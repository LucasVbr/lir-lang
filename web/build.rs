//! Embeds every program of the repository's `examples/`, so that the
//! playground's `charge examples/<name>` finds the same files as the
//! interpreter.

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("examples/ next to web/")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".lir"))
        .collect();
    names.sort();
    let entries: String = names
        .iter()
        .map(|name| {
            let path = dir.join(name).canonicalize().unwrap();
            format!("    ({name:?}, include_bytes!({path:?})),\n")
        })
        .collect();
    let code = format!("&[\n{entries}]");
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("examples.rs");
    fs::write(out, code).unwrap();
}
