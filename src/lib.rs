//! An interpreter for LIR (*Langage IUT de Rodez*), a Rust port of the Java
//! interpreter at <https://github.com/LucasVbr/lir-interpreter>.
//!
//! A line goes through [`lexer`] (label, keyword, arguments), then [`parser`]
//! (an [`ast`] node), then [`interpreter`], which runs it or stores it in the
//! [`program`].

pub mod ast;
pub mod context;
pub mod error;
pub mod files;
pub mod input;
pub mod interpreter;
pub mod java;
pub mod lexer;
pub mod next;
pub mod parser;
pub mod program;
#[rustfmt::skip]
mod unicode_tables;
pub mod value;

pub use interpreter::Interpreter;
