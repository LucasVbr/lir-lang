//! Splits an input line into label, keyword and arguments, and resolves the
//! keyword, the way the original `Analyseur` does.

use crate::error::Error;
use crate::java;

/// A line of input, cut up as the original does it.
#[derive(Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// The text before the first space, when the line starts with a digit.
    pub label: Option<&'a str>,
    pub keyword: &'a str,
    /// What follows the keyword, trimmed.
    pub arguments: &'a str,
}

/// Cuts a line typed at the prompt. Only single spaces separate the parts:
/// `10  affiche` has an empty keyword, and a tab does not separate anything.
pub fn split_line(line: &str) -> Line<'_> {
    let mut rest = java::trim(line);
    let mut label = None;
    if rest.chars().next().is_some_and(java::is_digit) {
        let (head, tail) = split_at_space(rest);
        label = Some(head);
        rest = tail;
    }
    let (keyword, arguments) = split_at_space(rest);
    Line {
        label,
        keyword,
        arguments: java::trim(arguments),
    }
}

/// `s.split(" ", 2)`, with an empty second part when there is no space.
pub fn split_at_space(s: &str) -> (&str, &str) {
    s.split_once(' ').unwrap_or((s, ""))
}

/// The keywords of the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Affiche,
    Fin,
}

impl Keyword {
    pub fn is_instruction(self) -> bool {
        match self {
            Keyword::Affiche => true,
            Keyword::Fin => false,
        }
    }
}

/// Resolves a keyword typed at the prompt: a command or an instruction.
pub fn command_keyword(word: &str) -> Result<Keyword, Error> {
    let key = class_name_suffix(word)?;
    match key.as_str() {
        "affiche" => Ok(Keyword::Affiche),
        "fin" => Ok(Keyword::Fin),
        _ => Err(unknown()),
    }
}

/// Resolves the keyword of a program line, which must be an instruction.
pub fn instruction_keyword(word: &str) -> Result<Keyword, Error> {
    match command_keyword(word)? {
        keyword if keyword.is_instruction() => Ok(keyword),
        _ => Err(unknown()),
    }
}

fn unknown() -> Error {
    Error::new("mot clé inconnu")
}

/// The original finds the class `Commande<Word>` or `Instruction<Word>` by
/// reflection, after checking that the word is in lower case and putting its
/// first character in upper case. The only lower-case character whose upper
/// case starts a keyword's class name other than its own letter is `ſ` (long
/// s), so `ſi` works as `si`. This returns the keyword the class name spells.
fn class_name_suffix(word: &str) -> Result<String, Error> {
    if java::is_blank(word) {
        return Err(Error::new("ligne vide"));
    }
    Ok(match word.strip_prefix('ſ') {
        Some(rest) => format!("s{rest}"),
        None => word.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(
        label: Option<&'static str>,
        keyword: &'static str,
        arguments: &'static str,
    ) -> Line<'static> {
        Line {
            label,
            keyword,
            arguments,
        }
    }

    #[test]
    fn splits_like_the_original() {
        assert_eq!(split_line("  affiche  5 "), line(None, "affiche", "5"));
        assert_eq!(split_line("affiche"), line(None, "affiche", ""));
        assert_eq!(split_line("10 affiche 5"), line(Some("10"), "affiche", "5"));
        assert_eq!(split_line("10  affiche"), line(Some("10"), "", "affiche"));
        assert_eq!(split_line("10"), line(Some("10"), "", ""));
        assert_eq!(split_line("1x affiche"), line(Some("1x"), "affiche", ""));
        assert_eq!(split_line("affiche\t5"), line(None, "affiche\t5", ""));
        assert_eq!(
            split_line("\u{661} affiche"),
            line(Some("\u{661}"), "affiche", "")
        );
    }

    #[test]
    fn resolves_keywords_like_the_original() {
        assert_eq!(command_keyword("affiche"), Ok(Keyword::Affiche));
        assert_eq!(command_keyword("fin"), Ok(Keyword::Fin));
        assert_eq!(instruction_keyword("affiche"), Ok(Keyword::Affiche));
        assert_eq!(
            instruction_keyword("fin"),
            Err(Error::new("mot clé inconnu"))
        );
        assert_eq!(instruction_keyword(""), Err(Error::new("ligne vide")));
        assert_eq!(
            command_keyword("Affiche"),
            Err(Error::new("mot clé inconnu"))
        );
        assert_eq!(command_keyword(""), Err(Error::new("ligne vide")));
        assert_eq!(command_keyword("\u{2003}"), Err(Error::new("ligne vide")));
    }
}
