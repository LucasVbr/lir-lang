use std::io;
use std::process::ExitCode;

use lir::Interpreter;

fn main() -> ExitCode {
    let mut interpreter = Interpreter::new(io::stdin().lock(), io::stdout().lock(), io::stderr());
    match interpreter.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
