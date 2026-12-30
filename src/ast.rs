//! The syntax tree.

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

/// An instruction: what a program line holds. It can also be run at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// Prints the value of the expression, or a line break without one.
    Affiche(Option<Expr>),
    /// Evaluates an expression, which assigns its value to a variable.
    Var(Expr),
    /// Ends the run of the program.
    Stop,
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
}
