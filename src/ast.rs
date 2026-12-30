//! The syntax tree.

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

impl IntOperator {
    pub fn from_char(c: char) -> Option<IntOperator> {
        Some(match c {
            '+' => IntOperator::Add,
            '-' => IntOperator::Sub,
            '*' => IntOperator::Mul,
            '/' => IntOperator::Div,
            '%' => IntOperator::Rem,
            _ => return None,
        })
    }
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

/// An instruction: what a program line holds. It can also be run at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// Prints the value of the expression, or a line break without one.
    Affiche(Option<Expr>),
}

/// What can be typed at the prompt without a label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Instruction(Instruction),
    /// Quits the interpreter.
    Fin,
}
