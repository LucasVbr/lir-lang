//! Labels and program lines.

use std::collections::BTreeMap;

use crate::ast::Instruction;
use crate::error::Error;
use crate::java;

pub const MIN_LABEL: u32 = 1;
pub const MAX_LABEL: u32 = 99999;

/// A line number, from 1 to 99999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(u32);

impl Label {
    pub fn parse(text: &str) -> Result<Label, Error> {
        java::parse_int(java::trim(text))
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (MIN_LABEL..=MAX_LABEL).contains(n))
            .map(Label)
            .ok_or_else(|| Error::new("valeur invalide pour une étiquette"))
    }

    pub fn value(self) -> u32 {
        self.0
    }
}

/// The program being edited: instructions sorted by label.
#[derive(Debug, Default)]
pub struct Program {
    lines: BTreeMap<Label, Instruction>,
}

impl Program {
    /// Adds a line, or replaces the line with the same label.
    pub fn insert(&mut self, label: Label, instruction: Instruction) {
        self.lines.insert(label, instruction);
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(Label::parse(" 10 ").map(Label::value), Ok(10));
        assert_eq!(Label::parse("+99999").map(Label::value), Ok(99999));
        assert_eq!(Label::parse("\u{661}\u{660}").map(Label::value), Ok(10));
        for bad in ["0", "100000", "-1", "1x", "", "4294967297"] {
            assert_eq!(
                Label::parse(bad),
                Err(Error::new("valeur invalide pour une étiquette")),
                "{bad:?}"
            );
        }
    }
}
