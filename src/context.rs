//! The variables of a session.

use std::collections::BTreeMap;

use crate::value::{Identifier, Value};

/// The variables, sorted by name. Names hold only `$`, letters and digits of
/// the BMP, for which byte order is the UTF-16 order the original sorts by.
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
}
