//! Builds the syntax tree from the arguments of a keyword.
//!
//! This follows the original's string cutting closely, since its error
//! messages, and which of them comes first, depend on it: the right operand is
//! checked before the left one, an `=` or a `+` between quotes is skipped by
//! some checks and not by others, and so on.

use crate::ast::{Command, Expr, Instruction, IntOperator, Operand};
use crate::error::Error;
use crate::java;
use crate::lexer::Keyword;
use crate::value::{self, Identifier, Value};

/// Parses what is typed at the prompt after a keyword.
pub fn parse_command(keyword: Keyword, arguments: &str) -> Result<Command, Error> {
    match keyword {
        Keyword::Fin => {
            no_arguments(arguments, "la commande fin n'a pas d'arguments")?;
            Ok(Command::Fin)
        }
        _ => parse_instruction(keyword, arguments).map(Command::Instruction),
    }
}

/// Parses the arguments of an instruction.
pub fn parse_instruction(keyword: Keyword, arguments: &str) -> Result<Instruction, Error> {
    match keyword {
        Keyword::Affiche => parse_affiche(arguments),
        Keyword::Fin => unreachable!("fin is not an instruction"),
    }
}

fn no_arguments(arguments: &str, message: &str) -> Result<(), Error> {
    if java::is_blank(arguments) {
        Ok(())
    } else {
        Err(Error::new(message))
    }
}

fn parse_affiche(arguments: &str) -> Result<Instruction, Error> {
    if find_unquoted(arguments, '=').is_some() {
        return Err(Error::new(
            "affectation impossible avec la commande affiche",
        ));
    }
    if java::is_blank(arguments) {
        return Ok(Instruction::Affiche(None));
    }
    parse_expression(java::trim(arguments)).map(|expr| Instruction::Affiche(Some(expr)))
}

/// Parses an expression: a string expression if it starts with `$` or `"`,
/// an integer expression otherwise.
pub fn parse_expression(text: &str) -> Result<Expr, Error> {
    let text = java::trim(text);
    if text.starts_with('$') || text.starts_with('"') {
        parse_string_expression(text)
    } else {
        parse_int_expression(text)
    }
}

const EMPTY_EXPRESSION: &str = "une expression ne peut être vide";

fn parse_string_expression(text: &str) -> Result<Expr, Error> {
    if java::is_blank(text) {
        return Err(Error::new(EMPTY_EXPRESSION));
    }
    let mut rest = java::trim(text);
    let mut target = None;
    // Any `=`, even between quotes, makes an assignment.
    if rest.starts_with('$') {
        if let Some(equals) = rest.find('=') {
            target = Some(Identifier::string(&rest[..equals])?);
            rest = &rest[equals + 1..];
        }
    }
    let (left, right) = match find_unquoted(rest, '+') {
        Some(plus) => {
            let right = string_operand(&rest[plus + 1..])?;
            (&rest[..plus], Some(right))
        }
        None => (rest, None),
    };
    let left = string_operand(left)?;
    Ok(Expr::Str {
        target,
        left,
        right,
    })
}

fn string_operand(text: &str) -> Result<Operand, Error> {
    if value::is_string_literal(text) {
        value::string_literal(text).map(Operand::Literal)
    } else {
        Identifier::string(text).map(Operand::Variable)
    }
}

fn parse_int_expression(text: &str) -> Result<Expr, Error> {
    if java::is_blank(text) {
        return Err(Error::new(EMPTY_EXPRESSION));
    }
    let mut rest = java::trim(text);
    let mut target = None;
    // Any `=` but a first character, even between quotes, makes an assignment.
    if let Some(equals) = rest.find('=').filter(|&i| i > 0) {
        target = Some(Identifier::int(java::trim(&rest[..equals]))?);
        rest = java::trim(&rest[equals + 1..]);
    }
    let mut left = rest;
    let mut operation = None;
    // The first operator character after the first character, quotes or not:
    // `-5` is an operand, `5--3` is 5 minus -3.
    if let Some((index, operator)) = find_int_operator(rest) {
        left = java::trim(&rest[..index]);
        if index == rest.len() - 1 {
            return Err(Error::new(format!("{rest} attend un opérande droit")));
        }
        let right = int_operand(java::trim(&rest[index + 1..]))?;
        operation = Some((operator, right));
    }
    let left = int_operand(left)?;
    Ok(Expr::Int {
        target,
        left,
        operation,
    })
}

fn find_int_operator(text: &str) -> Option<(usize, IntOperator)> {
    text.char_indices()
        .skip(1)
        .find_map(|(i, c)| IntOperator::from_char(c).map(|op| (i, op)))
}

fn int_operand(text: &str) -> Result<Operand, Error> {
    match java::parse_int(java::trim(text)) {
        Some(n) => Ok(Operand::Literal(Value::Int(n))),
        None => Identifier::int(text).map(Operand::Variable),
    }
}

/// The byte index of the first `c` that is not between double quotes, that
/// is, with an even number of quotes before it.
pub fn find_unquoted(text: &str, c: char) -> Option<usize> {
    let mut quotes = 0;
    for (i, current) in text.char_indices() {
        if current == c && quotes % 2 == 0 {
            return Some(i);
        }
        if current == '"' {
            quotes += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(n: i32) -> Operand {
        Operand::Literal(Value::Int(n))
    }

    fn error(text: &str) -> String {
        parse_affiche(text).unwrap_err().message().to_owned()
    }

    #[test]
    fn integer_expressions() {
        let expr = |left, operation| {
            Instruction::Affiche(Some(Expr::Int {
                target: None,
                left,
                operation,
            }))
        };
        assert_eq!(parse_affiche("-5"), Ok(expr(int(-5), None)));
        assert_eq!(
            parse_affiche("5--3"),
            Ok(expr(int(5), Some((IntOperator::Sub, int(-3)))))
        );
        assert_eq!(
            parse_affiche("7 % +2"),
            Ok(expr(int(7), Some((IntOperator::Rem, int(2)))))
        );
    }

    #[test]
    fn errors_come_in_the_original_order() {
        assert_eq!(
            error("a = 2"),
            "affectation impossible avec la commande affiche"
        );
        assert_eq!(error("x + 2x"), "2x n'est pas un identificateur d'entier");
        assert_eq!(error("2x + 3y"), "3y n'est pas un identificateur d'entier");
        assert_eq!(error("5 +"), "5 + attend un opérande droit");
        assert_eq!(error("\"a\" +"), " produit un résultat inattendu");
        assert_eq!(
            error("\"a\" + 5"),
            "5 n'est pas un identificateur de chaine"
        );
        assert_eq!(error("$a + \"=\""), "$a + \" produit un résultat inattendu");
        assert_eq!(error("a\"=\""), "a\" produit un résultat inattendu");
        assert_eq!(
            error("2147483648"),
            "2147483648 n'est pas un identificateur d'entier"
        );
    }

    #[test]
    fn finds_characters_outside_quotes() {
        assert_eq!(find_unquoted("\"a+b\" + $c", '+'), Some(6));
        assert_eq!(find_unquoted("\"a=b\"", '='), None);
        assert_eq!(find_unquoted("a=b", '='), Some(1));
    }
}
