//! The variables of a session.

use std::collections::BTreeMap;

use crate::error::Error;
use crate::value::{Identifier, Value};

/// The variables, sorted by name in code point order. The original sorts in
/// UTF-16 order, which differs only for letters outside the BMP.
#[derive(Debug, Default)]
pub struct Context {
    variables: BTreeMap<String, Value>,
}

impl Context {
    /// The value of a variable, which must have been set.
    pub fn get(&self, id: &Identifier) -> Result<Value, Error> {
        self.lookup(id).cloned()
    }

    /// The value of a variable, without copying it.
    pub fn lookup(&self, id: &Identifier) -> Result<&Value, Error> {
        self.variables.get(id.name()).ok_or_else(|| undefined(id))
    }

    /// The value of a variable, to change it in place.
    pub fn lookup_mut(&mut self, id: &Identifier) -> Result<&mut Value, Error> {
        self.variables
            .get_mut(id.name())
            .ok_or_else(|| undefined(id))
    }

    pub fn set(&mut self, id: &Identifier, value: Value) {
        self.variables.insert(id.name().to_owned(), value);
    }

    pub fn clear(&mut self) {
        self.variables.clear();
    }

    /// The listing of `defs`: one `name = value` line per variable.
    pub fn listing(&self) -> String {
        if self.variables.is_empty() {
            return "aucune variable n'est définie\n".to_owned();
        }
        self.variables
            .iter()
            .map(|(name, value)| format!("{name} = {}\n", shown(value)))
            .collect()
    }
}

fn undefined(id: &Identifier) -> Error {
    Error::new(format!("la variable {id} n'est pas définie"))
}

/// A value as `defs` shows it: strings between quotes, as they are, but a
/// line break written `\n`.
fn shown(value: &Value) -> String {
    match value {
        Value::Int(n) => n.to_string(),
        Value::Bool(_) | Value::Float(_) | Value::Array(_) | Value::Object(_) => value.literal(),
        Value::Str(s) => format!("\"{}\"", s.replace('\n', "\\n")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_shows_decimals() {
        let mut context = Context::default();
        context.set(&Identifier::new("$x").unwrap(), Value::Float(2.5));
        assert_eq!(context.listing(), "$x = 2.5\n");
    }

    #[test]
    fn listing_shows_arrays() {
        let mut context = Context::default();
        let t = Value::Array(vec![Value::Int(1), Value::Str("a".into())]);
        context.set(&Identifier::new("$t").unwrap(), t);
        assert_eq!(context.listing(), "$t = [1, \"a\"]\n");
    }

    #[test]
    fn listing_shows_objects() {
        let mut context = Context::default();
        let e = Value::Object(vec![("a".into(), Value::Int(1))]);
        context.set(&Identifier::new("$e").unwrap(), e);
        assert_eq!(context.listing(), "$e = {a: 1}\n");
    }

    #[test]
    fn listing_shows_booleans() {
        let mut context = Context::default();
        context.set(&Identifier::new("$m").unwrap(), Value::Bool(true));
        assert_eq!(context.listing(), "$m = vrai\n");
    }

    /// As in LIR 1, `defs` shows strings as they are, quotes and backslashes
    /// included; only a line break, which no LIR 1 value can hold, is
    /// written `\n`, to keep one variable per line.
    #[test]
    fn listing_shows_strings_as_they_are() {
        let mut context = Context::default();
        context.set(
            &Identifier::new("$s").unwrap(),
            Value::Str("\"a\" \\ b\nc".into()),
        );
        context.set(&Identifier::new("$x").unwrap(), Value::Int(-3));
        assert_eq!(context.listing(), "$s = \"\"a\" \\ b\\nc\"\n$x = -3\n");
    }

    #[test]
    fn reading_an_unset_variable_is_an_error() {
        let context = Context::default();
        assert_eq!(
            context.get(&Identifier::new("$inconnu").unwrap()),
            Err(Error::new("la variable $inconnu n'est pas définie"))
        );
    }
}
