//! Sessions whose output is checked against a transcript kept in the
//! repository, rather than against the original interpreter: what LIR 2 does
//! differently on purpose, and what the original never had.
//!
//! Each `tests/sessions/<name>.txt` is a session, in the format of
//! `tests/cases` (one line of input per line, `##` comment lines, `\u{...}`
//! escapes, a last `fin` added). It runs in-process, with standard output
//! and standard error written to one transcript, in order, and with
//! `charge` and `sauve` working on files in memory that hold `examples/`
//! and, at the top, the files of `tests/fixtures/`, as in `tests/reference.rs`. The transcript must equal `<name>.out`; with
//! `LIR_BLESS=1`, it is written there instead.

use std::cell::RefCell;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::rc::Rc;

use lir::files::Memory;
use lir::Interpreter;

/// A writer that several owners append to.
#[derive(Clone, Default)]
struct Shared(Rc<RefCell<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sessions_match_their_transcripts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("tests/sessions");
    let mut inputs: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "txt"))
        .collect();
    inputs.sort();
    assert!(!inputs.is_empty(), "no session in tests/sessions");
    let bless = std::env::var_os("LIR_BLESS").is_some();
    let mut failures = Vec::new();
    for input in inputs {
        let transcript = run(root, &fs::read_to_string(&input).unwrap());
        let expected_path = input.with_extension("out");
        if bless {
            fs::write(&expected_path, &transcript).unwrap();
            continue;
        }
        let expected = fs::read_to_string(&expected_path).unwrap_or_default();
        if transcript != expected {
            failures.push(format!(
                "{}\n--- expected\n{expected}\n--- got\n{transcript}",
                input.display()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn run(root: &Path, session: &str) -> String {
    let mut input: String = session
        .lines()
        .filter(|line| !line.starts_with("##"))
        .map(|line| unescape(line) + "\n")
        .collect();
    input.push_str("fin\n");
    let mut files = Memory::new();
    add_files(&mut files, root, &root.join("examples"));
    let fixtures = root.join("tests/fixtures");
    add_files(&mut files, &fixtures, &fixtures);
    let transcript = Shared::default();
    Interpreter::new(input.as_bytes(), transcript.clone(), transcript.clone())
        .with_files(files)
        .run()
        .unwrap();
    let bytes = transcript.0.borrow().clone();
    String::from_utf8(bytes).unwrap()
}

/// Adds the files under `dir`, by their path from `base`, and an empty
/// `.keep` in each folder below `base`, so that folders exist too.
fn add_files(files: &mut Memory, base: &Path, dir: &Path) {
    let relative = |path: &Path| {
        path.strip_prefix(base)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/")
    };
    if dir != base {
        files.insert(&format!("{}/.keep", relative(dir)), "");
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            add_files(files, base, &path);
        } else {
            files.insert(&relative(&path), fs::read(&path).unwrap());
        }
    }
}

/// Replaces `\u{...}` with the character.
fn unescape(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("\\u{") {
        let end = start + rest[start..].find('}').expect("unclosed \\u{");
        out.push_str(&rest[..start]);
        let code = u32::from_str_radix(&rest[start + 3..end], 16).expect("bad \\u{} escape");
        out.push(char::from_u32(code).expect("bad code point"));
        rest = &rest[end + 1..];
    }
    out + rest
}
