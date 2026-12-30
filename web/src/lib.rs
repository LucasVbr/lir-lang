//! The LIR interpreter for a browser: a WebAssembly module that runs one
//! session, reading and writing through functions that JavaScript provides.
//!
//! The page runs the module in a Web Worker. `read` blocks until the user
//! has typed a line, which the worker waits for on a `SharedArrayBuffer`, so
//! `entre` can ask for input in the middle of a program, as in a terminal.
//!
//! The crate is empty on other targets.

#![cfg(target_arch = "wasm32")]

use std::io::{self, BufReader, Read, Write};

use lir::files::Memory;
use lir::Interpreter;

#[link(wasm_import_module = "lir")]
extern "C" {
    /// Copies at most `capacity` bytes of input to `buffer`, waiting for
    /// some if there are none, and returns how many: 0 at the end.
    fn read(buffer: *mut u8, capacity: usize) -> usize;

    /// Writes `length` bytes to standard output (1) or error (2).
    fn write(stream: u32, bytes: *const u8, length: usize);
}

/// What the user types.
struct Input;

impl Read for Input {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        // SAFETY: the function writes at most `buffer.len()` bytes to it.
        Ok(unsafe { read(buffer.as_mut_ptr(), buffer.len()) })
    }
}

/// Standard output (1) or error (2).
struct Output(u32);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        // SAFETY: the function only reads the `bytes.len()` bytes given.
        unsafe { write(self.0, bytes.as_ptr(), bytes.len()) };
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The example programs, which `charge examples/<name>` loads.
const EXAMPLES: [(&str, &[u8]); 4] = [
    ("demo.lir", include_bytes!("../../examples/demo.lir")),
    (
        "etatCivil.lir",
        include_bytes!("../../examples/etatCivil.lir"),
    ),
    (
        "factorielle.lir",
        include_bytes!("../../examples/factorielle.lir"),
    ),
    (
        "Median3Entiers.lir",
        include_bytes!("../../examples/Median3Entiers.lir"),
    ),
];

/// The name under which the editor's program is given to the session.
const PROGRAM: &str = "programme.lir";

/// Reserves `length` bytes, for the page to copy the editor's program to
/// before calling [`lir_run`].
#[no_mangle]
pub extern "C" fn lir_alloc(length: usize) -> *mut u8 {
    let mut bytes = Vec::<u8>::with_capacity(length);
    let pointer = bytes.as_mut_ptr();
    std::mem::forget(bytes);
    pointer
}

/// Runs a session until `fin` or the end of the input. Files live in memory,
/// and last as long as the session: `examples/`, and the editor's program,
/// `length` bytes at `program` from [`lir_alloc`], as `programme.lir`.
///
/// # Safety
///
/// `program` must come from `lir_alloc(length)`, with `length` bytes written.
#[no_mangle]
pub unsafe extern "C" fn lir_run(program: *mut u8, length: usize) {
    let mut files = Memory::new();
    // SAFETY: allocated by lir_alloc with this capacity, and filled.
    files.insert(PROGRAM, unsafe {
        Vec::from_raw_parts(program, length, length)
    });
    for (name, contents) in EXAMPLES {
        files.insert(&format!("examples/{name}"), contents);
    }
    let input = BufReader::new(Input);
    let _ = Interpreter::new(input, Output(1), Output(2))
        .with_files(files)
        .run();
}
