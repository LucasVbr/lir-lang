//! The variables of a session.

use std::collections::BTreeMap;

use crate::value::{Identifier, Value};

/// The variables, sorted by name in code point order. The original sorts in
/// UTF-16 order, which differs only for letters outside the BMP.
#[derive(Debug, Default)]
pub struct Context {
    variables: BTreeMap<String, Value>,
}

impl Context {
    /// The value of a variable; 0 or "" when it is not defined.
    pub fn get(&self, id: &Identifier) -> Value {
        match self.variables.get(id.name()) {
            Some(value) => value.clone(),
            None if id.is_string() => Value::Str(String::new()),
            None => Value::Int(0),
        }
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
            .map(|(name, value)| format!("{name} = {}\n", value.literal()))
            .collect()
    }
}
