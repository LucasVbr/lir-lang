use std::env;
use std::io;
use std::process::ExitCode;

use lir::Interpreter;

const USAGE: &str = "\
Usage: lir [FILE.lir]

Without a file, starts an interactive session. With one, runs its program
as charge then lance would, reading what entre asks for from the input.

Options:
  -h, --help     Show this help
  -V, --version  Show the version";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut interpreter = Interpreter::new(io::stdin().lock(), io::stdout().lock(), io::stderr());
    let result = match args.as_slice() {
        [] => interpreter.run().map(|()| true),
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        [flag] if flag == "-V" || flag == "--version" => {
            println!("lir {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [flag] if flag.starts_with('-') && flag != "-" => {
            eprintln!("lir: unknown option {flag}\n\n{USAGE}");
            return ExitCode::from(2);
        }
        [path] => interpreter.run_file(path),
        _ => {
            eprintln!("lir: one file at most\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
