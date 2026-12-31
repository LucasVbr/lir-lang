//! Labels, program lines, and where the program is when it runs.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use crate::ast::Instruction;
use crate::error::Error;
use crate::java;
use crate::value::MAX_IDENTIFIER_LENGTH;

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

/// The name of a line, as in `20 boucle: affiche $i`: a letter, then
/// letters or digits, at most 25 characters, and never `vaen`, where `si`
/// cuts its condition.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Name(String);

impl Name {
    pub fn parse(text: &str) -> Result<Name, Error> {
        let name = java::trim(text);
        let valid = name.chars().next().is_some_and(java::is_letter)
            && name.chars().all(java::is_letter_or_digit)
            && java::len(name) <= MAX_IDENTIFIER_LENGTH
            && name != "vaen";
        if valid {
            Ok(Name(name.to_owned()))
        } else {
            Err(invalid_label())
        }
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where `vaen`, `si`, `procedure`, `lance`, `liste` and `efface` point: a
/// line number, or the name of a line, looked up when it is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Line(Label),
    Name(Name),
}

impl Target {
    /// A line number if the text is one, otherwise a name.
    pub fn parse(text: &str) -> Result<Target, Error> {
        Label::parse(text)
            .map(Target::Line)
            .or_else(|_| Name::parse(text).map(Target::Name))
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::Line(label) => write!(f, "{label}"),
            Target::Name(name) => write!(f, "{name}"),
        }
    }
}

/// A line of the program, without its label.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub name: Option<Name>,
    pub instruction: Instruction,
    /// `#` and the text after it, as typed, trailing blanks removed.
    pub comment: Option<String>,
}

impl Line {
    /// The line as `liste` and `sauve` write it: `20 boucle: affiche $i # x`.
    pub fn text(&self, label: Label) -> String {
        let mut text = label.to_string();
        if let Some(name) = &self.name {
            text += &format!(" {name}:");
        }
        let instruction = self.instruction.to_string();
        if !instruction.is_empty() {
            text += &format!(" {instruction}");
        }
        if let Some(comment) = &self.comment {
            text += &format!(" {comment}");
        }
        text + "\n"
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
    lines: BTreeMap<Label, Line>,
    /// The label of each named line.
    names: HashMap<Name, Label>,
    stack: Vec<Label>,
    running: bool,
}

impl Program {
    /// Adds a line, or replaces the line with the same label, name
    /// included. A name another line had moves to this one.
    pub fn insert(&mut self, label: Label, line: Line) {
        if let Some(old) = self.lines.get(&label).and_then(|line| line.name.clone()) {
            self.names.remove(&old);
        }
        if let Some(name) = &line.name {
            if let Some(other) = self.names.insert(name.clone(), label) {
                if let Some(other) = self.lines.get_mut(&other) {
                    other.name = None;
                }
            }
        }
        self.lines.insert(label, line);
    }

    /// The label a target points to. A name no line has is an error, which
    /// starts with `word`, the instruction or command that used it. A
    /// number is kept as it is, whether a line has it or not.
    pub fn resolve(&self, target: &Target, word: &str) -> Result<Label, Error> {
        match target {
            Target::Line(label) => Ok(*label),
            Target::Name(name) => self.names.get(name).copied().ok_or_else(|| {
                Error::new(format!(
                    "{word} impossible car l'étiquette {name} ne correspond à aucune instruction"
                ))
            }),
        }
    }

    /// The listing of `liste`: the lines from `start` to `end`.
    ///
    /// Kept from the original: it fails when it gets to a line at 99999,
    /// since it cannot make the label after it.
    pub fn listing(&self, start: Label, end: Label) -> Result<String, Error> {
        let mut text = String::new();
        for (label, line) in self.lines.range(start..=end) {
            text += &line.text(*label);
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
            if let Some(name) = self.lines.remove(label).and_then(|line| line.name) {
                self.names.remove(&name);
            }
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
            .map(|(label, line)| line.text(*label))
            .collect()
    }

    /// Forgets the lines and the state of the run.
    pub fn clear(&mut self) {
        self.lines.clear();
        self.names.clear();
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
            Some((&label, line)) if label.0 < MAX_LABEL => {
                self.stack.push(Label(label.0 + 1));
                Some(line.instruction.clone())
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
    fn names() {
        for good in ["boucle", "Fin2", "debut", "fin", "été"] {
            assert_eq!(
                Name::parse(good).map(|n| n.to_string()),
                Ok(good.to_owned())
            );
        }
        let long = "a".repeat(26);
        for bad in ["vaen", "2x", "$x", "a-b", "", long.as_str()] {
            assert_eq!(
                Name::parse(bad),
                Err(Error::new("valeur invalide pour une étiquette")),
                "{bad:?}"
            );
        }
        assert!(Name::parse(&"a".repeat(25)).is_ok());
        assert_eq!(Target::parse("20"), Ok(Target::Line(Label(20))));
        assert_eq!(
            Target::parse("boucle"),
            Ok(Target::Name(Name::parse("boucle").unwrap()))
        );
        assert_eq!(Target::parse("boucle").unwrap().to_string(), "boucle");
        assert_eq!(Target::parse(" 20 ").unwrap().to_string(), "20");
    }

    #[test]
    fn runs_lines_in_order_and_never_99999() {
        let mut program = Program::default();
        for label in [30, 10, 99999, 20] {
            let line = Line {
                name: None,
                instruction: Instruction::Stop,
                comment: None,
            };
            program.insert(Label(label), line);
        }
        program.start(Label(15));
        let mut ran = Vec::new();
        while program.next_instruction().is_some() {
            ran.push(program.stack.last().unwrap().0 - 1);
        }
        assert_eq!(ran, [20, 30]);
    }
}
