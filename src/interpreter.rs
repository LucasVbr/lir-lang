//! The read-eval-print loop and the execution of instructions.

use std::borrow::Cow;
use std::io::{self, BufRead, Write};

use crate::ast::{
    Access, BinOp, Command, Conversion, Expr, Instruction, LogicOp, Place, RelOperator,
};
use crate::context::Context;
use crate::error::Error;
use crate::files::{Disk, Files};
use crate::input::LineReader;
use crate::java;
use crate::parser::{self, Parsed};
use crate::program::{Label, Program};
use crate::value::{
    bool_word, depth, float_text, inner_weight, parse_decimal, too_big, too_deep, weight, Value,
    MAX_ARRAY_DEPTH, MAX_ARRAY_SIZE,
};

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
                Parsed::Comment => Ok(Outcome::Continue),
                Parsed::Line(label, line) => {
                    self.program.insert(label, line);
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
                let start = match start {
                    Some(target) => self.program.resolve(target, "lance")?,
                    None => Label::MIN,
                };
                self.program.start(start);
                self.run_program()?;
                Ok(Outcome::Continue)
            }
            Command::Liste(start, end) => {
                let start = self.program.resolve(start, "liste")?;
                let end = self.program.resolve(end, "liste")?;
                if start > end {
                    return Err(Error::new(parser::LISTE_USAGE));
                }
                let listing = self.program.listing(start, end)?;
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
                let start = self.program.resolve(start, "efface")?;
                let end = self.program.resolve(end, "efface")?;
                self.program.erase(start, end)?;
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
            // A comment without a label belongs to no line.
            if java::trim(line).starts_with('#') {
                continue;
            }
            // A line without a space cannot hold a label and a keyword.
            if !line.contains(' ') {
                self.program.clear();
                return Err(Error::new(format!("{line} n'est pas une ligne valide")));
            }
            match parser::parse_program_line(line) {
                Ok(Some((label, program_line))) => self.program.insert(label, program_line),
                Ok(None) => {}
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
                let indices = self.eval_indices(target)?;
                let value = self.eval(expr)?;
                self.assign(target, &indices, value)?;
                Ok(Outcome::Ok)
            }
            // Appending changes the array in place, without copying it.
            Instruction::Update(target, BinOp::Concat, expr) => {
                let indices = self.eval_indices(target)?;
                let added = self.eval(expr)?;
                self.append(target, &indices, added)?;
                Ok(Outcome::Ok)
            }
            Instruction::Update(target, op, expr) => {
                let indices = self.eval_indices(target)?;
                let current = self.place(target, &indices)?.clone();
                let value = combine(*op, current, self.eval(expr)?)?;
                self.assign(target, &indices, value)?;
                Ok(Outcome::Ok)
            }
            Instruction::Stop => {
                self.program.stop();
                Ok(Outcome::Ok)
            }
            Instruction::Entre(target) => {
                self.read_into(target)?;
                Ok(Outcome::Ok)
            }
            Instruction::Procedure(target) => {
                let target = self.program.resolve(target, "procedure")?;
                self.program.call(target);
                Ok(Outcome::Ok)
            }
            Instruction::Nothing => Ok(Outcome::Continue),
            Instruction::Retour => {
                self.program.return_from_call()?;
                Ok(Outcome::Ok)
            }
            Instruction::Vaen(target) => {
                let target = self.program.resolve(target, "vaen")?;
                self.jump(target)?;
                Ok(Outcome::Ok)
            }
            Instruction::Si(condition, target) => {
                match self.eval(condition)? {
                    Value::Bool(true) => {
                        let target = self.program.resolve(target, "vaen")?;
                        self.jump(target)?
                    }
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
            Expr::Array(cells) => Value::array(
                cells
                    .iter()
                    .map(|cell| self.eval(cell))
                    .collect::<Result<_, _>>()?,
            )?,
            Expr::Index { .. } => self.eval_ref(expr)?.into_owned(),
            Expr::Object(fields) => Value::object(
                fields
                    .iter()
                    .map(|(name, value)| Ok((name.clone(), self.eval(value)?)))
                    .collect::<Result<_, Error>>()?,
            )?,
            Expr::Field { .. } => self.eval_ref(expr)?.into_owned(),
            Expr::Neg(operand) => match self.eval(operand)? {
                Value::Int(n) => Value::Int(n.wrapping_neg()),
                Value::Float(x) => Value::Float(-x),
                _ => return Err(incompatible()),
            },
            // `taille` counts without copying an array.
            Expr::Convert(Conversion::Size, operand) => match &*self.eval_ref(operand)? {
                Value::Array(cells) => Value::Int(size(cells.len())),
                Value::Object(fields) => Value::Int(size(fields.len())),
                Value::Str(text) => Value::Int(size(java::len(text))),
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

    /// The value of an expression, borrowed when it is a variable or one of
    /// its cells, so that reading a cell does not copy the whole array.
    fn eval_ref(&self, expr: &Expr) -> Result<Cow<'_, Value>, Error> {
        match expr {
            Expr::Variable(id) => Ok(Cow::Borrowed(self.context.lookup(id)?)),
            Expr::Index { array, index } => {
                let step = Step::Index(self.eval(index)?);
                self.step_ref(array, &step)
            }
            Expr::Field { object, name } => self.step_ref(object, &Step::Field(name.clone())),
            _ => Ok(Cow::Owned(self.eval(expr)?)),
        }
    }

    /// One step from the value of an expression, borrowed when it can be.
    fn step_ref(&self, base: &Expr, step: &Step) -> Result<Cow<'_, Value>, Error> {
        Ok(match self.eval_ref(base)? {
            Cow::Borrowed(base) => Cow::Borrowed(cell(base, step)?),
            Cow::Owned(base) => Cow::Owned(cell(&base, step)?.clone()),
        })
    }

    /// The steps of a place, its indices evaluated from left to right.
    fn eval_indices(&self, place: &Place) -> Result<Vec<Step>, Error> {
        place
            .indices
            .iter()
            .map(|access| match access {
                Access::Index(index) => Ok(Step::Index(self.eval(index)?)),
                Access::Field(name) => Ok(Step::Field(name.clone())),
            })
            .collect()
    }

    /// What a place holds now. Its variable must be defined, and each of its
    /// cells and fields must exist.
    fn place(&self, place: &Place, indices: &[Step]) -> Result<&Value, Error> {
        walk(self.context.lookup(&place.name)?, indices)
    }

    /// Checks that a value can be written to a place: every step but the
    /// last must exist, and the last may be a field the object lacks yet.
    fn check_place(&self, place: &Place, indices: &[Step]) -> Result<(), Error> {
        // A variable alone may be new.
        let Some((last, steps)) = indices.split_last() else {
            return Ok(());
        };
        let root = self.context.lookup(&place.name)?;
        let parent = walk(root, steps)?;
        match (parent, last) {
            (Value::Object(_), step) => field_key(step).map(|_| ()),
            (parent, step) => cell(parent, step).map(|_| ()),
        }
    }

    /// Writes a value into a place. A cell must exist already, and on any
    /// error the variable keeps its value.
    fn assign(&mut self, place: &Place, indices: &[Step], value: Value) -> Result<(), Error> {
        if indices.is_empty() {
            self.context.set(&place.name, value);
            return Ok(());
        }
        self.check_place(place, indices)?;
        if indices.len() + depth(&value) > MAX_ARRAY_DEPTH {
            return Err(too_deep());
        }
        let root = self.context.lookup_mut(&place.name)?;
        // The limit counts every nested value: check it before writing,
        // only when the place grows. A new field adds itself too.
        let (last, steps) = indices.split_last().expect("not empty");
        let old = match cell(walk(root, steps)?, last) {
            Ok(old) => 1 + inner_weight(old),
            Err(_) => 0,
        };
        let new = 1 + inner_weight(&value);
        if new > old && inner_weight(root) - old + new > MAX_ARRAY_SIZE {
            return Err(too_big());
        }
        let parent = steps
            .iter()
            .try_fold(root, |value, step| cell_mut(value, step))?;
        *cell_or_new_mut(parent, last)? = value;
        Ok(())
    }

    /// `var <place> @= <array>`: the cells of `added` go at the end of the
    /// array in the place. On any error the variable keeps its value.
    fn append(&mut self, place: &Place, indices: &[Step], added: Value) -> Result<(), Error> {
        let (Value::Array(_), Value::Array(added)) = (self.place(place, indices)?, added) else {
            return Err(incompatible());
        };
        let total = inner_weight(self.context.lookup(&place.name)?);
        if total + weight(&added) > MAX_ARRAY_SIZE {
            return Err(too_big());
        }
        let added = Value::Array(added);
        if indices.len() + depth(&added) > MAX_ARRAY_DEPTH {
            return Err(too_deep());
        }
        let Value::Array(added) = added else {
            unreachable!("built above")
        };
        let root = self.context.lookup_mut(&place.name)?;
        if let Value::Array(cells) = indices.iter().try_fold(root, |v, i| cell_mut(v, i))? {
            cells.extend(added);
        }
        Ok(())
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
    fn read_into(&mut self, target: &Place) -> Result<(), Error> {
        // A wrong place is reported before anything is read.
        let indices = self.eval_indices(target)?;
        self.check_place(target, &indices)?;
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
        self.assign(target, &indices, value)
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
        (BinOp::Concat, Value::Array(mut a), Value::Array(b)) => {
            a.extend(b);
            Value::array(a)
        }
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
    let op = match op {
        RelOperator::EqEq => RelOperator::Eq,
        RelOperator::NotEq => RelOperator::Ne,
        op => op,
    };
    if op == RelOperator::In {
        return match (left, right) {
            (value, Value::Array(cells)) => Ok(cells.iter().any(|cell| equal(&value, cell))),
            (Value::Str(part), Value::Str(text)) => Ok(text.contains(&part)),
            (Value::Str(name), Value::Object(fields)) => {
                Ok(fields.iter().any(|(field, _)| *field == name))
            }
            _ => Err(incompatible()),
        };
    }
    let ordering = match (left, right) {
        (a @ Value::Array(_), b @ Value::Array(_))
        | (a @ Value::Object(_), b @ Value::Object(_)) => {
            return match op {
                RelOperator::Eq => Ok(equal(&a, &b)),
                RelOperator::Ne => Ok(!equal(&a, &b)),
                _ => Err(incompatible()),
            }
        }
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
        RelOperator::In | RelOperator::EqEq | RelOperator::NotEq => unreachable!("handled above"),
    })
}

/// A size, at most 10,000, as an integer.
fn size(n: usize) -> i32 {
    i32::try_from(n).expect("sizes are bounded")
}

/// The position of a cell: an integer, from 0 to the size excluded.
fn position(cells: &[Value], index: &Value) -> Result<usize, Error> {
    let Value::Int(i) = index else {
        return Err(Error::new("un indice doit être un entier"));
    };
    usize::try_from(*i)
        .ok()
        .filter(|&i| i < cells.len())
        .ok_or_else(|| {
            Error::new(format!(
                "indice {i} hors du tableau (taille {})",
                cells.len()
            ))
        })
}

/// A step of a place at run time: an index, evaluated, or a field name.
#[derive(Debug)]
enum Step {
    Index(Value),
    Field(String),
}

/// The name of the field a step reaches.
fn field_key(step: &Step) -> Result<&str, Error> {
    match step {
        Step::Field(name) | Step::Index(Value::Str(name)) => Ok(name),
        Step::Index(_) => Err(Error::new("le nom d'un champ est une chaîne")),
    }
}

fn not_an_object() -> Error {
    Error::new("seul un objet a des champs")
}

fn missing_field(name: &str) -> Error {
    Error::new(format!("le champ {name} n'existe pas"))
}

/// The error of a step on a value that has neither cells nor fields.
fn no_step(step: &Step) -> Error {
    match step {
        Step::Field(_) | Step::Index(Value::Str(_)) => not_an_object(),
        Step::Index(_) => incompatible(),
    }
}

/// The value that steps reach from a value.
fn walk<'v>(root: &'v Value, indices: &[Step]) -> Result<&'v Value, Error> {
    indices
        .iter()
        .try_fold(root, |value, step| cell(value, step))
}

/// A cell of an array, or a field of an object.
fn cell<'v>(value: &'v Value, step: &Step) -> Result<&'v Value, Error> {
    match (value, step) {
        (Value::Array(cells), Step::Index(index)) => Ok(&cells[position(cells, index)?]),
        (Value::Array(_), Step::Field(_)) => Err(not_an_object()),
        (Value::Object(fields), step) => {
            let name = field_key(step)?;
            fields
                .iter()
                .find(|(field, _)| field == name)
                .map(|(_, value)| value)
                .ok_or_else(|| missing_field(name))
        }
        (_, step) => Err(no_step(step)),
    }
}

fn cell_mut<'v>(value: &'v mut Value, step: &Step) -> Result<&'v mut Value, Error> {
    match (value, step) {
        (Value::Array(cells), Step::Index(index)) => {
            let i = position(cells, index)?;
            Ok(&mut cells[i])
        }
        (Value::Array(_), Step::Field(_)) => Err(not_an_object()),
        (Value::Object(fields), step) => {
            let name = field_key(step)?;
            fields
                .iter_mut()
                .find(|(field, _)| field == name)
                .map(|(_, value)| value)
                .ok_or_else(|| missing_field(name))
        }
        (_, step) => Err(no_step(step)),
    }
}

/// As [`cell_mut`], but a field the object lacks is added at its end.
fn cell_or_new_mut<'v>(value: &'v mut Value, step: &Step) -> Result<&'v mut Value, Error> {
    if let Value::Object(fields) = value {
        let name = field_key(step)?;
        let i = match fields.iter().position(|(field, _)| field == name) {
            Some(i) => i,
            None => {
                fields.push((name.to_owned(), Value::Int(0)));
                fields.len() - 1
            }
        };
        return Ok(&mut fields[i].1);
    }
    cell_mut(value, step)
}

/// Equality between any two values: integers and decimals as numbers,
/// arrays cell by cell; values of different types are not equal.
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
        }
        // Field by field, whatever their order.
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter().all(|(name, value)| {
                    b.iter().any(|(other, v)| other == name && equal(value, v))
                })
        }
        (a, b) => match (number(a), number(b)) {
            (Some(x), Some(y)) => x == y,
            _ => a == b,
        },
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
        (Conversion::TypeOf, Value::Array(_)) => Value::Str("tableau".into()),
        (Conversion::TypeOf, Value::Object(_)) => Value::Str("objet".into()),
        (Conversion::Fields, Value::Object(fields)) => Value::array(
            fields
                .into_iter()
                .map(|(name, _)| Value::Str(name))
                .collect(),
        )?,
        (Conversion::Fields, _) => return Err(incompatible()),
        (Conversion::Size, Value::Object(fields)) => Value::Int(size(fields.len())),
        (Conversion::Size, Value::Array(cells)) => Value::Int(size(cells.len())),
        (Conversion::Size, Value::Str(text)) => Value::Int(size(java::len(&text))),
        (Conversion::Size, _) => return Err(incompatible()),
        (Conversion::Str, value @ (Value::Array(_) | Value::Object(_))) => {
            Value::string(value.literal())?
        }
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
        (_, Value::Array(_) | Value::Object(_)) => return Err(incompatible()),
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

    const TYPE: &str = "nok : opérande invalide ou type incompatible\n";

    #[test]
    fn arrays_read() {
        let (out, err) = run(
            "var $t = [12, 15.5, 9]\naffiche $t[0]\naffiche $t[2]\naffiche $t\n\
                              affiche taille $t\naffiche typede $t\n",
        );
        assert_eq!(out, "ok\n12\n9\n[12, 15.5, 9]\n3\ntableau\n");
        assert_eq!(err, "");
    }

    #[test]
    fn arrays_index_errors() {
        let (out, err) = run("var $t = [12, 15.5, 9]\naffiche $t[3]\naffiche $t[-1]\n\
                              affiche $t[1.0]\naffiche $t[\"0\"]\nvar $n = 5\naffiche $n[0]\n\
                              affiche \"abc\"[0]\n");
        assert_eq!(out, "ok\nok\n");
        assert_eq!(
            err,
            format!(
                "nok : indice 3 hors du tableau (taille 3)\n\
                 nok : indice -1 hors du tableau (taille 3)\n\
                 nok : un indice doit être un entier\n\
                 nok : un indice doit être un entier\n{TYPE}{TYPE}"
            )
        );
    }

    #[test]
    fn arrays_change() {
        let (out, err) = run("var $t = [1, 2]\nvar $t[1] = \"b\"\nvar $t[0] += 10\n\
                              var $t @= [vrai]\naffiche $t\n");
        assert_eq!(out, "ok\nok\nok\nok\n[11, \"b\", vrai]\n");
        assert_eq!(err, "");
        let (out, _) = run("var $g = [[1, 2], [3]]\nvar $g[0][1] = 0\naffiche $g[0]\n");
        assert_eq!(out, "ok\nok\n[1, 0]\n");
    }

    #[test]
    fn arrays_copy() {
        let (out, _) = run("var $a = [1]\nvar $b = $a\nvar $b[0] = 2\naffiche $a\n");
        assert_eq!(out, "ok\nok\nok\n[1]\n");
        let (out, _) = run("var $t = [1]\nvar $t[0] = $t\naffiche $t\n");
        assert_eq!(out, "ok\nok\n[[1]]\n");
    }

    #[test]
    fn arrays_failed_change_keeps_value() {
        let (out, err) = run("var $t = [1]\nvar $t[5] = 2\naffiche $t\n");
        assert_eq!(out, "ok\n[1]\n");
        assert_eq!(err, "nok : indice 5 hors du tableau (taille 1)\n");
        let full = vec!["0"; 10_000].join(", ");
        let (out, err) = run(&format!(
            "var $t = [{full}]\nvar $t @= [1]\naffiche taille $t\n"
        ));
        assert_eq!(out, "ok\n10000\n");
        assert_eq!(
            err,
            "nok : taille maximale d'un tableau ou d'un objet dépassée\n"
        );
        let (out, err) = run(&format!(
            "var $t = [{full}]\nvar $u = [0]\nvar $u[0] = $t\naffiche taille $u\n"
        ));
        assert_eq!(out, "ok\nok\n1\n");
        assert_eq!(
            err,
            "nok : taille maximale d'un tableau ou d'un objet dépassée\n"
        );
    }

    #[test]
    fn arrays_compare() {
        let (out, err) = run(
            "affiche [1, [2]] = [1, [2.0]]\naffiche [1, \"a\"] = [1, 2]\n\
                              affiche [1] <> [1, 1]\naffiche [1] < [2]\naffiche [1] = 1\n",
        );
        assert_eq!(out, "vrai\nfaux\nvrai\n");
        assert_eq!(err, format!("{TYPE}{TYPE}"));
    }

    #[test]
    fn arrays_with_strings() {
        let (out, err) = run("affiche \"t = \" + [1, \"a\"]\naffiche chaine [2.0]\n\
                              affiche taille \"été\"\n");
        assert_eq!(out, "t = [1, \"a\"]\n[2.0]\n3\n");
        assert_eq!(err, "");
    }

    #[test]
    fn arrays_type_errors() {
        let (out, err) = run("affiche [1] + [2]\naffiche [1] @ 1\naffiche 1 @ 2\n\
                              affiche \"a\" @ [\"b\"]\naffiche [1] + 1\naffiche [1] * 2\n\
                              affiche -[1]\naffiche entier [1]\naffiche taille 5\n\
                              si [vrai] vaen 10\n");
        assert_eq!(out, "");
        assert_eq!(
            err,
            format!(
                "{}nok : la condition doit être un booléen\n",
                TYPE.repeat(9)
            )
        );
    }

    #[test]
    fn arrays_doubling_stops() {
        let (_, err) = run("10 var $t = [0]\n20 var $t @= $t\n30 vaen 20\nlance\n");
        assert!(
            err.starts_with("nok : taille maximale d'un tableau ou d'un objet dépassée"),
            "{err}"
        );
        let (out, err) = run(&format!(
            "var $t = [1]\n{}",
            "var $t = [$t, $t]\n".repeat(14)
        ));
        assert_eq!(out, "ok\n".repeat(12));
        assert_eq!(
            err,
            "nok : taille maximale d'un tableau ou d'un objet dépassée\n".repeat(3)
        );
    }

    /// The interpreter recurses into nested arrays; in the playground's
    /// WebAssembly stack, 10,000 levels crash it.
    #[test]
    fn arrays_nest_at_most_100_deep() {
        let wrap = "var $t = [$t]\n";
        let (out, err) = run(&format!(
            "var $t = []\n{}affiche taille $t\n{wrap}affiche typede $t[0]\n",
            wrap.repeat(99)
        ));
        assert_eq!(out, format!("{}1\ntableau\n", "ok\n".repeat(100)));
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
        let deep = format!("var $t = []\n{}", wrap.repeat(99));
        let (_, err) = run(&format!("{deep}var $u = [0]\nvar $u[0] = $t\n"));
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
        let (_, err) = run(&format!("{deep}var $u = [[]]\nvar $u[0] @= [$t]\n"));
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
        let (out, err) = run(&format!(
            "{deep}var $u = $t\nvar $u @= [1]\naffiche taille $u\n"
        ));
        assert!(out.ends_with("2\n"), "{out}");
        assert_eq!(err, "");
    }

    #[test]
    fn entre_into_a_cell() {
        let (out, err) = run("var $t = [0, 0]\nentre $t[1]\n12.5\naffiche $t\n");
        assert_eq!(out, "ok\nok\n[0, 12.5]\n");
        assert_eq!(err, "");
        let (out, err) = run("var $t = [0, 0]\nentre $t[2]\naffiche \"suite\"\n");
        assert_eq!(out, "ok\nsuite\n");
        assert_eq!(err, "nok : indice 2 hors du tableau (taille 2)\n");
    }

    #[test]
    fn arrays_round_trip() {
        let files = crate::files::Memory::new();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let input = "10 var $t = [\"a, b]\", [1.0], vrai]\nsauve t.lir\ndebut\n\
                     charge t.lir\nliste\nfin\n";
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        let out = String::from_utf8(out).unwrap();
        assert!(
            out.contains("? 10 var $t = [\"a, b]\", [1.0], vrai]\n"),
            "{out}"
        );
        assert_eq!(String::from_utf8(err).unwrap(), "");
    }

    #[test]
    fn double_equals_and_bang_equals() {
        let (out, err) = run(
            "affiche 2 == 2.0\naffiche \"a\" != \"b\"\naffiche [1] == [1]\naffiche vrai != faux\n",
        );
        assert_eq!(out, "vrai\nvrai\nvrai\nvrai\n");
        assert_eq!(err, "");
        let (_, err) = run("affiche 1 == \"1\"\n");
        let (_, expected) = run("affiche 1 = \"1\"\n");
        assert_eq!(err, expected);
        assert!(err.starts_with("nok : "), "{err}");
    }

    #[test]
    fn dans_finds_a_value() {
        let (out, err) = run("var $t = [1, 2.5, \"a\", [3]]\naffiche 2.5 dans $t\n\
                              affiche 2 dans $t\naffiche [3] dans $t\naffiche 1.0 dans $t\n\
                              affiche \"ou\" dans \"bonjour\"\naffiche \"x\" dans \"bonjour\"\n\
                              affiche \"\" dans \"abc\"\naffiche 1 dans 5\naffiche 1 dans \"abc\"\n");
        assert_eq!(out, "ok\nvrai\nfaux\nvrai\nvrai\nvrai\nfaux\nvrai\n");
        assert_eq!(err, format!("{TYPE}{TYPE}"));
    }

    #[test]
    fn summing_10000_cells() {
        let (out, err) = run(
            "10 var $t = []\n20 var $t @= [1]\n30 si taille $t < 10000 vaen 20\n\
                              40 var $s = 0\n50 var $i = 0\n60 var $s += $t[$i]\n\
                              70 var $i += 1\n80 si $i < 10000 vaen 60\n90 affiche $s\nlance\n",
        );
        assert!(out.ends_with("10000\n"), "{out}");
        assert_eq!(err, "");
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

    #[test]
    fn names_jump_forward() {
        let (out, err) = run("10 vaen fin\n20 affiche \"non\"\n90 fin: affiche \"fin\"\nlance\n");
        assert_eq!(err, "");
        assert!(out.contains("fin\n") && !out.contains("non"), "{out}");
    }

    #[test]
    fn names_loop() {
        let (out, err) = run(
            "10 var $i = 0\n20 boucle: var $i += 1\n30 si $i < 3 vaen boucle\n40 affiche $i\nlance\n",
        );
        assert_eq!(err, "");
        assert!(
            out.ends_with("ok\n3\n\n") || out.ends_with("ok\n3\n"),
            "{out:?}"
        );
    }

    #[test]
    fn names_in_procedure_and_lance() {
        let (out, err) = run(
            "10 affiche \"a\"\n20 stop\n30 sp: affiche \"b\"\n40 retour\n\
             50 debut2: procedure sp\n60 affiche \"c\"\n70 stop\nlance debut2\n",
        );
        assert_eq!(err, "");
        assert!(out.contains("bc") && !out.contains('a'), "{out:?}");
    }

    #[test]
    fn names_missing() {
        let (_, err) = run(
            "10 affiche 1\nvaen nulle\nprocedure nulle\nlance nulle\nliste nulle:nulle\n\
             efface nulle:nulle\n20 si vrai vaen nulle\nlance\n",
        );
        let message = |word: &str| {
            format!("nok : {word} impossible car l'étiquette nulle ne correspond à aucune instruction\n")
        };
        assert_eq!(
            err,
            ["vaen", "procedure", "lance", "liste", "efface", "vaen"]
                .map(message)
                .concat()
        );
    }

    #[test]
    fn names_move() {
        let (out, err) = run("10 a: affiche 1\n20 a: affiche 2\nliste\nvaen a\n");
        assert_eq!(err, "");
        assert!(out.contains("10 affiche 1\n20 a: affiche 2\n"), "{out}");
        assert!(out.ends_with("20 a: affiche 2\n2ok\n"), "{out:?}");
        let (out, _) = run("10 a: affiche 1\n10 affiche 3\nliste\n");
        assert!(out.contains("10 affiche 3\n"), "{out}");
        let (_, err) = run("10 a: affiche 1\n10 affiche 3\nvaen a\n");
        assert_eq!(
            err,
            "nok : vaen impossible car l'étiquette a ne correspond à aucune instruction\n"
        );
    }

    #[test]
    fn names_range_order() {
        let (out, err) = run(
            "10 debut: affiche 1\n20 fin: affiche 2\nliste fin:debut\nliste debut:fin\n\
             efface debut:fin\nliste\nvaen debut\n",
        );
        assert!(
            out.contains("10 debut: affiche 1\n20 fin: affiche 2\n"),
            "{out}"
        );
        assert!(out.contains("aucune ligne à afficher"), "{out}");
        assert_eq!(
            err,
            "nok : usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin> \n\
             nok : vaen impossible car l'étiquette debut ne correspond à aucune instruction\n"
        );
    }

    #[test]
    fn names_round_trip() {
        let mut files = crate::files::Memory::new();
        files.insert("deux.lir", "10 a: affiche 1\n20 a: affiche 2\n");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let input = "10 boucle: affiche 1\n20 vaen boucle\nsauve n.lir\ndebut\ncharge n.lir\n\
                     liste\ncharge deux.lir\nliste\nfin\n";
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(err, "");
        assert!(
            out.contains("10 boucle: affiche 1\n20 vaen boucle\n"),
            "{out}"
        );
        assert!(out.contains("10 affiche 1\n20 a: affiche 2\n"), "{out}");
    }

    #[test]
    fn lines_that_look_like_names() {
        let (out, err) =
            run("20 affiche \"a: b\"\n30 var $x = 1\n40 si $x = \"vaen\" vaen 100\nliste\n");
        assert_eq!(err, "");
        assert!(
            out.contains("20 affiche \"a: b\"\n30 var $x = 1\n40 si $x = \"vaen\" vaen 100\n"),
            "{out}"
        );
    }

    #[test]
    fn comments_run_as_nothing() {
        let (out, err) = run("10 # début\n20 affiche 1 # un\n30 # fin\nlance\n");
        assert_eq!(err, "");
        assert!(out.starts_with("ok\nok\nok\n1"), "{out:?}");
    }

    #[test]
    fn comments_at_the_prompt() {
        let (out, err) = run("# note\naffiche 2 # deux\n");
        assert_eq!(err, "");
        assert_eq!(out, "2\n");
    }

    #[test]
    fn comments_are_kept() {
        let mut files = crate::files::Memory::new();
        files.insert("titre.lir", "# Titre\n10 affiche 1\n");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let input = "10 # début\n20 affiche 1 # un\n30 saisie: # fin\nsauve c.lir\ndebut\n\
                     charge c.lir\nliste\ncharge titre.lir\nliste\nfin\n";
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(err, "");
        assert!(
            out.contains(
                "? 10 # début\n20 affiche 1 # un\n30 saisie: # fin\n? ok\n? 10 affiche 1\n"
            ),
            "{out}"
        );
    }

    #[test]
    fn comments_jump_target() {
        let (out, err) =
            run("10 vaen suite\n20 affiche \"non\"\n30 suite: # ici\n40 affiche \"oui\"\nlance\n");
        assert_eq!(err, "");
        assert!(out.contains("oui") && !out.contains("non"), "{out}");
    }

    const ADA: &str = "var $e = {nom: \"Ada\", age: 17}\n";

    #[test]
    fn objects_read() {
        let (out, err) = run(&format!(
            "{ADA}affiche $e.nom\naffiche $e[\"age\"]\nvar $k = \"nom\"\naffiche $k + \" : \" + $e[$k]\n"
        ));
        assert_eq!(err, "");
        assert_eq!(out, "ok\nAda\n17\nok\nnom : Ada\n");
    }

    #[test]
    fn objects_change() {
        let (out, err) = run(&format!(
            "{ADA}var $e.age = 18\nvar $e.ville = \"Rodez\"\nvar $e[\"age\"] += 1\naffiche $e\n"
        ));
        assert_eq!(err, "");
        assert!(
            out.ends_with("{nom: \"Ada\", age: 19, ville: \"Rodez\"}\n"),
            "{out}"
        );
    }

    #[test]
    fn objects_errors() {
        let (_, err) = run(&format!(
            "{ADA}affiche $e.x\naffiche $e[0]\naffiche [1].x\naffiche [1][\"x\"]\naffiche (3).x\n\
             var $n = 3\nvar $n.x = 1\nvar $u.x = 1\nvar $e.x.y = 1\n"
        ));
        assert_eq!(
            err,
            "nok : le champ x n'existe pas\n\
             nok : le nom d'un champ est une chaîne\n\
             nok : seul un objet a des champs\n\
             nok : un indice doit être un entier\n\
             nok : seul un objet a des champs\n\
             nok : seul un objet a des champs\n\
             nok : la variable $u n'est pas définie\n\
             nok : le champ x n'existe pas\n"
        );
    }

    #[test]
    fn objects_tools() {
        let (out, err) = run(&format!(
            "{ADA}affiche taille $e\naffiche champs $e\naffiche \"nom\" dans $e\n\
             affiche \"x\" dans $e\naffiche typede $e\naffiche taille {{}}\naffiche champs {{}}\n"
        ));
        assert_eq!(err, "");
        assert!(
            out.ends_with("2\n[\"nom\", \"age\"]\nvrai\nfaux\nobjet\n0\n[]\n"),
            "{out}"
        );
        let (_, err) = run(&format!("{ADA}affiche 3 dans $e\naffiche champs [1]\n"));
        assert_eq!(err, TYPE.repeat(2));
    }

    #[test]
    fn objects_compare_and_convert() {
        let (out, err) = run(
            "affiche {a: 1, b: 2} == {b: 2, a: 1}\naffiche {a: 1} != {a: 1.0}\n\
             affiche {a: 1} == {a: 1, b: 2}\naffiche chaine {a: 1}\n\
             affiche \"x\" + {a: 1}\n",
        );
        assert_eq!(err, "");
        assert_eq!(out, "vrai\nfaux\nfaux\n{a: 1}\nx{a: 1}\n");
        let (_, err) = run(
            "affiche entier {}\naffiche {} @ {}\naffiche {} < {}\naffiche {} + 1\naffiche {a: 1} == [1]\n",
        );
        assert_eq!(err, TYPE.repeat(5));
    }

    #[test]
    fn records_in_arrays() {
        let (out, err) = run(
            "var $c = [{n: 1}, {n: 2}]\nvar $c[1].n += 5\naffiche $c[1].n\naffiche $c[0]\n\
             var $c[0][\"m\"] = [3]\nvar $c[0].m @= [4]\naffiche $c[0].m[1]\n",
        );
        assert_eq!(err, "");
        assert_eq!(out, "ok\nok\n7\n{n: 1}\nok\nok\n4\n");
    }

    #[test]
    fn objects_copy() {
        let (out, err) =
            run("var $a = {x: 0}\nvar $b = $a\nvar $b.y = 1\nvar $b.x = 2\naffiche $a\n");
        assert_eq!(err, "");
        assert!(out.ends_with("{x: 0}\n"), "{out}");
    }

    #[test]
    fn objects_failed_change_keeps_value() {
        let (out, err) = run(&format!(
            "{ADA}var $e.age = 1 / 0\nvar $e.x = 1 / 0\nentre $u.nom\naffiche $e\n"
        ));
        assert_eq!(
            err,
            "nok : division par 0\nnok : division par 0\nnok : la variable $u n'est pas définie\n"
        );
        assert!(out.ends_with("{nom: \"Ada\", age: 17}\n"), "{out}");
    }

    #[test]
    fn entre_into_a_field() {
        let (out, err) =
            session("var $e = {}\nentre $e.nom\nAda\nentre $e[\"age\"]\n17\naffiche $e\nfin\n");
        assert_eq!(err, "");
        assert!(out.contains("{nom: \"Ada\", age: 17}"), "{out}");
    }

    #[test]
    fn objects_nest_at_most_100_deep() {
        let wrap = "var $o = {a: $o}\n";
        let (out, err) = run(&format!(
            "var $o = {{}}\n{}affiche typede $o.a\n{wrap}",
            wrap.repeat(99)
        ));
        assert!(out.ends_with("objet\n"), "{out}");
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
        let deep = format!("var $o = {{}}\n{}", wrap.repeat(99));
        let (_, err) = run(&format!("{deep}var $p = {{}}\nvar $p.b = $o\n"));
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
        let (_, err) = run(&format!("{deep}var $p = [$o]\n"));
        assert_eq!(err, "nok : tableau ou objet trop imbriqué\n");
    }

    #[test]
    fn objects_round_trip() {
        let mut files = crate::files::Memory::new();
        files.insert(
            "e.lir",
            "10 var $e = {nom: \"Ada\", \"nom de famille\": \"L\"}\n",
        );
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let input = "charge e.lir\n20 affiche $e[\"nom de famille\"] + $e.nom\nsauve f.lir\n\
                     debut\ncharge f.lir\nliste\nlance\nfin\n";
        Interpreter::new(input.as_bytes(), &mut out, &mut err)
            .with_files(files)
            .run()
            .unwrap();
        let (out, err) = (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        );
        assert_eq!(err, "");
        assert!(
            out.contains(
                "10 var $e = {nom: \"Ada\", \"nom de famille\": \"L\"}\n\
                 20 affiche $e[\"nom de famille\"] + $e.nom\n"
            ),
            "{out}"
        );
        assert!(out.contains("LAda"), "{out}");
    }

    #[test]
    fn summing_10000_fields() {
        let (out, err) = run(
            "10 var $e = {}\n20 var $i = 0\n30 var $e[\"f\" + $i] = 1\n40 var $i += 1\n\
             50 si $i < 10000 vaen 30\n60 var $c = champs $e\n70 var $s = 0\n80 var $i = 0\n\
             90 var $s += $e[$c[$i]]\n100 var $i += 1\n110 si $i < taille $c vaen 90\n\
             120 affiche $s\nlance\n",
        );
        assert_eq!(err, "");
        assert!(out.ends_with("10000\n"), "{out}");
        let (_, err) = run(
            "10 var $e = {}\n20 var $i = 0\n30 var $e[\"f\" + $i] = 1\n40 var $i += 1\n\
             50 si $i < 10001 vaen 30\nlance\n",
        );
        assert!(
            err.starts_with("nok : taille maximale d'un tableau ou d'un objet dépassée"),
            "{err}"
        );
    }
}
