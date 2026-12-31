//! The read-eval-print loop and the execution of instructions.

use std::io::{self, BufRead, Write};

use crate::ast::{BinOp, Command, Conversion, Expr, Instruction, LogicOp, Place, RelOperator};
use crate::context::Context;
use crate::error::Error;
use crate::files::{Disk, Files};
use crate::input::LineReader;
use crate::java;
use crate::parser::{self, Parsed};
use crate::program::{Label, Program};
use crate::value::{bool_word, float_text, parse_decimal, Identifier, Value};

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
                self.context.set(variable(target)?, value);
                Ok(Outcome::Ok)
            }
            Instruction::Update(target, op, expr) => {
                let target = variable(target)?;
                let current = self.context.get(target)?;
                let value = combine(*op, current, self.eval(expr)?)?;
                self.context.set(target, value);
                Ok(Outcome::Ok)
            }
            Instruction::Stop => {
                self.program.stop();
                Ok(Outcome::Ok)
            }
            Instruction::Entre(target) => {
                self.read_into(variable(target)?)?;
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
                match self.eval(condition)? {
                    Value::Bool(true) => self.jump(*target)?,
                    Value::Bool(false) => {}
                    _ => return Err(Error::new("la condition doit être un booléen")),
                }
                Ok(Outcome::Ok)
            }
        }
    }

    /// The value of an expression. A variable may hold either type, so
    /// types are checked here.
    fn eval(&self, expr: &Expr) -> Result<Value, Error> {
        Ok(match expr {
            Expr::Literal(value) => value.clone(),
            Expr::Variable(id) => self.context.get(id)?,
            Expr::Array(_) | Expr::Index { .. } => return Err(incompatible()),
            Expr::Neg(operand) => match self.eval(operand)? {
                Value::Int(n) => Value::Int(n.wrapping_neg()),
                Value::Float(x) => Value::Float(-x),
                _ => return Err(incompatible()),
            },
            Expr::Convert(conversion, operand) => convert(*conversion, self.eval(operand)?)?,
            Expr::Binary { op, left, right } => combine(*op, self.eval(left)?, self.eval(right)?)?,
            Expr::Not(operand) => Value::Bool(!self.eval_bool(operand)?),
            Expr::Compare { op, left, right } => {
                Value::Bool(compare(*op, self.eval(left)?, self.eval(right)?)?)
            }
            // The right side is evaluated only when the left side does not
            // decide.
            Expr::Logic { op, left, right } => {
                let left = self.eval_bool(left)?;
                Value::Bool(match op {
                    LogicOp::And => left && self.eval_bool(right)?,
                    LogicOp::Or => left || self.eval_bool(right)?,
                })
            }
        })
    }

    fn eval_bool(&self, expr: &Expr) -> Result<bool, Error> {
        match self.eval(expr)? {
            Value::Bool(b) => Ok(b),
            _ => Err(incompatible()),
        }
    }

    /// `entre`: reads the next line of input: an integer when it is one,
    /// blanks around it aside, else a decimal when it is one, otherwise the
    /// line as typed. At the end of the input, where the original
    /// crashes, this reads an empty line.
    fn read_into(&mut self, id: &Identifier) -> Result<(), Error> {
        let io_error = |e: io::Error| Error::new(e.to_string());
        self.out.flush().map_err(io_error)?;
        let line = self
            .input
            .next_line()
            .map_err(io_error)?
            .unwrap_or_default();
        let text = java::trim(&line);
        let value = match (java::parse_int(text), parse_decimal(text)) {
            (Some(n), _) => Value::Int(n),
            (None, Some(x)) => Value::Float(x),
            (None, None) => Value::string(line)?,
        };
        self.context.set(id, value);
        Ok(())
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
        BinOp::Concat => return Err(incompatible()),
    })
}

/// A binary operation on two values.
fn combine(op: BinOp, left: Value, right: Value) -> Result<Value, Error> {
    match (op, left, right) {
        (op, Value::Int(a), Value::Int(b)) => Ok(Value::Int(apply(op, a, b)?)),
        // A concatenation: the other side becomes its text.
        (BinOp::Add, a, b) if matches!(a, Value::Str(_)) || matches!(b, Value::Str(_)) => {
            Value::string(format!("{a}{b}"))
        }
        // One side at least is a decimal.
        (op, a, b) => match (number(&a), number(&b)) {
            (Some(a), Some(b)) => apply_decimal(op, a, b).map(Value::Float),
            _ => Err(incompatible()),
        },
    }
}

/// An integer or a decimal, as a decimal.
fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Int(n) => Some(f64::from(*n)),
        Value::Float(x) => Some(*x),
        _ => None,
    }
}

/// Decimal arithmetic. `%` keeps the sign of the left side; dividing by
/// zero and a result that is not finite are errors, never special values.
fn apply_decimal(operator: BinOp, left: f64, right: f64) -> Result<f64, Error> {
    if matches!(operator, BinOp::Div | BinOp::Rem) && right == 0.0 {
        return Err(Error::new("division par 0"));
    }
    let result = match operator {
        BinOp::Add => left + right,
        BinOp::Sub => left - right,
        BinOp::Mul => left * right,
        BinOp::Div => left / right,
        BinOp::Rem => left % right,
        BinOp::Concat => return Err(incompatible()),
    };
    if result.is_finite() {
        Ok(result)
    } else {
        Err(Error::new("résultat trop grand pour un réel"))
    }
}

/// A comparison: integers as numbers, strings in Unicode order, and
/// booleans for equality only.
fn compare(op: RelOperator, left: Value, right: Value) -> Result<bool, Error> {
    let ordering = match (left, right) {
        (Value::Int(a), Value::Int(b)) => a.cmp(&b),
        (a @ (Value::Int(_) | Value::Float(_)), b @ (Value::Int(_) | Value::Float(_))) => {
            let (a, b) = (number(&a).expect("a number"), number(&b).expect("a number"));
            a.partial_cmp(&b).expect("decimals are never NaN")
        }
        (Value::Str(a), Value::Str(b)) => a.cmp(&b),
        (Value::Bool(a), Value::Bool(b)) if matches!(op, RelOperator::Eq | RelOperator::Ne) => {
            a.cmp(&b)
        }
        _ => return Err(incompatible()),
    };
    Ok(match op {
        RelOperator::Lt => ordering.is_lt(),
        RelOperator::Le => ordering.is_le(),
        RelOperator::Gt => ordering.is_gt(),
        RelOperator::Ge => ordering.is_ge(),
        RelOperator::Eq => ordering.is_eq(),
        RelOperator::Ne => ordering.is_ne(),
    })
}

/// The variable of a place without indices. Cells come with arrays.
fn variable(place: &Place) -> Result<&Identifier, Error> {
    if place.indices.is_empty() {
        Ok(&place.name)
    } else {
        Err(incompatible())
    }
}

fn incompatible() -> Error {
    Error::new("opérande invalide ou type incompatible")
}

/// `typede`, `entier` and `chaine`.
fn convert(conversion: Conversion, value: Value) -> Result<Value, Error> {
    Ok(match (conversion, value) {
        (Conversion::TypeOf, Value::Int(_)) => Value::Str("entier".into()),
        (Conversion::TypeOf, Value::Str(_)) => Value::Str("chaine".into()),
        (Conversion::TypeOf, Value::Bool(_)) => Value::Str("booleen".into()),
        (Conversion::TypeOf, Value::Float(_)) => Value::Str("reel".into()),
        (Conversion::Int | Conversion::Real, Value::Bool(_)) => return Err(incompatible()),
        (Conversion::Int, Value::Float(x)) => {
            let whole = x.trunc();
            if whole < f64::from(i32::MIN) || whole > f64::from(i32::MAX) {
                return Err(Error::new(format!(
                    "« {} » ne peut pas être converti en entier",
                    float_text(x)
                )));
            }
            Value::Int(whole as i32)
        }
        (Conversion::Real, Value::Int(n)) => Value::Float(f64::from(n)),
        (Conversion::Real, Value::Str(text)) => {
            let text = java::trim(&text);
            let x = java::parse_int(text)
                .map(f64::from)
                .or_else(|| parse_decimal(text))
                .ok_or_else(|| {
                    Error::new(format!("« {text} » ne peut pas être converti en réel"))
                })?;
            Value::Float(x)
        }
        // A large decimal can print longer than a string may be.
        (Conversion::Str, Value::Float(x)) => Value::string(float_text(x))?,
        (Conversion::Str, Value::Bool(b)) => Value::Str(bool_word(b).into()),
        (Conversion::Int, Value::Str(text)) => {
            let text = java::trim(&text);
            Value::Int(java::parse_int(text).ok_or_else(|| {
                Error::new(format!("« {text} » ne peut pas être converti en entier"))
            })?)
        }
        (Conversion::Str, Value::Int(n)) => Value::Str(n.to_string()),
        (_, Value::Array(_)) => return Err(incompatible()),
        (_, value) => value,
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
        let (out, err) = session("affiche \"a\" + 1\naffiche 1/0\n10 affiche\nfin\n");
        assert_eq!(out, format!("{WELCOME}\n? a1\n? ? ok\n? {GOODBYE}\n"));
        assert_eq!(err, "nok : division par 0\n");
    }

    /// The lines, then what went to stdout after the welcome, prompts
    /// dropped, and what went to stderr.
    fn run(lines: &str) -> (String, String) {
        let (out, err) = session(&format!("{lines}fin\n"));
        let out = out[WELCOME.len() + 1..out.len() - GOODBYE.len() - 1].replace("? ", "");
        (out, err)
    }

    #[test]
    fn var_assigns_and_says_ok() {
        let (out, err) = run("var $x = 6 * 7\nvar $s = \"x=\"\naffiche $s + $x\n");
        assert_eq!(out, "ok\nok\nx=42\n");
        assert_eq!(err, "");
    }

    #[test]
    fn compound_assignment() {
        let (out, err) = run(
            "var $x = 10\nvar $x += 5\nvar $x -= 1\nvar $x *= 2 + 1\nvar $x /= 4\nvar $x %= 4\n\
             affiche $x\nvar $s = \"n=\"\nvar $s += $x\nvar $s += 1 + 1\naffiche $s\n",
        );
        assert_eq!(out, "ok\nok\nok\nok\nok\nok\n2\nok\nok\nok\nn=22\n");
        assert_eq!(err, "");
        let (_, err) = run("var $y += 1\nvar $s = \"a\"\nvar $s -= 1\nvar $x = 1\nvar $x /= 0\n");
        assert_eq!(
            err,
            "nok : la variable $y n'est pas définie\n\
             nok : opérande invalide ou type incompatible\n\
             nok : division par 0\n"
        );
    }

    #[test]
    fn a_variable_holds_either_type() {
        let (out, err) = run("var $a = 5\nvar $a = \"cinq\"\naffiche $a\nvar $a = $a + 1\ndefs\n");
        assert_eq!(out, "ok\nok\ncinq\nok\n$a = \"cinq1\"\n");
        assert_eq!(err, "");
    }

    #[test]
    fn types_are_checked_when_the_line_runs() {
        let incompatible = "nok : opérande invalide ou type incompatible\n";
        for line in [
            "affiche $s - 1",
            "affiche -$s",
            "affiche $s * 2",
            "si $s = 1 vaen 10",
        ] {
            let (_, err) = run(&format!("var $s = \"a\"\n{line}\n"));
            assert_eq!(err, incompatible, "{line}");
        }
        // In a program, the error stops it at the line that fails.
        let (out, err) = run("10 var $s = \"a\"\n20 affiche $s % 2\n30 affiche 1\nlance\n");
        assert_eq!(out, "ok\nok\nok\n");
        assert_eq!(err, "nok : opérande invalide ou type incompatible\n");
    }

    #[test]
    fn reading_an_unset_variable_is_an_error() {
        let (out, err) = run("affiche $inconnu\nvar $x = $x + 1\n");
        assert_eq!(out, "");
        assert_eq!(
            err,
            "nok : la variable $inconnu n'est pas définie\n\
             nok : la variable $x n'est pas définie\n"
        );
    }

    #[test]
    fn entre_reads_an_integer_or_a_string() {
        let (out, err) = run("entre $a\n 42 \nentre $b\nAda\nentre $c\n-0\nentre $d\n 4 2\ndefs\n");
        assert_eq!(
            out,
            "ok\nok\nok\nok\n$a = 42\n$b = \"Ada\"\n$c = 0\n$d = \" 4 2\"\n"
        );
        assert_eq!(err, "");
        let (_, err) = run(&format!("entre $a\n{}\n", "a".repeat(10_001)));
        assert_eq!(err, "nok : longueur maximale d'une chaîne dépassée\n");
    }

    #[test]
    fn typede_entier_and_chaine() {
        let (out, err) = run(
            "var $s = \" 42 \"\naffiche typede $s\naffiche entier $s + 1\n\
             affiche typede (chaine 7)\naffiche chaine 7 + 1\naffiche typede entier \"-3\"\n\
             affiche entier \"abc\"\naffiche entier \"99999999999\"\n",
        );
        assert_eq!(out, "ok\nchaine\n43\nchaine\n71\nentier\n");
        assert_eq!(
            err,
            "nok : « abc » ne peut pas être converti en entier\n\
             nok : « 99999999999 » ne peut pas être converti en entier\n"
        );
    }

    #[test]
    fn booleans_print_and_compare() {
        let (out, err) = run(
            "affiche 2 > 1\nvar $m = 17 >= 18\naffiche \"majeur : \" + $m\naffiche typede vrai\n\
             affiche chaine faux + \"!\"\naffiche vrai = (1 < 2)\naffiche \"a\" < \"b\"\n\
             affiche \"vrai et faux\"\nvar $et = vrai <> faux\naffiche $et\ndefs\n",
        );
        assert_eq!(
            out,
            "vrai\nok\nmajeur : faux\nbooleen\nfaux!\nvrai\nvrai\nvrai et faux\nok\nvrai\n\
             $et = vrai\n$m = faux\n"
        );
        assert_eq!(err, "");
    }

    #[test]
    fn logic_is_lazy() {
        let (out, err) =
            run("affiche faux et 1 / 0 = 0\naffiche vrai ou $inconnu\naffiche vrai et 1 / 0 = 0\n");
        assert_eq!(out, "faux\nvrai\n");
        assert_eq!(err, "nok : division par 0\n");
    }

    #[test]
    fn type_errors_with_booleans() {
        for line in [
            "vrai + 1",
            "vrai < faux",
            "non 1",
            "1 et vrai",
            "entier vrai",
            "-vrai",
            "faux ou 2",
            "1 = \"1\"",
            "vrai = 1",
        ] {
            let (out, err) = run(&format!("affiche {line}\n"));
            assert_eq!(out, "", "{line}");
            assert_eq!(
                err, "nok : opérande invalide ou type incompatible\n",
                "{line}"
            );
        }
    }

    #[test]
    fn si_is_strict() {
        let (_, err) = run("var $n = 5\nsi $n vaen 10\n");
        assert_eq!(err, "nok : la condition doit être un booléen\n");
        let (out, err) = run("10 var $n = 5\n20 si $n vaen 10\n30 affiche \"jamais\"\nlance\n");
        assert!(!out.contains("jamais"), "{out}");
        assert!(
            err.starts_with("nok : la condition doit être un booléen"),
            "{err}"
        );
        let (out, err) = run(
            "10 var $ok = non faux\n20 si $ok et 1 < 2 vaen 40\n30 affiche \"non\"\n\
             40 affiche \"oui\"\nlance\n",
        );
        assert_eq!(err, "");
        assert!(out.ends_with("oui\n") && !out.contains("non\n"), "{out}");
    }

    #[test]
    fn decimals_compute() {
        let (out, err) = run(
            "affiche 7 / 2\naffiche 7.0 / 2\naffiche 2 * 1.5\naffiche 0.1 + 0.2\n\
             affiche 7.5 % 2\naffiche -7.5 % 2\naffiche -(1.5)\naffiche \"x = \" + 1.5\n\
             var $x = 1\nvar $x += 0.5\naffiche $x\naffiche typede 2.0\ndefs\n",
        );
        assert_eq!(
            out,
            "3\n3.5\n3.0\n0.30000000000000004\n1.5\n-1.5\n-1.5\nx = 1.5\nok\nok\n1.5\nreel\n\
             $x = 1.5\n"
        );
        assert_eq!(err, "");
    }

    #[test]
    fn decimals_compare() {
        let (out, err) = run(
            "affiche 2 = 2.0\naffiche 1 < 1.5\naffiche 2147483647 = 2147483647.0\n\
             affiche 1.5 = \"1.5\"\n",
        );
        assert_eq!(out, "vrai\nvrai\nvrai\n");
        assert_eq!(err, "nok : opérande invalide ou type incompatible\n");
    }

    #[test]
    fn decimals_convert() {
        let (out, err) = run(
            "affiche entier 3.7\naffiche entier -3.7\naffiche entier 2147483647.9\n\
             affiche entier -2147483648.5\naffiche entier 2147483648.0\naffiche reel 7\n\
             affiche reel \" 3.5 \"\naffiche reel \"4\"\naffiche reel \"abc\"\n\
             affiche chaine 2.5 + \"!\"\naffiche entier \"3.5\"\naffiche reel vrai\n\
             affiche entier vrai\n",
        );
        assert_eq!(out, "3\n-3\n2147483647\n-2147483648\n7.0\n3.5\n4.0\n2.5!\n");
        assert_eq!(
            err,
            "nok : « 2147483648.0 » ne peut pas être converti en entier\n\
             nok : « abc » ne peut pas être converti en réel\n\
             nok : « 3.5 » ne peut pas être converti en entier\n\
             nok : opérande invalide ou type incompatible\n\
             nok : opérande invalide ou type incompatible\n"
        );
    }

    #[test]
    fn decimals_have_no_special_values() {
        let big = format!("1{}.0", "0".repeat(300));
        let (out, err) = run(&format!(
            "affiche 0.0 / 0\naffiche 1.5 % 0\nvar $b = {big}\naffiche $b * $b\n"
        ));
        assert_eq!(out, "ok\n");
        assert_eq!(
            err,
            "nok : division par 0\nnok : division par 0\nnok : résultat trop grand pour un réel\n"
        );
    }

    #[test]
    /// The largest decimal prints in about 310 characters, well within the
    /// limit; `chaine` still goes through the length check.
    fn chaine_of_the_largest_decimal() {
        let (out, err) = run(&format!("affiche chaine {}.0\n", "9".repeat(308)));
        assert_eq!(err, "");
        assert!(out.starts_with("1000") && out.ends_with(".0\n"), "{out}");
    }

    #[test]
    fn entre_reads_decimals() {
        for (input, shown) in [
            (" 3.5 ", "reel 3.5"),
            ("-0.5", "reel -0.5"),
            ("7", "entier 7"),
            ("3,5", "chaine 3,5"),
            ("1e3", "chaine 1e3"),
            ("3.", "chaine 3."),
        ] {
            let (out, err) = run(&format!(
                "entre $x\n{input}\naffiche typede $x + \" \" + $x\n"
            ));
            assert_eq!(out, format!("ok\n{shown}\n"), "{input}");
            assert_eq!(err, "", "{input}");
        }
    }

    /// The original recurses at each jump and overflows its stack in long
    /// loops. Here a jump is a jump.
    #[test]
    fn long_loops_do_not_overflow() {
        let (out, err) =
            session("5 var $i = 0\n10 var $i = $i + 1\n20 si $i < 200000 vaen 10\n30 affiche $i\nlance\nfin\n");
        assert_eq!(err, "");
        assert!(
            out.ends_with("? 200000\n? Au revoir, à bientôt !\n"),
            "{out}"
        );
    }

    #[test]
    fn strings_hold_10000_characters() {
        let (out, err) = run(&format!(
            "affiche \"{}\\n\"\naffiche \"{}\"\n",
            "a".repeat(9_999),
            "a".repeat(10_001)
        ));
        assert_eq!(out, format!("{}\n\n", "a".repeat(9_999)));
        assert_eq!(err, "nok : longueur maximale d'une chaîne dépassée\n");
    }

    #[test]
    fn a_doubling_loop_stops() {
        let (_, err) = run("10 var $s = \"ab\"\n20 var $s += $s\n30 vaen 20\nlance\n");
        assert!(
            err.starts_with("nok : longueur maximale d'une chaîne dépassée"),
            "{err}"
        );
    }

    #[test]
    fn entre_keeps_the_length_limit() {
        let (out, err) = run(&format!(
            "var $x = 1\nentre $x\n{}\naffiche typede $x\n",
            "a".repeat(10_000)
        ));
        assert_eq!(out, "ok\nok\nchaine\n");
        assert_eq!(err, "");
        let (out, err) = run(&format!(
            "var $x = 1\nentre $x\n{}\naffiche $x\n",
            "a".repeat(10_001)
        ));
        assert_eq!(out, "ok\n1\n");
        assert_eq!(err, "nok : longueur maximale d'une chaîne dépassée\n");
    }

    #[test]
    fn a_file_with_a_string_too_long_does_not_load() {
        let line = format!("20 affiche \"{}\"", "a".repeat(10_001));
        let mut files = crate::files::Memory::new();
        files.insert("a.lir", format!("10 affiche 1\n{line}\n").as_str());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        Interpreter::new("charge a.lir\nfin\n".as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        assert_eq!(
            String::from_utf8(err).unwrap(),
            format!("nok : {line} => ligne 2\n")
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
