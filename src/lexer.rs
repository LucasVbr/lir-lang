//! Lexical analysis.
//!
//! A line is first cut into label, keyword and arguments, and the keyword
//! resolved, the way the original `Analyseur` does. The arguments are then cut
//! into tokens by [`tokenize`].

use std::ops::Range;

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
    Charge,
    Debut,
    Defs,
    Efface,
    Entre,
    Fin,
    Lance,
    Liste,
    Procedure,
    Retour,
    Sauve,
    Si,
    Stop,
    Vaen,
    Var,
}

impl Keyword {
    pub fn is_instruction(self) -> bool {
        match self {
            Keyword::Affiche
            | Keyword::Entre
            | Keyword::Procedure
            | Keyword::Retour
            | Keyword::Si
            | Keyword::Stop
            | Keyword::Vaen
            | Keyword::Var => true,
            Keyword::Charge
            | Keyword::Debut
            | Keyword::Defs
            | Keyword::Efface
            | Keyword::Fin
            | Keyword::Lance
            | Keyword::Liste
            | Keyword::Sauve => false,
        }
    }
}

/// Resolves a keyword typed at the prompt: a command or an instruction.
pub fn command_keyword(word: &str) -> Result<Keyword, Error> {
    let key = class_name_suffix(word)?;
    match key.as_str() {
        "affiche" => Ok(Keyword::Affiche),
        "charge" => Ok(Keyword::Charge),
        "debut" => Ok(Keyword::Debut),
        "defs" => Ok(Keyword::Defs),
        "efface" => Ok(Keyword::Efface),
        "entre" => Ok(Keyword::Entre),
        "fin" => Ok(Keyword::Fin),
        "lance" => Ok(Keyword::Lance),
        "liste" => Ok(Keyword::Liste),
        "procedure" => Ok(Keyword::Procedure),
        "retour" => Ok(Keyword::Retour),
        "sauve" => Ok(Keyword::Sauve),
        "si" => Ok(Keyword::Si),
        "stop" => Ok(Keyword::Stop),
        "vaen" => Ok(Keyword::Vaen),
        "var" => Ok(Keyword::Var),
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

/// A token of the arguments of a keyword.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    /// A string between double quotes, quotes included in its span.
    Str,
    /// Any other run of characters up to a blank, a quote or an operator: an
    /// integer, an identifier, or something invalid that the parser reports.
    /// A quote that is never closed starts a word running to the end.
    Word,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Colon,
}

/// A token and where it is in the source, in bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned {
    pub token: Token,
    pub span: Range<usize>,
}

/// Cuts arguments into tokens. It never fails: what cannot be a valid operand
/// becomes a [`Token::Word`], and the parser reports it with the original's
/// message.
pub fn tokenize(source: &str) -> Vec<Spanned> {
    let mut tokens = Vec::new();
    let mut chars = source.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        if is_blank(c) {
            continue;
        }
        let mut end = start + c.len_utf8();
        let token = match c {
            '"' => match source[end..].find('"') {
                Some(close) => {
                    end += close + 1;
                    Token::Str
                }
                None => {
                    end = source.len();
                    Token::Word
                }
            },
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '%' => Token::Percent,
            '=' => Token::Eq,
            ':' => Token::Colon,
            '<' | '>' => {
                let token = match (c, source[end..].chars().next()) {
                    ('<', Some('=')) => Token::Le,
                    ('<', Some('>')) => Token::Ne,
                    ('>', Some('=')) => Token::Ge,
                    ('<', _) => Token::Lt,
                    _ => Token::Gt,
                };
                if matches!(token, Token::Le | Token::Ne | Token::Ge) {
                    end += 1;
                }
                token
            }
            _ => {
                while let Some(&(i, c)) = chars.peek() {
                    if is_blank(c) || is_separator(c) {
                        break;
                    }
                    end = i + c.len_utf8();
                    chars.next();
                }
                Token::Word
            }
        };
        while chars.peek().is_some_and(|&(i, _)| i < end) {
            chars.next();
        }
        tokens.push(Spanned {
            token,
            span: start..end,
        });
    }
    tokens
}

fn is_blank(c: char) -> bool {
    c <= ' ' || java::is_whitespace(c)
}

fn is_separator(c: char) -> bool {
    matches!(c, '"' | '+' | '-' | '*' | '/' | '%' | '=' | ':' | '<' | '>')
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
        assert_eq!(instruction_keyword("var"), Ok(Keyword::Var));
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

    fn tokens(source: &str) -> Vec<(Token, &str)> {
        tokenize(source)
            .into_iter()
            .map(|t| (t.token, &source[t.span]))
            .collect()
    }

    #[test]
    fn tokenizes_expressions() {
        use Token::*;
        assert_eq!(
            tokens("x+-5"),
            [(Word, "x"), (Plus, "+"), (Minus, "-"), (Word, "5")]
        );
        assert_eq!(
            tokens(" \"a + b = c\" + $é2"),
            [(Str, "\"a + b = c\""), (Plus, "+"), (Word, "$é2")]
        );
        assert_eq!(tokens("a😀 2x"), [(Word, "a😀"), (Word, "2x")]);
        assert_eq!(
            tokens("<> < >= <="),
            [(Ne, "<>"), (Lt, "<"), (Ge, ">="), (Le, "<=")]
        );
        assert_eq!(
            tokens("\"a\"b\""),
            [(Str, "\"a\""), (Word, "b"), (Word, "\"")]
        );
        assert_eq!(tokens("10:20"), [(Word, "10"), (Colon, ":"), (Word, "20")]);
    }
}
