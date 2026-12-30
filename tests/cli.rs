//! The command line: a file to run, options.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn lir(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_lir"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}

fn program(name: &str, source: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, source).unwrap();
    path
}

#[test]
fn runs_a_file_without_the_prompt() {
    let output = lir(&["examples/factorielle.lir"], "5\n");
    assert!(output.status.success());
    assert_eq!(
        text(&output.stdout),
        "Bienvenue dans le programme factorielle.lir !\nEntrez un entier : 5! = 120\n"
    );
    assert_eq!(text(&output.stderr), "");
}

#[test]
fn reports_a_failing_run_and_fails() {
    let path = program(
        "fails.lir",
        "10 affiche \"a\"\n20 var $x = 1 / 0\n30 affiche \"b\"\n",
    );
    let output = lir(&[path.to_str().unwrap()], "");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "a");
    assert_eq!(text(&output.stderr), "nok : division par 0\n");
}

#[test]
fn reports_a_file_it_cannot_load() {
    let output = lir(&["absent.lir"], "");
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).ends_with("/absent.lir est introuvable\n"));

    let path = program("wrong.lir", "10 affiche 1\n20 afiche 2\n");
    let output = lir(&[path.to_str().unwrap()], "");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stderr), "nok : 20 afiche 2 => ligne 2\n");
}

#[test]
fn stop_ends_the_run_with_success() {
    let path = program("stop.lir", "10 affiche \"a\"\n20 stop\n30 affiche \"b\"\n");
    let output = lir(&[path.to_str().unwrap()], "");
    assert!(output.status.success());
    assert_eq!(text(&output.stdout), "a");
}

#[test]
fn options() {
    let help = lir(&["--help"], "");
    assert!(help.status.success());
    assert!(text(&help.stdout).starts_with("Usage: lir [FILE.lir]"));
    let version = lir(&["-V"], "");
    assert_eq!(
        text(&version.stdout),
        format!("lir {}\n", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(lir(&["--nope"], "").status.code(), Some(2));
    assert_eq!(lir(&["a.lir", "b.lir"], "").status.code(), Some(2));
}

#[test]
fn without_a_file_the_session_is_interactive() {
    let output = lir(&[], "affiche 1\nfin\n");
    assert!(text(&output.stdout).starts_with("Interpréteur Langage IUT de Rodez, bienvenue !"));
    assert!(text(&output.stdout).ends_with("? 1\n? Au revoir, à bientôt !\n"));
}
