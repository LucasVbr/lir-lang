//! The read-eval-print loop and the execution of instructions.

use std::io::{self, BufRead, Write};

use crate::ast::{BinOp, Command, Condition, Expr, Instruction, RelOperator};
use crate::context::Context;
use crate::error::Error;
use crate::files::{Disk, Files};
use crate::input::LineReader;
use crate::java;
use crate::parser::{self, Parsed};
use crate::program::{Label, Program};
use crate::value::{Identifier, Value};

const PROMPT: &str = "? ";
const WELCOME: &str = "Interpréteur Langage IUT de Rodez, bienvenue !\n\
                       Entrez vos commandes et instructions après l’invite ? \n";
const GOODBYE: &str = "Au revoir, à bientôt !";

/// What running a command asks of the loop.
enum Outcome {
    /// Print `ok`, since the command printed nothing, and go on reading.
    Ok,
    /// Go on reading.
    Continue,
    /// Quit.
    Quit,
}

/// An interpreter session, reading from `input` and writing to `out` and,
/// for errors, `err`.
pub struct Interpreter<R, W, E> {
    input: LineReader<R>,
    out: W,
    err: E,
    context: Context,
    program: Program,
    /// Whether instructions come from a run of the program, rather than
    /// from the prompt.
    in_run: bool,
    /// Where `charge` and `sauve` find files.
    files: Box<dyn Files>,
}

impl<R: BufRead, W: Write, E: Write> Interpreter<R, W, E> {
    pub fn new(input: R, out: W, err: E) -> Self {
        Interpreter {
            input: LineReader::new(input),
            out,
            err,
            context: Context::default(),
            program: Program::default(),
            in_run: false,
            files: Box::new(Disk),
        }
    }

    /// The same session, with `charge` and `sauve` working on `files`
    /// rather than on the disk.
    pub fn with_files(mut self, files: impl Files + 'static) -> Self {
        self.files = Box::new(files);
        self
    }

    /// Runs the session until `fin`, or the end of the input.
    pub fn run(&mut self) -> io::Result<()> {
        writeln!(self.out, "{WELCOME}")?;
        loop {
            write!(self.out, "{PROMPT}")?;
            self.out.flush()?;
            let Some(line) = self.input.next_line()? else {
                // The original crashes here; ending quietly is kinder.
                return Ok(());
            };
            let result = parser::parse_line(&line).and_then(|parsed| match parsed {
                Parsed::Line(label, instruction) => {
                    self.program.insert(label, instruction);
                    self.print("ok\n")?;
                    Ok(Outcome::Continue)
                }
                Parsed::Command(command) => self.execute_line(&command),
            });
            match result {
                Ok(Outcome::Quit) => return self.out.flush(),
                Ok(Outcome::Ok | Outcome::Continue) => {}
                Err(error) => self.report(&error)?,
            }
        }
    }

    /// Runs the program of a file, as `charge` then `lance` would, without
    /// the prompt: no welcome, no `ok`. `entre` reads the input. Returns
    /// whether it went to its end without an error, which is then reported.
    pub fn run_file(&mut self, path: &str) -> io::Result<bool> {
        let result = self.load(path).and_then(|()| {
            self.program.start(Label::MIN);
            self.run_program()
        });
        match result {
            Ok(()) => {
                self.out.flush()?;
                Ok(true)
            }
            Err(error) => {
                self.report(&error)?;
                Ok(false)
            }
        }
    }

    fn report(&mut self, error: &Error) -> io::Result<()> {
        self.out.flush()?;
        writeln!(self.err, "nok : {error}")?;
        self.err.flush()
    }

    fn execute_line(&mut self, command: &Command) -> Result<Outcome, Error> {
        let outcome = self.execute_command(command)?;
        if let Outcome::Ok = outcome {
            self.print("ok\n")?;
        }
        // The original ends the line after `lance` and after an `affiche`
        // with arguments, which print without a line break.
        if matches!(
            command,
            Command::Lance(_) | Command::Instruction(Instruction::Affiche(Some(_)))
        ) {
            self.print("\n")?;
        }
        Ok(outcome)
    }

    fn execute_command(&mut self, command: &Command) -> Result<Outcome, Error> {
        match command {
            Command::Fin => {
                self.print(&format!("{GOODBYE}\n"))?;
                Ok(Outcome::Quit)
            }
            Command::Debut => {
                self.context.clear();
                self.program.clear();
                Ok(Outcome::Ok)
            }
            Command::Defs => {
                let listing = self.context.listing();
                self.print(&listing)?;
                Ok(Outcome::Continue)
            }
            Command::Lance(start) => {
                self.program.start(start.unwrap_or(Label::MIN));
                self.run_program()?;
                Ok(Outcome::Continue)
            }
            Command::Liste(start, end) => {
                let listing = self.program.listing(*start, *end)?;
                self.print(&listing)?;
                Ok(Outcome::Continue)
            }
            Command::Charge(path) => {
                self.load(path)?;
                Ok(Outcome::Ok)
            }
            Command::Sauve(path) => {
                let source = self.program.source();
                self.files.write(path, source.as_bytes()).map_err(|_| {
                    Error::new(
                        "impossible de sauvegarder le programme dans le fichier \
                         (le chemin est peut-être invalide)",
                    )
                })?;
                Ok(Outcome::Ok)
            }
            Command::Efface(start, end) => {
                self.program.erase(*start, *end)?;
                Ok(Outcome::Ok)
            }
            Command::Instruction(instruction) => self.execute(instruction),
        }
    }

    /// `charge`: replaces the program with the lines of a file. The program
    /// is cleared first, and again if a line is wrong, so a wrong file leaves
    /// none. Blank lines are skipped and not counted.
    fn load(&mut self, path: &str) -> Result<(), Error> {
        self.program.clear();
        let bytes = self
            .files
            .read(path)
            .map_err(|_| Error::new(format!("{} est introuvable", self.files.absolute(path))))?;
        let text = String::from_utf8_lossy(&bytes);
        let mut count = 0;
        for line in file_lines(&text) {
            if java::is_blank(line) {
                continue;
            }
            count += 1;
            // A line without a space cannot hold a label and a keyword.
            if !line.contains(' ') {
                self.program.clear();
                return Err(Error::new(format!("{line} n'est pas une ligne valide")));
            }
            match parser::parse_program_line(line) {
                Ok((label, instruction)) => self.program.insert(label, instruction),
                Err(_) => {
                    self.program.clear();
                    return Err(Error::new(format!("{line} => ligne {count}")));
                }
            }
        }
        Ok(())
    }

    /// Runs the program until it ends, stops or fails.
    ///
    /// This is a loop where the original recurses at each jump, which
    /// overflows its stack after a few thousand jumps.
    fn run_program(&mut self) -> Result<(), Error> {
        self.in_run = true;
        let result = (|| {
            while let Some(instruction) = self.program.next_instruction() {
                self.execute(&instruction)?;
            }
            Ok(())
        })();
        self.in_run = false;
        result
    }

    /// `vaen`: inside a run, the loop goes on at the target; typed at the
    /// prompt, it runs the program from there.
    fn jump(&mut self, target: Label) -> Result<(), Error> {
        self.program.jump(target)?;
        if self.in_run {
            Ok(())
        } else {
            self.run_program()
        }
    }

    /// Runs an instruction. The outcome matters only when it is typed at the
    /// prompt.
    fn execute(&mut self, instruction: &Instruction) -> Result<Outcome, Error> {
        match instruction {
            Instruction::Affiche(None) => {
                self.print("\n")?;
                Ok(Outcome::Continue)
            }
            Instruction::Affiche(Some(expr)) => {
                let value = self.eval(expr)?;
                self.print(&value.to_string())?;
                Ok(Outcome::Continue)
            }
            Instruction::Var(target, expr) => {
                let value = self.eval(expr)?;
                self.context.set(target, value);
                Ok(Outcome::Ok)
            }
            Instruction::Stop => {
                self.program.stop();
                Ok(Outcome::Ok)
            }
            Instruction::Entre(id) => {
                self.read_into(id)?;
                Ok(Outcome::Ok)
            }
            Instruction::Procedure(target) => {
                self.program.call(*target);
                Ok(Outcome::Ok)
            }
            Instruction::Retour => {
                self.program.return_from_call()?;
                Ok(Outcome::Ok)
            }
            Instruction::Vaen(target) => {
                self.jump(*target)?;
                Ok(Outcome::Ok)
            }
            Instruction::Si(condition, target) => {
                if self.holds(condition)? {
                    self.jump(*target)?;
                }
                Ok(Outcome::Ok)
            }
        }
    }

    /// The value of an expression. Its types were checked when it was
    /// parsed.
    fn eval(&self, expr: &Expr) -> Result<Value, Error> {
        Ok(match expr {
            Expr::Literal(value) => value.clone(),
            Expr::Variable(id) => self.context.get(id),
            Expr::Neg(operand) => Value::Int(self.eval_int(operand)?.wrapping_neg()),
            Expr::Binary { op, left, right } => match (self.eval(left)?, self.eval(right)?) {
                (Value::Int(a), Value::Int(b)) => Value::Int(apply(*op, a, b)?),
                (Value::Str(a), Value::Str(b)) => Value::string(a + &b)?,
                _ => unreachable!("types are checked when parsed"),
            },
        })
    }

    fn eval_int(&self, expr: &Expr) -> Result<i32, Error> {
        match self.eval(expr)? {
            Value::Int(n) => Ok(n),
            Value::Str(_) => unreachable!("types are checked when parsed"),
        }
    }

    /// `entre`: reads the next line of input. An integer is trimmed first; a
    /// string is kept as typed. At the end of the input, where the original
    /// crashes, this reads an empty line.
    fn read_into(&mut self, id: &Identifier) -> Result<(), Error> {
        let io_error = |e: io::Error| Error::new(e.to_string());
        self.out.flush().map_err(io_error)?;
        let line = self
            .input
            .next_line()
            .map_err(io_error)?
            .unwrap_or_default();
        let value = if id.is_string() {
            Value::string(line).ok()
        } else {
            java::parse_int(java::trim(&line)).map(Value::Int)
        };
        let value = value.ok_or_else(|| Error::new("type saisi et type demandé incompatibles"))?;
        self.context.set(id, value);
        Ok(())
    }

    fn holds(&self, condition: &Condition) -> Result<bool, Error> {
        let ordering = match (self.eval(&condition.left)?, self.eval(&condition.right)?) {
            (Value::Int(a), Value::Int(b)) => a.cmp(&b),
            (Value::Str(a), Value::Str(b)) => a.cmp(&b),
            _ => unreachable!("a condition compares values of one type"),
        };
        Ok(match condition.operator {
            RelOperator::Lt => ordering.is_lt(),
            RelOperator::Le => ordering.is_le(),
            RelOperator::Gt => ordering.is_gt(),
            RelOperator::Ge => ordering.is_ge(),
            RelOperator::Eq => ordering.is_eq(),
            RelOperator::Ne => ordering.is_ne(),
        })
    }

    fn print(&mut self, text: &str) -> Result<(), Error> {
        self.out
            .write_all(text.as_bytes())
            .map_err(|e| Error::new(e.to_string()))
    }
}

/// The lines of a file, as `BufferedReader.readLine` cuts them: at `\n`,
/// `\r` or `\r\n`.
fn file_lines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        match rest.find(['\n', '\r']) {
            Some(end) => {
                lines.push(&rest[..end]);
                let skip = if rest[end..].starts_with("\r\n") {
                    2
                } else {
                    1
                };
                rest = &rest[end + skip..];
            }
            None => {
                lines.push(rest);
                rest = "";
            }
        }
    }
    lines
}

/// Integer arithmetic as in Java: wrapping on overflow, division truncated
/// toward zero.
fn apply(operator: BinOp, left: i32, right: i32) -> Result<i32, Error> {
    let division_by_zero = || Error::new("division par 0");
    Ok(match operator {
        BinOp::Add => left.wrapping_add(right),
        BinOp::Sub => left.wrapping_sub(right),
        BinOp::Mul => left.wrapping_mul(right),
        BinOp::Div if right == 0 => return Err(division_by_zero()),
        BinOp::Div => left.wrapping_div(right),
        BinOp::Rem if right == 0 => return Err(division_by_zero()),
        BinOp::Rem => left.wrapping_rem(right),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_is_java_int_arithmetic() {
        assert_eq!(apply(BinOp::Add, i32::MAX, 1), Ok(i32::MIN));
        assert_eq!(apply(BinOp::Mul, 65536, 65536), Ok(0));
        assert_eq!(apply(BinOp::Div, -7, 2), Ok(-3));
        assert_eq!(apply(BinOp::Rem, -7, 2), Ok(-1));
        assert_eq!(apply(BinOp::Div, i32::MIN, -1), Ok(i32::MIN));
        assert_eq!(apply(BinOp::Rem, i32::MIN, -1), Ok(0));
        assert_eq!(apply(BinOp::Rem, 1, 0), Err(Error::new("division par 0")));
    }

    fn session(input: &str) -> (String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .run()
            .unwrap();
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn a_short_session() {
        let (out, err) = session("affiche \"a\" + $b\naffiche 1/0\n10 affiche\nfin\n");
        assert_eq!(out, format!("{WELCOME}\n? a\n? ? ok\n? {GOODBYE}\n"));
        assert_eq!(err, "nok : division par 0\n");
    }

    #[test]
    fn var_assigns_and_says_ok() {
        let (out, err) = session("var x = 6 * 7\nvar $s = \"x=\"\naffiche $s + x\nfin\n");
        assert_eq!(out, format!("{WELCOME}\n? ok\n? ok\n? ? {GOODBYE}\n"));
        assert_eq!(err, "nok : opérande invalide ou type incompatible\n");
        let (out, _) = session("var x = 6 * 7\nvar $s = \"x=\"\naffiche $s\naffiche x\nfin\n");
        assert_eq!(
            out,
            format!("{WELCOME}\n? ok\n? ok\n? x=\n? 42\n? {GOODBYE}\n")
        );
    }

    /// The original recurses at each jump and overflows its stack in long
    /// loops. Here a jump is a jump.
    #[test]
    fn long_loops_do_not_overflow() {
        let (out, err) =
            session("10 var i = i + 1\n20 si i < 200000 vaen 10\n30 affiche i\nlance\nfin\n");
        assert_eq!(err, "");
        assert!(
            out.ends_with("? 200000\n? Au revoir, à bientôt !\n"),
            "{out}"
        );
    }

    #[test]
    fn charge_and_sauve_work_in_memory() {
        let mut files = crate::files::Memory::new();
        files.insert("examples/a.lir", "10 affiche \"a\"\n\n20 affiche 1 + 1\n");
        files.insert("dossier.lir/.keep", "");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let input = "charge ./examples//a.lir\nlance\nsauve b.lir\ndebut\ncharge /b.lir\n\
                     liste\ncharge c.lir\nsauve dossier.lir\nfin\n";
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert!(
            out.contains("? ok\n? a2\n? ok\n? ok\n? ok\n? 10 affiche \"a\"\n20 affiche 1 + 1\n"),
            "{out}"
        );
        assert_eq!(
            err,
            "nok : /c.lir est introuvable\n\
             nok : impossible de sauvegarder le programme dans le fichier \
             (le chemin est peut-être invalide)\n"
        );
    }
}
