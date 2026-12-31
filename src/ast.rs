//! The syntax tree: expressions are binary trees.
//!
//! Each node prints in a canonical form, which is what `liste` shows and
//! `sauve` writes: one space around each binary operator, and only the
//! parentheses that precedence needs, so that it reads back as the same tree.

use std::fmt;

use crate::program::Target;
use crate::value::{is_bare_name, Identifier, Value};

/// A prefix word that converts or inspects a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conversion {
    /// `typede`: "entier" or "chaine".
    TypeOf,
    /// `entier`: a string read as an integer.
    Int,
    /// `chaine`: an integer written as a string.
    Str,
    /// `reel`: an integer or a text read as a decimal.
    Real,
    /// `taille`: the cells of an array, the fields of an object, or the
    /// characters of a string.
    Size,
    /// `champs`: the names of an object's fields, as an array of strings.
    Fields,
}

impl Conversion {
    pub fn word(self) -> &'static str {
        match self {
            Conversion::TypeOf => "typede",
            Conversion::Int => "entier",
            Conversion::Str => "chaine",
            Conversion::Real => "reel",
            Conversion::Size => "taille",
            Conversion::Fields => "champs",
        }
    }

    pub fn from_word(word: &str) -> Option<Conversion> {
        Some(match word {
            "typede" => Conversion::TypeOf,
            "entier" => Conversion::Int,
            "chaine" => Conversion::Str,
            "reel" => Conversion::Real,
            "taille" => Conversion::Size,
            "champs" => Conversion::Fields,
            _ => return None,
        })
    }
}

/// `et` or `ou`, which evaluate their right side only when the left side
/// does not decide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicOp {
    And,
    Or,
}

impl LogicOp {
    /// How tightly it binds: `et` before `ou`.
    pub fn precedence(self) -> u8 {
        match self {
            LogicOp::Or => 1,
            LogicOp::And => 2,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            LogicOp::And => "et",
            LogicOp::Or => "ou",
        }
    }
}

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// `@`: two arrays end to end.
    Concat,
}

impl BinOp {
    /// How tightly it binds: `* / %` before `+ - @`.
    pub fn precedence(self) -> u8 {
        match self {
            BinOp::Add | BinOp::Sub | BinOp::Concat => 4,
            BinOp::Mul | BinOp::Div | BinOp::Rem => 5,
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Concat => "@",
        }
    }
}

/// An expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(Value),
    Variable(Identifier),
    /// `[a, b]`: an array of the values of its expressions.
    Array(Vec<Expr>),
    /// `e[i]`: a cell of an array, the first being 0. It binds tighter than
    /// every prefix operator.
    Index {
        array: Box<Expr>,
        index: Box<Expr>,
    },
    /// `{nom: e}`: an object of the values of its expressions, in order.
    Object(Vec<(String, Expr)>),
    /// `e.nom`: a field of an object. It binds as `e[i]`.
    Field {
        object: Box<Expr>,
        name: String,
    },
    /// A unary minus.
    Neg(Box<Expr>),
    /// `non`, which binds like a unary minus.
    Not(Box<Expr>),
    /// `typede`, `entier` or `chaine`, which bind like a unary minus.
    Convert(Conversion, Box<Expr>),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// A comparison, which gives a boolean. Comparisons do not chain.
    Compare {
        op: RelOperator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `et` or `ou`.
    Logic {
        op: LogicOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

/// The precedence of comparisons, between `et` and `+ -`.
const COMPARE: u8 = 3;
/// The precedence of the prefix operators.
const PREFIX: u8 = 6;

impl Expr {
    /// The precedence of its outer operator; operands bind tightest.
    fn precedence(&self) -> u8 {
        match self {
            Expr::Logic { op, .. } => op.precedence(),
            Expr::Compare { .. } => COMPARE,
            Expr::Binary { op, .. } => op.precedence(),
            Expr::Neg(_) | Expr::Not(_) | Expr::Convert(..) => PREFIX,
            Expr::Literal(_)
            | Expr::Variable(_)
            | Expr::Array(_)
            | Expr::Index { .. }
            | Expr::Object(_)
            | Expr::Field { .. } => PREFIX + 1,
        }
    }
}

/// Writes `expr`, in parentheses when it binds less tightly than `min`.
fn write_operand(f: &mut fmt::Formatter<'_>, expr: &Expr, min: u8) -> fmt::Result {
    if expr.precedence() < min {
        write!(f, "({expr})")
    } else {
        write!(f, "{expr}")
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Literal(value) => f.write_str(&value.literal()),
            Expr::Variable(id) => write!(f, "{id}"),
            Expr::Array(cells) => {
                f.write_str("[")?;
                for (i, cell) in cells.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{cell}")?;
                }
                f.write_str("]")
            }
            Expr::Index { array, index } => {
                write_operand(f, array, PREFIX + 1)?;
                write!(f, "[{index}]")
            }
            Expr::Object(fields) => {
                f.write_str("{")?;
                for (i, (name, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{}: {value}", field_name(name))?;
                }
                f.write_str("}")
            }
            Expr::Field { object, name } => {
                write_operand(f, object, PREFIX + 1)?;
                write!(f, ".{name}")
            }
            Expr::Neg(operand) => {
                f.write_str("-")?;
                write_operand(f, operand, PREFIX)
            }
            Expr::Not(operand) => {
                f.write_str("non ")?;
                write_operand(f, operand, PREFIX)
            }
            Expr::Convert(conversion, operand) => {
                write!(f, "{} ", conversion.word())?;
                write_operand(f, operand, PREFIX)
            }
            Expr::Binary { op, left, right } => {
                // Left-associative: the right operand needs parentheses even
                // at the same precedence.
                write_operand(f, left, op.precedence())?;
                write!(f, " {} ", op.symbol())?;
                write_operand(f, right, op.precedence() + 1)
            }
            Expr::Logic { op, left, right } => {
                write_operand(f, left, op.precedence())?;
                write!(f, " {} ", op.symbol())?;
                write_operand(f, right, op.precedence() + 1)
            }
            Expr::Compare { op, left, right } => {
                // Comparisons do not chain: an operand that is one is
                // written in parentheses on either side.
                write_operand(f, left, COMPARE + 1)?;
                write!(f, " {op} ")?;
                write_operand(f, right, COMPARE + 1)
            }
        }
    }
}

/// A relational operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelOperator {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    /// `==`: compares as `=`, and prints as typed.
    EqEq,
    /// `!=`: compares as `<>`, and prints as typed.
    NotEq,
    /// `dans`: a cell of an array equals the value, or a string occurs in
    /// another.
    In,
}

impl RelOperator {
    pub fn from_symbol(symbol: &str) -> Option<RelOperator> {
        Some(match symbol {
            "<" => RelOperator::Lt,
            "<=" => RelOperator::Le,
            ">" => RelOperator::Gt,
            ">=" => RelOperator::Ge,
            "=" => RelOperator::Eq,
            "<>" => RelOperator::Ne,
            "==" => RelOperator::EqEq,
            "!=" => RelOperator::NotEq,
            _ => return None,
        })
    }
}

impl fmt::Display for RelOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RelOperator::Lt => "<",
            RelOperator::Le => "<=",
            RelOperator::Gt => ">",
            RelOperator::Ge => ">=",
            RelOperator::Eq => "=",
            RelOperator::Ne => "<>",
            RelOperator::EqEq => "==",
            RelOperator::NotEq => "!=",
            RelOperator::In => "dans",
        })
    }
}

/// What `var` and `entre` assign: a variable, or a cell of the array it
/// holds, as in `$g[1][$i]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub name: Identifier,
    pub indices: Vec<Access>,
}

/// A step from a value to one inside it: `[e]` or `.nom`.
#[derive(Debug, Clone, PartialEq)]
pub enum Access {
    Index(Expr),
    Field(String),
}

impl fmt::Display for Access {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Access::Index(index) => write!(f, "[{index}]"),
            Access::Field(name) => write!(f, ".{name}"),
        }
    }
}

/// A field name as a literal writes it: bare, or between quotes.
fn field_name(name: &str) -> String {
    if is_bare_name(name) {
        name.to_owned()
    } else {
        Value::Str(name.to_owned()).literal()
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        for access in &self.indices {
            write!(f, "{access}")?;
        }
        Ok(())
    }
}

/// An instruction: what a program line holds. It can also be run at once.
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    /// Prints the value of the expression, or a line break without one.
    Affiche(Option<Expr>),
    /// Assigns the value of an expression to a variable, or to a cell.
    Var(Place, Expr),
    /// `var $x += e`, and `-=`, `*=`, `/=`, `%=`: `$x = $x op (e)`.
    Update(Place, BinOp, Expr),
    /// Ends the run of the program.
    Stop,
    /// Goes on at a line.
    Vaen(Target),
    /// Goes on at a line if the condition, a boolean, is `vrai`.
    Si(Expr, Target),
    /// Goes on at a line, and comes back after this line at `retour`.
    Procedure(Target),
    /// Comes back after the last `procedure`.
    Retour,
    /// Reads a line into a variable, or into a cell.
    Entre(Place),
    /// A line with only a comment: does nothing.
    Nothing,
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::Affiche(None) => f.write_str("affiche"),
            Instruction::Affiche(Some(expr)) => write!(f, "affiche {expr}"),
            Instruction::Var(target, expr) => write!(f, "var {target} = {expr}"),
            Instruction::Update(target, op, expr) => {
                write!(f, "var {target} {}= {expr}", op.symbol())
            }
            Instruction::Stop => f.write_str("stop"),
            Instruction::Vaen(label) => write!(f, "vaen {label}"),
            Instruction::Si(condition, label) => write!(f, "si {condition} vaen {label}"),
            Instruction::Procedure(label) => write!(f, "procedure {label}"),
            Instruction::Retour => f.write_str("retour"),
            Instruction::Entre(id) => write!(f, "entre {id}"),
            Instruction::Nothing => Ok(()),
        }
    }
}

/// What can be typed at the prompt without a label.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Instruction(Instruction),
    /// Forgets every variable and every program line.
    Debut,
    /// Lists the variables.
    Defs,
    /// Quits the interpreter.
    Fin,
    /// Runs the program, from its first line or from a label.
    Lance(Option<Target>),
    /// Lists the program lines between two lines, included.
    Liste(Target, Target),
    /// Deletes the program lines between two lines, included.
    Efface(Target, Target),
    /// Replaces the program with the one in a file.
    Charge(String),
    /// Writes the program to a file.
    Sauve(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::Target;
    use crate::value::{Identifier, Value};

    fn int(n: i32) -> Expr {
        Expr::Literal(Value::Int(n))
    }

    fn var(name: &str) -> Expr {
        Expr::Variable(Identifier::new(&format!("${name}")).unwrap())
    }

    fn bin(op: BinOp, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    fn neg(e: Expr) -> Expr {
        Expr::Neg(Box::new(e))
    }

    fn cmp(op: RelOperator, left: Expr, right: Expr) -> Expr {
        Expr::Compare {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    fn logic(op: LogicOp, left: Expr, right: Expr) -> Expr {
        Expr::Logic {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    fn and(left: Expr, right: Expr) -> Expr {
        logic(LogicOp::And, left, right)
    }

    fn or(left: Expr, right: Expr) -> Expr {
        logic(LogicOp::Or, left, right)
    }

    fn not(e: Expr) -> Expr {
        Expr::Not(Box::new(e))
    }

    fn boolean(b: bool) -> Expr {
        Expr::Literal(Value::Bool(b))
    }

    #[test]
    fn prints_booleans_with_minimal_parentheses() {
        use RelOperator::*;
        let (a, b, c, age) = (var("a"), var("b"), var("c"), var("age"));
        assert_eq!(
            or(
                and(cmp(Gt, a.clone(), int(0)), cmp(Gt, b.clone(), int(0))),
                c.clone()
            )
            .to_string(),
            "$a > 0 et $b > 0 ou $c"
        );
        assert_eq!(
            and(a.clone(), or(b.clone(), c.clone())).to_string(),
            "$a et ($b ou $c)"
        );
        assert_eq!(
            not(cmp(Ge, age.clone(), int(18))).to_string(),
            "non ($age >= 18)"
        );
        assert_eq!(
            cmp(Ge, not(age.clone()), int(18)).to_string(),
            "non $age >= 18"
        );
        assert_eq!(
            cmp(Eq, cmp(Lt, a.clone(), int(3)), boolean(true)).to_string(),
            "($a < 3) = vrai"
        );
        assert_eq!(
            cmp(
                Lt,
                bin(BinOp::Add, a.clone(), int(1)),
                bin(BinOp::Mul, b.clone(), int(2))
            )
            .to_string(),
            "$a + 1 < $b * 2"
        );
        assert_eq!(not(not(boolean(true))).to_string(), "non non vrai");
        assert_eq!(and(a, and(b, c)).to_string(), "$a et ($b et $c)");
    }

    #[test]
    fn prints_with_minimal_parentheses() {
        use BinOp::*;
        let (a, b, c) = (var("a"), var("b"), var("c"));
        assert_eq!(
            bin(Mul, bin(Add, a.clone(), b.clone()), int(2)).to_string(),
            "($a + $b) * 2"
        );
        assert_eq!(
            bin(Add, a.clone(), bin(Mul, b.clone(), int(2))).to_string(),
            "$a + $b * 2"
        );
        assert_eq!(
            bin(Sub, a.clone(), bin(Sub, b.clone(), c.clone())).to_string(),
            "$a - ($b - $c)"
        );
        assert_eq!(
            bin(Sub, bin(Sub, a.clone(), b.clone()), c.clone()).to_string(),
            "$a - $b - $c"
        );
        assert_eq!(
            neg(bin(Add, a.clone(), b.clone())).to_string(),
            "-($a + $b)"
        );
        assert_eq!(bin(Mul, neg(a.clone()), b.clone()).to_string(), "-$a * $b");
        assert_eq!(
            bin(Div, a.clone(), bin(Mul, b, c)).to_string(),
            "$a / ($b * $c)"
        );
        assert_eq!(bin(Add, int(1), int(-5)).to_string(), "1 + -5");
    }

    #[test]
    fn prints_instructions() {
        assert_eq!(Conversion::from_word("reel"), Some(Conversion::Real));
        assert_eq!(Conversion::Real.word(), "reel");
        let x = Identifier::new("$x").unwrap();
        let x = Place {
            name: x,
            indices: vec![],
        };
        let var_x = Instruction::Var(x, bin(BinOp::Add, var("a"), int(1)));
        assert_eq!(var_x.to_string(), "var $x = $a + 1");
        let si = Instruction::Si(
            cmp(
                RelOperator::Lt,
                bin(BinOp::Add, var("a"), int(1)),
                bin(BinOp::Mul, var("b"), int(2)),
            ),
            Target::parse("100").unwrap(),
        );
        assert_eq!(si.to_string(), "si $a + 1 < $b * 2 vaen 100");
        assert_eq!(Instruction::Affiche(None).to_string(), "affiche");
        let s = Instruction::Affiche(Some(Expr::Literal(Value::Str("a b".into()))));
        assert_eq!(s.to_string(), "affiche \"a b\"");
        assert_eq!(Conversion::from_word("taille"), Some(Conversion::Size));
        let index = |array: Expr, index: Expr| Expr::Index {
            array: Box::new(array),
            index: Box::new(index),
        };
        let place = Place {
            name: Identifier::new("$g").unwrap(),
            indices: vec![Access::Index(int(1)), Access::Index(var("i"))],
        };
        let set = Instruction::Var(place, Expr::Array(vec![int(1), Expr::Array(vec![])]));
        assert_eq!(set.to_string(), "var $g[1][$i] = [1, []]");
        let sum = index(bin(BinOp::Add, var("a"), var("b")), int(0));
        assert_eq!(sum.to_string(), "($a + $b)[0]");
        let neg = index(Expr::Neg(Box::new(var("x"))), int(0));
        assert_eq!(neg.to_string(), "(-$x)[0]");
        let nested = index(index(var("g"), int(1)), int(2));
        assert_eq!(Expr::Neg(Box::new(nested)).to_string(), "-$g[1][2]");
    }
}
