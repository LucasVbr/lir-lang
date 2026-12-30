//! Labels, program lines, and where the program is when it runs.

use std::collections::BTreeMap;
use std::fmt;

use crate::ast::Instruction;
use crate::error::Error;
use crate::java;

pub const MIN_LABEL: u32 = 1;
pub const MAX_LABEL: u32 = 99999;

fn invalid_label() -> Error {
    Error::new("valeur invalide pour une étiquette")
}

/// A line number, from 1 to 99999.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(u32);

impl Label {
    pub fn parse(text: &str) -> Result<Label, Error> {
        java::parse_int(java::trim(text))
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| (MIN_LABEL..=MAX_LABEL).contains(n))
            .map(Label)
            .ok_or_else(invalid_label)
    }

    pub const MIN: Label = Label(MIN_LABEL);
    pub const MAX: Label = Label(MAX_LABEL);

    pub fn value(self) -> u32 {
        self.0
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The program: instructions sorted by label, and the state of its run.
///
/// As in the original, the run is a stack of labels whose top is where to
/// go on: the next line at or after it. `procedure` pushes, `retour` pops.
/// The stack outlives the run (until `lance`, `debut` or `charge` clears it),
/// so commands typed afterwards see what the run left on it.
#[derive(Debug, Default)]
pub struct Program {
    lines: BTreeMap<Label, Instruction>,
    stack: Vec<Label>,
    running: bool,
}

impl Program {
    /// Adds a line, or replaces the line with the same label.
    pub fn insert(&mut self, label: Label, instruction: Instruction) {
        self.lines.insert(label, instruction);
    }

    /// The listing of `liste`: the lines from `start` to `end`.
    ///
    /// Kept from the original: it fails when it gets to a line at 99999,
    /// since it cannot make the label after it.
    pub fn listing(&self, start: Label, end: Label) -> Result<String, Error> {
        let mut text = String::new();
        for (label, instruction) in self.lines.range(start..=end) {
            text += &format!("{label} {instruction}\n");
            if *label == Label::MAX {
                return Err(invalid_label());
            }
        }
        if text.is_empty() {
            text = "aucune ligne à afficher\n".to_owned();
        }
        Ok(text)
    }

    /// Deletes the lines from `start` to `end`.
    ///
    /// Kept from the original: when the line at 99999 is among them, it is
    /// deleted with the others, then the command fails.
    pub fn erase(&mut self, start: Label, end: Label) -> Result<(), Error> {
        if end < start {
            return Err(Error::new("erreur dans l'intervalle d'étiquettes"));
        }
        let labels: Vec<Label> = self.lines.range(start..=end).map(|(&l, _)| l).collect();
        for label in &labels {
            self.lines.remove(label);
        }
        if labels.last() == Some(&Label::MAX) {
            return Err(invalid_label());
        }
        Ok(())
    }

    /// The whole program, as `sauve` writes it: one `label instruction` line
    /// each, the line at 99999 included.
    pub fn source(&self) -> String {
        self.lines
            .iter()
            .map(|(label, instruction)| format!("{label} {instruction}\n"))
            .collect()
    }

    /// Forgets the lines and the state of the run.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.stack.clear();
    }

    /// Starts a run at the first line at or after `start`.
    pub fn start(&mut self, start: Label) {
        self.stack.clear();
        self.stack.push(start);
        self.running = true;
    }

    /// Goes on at `target`, which must hold a line: replaces the top of the
    /// stack, and runs again if the run had ended.
    pub fn jump(&mut self, target: Label) -> Result<(), Error> {
        if !self.lines.contains_key(&target) {
            return Err(Error::new(format!(
                "vaen impossible car l'étiquette {target} ne correspond à aucune instruction"
            )));
        }
        self.stack.pop();
        self.stack.push(target);
        self.running = true;
        Ok(())
    }

    /// `procedure`: pushes `target` above the label after the current line,
    /// so the run goes on at `target`, and comes back at `retour`. The
    /// target needs no line: the run goes on at the next one. Typed at the
    /// prompt, it only pushes.
    pub fn call(&mut self, target: Label) {
        self.stack.push(target);
    }

    /// `retour`: pops the top of the stack, so the run goes on below it. It
    /// fails, as in the original, when that leaves the stack empty.
    pub fn return_from_call(&mut self) -> Result<(), Error> {
        self.stack.pop();
        if self.stack.is_empty() {
            return Err(Error::new(
                "retour nécessite un appel de procédure au préalable",
            ));
        }
        Ok(())
    }

    /// Ends the run after the current instruction.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// The next instruction of the run, if any. Moves past it first, so that
    /// the instruction can change where the run goes on.
    ///
    /// Kept from the original: the line at label 99999 is never run, the run
    /// ends when it gets there.
    pub fn next_instruction(&mut self) -> Option<Instruction> {
        if !self.running {
            return None;
        }
        let at = self.stack.pop().expect("a running program has a place");
        match self.lines.range(at..).next() {
            Some((&label, instruction)) if label.0 < MAX_LABEL => {
                self.stack.push(Label(label.0 + 1));
                Some(instruction.clone())
            }
            _ => {
                self.running = false;
                None
            }
        }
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

    #[test]
    fn runs_lines_in_order_and_never_99999() {
        let mut program = Program::default();
        for label in [30, 10, 99999, 20] {
            program.insert(Label(label), Instruction::Stop);
        }
        program.start(Label(15));
        let mut ran = Vec::new();
        while program.next_instruction().is_some() {
            ran.push(program.stack.last().unwrap().0 - 1);
        }
        assert_eq!(ran, [20, 30]);
    }
}
