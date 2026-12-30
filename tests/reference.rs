//! Compares this interpreter with the original one, the jar of the rendu-2021
//! release (`scripts/fetch-reference.sh` downloads it to `reference/`, or set
//! `LIR_REFERENCE_JAR`).
//!
//! Only what LIR 2 still does as LIR 1 is compared here. What it does
//! differently on purpose (full expressions, new messages for malformed lines,
//! the divergences listed in the guide) is checked by `tests/sessions.rs`.
//!
//! Each file of `tests/cases` is a session: one line of input per line, with
//! `\u{...}` escapes, and `##` starting a comment line. A last `fin` is added.
//! Both interpreters get the same lines, and must give the same standard
//! output, standard error, interleaving of the two, and exit status, and
//! leave the same files behind. Each run has a working directory of its own,
//! holding a copy of `examples/` and of the files in `tests/fixtures`; its
//! path is shown as `<dir>` in the outputs.
//!
//! The input goes through a pseudo-terminal, one line at a time: the next line
//! is written only once the interpreter has read the previous one, and a
//! moment later. The original reads `entre` with a `Scanner` of its own, which
//! misses lines that the main `Scanner` has already buffered: from a pipe, but
//! also from the terminal when a line arrives right after the previous one,
//! since Java's decoder reads on while `available()` says there is more.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);

/// How long to wait, once a line has been read, before writing the next one.
const SETTLE: Duration = Duration::from_millis(30);

#[test]
fn same_output_as_the_original() {
    let Some(jar) = reference_jar() else {
        return;
    };
    let cases = load_cases();
    assert!(!cases.is_empty(), "no case in tests/cases");
    let workers = thread::available_parallelism().map_or(4, |n| n.get());
    let failures: Vec<String> = thread::scope(|scope| {
        let chunks: Vec<_> = cases.chunks(cases.len().div_ceil(workers)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                let jar = &jar;
                scope.spawn(move || {
                    chunk
                        .iter()
                        .filter_map(|case| compare(jar, case))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert!(
        failures.is_empty(),
        "{} of {} cases differ from the original:\n\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

fn reference_jar() -> Option<PathBuf> {
    let jar = std::env::var_os("LIR_REFERENCE_JAR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("reference/interpreteurLIR.jar")
        });
    if jar.is_file() {
        return Some(jar);
    }
    if std::env::var_os("LIR_SKIP_REFERENCE").is_some() {
        eprintln!("LIR_SKIP_REFERENCE is set: not comparing with the original");
        return None;
    }
    panic!(
        "{} is missing: run scripts/fetch-reference.sh (needs Java to run), \
         or set LIR_SKIP_REFERENCE=1 to skip this test",
        jar.display()
    );
}

struct Case {
    name: String,
    lines: Vec<String>,
}

fn load_cases() -> Vec<Case> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases");
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            let mut lines: Vec<String> = text
                .lines()
                .filter(|line| !line.starts_with("##"))
                .map(unescape)
                .collect();
            lines.push("fin".into());
            Case {
                name: path.file_stem().unwrap().to_string_lossy().into_owned(),
                lines,
            }
        })
        .collect()
}

/// Replaces `\u{...}` with the character.
fn unescape(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("\\u{") {
        out.push_str(&rest[..start]);
        let end = start + rest[start..].find('}').expect("unclosed \\u{");
        let code = u32::from_str_radix(&rest[start + 3..end], 16).expect("bad \\u{} escape");
        out.push(char::from_u32(code).expect("not a character"));
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[derive(PartialEq)]
struct Outputs {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    merged: Vec<u8>,
    status: Option<i32>,
    /// The files in the working directory after the run, by path.
    files: BTreeMap<String, Vec<u8>>,
}

fn compare(jar: &Path, case: &Case) -> Option<String> {
    let java = |dir: &Path| {
        let mut command = Command::new(std::env::var_os("JAVA").unwrap_or_else(|| "java".into()));
        command
            .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC"])
            .args(["-Dstdout.encoding=UTF-8", "-Dstderr.encoding=UTF-8"])
            .args(["-Dsun.stdout.encoding=UTF-8", "-Dsun.stderr.encoding=UTF-8"])
            .arg("-jar")
            .arg(jar)
            .current_dir(dir);
        command
    };
    let rust = |dir: &Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lir"));
        command.current_dir(dir);
        command
    };
    let expected = outputs(&case.name, "java", &java, &case.lines);
    let actual = outputs(&case.name, "rust", &rust, &case.lines);
    if expected == actual {
        return None;
    }
    let mut report = format!("--- case {} ---\n", case.name);
    let mut section = |what: &str, expected: &[u8], actual: &[u8]| {
        if expected != actual {
            report += &format!(
                "{what}:\n  original: {:?}\n  port:     {:?}\n",
                String::from_utf8_lossy(expected),
                String::from_utf8_lossy(actual)
            );
        }
    };
    section("stdout", &expected.stdout, &actual.stdout);
    section("stderr", &expected.stderr, &actual.stderr);
    if expected.stdout == actual.stdout && expected.stderr == actual.stderr {
        section(
            "stdout and stderr together",
            &expected.merged,
            &actual.merged,
        );
    }
    if expected.files != actual.files {
        report += &format!(
            "files:\n  original: {:?}\n  port:     {:?}\n",
            readable(&expected.files),
            readable(&actual.files)
        );
    }
    if expected.status != actual.status {
        report += &format!(
            "exit status: original {:?}, port {:?}\n",
            expected.status, actual.status
        );
    }
    Some(report)
}

/// Runs the session twice: with stdout and stderr apart, then together.
fn outputs(
    case: &str,
    implementation: &str,
    command: &dyn Fn(&Path) -> Command,
    lines: &[String],
) -> Outputs {
    let dir = work_dir(case, implementation, "apart");
    let mut apart = command(&dir);
    apart.stdout(Stdio::piped()).stderr(Stdio::piped());
    let (mut child, pty) = spawn(apart);
    let stdout = read_all(child.stdout.take().unwrap());
    let stderr = read_all(child.stderr.take().unwrap());
    let status = feed_and_wait(&mut child, &pty, lines, case);
    let (stdout, stderr) = (
        hide_dir(stdout.join().unwrap(), &dir),
        hide_dir(stderr.join().unwrap(), &dir),
    );
    let files = files_in(&dir);

    let dir = work_dir(case, implementation, "together");
    let (reader, writer) = pipe();
    let mut together = command(&dir);
    together
        .stdout(Stdio::from(writer.try_clone().unwrap()))
        .stderr(Stdio::from(writer));
    let (mut child, pty) = spawn(together);
    let merged = read_all(fs::File::from(reader));
    let merged_status = feed_and_wait(&mut child, &pty, lines, case);
    let merged = hide_dir(merged.join().unwrap(), &dir);
    assert_eq!(
        status.code(),
        merged_status.code(),
        "{case}: exit status changed between runs"
    );
    Outputs {
        stdout,
        stderr,
        merged,
        status: status.code(),
        files,
    }
}

/// Replaces the path of the working directory with `<dir>`.
fn hide_dir(output: Vec<u8>, dir: &Path) -> Vec<u8> {
    let text = String::from_utf8_lossy(&output);
    text.replace(&*dir.to_string_lossy(), "<dir>").into_bytes()
}

/// The files under `dir`, by relative path.
fn files_in(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let name = path
                    .strip_prefix(dir)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                files.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    files
}

fn readable(files: &BTreeMap<String, Vec<u8>>) -> BTreeMap<&str, String> {
    files
        .iter()
        .map(|(name, bytes)| (name.as_str(), String::from_utf8_lossy(bytes).into_owned()))
        .collect()
}

/// A fresh working directory for one run, with the LIR 1 examples under
/// `examples/` and the files of `tests/fixtures`.
fn work_dir(case: &str, implementation: &str, run: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("reference")
        .join(case)
        .join(format!("{implementation}-{run}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The jar only runs LIR 1, so both get the LIR 1 examples.
    copy_dir(
        &root.join("tests/fixtures/examples-lir1"),
        &dir.join("examples"),
    );
    copy_dir(&root.join("tests/fixtures"), &dir);
    dir
}

fn copy_dir(from: &Path, to: &Path) {
    if !from.is_dir() {
        return;
    }
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

struct Pty {
    master: fs::File,
    slave: OwnedFd,
}

/// Spawns the command with a pseudo-terminal as its standard input. The
/// command is dropped here, closing its copies of the pipes' write ends.
fn spawn(mut command: Command) -> (Child, Pty) {
    let pty = open_pty();
    command.stdin(Stdio::from(pty.slave.try_clone().unwrap()));
    let child = command.spawn().expect("cannot start the interpreter");
    (child, pty)
}

fn open_pty() -> Pty {
    let (mut master, mut slave) = (0, 0);
    // SAFETY: openpty writes two file descriptors, which we then own.
    let (master, slave) = unsafe {
        let rc = libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        assert_eq!(rc, 0, "openpty failed");
        (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
    };
    // No echo: nothing would read it from the master side.
    // SAFETY: termios is plain data, filled by tcgetattr before use.
    unsafe {
        let mut termios: libc::termios = std::mem::zeroed();
        assert_eq!(libc::tcgetattr(slave.as_raw_fd(), &mut termios), 0);
        termios.c_lflag &= !(libc::ECHO | libc::ECHONL);
        assert_eq!(
            libc::tcsetattr(slave.as_raw_fd(), libc::TCSANOW, &termios),
            0
        );
    }
    Pty {
        master: fs::File::from(master),
        slave,
    }
}

fn pipe() -> (OwnedFd, OwnedFd) {
    let mut fds = [0; 2];
    // SAFETY: pipe writes two file descriptors, which we then own.
    unsafe {
        assert_eq!(libc::pipe(fds.as_mut_ptr()), 0, "pipe failed");
        (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1]))
    }
}

/// Bytes written to the terminal and not read yet by the interpreter.
fn unread(pty: &Pty) -> libc::c_int {
    let mut count: libc::c_int = 0;
    // SAFETY: FIONREAD writes one int.
    let rc = unsafe { libc::ioctl(pty.slave.as_raw_fd(), libc::FIONREAD as _, &mut count) };
    assert_eq!(rc, 0, "ioctl(FIONREAD) failed");
    count
}

fn feed_and_wait(child: &mut Child, pty: &Pty, lines: &[String], case: &str) -> ExitStatus {
    let deadline = Instant::now() + TIMEOUT;
    let mut master = &pty.master;
    for line in lines {
        // Wait until the previous line has been read.
        while unread(pty) > 0 {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            check_deadline(child, deadline, case);
            thread::sleep(Duration::from_millis(2));
        }
        if child.try_wait().unwrap().is_some() {
            break;
        }
        // Let the reader finish its read before the next line shows up.
        thread::sleep(SETTLE);
        master.write_all(format!("{line}\n").as_bytes()).unwrap();
    }
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        check_deadline(child, deadline, case);
        thread::sleep(Duration::from_millis(5));
    }
}

fn check_deadline(child: &mut Child, deadline: Instant, case: &str) {
    if Instant::now() > deadline {
        let _ = child.kill();
        panic!("{case}: no exit after {TIMEOUT:?}");
    }
}

fn read_all(mut from: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        from.read_to_end(&mut bytes).unwrap();
        bytes
    })
}
