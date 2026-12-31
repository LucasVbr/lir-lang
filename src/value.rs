//! Values, literals and identifiers.

use std::fmt;

use crate::error::Error;
use crate::java;

/// Longest string, in characters.
pub const MAX_STRING_LENGTH: usize = 10_000;

/// Most values an array holds, those of nested arrays included.
pub const MAX_ARRAY_SIZE: usize = 10_000;

/// Deepest nesting of arrays: `[]` is one level, `[[]]` two. The
/// interpreter recurses into nested arrays, and the playground's
/// WebAssembly stack is small.
pub const MAX_ARRAY_DEPTH: usize = 100;

/// Longest identifier, in characters, `$` not counted.
pub const MAX_IDENTIFIER_LENGTH: usize = 25;

/// A value: a 32-bit integer, a 64-bit decimal, a string of at most 10,000
/// characters, a boolean, or an array of values. Cloning an array copies
/// it, so a variable never shares its array with another.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i32),
    Float(f64),
    Str(String),
    Bool(bool),
    Array(Vec<Value>),
}

/// How deep arrays nest in a value: 0 for anything but an array.
pub fn depth(value: &Value) -> usize {
    match value {
        Value::Array(cells) => 1 + cells.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// The error of an array nested deeper than [`MAX_ARRAY_DEPTH`].
pub fn too_deep() -> Error {
    Error::new("tableau trop imbriqué")
}

/// How many values the cells hold, counted against [`MAX_ARRAY_SIZE`]: each
/// cell, plus the values of each nested array.
pub fn weight(cells: &[Value]) -> usize {
    cells
        .iter()
        .map(|cell| match cell {
            Value::Array(inner) => 1 + weight(inner),
            _ => 1,
        })
        .sum()
}

/// A decimal as LIR writes it: the shortest digits that read back as the
/// same value, in plain notation, and always with a point. A negative zero
/// is written as zero.
pub fn float_text(x: f64) -> String {
    let text = if x == 0.0 { 0.0f64 } else { x }.to_string();
    if text.contains('.') {
        text
    } else {
        text + ".0"
    }
}

/// A decimal literal: an optional sign, ASCII digits, a point, then ASCII
/// digits; `None` for anything else, or for a value too large to be finite.
pub fn parse_decimal(text: &str) -> Option<f64> {
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if !is_decimal(unsigned) {
        return None;
    }
    text.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// ASCII digits, a point, then ASCII digits: a decimal literal without its
/// sign, whatever its size.
pub fn is_decimal(text: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    text.split_once('.')
        .is_some_and(|(whole, fraction)| digits(whole) && digits(fraction))
}

/// A boolean as LIR writes it.
pub fn bool_word(b: bool) -> &'static str {
    if b {
        "vrai"
    } else {
        "faux"
    }
}

impl Value {
    /// A string value, checked against the length limit.
    pub fn string(value: String) -> Result<Value, Error> {
        if java::len(&value) > MAX_STRING_LENGTH {
            return Err(Error::new("longueur maximale d'une chaîne dépassée"));
        }
        Ok(Value::Str(value))
    }

    /// An array value, checked against the size limit.
    pub fn array(cells: Vec<Value>) -> Result<Value, Error> {
        if weight(&cells) > MAX_ARRAY_SIZE {
            return Err(Error::new("taille maximale d'un tableau dépassée"));
        }
        let array = Value::Array(cells);
        if depth(&array) > MAX_ARRAY_DEPTH {
            return Err(too_deep());
        }
        Ok(array)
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
            Value::Float(x) => float_text(*x),
            Value::Bool(b) => bool_word(*b).to_string(),
            Value::Array(cells) => {
                let cells: Vec<String> = cells.iter().map(Value::literal).collect();
                format!("[{}]", cells.join(", "))
            }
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
            Value::Float(x) => f.write_str(&float_text(*x)),
            Value::Str(s) => f.write_str(s),
            Value::Bool(b) => f.write_str(bool_word(*b)),
            Value::Array(_) => f.write_str(&self.literal()),
        }
    }
}

/// The name of a variable: `$`, a letter, then letters or digits, 25 at most
/// without the `$`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identifier {
    name: String,
}

impl Identifier {
    /// An identifier, from text that may be surrounded by blanks.
    pub fn new(text: &str) -> Result<Identifier, Error> {
        let name = java::trim(text);
        let Some(bare) = name.strip_prefix('$') else {
            return Err(Error::new(format!(
                "{name} n'est pas une variable : une variable commence par $ (écrire ${name})"
            )));
        };
        let valid = !bare.is_empty()
            && java::len(bare) <= MAX_IDENTIFIER_LENGTH
            && bare.chars().all(java::is_letter_or_digit);
        if !valid {
            return Err(Error::new(format!("{name} produit un résultat inattendu")));
        }
        if !bare.chars().next().is_some_and(java::is_letter) {
            return Err(Error::new(format!(
                "{name} n'est pas un nom de variable : une lettre doit suivre le $"
            )));
        }
        Ok(Identifier {
            name: name.to_owned(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn decimals_print_with_their_point() {
        assert_eq!(float_text(3.0), "3.0");
        assert_eq!(float_text(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(float_text(-0.5), "-0.5");
        assert_eq!(float_text(-0.0), "0.0");
        assert_eq!(float_text(1e21), "1000000000000000000000.0");
        assert_eq!(Value::Float(2.5).literal(), "2.5");
        assert_eq!(Value::Float(2.5).to_string(), "2.5");
    }

    #[test]
    fn decimal_text() {
        assert_eq!(parse_decimal("3.5"), Some(3.5));
        assert_eq!(parse_decimal("-0.25"), Some(-0.25));
        assert_eq!(parse_decimal("+2.0"), Some(2.0));
        for text in [".5", "5.", "1e3", "3,5", " 3.5", "3", "-.5", "٣.٥", ""] {
            assert_eq!(parse_decimal(text), None, "{text}");
        }
        assert_eq!(parse_decimal(&format!("{}.0", "9".repeat(400))), None);
    }
    #[test]
    fn booleans_print_as_words() {
        assert_eq!(Value::Bool(true).literal(), "vrai");
        assert_eq!(Value::Bool(false).to_string(), "faux");
    }

    use super::*;

    fn message<T: fmt::Debug>(result: Result<T, Error>) -> String {
        result.unwrap_err().message().to_owned()
    }

    #[test]
    fn arrays_print_as_literals() {
        let t = Value::Array(vec![
            Value::Int(12),
            Value::Float(15.5),
            Value::Str("a\"b".into()),
            Value::Bool(true),
            Value::Array(vec![Value::Int(1)]),
        ]);
        assert_eq!(t.literal(), r#"[12, 15.5, "a\"b", vrai, [1]]"#);
        assert_eq!(t.to_string(), r#"[12, 15.5, "a\"b", vrai, [1]]"#);
        assert_eq!(Value::Array(vec![]).literal(), "[]");
    }

    #[test]
    fn arrays_hold_10000_values() {
        assert!(Value::array(vec![Value::Int(0); 10_000]).is_ok());
        assert_eq!(
            message(Value::array(vec![Value::Int(0); 10_001])),
            "taille maximale d'un tableau dépassée"
        );
        let grid = |n| vec![Value::Array(vec![Value::Int(0); n]); 100];
        assert_eq!(weight(&grid(99)), 10_000);
        assert!(Value::array(grid(99)).is_ok());
        assert!(Value::array(grid(100)).is_err());
    }

    #[test]
    fn strings_hold_10000_characters() {
        assert!(Value::string("a".repeat(10_000)).is_ok());
        assert!(Value::string("é".repeat(10_000)).is_ok());
        assert!(Value::string("😀".repeat(10_000)).is_ok());
        assert_eq!(
            message(Value::string("a".repeat(10_001))),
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
        assert_eq!(Identifier::new(" $nom ").unwrap().name(), "$nom");
        assert_eq!(Identifier::new("$x2").unwrap().name(), "$x2");
        assert!(Identifier::new(&format!("${}", "a".repeat(25))).is_ok());
        assert_eq!(
            message(Identifier::new(&format!("${}", "a".repeat(26)))),
            format!("${} produit un résultat inattendu", "a".repeat(26))
        );
        assert_eq!(
            message(Identifier::new("x")),
            "x n'est pas une variable : une variable commence par $ (écrire $x)"
        );
        assert_eq!(
            message(Identifier::new("$2")),
            "$2 n'est pas un nom de variable : une lettre doit suivre le $"
        );
        assert_eq!(
            message(Identifier::new("$")),
            "$ produit un résultat inattendu"
        );
    }
}
