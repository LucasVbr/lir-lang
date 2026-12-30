//! The syntax tree.
//!
//! Each node prints the way the original's `toString` does, which is what
//! `liste` shows and `sauve` writes: literals normalised (`+05` is `5`), single
//! spaces around operators.

use std::fmt;

use crate::java;
use crate::program::Label;
use crate::value::{Identifier, Value};

/// An operand: a literal or a variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operand {
    Literal(Value),
    Variable(Identifier),
}

/// An operator of an integer expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntOperator {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

/// An expression: one operand, or two with one operator, and maybe an
/// assignment of the result. There is no precedence, since there is only
/// ever one operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Int {
        target: Option<Identifier>,
        left: Operand,
        operation: Option<(IntOperator, Operand)>,
    },
    /// A string, or the concatenation of two.
    Str {
        target: Option<Identifier>,
        left: Operand,
        right: Option<Operand>,
    },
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
            _ => return None,
        })
    }
}

/// A condition of `si`: two operands of the same type and an operator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Condition {
    pub left: Operand,
    pub operator: RelOperator,
    pub right: Operand,
}

/// An instruction: what a program line holds. It can also be run at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// Prints the value of the expression, or a line break without one.
    Affiche(Option<Expr>),
    /// Evaluates an expression, which assigns its value to a variable.
    Var(Expr),
    /// Ends the run of the program.
    Stop,
    /// Goes on at a label.
    Vaen(Label),
    /// Goes on at a label if the condition holds.
    Si(Condition, Label),
    /// Goes on at a label, and comes back after this line at `retour`.
    Procedure(Label),
    /// Comes back after the last `procedure`.
    Retour,
    /// Reads a line into a variable.
    Entre(Identifier),
}

/// What can be typed at the prompt without a label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Instruction(Instruction),
    /// Forgets every variable and every program line.
    Debut,
    /// Lists the variables.
    Defs,
    /// Quits the interpreter.
    Fin,
    /// Runs the program, from its first line or from a label.
    Lance(Option<Label>),
    /// Lists the program lines between two labels, included.
    Liste(Label, Label),
    /// Deletes the program lines between two labels, included.
    Efface(Label, Label),
    /// Replaces the program with the one in a file.
    Charge(String),
    /// Writes the program to a file.
    Sauve(String),
}

impl fmt::Display for Operand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Operand::Literal(value) => f.write_str(&value.literal()),
            Operand::Variable(id) => write!(f, "{id}"),
        }
    }
}

impl fmt::Display for IntOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IntOperator::Add => "+",
            IntOperator::Sub => "-",
            IntOperator::Mul => "*",
            IntOperator::Div => "/",
            IntOperator::Rem => "%",
        })
    }
}

/// `[target = ]left operator right`, as the original builds it: the parts
/// joined by spaces, then trimmed.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (target, left, operator, right) = match self {
            Expr::Int {
                target,
                left,
                operation,
            } => (
                target,
                left,
                operation.as_ref().map(|(op, _)| op.to_string()),
                operation.as_ref().map(|(_, right)| right),
            ),
            Expr::Str {
                target,
                left,
                right,
            } => (
                target,
                left,
                right.as_ref().map(|_| "+".to_owned()),
                right.as_ref(),
            ),
        };
        let mut text = String::new();
        if let Some(target) = target {
            text += &format!("{target} = ");
        }
        text += &format!("{left} {} ", operator.unwrap_or_default());
        if let Some(right) = right {
            text += &right.to_string();
        }
        f.write_str(java::trim(&text))
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::Affiche(None) => f.write_str("affiche"),
            Instruction::Affiche(Some(expr)) => write!(f, "affiche {expr}"),
            Instruction::Var(expr) => write!(f, "var {expr}"),
            Instruction::Stop => f.write_str("stop"),
            Instruction::Vaen(label) => write!(f, "vaen {label}"),
            Instruction::Procedure(label) => write!(f, "procedure {label}"),
            Instruction::Retour => f.write_str("retour"),
            Instruction::Entre(id) => write!(f, "entre {id}"),
            Instruction::Si(condition, label) => write!(f, "si {condition} vaen {label}"),
        }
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
        })
    }
}

impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.left, self.operator, self.right)
    }
}
