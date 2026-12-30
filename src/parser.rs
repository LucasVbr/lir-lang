//! Syntax analysis: builds the syntax tree from the tokens of a keyword's
//! arguments.
//!
//! ```text
//! expression := [target "="] operand [operator operand]
//! ```
//!
//! An expression has at most one operator, so there is no precedence. The
//! tokens locate the operator and the assignment; each operand is then
//! checked as one piece of text, as the original does, so that an invalid
//! operand (`2x`, `5 5`, `"abc`) gets the original's message. The right
//! operand is checked before the left one, as in the original.

use crate::ast::{Command, Expr, Instruction, IntOperator, Operand};
use crate::error::Error;
use crate::java;
use crate::lexer::{self, Keyword, Spanned, Token};
use crate::program::Label;
use crate::value::{self, Identifier, Value};

/// Parses what is typed at the prompt after a keyword.
pub fn parse_command(keyword: Keyword, arguments: &str) -> Result<Command, Error> {
    match keyword {
        Keyword::Debut => {
            no_arguments(arguments, "la commande debut n'a pas d'arguments")?;
            Ok(Command::Debut)
        }
        Keyword::Defs => {
            no_arguments(arguments, "la commande defs n'a pas d'arguments")?;
            Ok(Command::Defs)
        }
        Keyword::Fin => {
            no_arguments(arguments, "la commande fin n'a pas d'arguments")?;
            Ok(Command::Fin)
        }
        Keyword::Lance if java::is_blank(arguments) => Ok(Command::Lance(None)),
        Keyword::Lance => Label::parse(arguments).map(|label| Command::Lance(Some(label))),
        Keyword::Liste => parse_liste(arguments),
        Keyword::Efface => parse_efface(arguments),
        _ => parse_instruction(keyword, arguments).map(Command::Instruction),
    }
}

/// Parses the arguments of an instruction.
pub fn parse_instruction(keyword: Keyword, arguments: &str) -> Result<Instruction, Error> {
    match keyword {
        Keyword::Affiche => parse_affiche(arguments),
        Keyword::Var => parse_var(arguments),
        Keyword::Stop => {
            no_arguments(arguments, "l'instruction stop n'a pas d'arguments")?;
            Ok(Instruction::Stop)
        }
        Keyword::Debut
        | Keyword::Defs
        | Keyword::Efface
        | Keyword::Fin
        | Keyword::Lance
        | Keyword::Liste => {
            unreachable!("{keyword:?} is not an instruction")
        }
    }
}

/// `liste`, or `liste <start>:<end>` with start <= end. A third part is
/// ignored, as in the original.
fn parse_liste(arguments: &str) -> Result<Command, Error> {
    const USAGE: &str = "usage liste <étiquette_début>:<étiquette_fin> \
                         avec <étiquette_début> <= <étiquette_fin> ";
    if java::is_blank(arguments) {
        return Ok(Command::Liste(Label::MIN, Label::MAX));
    }
    let parts = split_colons(arguments);
    if parts.len() < 2 {
        return Err(Error::new(USAGE));
    }
    let (start, end) = (Label::parse(parts[0])?, Label::parse(parts[1])?);
    if start > end {
        return Err(Error::new(USAGE));
    }
    Ok(Command::Liste(start, end))
}

/// `efface <start>:<end>`. A start after the end is an error when it runs.
fn parse_efface(arguments: &str) -> Result<Command, Error> {
    let parts = split_colons(arguments);
    if parts.len() != 2 {
        return Err(Error::new("usage efface <étiquette_début>:<étiquette_fin>"));
    }
    Ok(Command::Efface(
        Label::parse(parts[0])?,
        Label::parse(parts[1])?,
    ))
}

/// Java's `split(":")`: the text when there is no colon, otherwise the
/// parts without the empty ones at the end.
fn split_colons(text: &str) -> Vec<&str> {
    if !text.contains(':') {
        return vec![text];
    }
    let mut parts: Vec<&str> = text.split(':').collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

fn no_arguments(arguments: &str, message: &str) -> Result<(), Error> {
    if java::is_blank(arguments) {
        Ok(())
    } else {
        Err(Error::new(message))
    }
}

fn parse_affiche(arguments: &str) -> Result<Instruction, Error> {
    let parser = Parser::new(arguments);
    if parser.find(|token| token == Token::Eq).is_some() {
        return Err(Error::new(
            "affectation impossible avec la commande affiche",
        ));
    }
    if java::is_blank(arguments) {
        return Ok(Instruction::Affiche(None));
    }
    parse_expression(arguments).map(|expr| Instruction::Affiche(Some(expr)))
}

/// `var <identifier> = <expression>`. Like the original, this only checks that
/// there is an `=` outside quotes and not first; the expression parser does
/// the rest. So `var "a" = "b"` is accepted, and assigns nothing.
fn parse_var(arguments: &str) -> Result<Instruction, Error> {
    let assigns = Parser::new(arguments)
        .find(|token| token == Token::Eq)
        .is_some_and(|equals| equals.span.start > 0);
    if java::is_blank(arguments) || !assigns {
        return Err(Error::new("usage var <identificateur> = <expression>"));
    }
    parse_expression(arguments).map(Instruction::Var)
}

const EMPTY_EXPRESSION: &str = "une expression ne peut être vide";

/// Parses an expression: a string expression if it starts with `$` or `"`,
/// an integer expression otherwise.
pub fn parse_expression(text: &str) -> Result<Expr, Error> {
    if java::is_blank(text) {
        return Err(Error::new(EMPTY_EXPRESSION));
    }
    let text = java::trim(text);
    let parser = Parser::new(text);
    if text.starts_with('$') || text.starts_with('"') {
        parser.string_expression()
    } else {
        parser.int_expression()
    }
}

/// A cursor over the tokens of an expression.
struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Spanned>,
    /// The first token not consumed yet.
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Parser {
            source,
            tokens: lexer::tokenize(source),
            position: 0,
        }
    }

    /// The first token from the cursor on that matches.
    fn find(&self, matches: impl Fn(Token) -> bool) -> Option<&Spanned> {
        self.tokens[self.position..]
            .iter()
            .find(|spanned| matches(spanned.token))
    }

    /// Consumes the tokens up to `token`, included, and returns the text
    /// before it.
    fn take_until(&mut self, token: &Spanned) -> &'a str {
        let start = self.rest_start();
        self.position = self
            .tokens
            .iter()
            .position(|t| t == token)
            .map_or(self.tokens.len(), |i| i + 1);
        &self.source[start..token.span.start]
    }

    /// The text from the cursor to the end.
    fn rest(&self) -> &'a str {
        &self.source[self.rest_start()..]
    }

    fn rest_start(&self) -> usize {
        match self.position {
            0 => 0,
            n => self.tokens[n - 1].span.end,
        }
    }

    /// `[$target =] operand [+ operand]`: the first `+` is the operator,
    /// anything else belongs to an operand.
    fn string_expression(mut self) -> Result<Expr, Error> {
        let mut target = None;
        let equals = self.find(|token| token == Token::Eq).cloned();
        if let Some(equals) = equals.filter(|_| self.source.starts_with('$')) {
            target = Some(Identifier::string(self.take_until(&equals))?);
        }
        let (left, right) = match self.find(|token| token == Token::Plus).cloned() {
            Some(plus) => {
                let left = self.take_until(&plus);
                (left, Some(string_operand(self.rest())?))
            }
            None => (self.rest(), None),
        };
        let left = string_operand(left)?;
        Ok(Expr::Str {
            target,
            left,
            right,
        })
    }

    /// `[target =] operand [operator operand]`, where the operator is the
    /// first one after the first token: `-5` is an operand, `5--3` is 5
    /// minus -3.
    fn int_expression(mut self) -> Result<Expr, Error> {
        let mut target = None;
        if let Some(equals) = self.tokens[1.min(self.tokens.len())..]
            .iter()
            .find(|t| t.token == Token::Eq)
            .cloned()
        {
            target = Some(Identifier::int(java::trim(self.take_until(&equals)))?);
        }
        let expression = java::trim(self.rest());
        let first = self.position;
        let operator = self.tokens.get(first + 1..).and_then(|tokens| {
            tokens
                .iter()
                .find_map(|t| int_operator(t.token).map(|op| (t.clone(), op)))
        });
        let Some((token, operator)) = operator else {
            return Ok(Expr::Int {
                target,
                left: int_operand(expression)?,
                operation: None,
            });
        };
        let left = self.take_until(&token);
        let right = self.rest();
        if right.is_empty() {
            return Err(Error::new(format!("{expression} attend un opérande droit")));
        }
        let right = int_operand(java::trim(right))?;
        let left = int_operand(java::trim(left))?;
        Ok(Expr::Int {
            target,
            left,
            operation: Some((operator, right)),
        })
    }
}

fn int_operator(token: Token) -> Option<IntOperator> {
    Some(match token {
        Token::Plus => IntOperator::Add,
        Token::Minus => IntOperator::Sub,
        Token::Star => IntOperator::Mul,
        Token::Slash => IntOperator::Div,
        Token::Percent => IntOperator::Rem,
        _ => return None,
    })
}

/// A string literal, or else a string variable.
fn string_operand(text: &str) -> Result<Operand, Error> {
    if value::is_string_literal(text) {
        value::string_literal(text).map(Operand::Literal)
    } else {
        Identifier::string(text).map(Operand::Variable)
    }
}

/// An integer literal, or else an integer variable.
fn int_operand(text: &str) -> Result<Operand, Error> {
    match java::parse_int(java::trim(text)) {
        Some(n) => Ok(Operand::Literal(Value::Int(n))),
        None => Identifier::int(text).map(Operand::Variable),
    }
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
        assert_eq!(error("5 5"), "5 5 produit un résultat inattendu");
        assert_eq!(error("+-5"), "+ produit un résultat inattendu");
        assert_eq!(error("\"abc"), "\"abc produit un résultat inattendu");
        assert_eq!(
            error("$a + \"x\" + $b"),
            "\"x\" + $b produit un résultat inattendu"
        );
        assert_eq!(
            error("2147483648"),
            "2147483648 n'est pas un identificateur d'entier"
        );
    }

    /// Where the port parts from the original, on purpose (see the README):
    /// an `=` between quotes is text, wherever it is.
    #[test]
    fn quoted_equals_is_text() {
        let string = |s: &str| Operand::Literal(Value::Str(s.into()));
        let variable = Operand::Variable(Identifier::string("$a").unwrap());
        assert_eq!(
            parse_affiche("$a + \"=\""),
            Ok(Instruction::Affiche(Some(Expr::Str {
                target: None,
                left: variable,
                right: Some(string("=")),
            })))
        );
        assert_eq!(error("a\"=\""), "a\"=\" produit un résultat inattendu");
    }
}
