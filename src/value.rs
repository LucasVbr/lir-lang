//! Values, literals and identifiers.

use std::fmt;

use crate::error::Error;
use crate::java;

/// Longest string, in characters.
pub const MAX_STRING_LENGTH: usize = 70;

/// Longest identifier, in characters, `$` not counted.
pub const MAX_IDENTIFIER_LENGTH: usize = 25;

/// A value: a 32-bit integer or a string of at most 70 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i32),
    Str(String),
}

impl Value {
    /// A string value, checked against the length limit.
    pub fn string(value: String) -> Result<Value, Error> {
        if java::len(&value) > MAX_STRING_LENGTH {
            return Err(Error::new("longueur maximale d'une chaîne dépassée"));
        }
        Ok(Value::Str(value))
    }
}

impl Value {
    /// The value written as a constant: strings between quotes, with the
    /// escapes that make them read back the same. A backslash is doubled only
    /// where it would otherwise start an escape: before `n`, `"` or `\\`, or
    /// last.
    pub fn literal(&self) -> String {
        match self {
            Value::Int(n) => n.to_string(),
            Value::Str(s) => {
                let mut text = String::from("\"");
                let mut chars = s.chars().peekable();
                while let Some(c) = chars.next() {
                    match c {
                        '\n' => text.push_str("\\n"),
                        '"' => text.push_str("\\\""),
                        '\\' if matches!(chars.peek(), None | Some('n' | '"' | '\\')) => {
                            text.push_str("\\\\")
                        }
                        _ => text.push(c),
                    }
                }
                text.push('"');
                text
            }
        }
    }
}

/// Prints the value as `affiche` does: strings without their quotes.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{n}"),
            Value::Str(s) => f.write_str(s),
        }
    }
}

/// Whether the text, trimmed, is an integer literal.
pub fn is_int_literal(text: &str) -> bool {
    java::parse_int(java::trim(text)).is_some()
}

/// Whether the text, trimmed, is a string literal: anything between two
/// double quotes, other double quotes included.
pub fn is_string_literal(text: &str) -> bool {
    let text = java::trim(text);
    java::len(text) >= 2 && text.starts_with('"') && text.ends_with('"')
}

/// Parses a string literal: trims it, then drops its outer quotes.
pub fn string_literal(text: &str) -> Result<Value, Error> {
    let text = java::trim(text);
    if !is_string_literal(text) {
        return Err(Error::new(format!(
            "{text} n'est pas une constante de type chaîne"
        )));
    }
    Value::string(text[1..text.len() - 1].to_owned())
}

/// The name of a variable: `$` and a letter for a string, a letter for an
/// integer, then letters or digits, 25 at most without the `$`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    name: String,
}

impl Identifier {
    /// An identifier of a string variable.
    pub fn string(text: &str) -> Result<Identifier, Error> {
        let name = checked_name(text)?;
        let mut chars = name.chars();
        if !(chars.next() == Some('$') && chars.next().is_some_and(java::is_letter)) {
            return Err(Error::new(format!(
                "{name} n'est pas un identificateur de chaine"
            )));
        }
        Ok(Identifier {
            name: name.to_owned(),
        })
    }

    /// An identifier of an integer variable.
    pub fn int(text: &str) -> Result<Identifier, Error> {
        let name = checked_name(text)?;
        // The original checks the text as given here, untrimmed. Callers
        // always pass trimmed text, but the message shows it as given.
        let mut chars = text.chars();
        let valid = java::len(text) <= MAX_IDENTIFIER_LENGTH
            && chars.next().is_some_and(java::is_letter)
            && chars.all(java::is_letter_or_digit);
        if !valid {
            return Err(Error::new(format!(
                "{text} n'est pas un identificateur d'entier"
            )));
        }
        Ok(Identifier {
            name: name.to_owned(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_string(&self) -> bool {
        self.name.starts_with('$')
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

/// The check common to both kinds of identifiers, on the trimmed text.
fn checked_name(text: &str) -> Result<&str, Error> {
    let name = java::trim(text);
    let bare = name.strip_prefix('$').unwrap_or(name);
    let valid = !name.is_empty()
        && !java::is_blank(bare)
        && java::len(bare) <= MAX_IDENTIFIER_LENGTH
        && bare.chars().all(java::is_letter_or_digit);
    if !valid {
        return Err(Error::new(format!("{name} produit un résultat inattendu")));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message<T: fmt::Debug>(result: Result<T, Error>) -> String {
        result.unwrap_err().message().to_owned()
    }

    #[test]
    fn string_literals() {
        assert_eq!(string_literal(" \"a\"b\" "), Ok(Value::Str("a\"b".into())));
        assert_eq!(string_literal("\"\""), Ok(Value::Str(String::new())));
        assert_eq!(
            message(string_literal("\"")),
            "\" n'est pas une constante de type chaîne"
        );
        let seventy = format!("\"{}\"", "é".repeat(70));
        assert!(string_literal(&seventy).is_ok());
        assert!(string_literal(&format!("\"{}\"", "😀".repeat(70))).is_ok());
        let too_long = format!("\"{}\"", "😀".repeat(71));
        assert_eq!(
            message(string_literal(&too_long)),
            "longueur maximale d'une chaîne dépassée"
        );
    }

    #[test]
    fn literals_escape_what_must_be() {
        assert_eq!(Value::Str("a\n\"b\\".into()).literal(), r#""a\n\"b\\""#);
        assert_eq!(
            Value::Str("C:\\dossier".into()).literal(),
            r#""C:\dossier""#
        );
        assert_eq!(Value::Str("a\\nb".into()).literal(), r#""a\\nb""#);
        assert_eq!(Value::Str("fin\\".into()).literal(), r#""fin\\""#);
        assert_eq!(Value::Int(-5).literal(), "-5");
    }

    #[test]
    fn identifiers() {
        assert_eq!(Identifier::string(" $nom ").unwrap().name(), "$nom");
        assert_eq!(Identifier::int("x2").unwrap().name(), "x2");
        assert!(Identifier::int(&"a".repeat(25)).is_ok());
        assert!(Identifier::string(&format!("${}", "a".repeat(25))).is_ok());
        assert_eq!(
            message(Identifier::int(&"a".repeat(26))),
            format!("{} produit un résultat inattendu", "a".repeat(26))
        );
        assert_eq!(
            message(Identifier::int("")),
            " produit un résultat inattendu"
        );
        assert_eq!(
            message(Identifier::int("$")),
            "$ produit un résultat inattendu"
        );
        assert_eq!(
            message(Identifier::int("2x")),
            "2x n'est pas un identificateur d'entier"
        );
        assert_eq!(
            message(Identifier::int("$x")),
            "$x n'est pas un identificateur d'entier"
        );
        assert_eq!(
            message(Identifier::string("x")),
            "x n'est pas un identificateur de chaine"
        );
        assert_eq!(
            message(Identifier::string("$2")),
            "$2 n'est pas un identificateur de chaine"
        );
    }
}
