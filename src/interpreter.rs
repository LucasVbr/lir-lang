//! The read-eval-print loop and the execution of instructions.

use std::io::{self, BufRead, Write};

use crate::ast::{Command, Expr, Instruction, IntOperator, Operand};
use crate::context::Context;
use crate::error::Error;
use crate::input::LineReader;
use crate::java;
use crate::lexer::{self, Line};
use crate::parser;
use crate::program::{Label, Program};
use crate::value::Value;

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
}

impl<R: BufRead, W: Write, E: Write> Interpreter<R, W, E> {
    pub fn new(input: R, out: W, err: E) -> Self {
        Interpreter {
            input: LineReader::new(input),
            out,
            err,
            context: Context::default(),
            program: Program::default(),
        }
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
            let line = lexer::split_line(&line);
            let result = match line.label {
                Some(label) => self.edit_program(label, &line),
                None => self.execute_line(&line),
            };
            match result {
                Ok(Outcome::Quit) => return self.out.flush(),
                Ok(Outcome::Ok | Outcome::Continue) => {}
                Err(error) => self.report(&error)?,
            }
        }
    }

    fn report(&mut self, error: &Error) -> io::Result<()> {
        self.out.flush()?;
        writeln!(self.err, "nok : {error}")?;
        self.err.flush()
    }

    /// Adds a line to the program. The keyword is checked first, then the
    /// arguments, then the label.
    fn edit_program(&mut self, label: &str, line: &Line) -> Result<Outcome, Error> {
        let keyword = lexer::instruction_keyword(line.keyword)?;
        let instruction = parser::parse_instruction(keyword, line.arguments)?;
        let label = Label::parse(label)?;
        self.program.insert(label, instruction);
        self.print("ok\n")?;
        Ok(Outcome::Continue)
    }

    fn execute_line(&mut self, line: &Line) -> Result<Outcome, Error> {
        let keyword = lexer::command_keyword(line.keyword)?;
        let command = parser::parse_command(keyword, line.arguments)?;
        let outcome = self.execute_command(&command)?;
        if let Outcome::Ok = outcome {
            self.print("ok\n")?;
        }
        // The original ends the line after `lance` and after an `affiche`
        // with arguments, which print without a line break.
        if line.keyword == "lance" || line.keyword == "affiche" && !java::is_blank(line.arguments) {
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
            Command::Efface(start, end) => {
                self.program.erase(*start, *end)?;
                Ok(Outcome::Ok)
            }
            Command::Instruction(instruction) => self.execute(instruction),
        }
    }

    /// Runs the program until it ends, stops or fails.
    fn run_program(&mut self) -> Result<(), Error> {
        while let Some(instruction) = self.program.next_instruction() {
            self.execute(&instruction)?;
        }
        Ok(())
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
                let value = self.evaluate(expr)?;
                self.print(&value.to_string())?;
                Ok(Outcome::Continue)
            }
            Instruction::Var(expr) => {
                self.evaluate(expr)?;
                Ok(Outcome::Ok)
            }
            Instruction::Stop => {
                self.program.stop();
                Ok(Outcome::Ok)
            }
        }
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<Value, Error> {
        let (target, value) = match expr {
            Expr::Int {
                target,
                left,
                operation,
            } => {
                let left = self.int_operand(left);
                let value = match operation {
                    None => left,
                    Some((operator, right)) => apply(*operator, left, self.int_operand(right))?,
                };
                (target, Value::Int(value))
            }
            Expr::Str {
                target,
                left,
                right,
            } => {
                let mut value = self.string_operand(left);
                if let Some(right) = right {
                    value.push_str(&self.string_operand(right));
                }
                (target, Value::string(value)?)
            }
        };
        if let Some(target) = target {
            self.context.set(target, value.clone());
        }
        Ok(value)
    }

    fn operand(&self, operand: &Operand) -> Value {
        match operand {
            Operand::Literal(value) => value.clone(),
            Operand::Variable(id) => self.context.get(id),
        }
    }

    fn int_operand(&self, operand: &Operand) -> i32 {
        match self.operand(operand) {
            Value::Int(n) => n,
            Value::Str(_) => unreachable!("an integer operand holds an integer"),
        }
    }

    fn string_operand(&self, operand: &Operand) -> String {
        match self.operand(operand) {
            Value::Str(s) => s,
            Value::Int(_) => unreachable!("a string operand holds a string"),
        }
    }

    fn print(&mut self, text: &str) -> Result<(), Error> {
        self.out
            .write_all(text.as_bytes())
            .map_err(|e| Error::new(e.to_string()))
    }
}

/// Integer arithmetic as in Java: wrapping on overflow, division truncated
/// toward zero.
fn apply(operator: IntOperator, left: i32, right: i32) -> Result<i32, Error> {
    let division_by_zero = || Error::new("division par 0");
    Ok(match operator {
        IntOperator::Add => left.wrapping_add(right),
        IntOperator::Sub => left.wrapping_sub(right),
        IntOperator::Mul => left.wrapping_mul(right),
        IntOperator::Div if right == 0 => return Err(division_by_zero()),
        IntOperator::Div => left.wrapping_div(right),
        IntOperator::Rem if right == 0 => return Err(division_by_zero()),
        IntOperator::Rem => left.wrapping_rem(right),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_is_java_int_arithmetic() {
        assert_eq!(apply(IntOperator::Add, i32::MAX, 1), Ok(i32::MIN));
        assert_eq!(apply(IntOperator::Mul, 65536, 65536), Ok(0));
        assert_eq!(apply(IntOperator::Div, -7, 2), Ok(-3));
        assert_eq!(apply(IntOperator::Rem, -7, 2), Ok(-1));
        assert_eq!(apply(IntOperator::Div, i32::MIN, -1), Ok(i32::MIN));
        assert_eq!(apply(IntOperator::Rem, i32::MIN, -1), Ok(0));
        assert_eq!(
            apply(IntOperator::Rem, 1, 0),
            Err(Error::new("division par 0"))
        );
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
        assert_eq!(err, "nok : x n'est pas un identificateur de chaine\n");
        let (out, _) = session("var x = 6 * 7\nvar $s = \"x=\"\naffiche $s\naffiche x\nfin\n");
        assert_eq!(
            out,
            format!("{WELCOME}\n? ok\n? ok\n? x=\n? 42\n? {GOODBYE}\n")
        );
    }
}
