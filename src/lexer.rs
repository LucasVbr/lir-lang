//! Lexical analysis of a whole line, with logos.
//!
//! The patterns only cut the line: a string, an operator, or a word, which
//! is any run of characters up to a blank, a quote or an operator. A word is
//! then classified with Java's character tables (`java.rs`), so that digits
//! and letters are exactly those of `Character.isDigit` and
//! `Character.isLetter`.

use std::ops::Range;

use logos::Logos;

use crate::java;
use crate::value;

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

/// A token of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token<'a> {
    /// A run of decimal digits, without a sign.
    Int(&'a str),
    /// ASCII digits, a point, then ASCII digits, without a sign.
    Float(&'a str),
    /// A string literal, without its quotes.
    Str(String),
    /// A letter, then letters or digits. Keywords are identifiers too.
    Ident(&'a str),
    /// `$`, a letter, then letters or digits, `$` included.
    StrIdent(&'a str),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    /// `@`, which puts two arrays end to end.
    At,
    LBrace,
    RBrace,
    /// `.`, before the name of a field.
    Dot,
    Eq,
    Ne,
    /// `==`, the same comparison as `=`.
    EqEq,
    /// `!=`, the same comparison as `<>`.
    BangEq,
    Lt,
    Le,
    Gt,
    Ge,
    Colon,
    /// `#` and the rest of the line, outside a string.
    Comment(&'a str),
    /// Anything else up to a blank: `2x`, `"abc`.
    Error(&'a str),
}

/// How logos cuts the line. Blanks are what Java's `trim` strips (up to
/// U+0020) and `Character.isWhitespace`.
#[derive(Logos, Debug, Clone, Copy, PartialEq, Eq)]
#[logos(skip r"[\x00-\x20\u{1680}\u{2000}-\u{2006}\u{2008}-\u{200A}\u{2028}\u{2029}\u{205F}\u{3000}]+")]
enum Raw {
    /// A backslash takes the character after it, so `\"` does not close.
    #[regex(r#""([^"\\]|\\.)*""#)]
    Str,
    /// A quote that is never closed takes the rest of the line.
    #[regex(r#""([^"\\]|\\.)*\\?"#)]
    Unclosed,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("[")]
    LBracket,
    #[token("]")]
    RBracket,
    #[token(",")]
    Comma,
    #[token("@")]
    At,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token("=")]
    Eq,
    #[token("<>")]
    Ne,
    #[token("==")]
    EqEq,
    #[token("!=")]
    BangEq,
    #[token("<")]
    Lt,
    #[token("<=")]
    Le,
    #[token(">")]
    Gt,
    #[token(">=")]
    Ge,
    #[token(":")]
    Colon,
    /// It takes the rest of the line, on purpose.
    #[regex(r"#[^\n]*", allow_greedy = true)]
    Comment,
    #[regex(r#"[^\x00-\x20\u{1680}\u{2000}-\u{2006}\u{2008}-\u{200A}\u{2028}\u{2029}\u{205F}\u{3000}"+\-*/%()\[\],@=<>:!#{}]+"#)]
    Word,
}

/// Cuts a line into tokens, each with its place in the line, in bytes.
pub fn lex(line: &str) -> Vec<(Token<'_>, Range<usize>)> {
    let mut lexer = Raw::lexer(line);
    let mut tokens = Vec::new();
    while let Some(raw) = lexer.next() {
        let text = lexer.slice();
        let token = match raw {
            Ok(Raw::Str) => Token::Str(unescape(&text[1..text.len() - 1])),
            Ok(Raw::Unclosed) | Err(()) => Token::Error(text),
            Ok(Raw::Plus) => Token::Plus,
            Ok(Raw::Minus) => Token::Minus,
            Ok(Raw::Star) => Token::Star,
            Ok(Raw::Slash) => Token::Slash,
            Ok(Raw::Percent) => Token::Percent,
            Ok(Raw::LParen) => Token::LParen,
            Ok(Raw::RParen) => Token::RParen,
            Ok(Raw::LBracket) => Token::LBracket,
            Ok(Raw::RBracket) => Token::RBracket,
            Ok(Raw::Comma) => Token::Comma,
            Ok(Raw::At) => Token::At,
            Ok(Raw::LBrace) => Token::LBrace,
            Ok(Raw::RBrace) => Token::RBrace,
            Ok(Raw::Eq) => Token::Eq,
            Ok(Raw::Ne) => Token::Ne,
            Ok(Raw::EqEq) => Token::EqEq,
            Ok(Raw::BangEq) => Token::BangEq,
            Ok(Raw::Lt) => Token::Lt,
            Ok(Raw::Le) => Token::Le,
            Ok(Raw::Gt) => Token::Gt,
            Ok(Raw::Ge) => Token::Ge,
            Ok(Raw::Colon) => Token::Colon,
            Ok(Raw::Comment) => Token::Comment(text),
            Ok(Raw::Word) if has_fields(text) => {
                push_fields(&mut tokens, text, lexer.span().start);
                continue;
            }
            Ok(Raw::Word) => word(text),
        };
        tokens.push((token, lexer.span()));
    }
    tokens
}

/// Whether a word reaches fields, as `$e.nom` or `.nom` after `]` or `)`:
/// it starts with a variable or with a dot then a letter. Other words with
/// a point, as `3.5`, stay whole.
fn has_fields(text: &str) -> bool {
    let mut chars = text.chars();
    match chars.next() {
        Some('$') => chars.next().is_some_and(java::is_letter) && text.contains('.'),
        Some('.') => chars.next().is_some_and(java::is_letter),
        _ => false,
    }
}

/// Cuts a word at each dot, each dot a token of its own.
fn push_fields<'a>(tokens: &mut Vec<(Token<'a>, Range<usize>)>, text: &'a str, start: usize) {
    let mut at = 0;
    for (i, part) in text.split('.').enumerate() {
        if i > 0 {
            tokens.push((Token::Dot, start + at - 1..start + at));
        }
        if !part.is_empty() {
            tokens.push((word(part), start + at..start + at + part.len()));
        }
        at += part.len() + 1;
    }
}

/// The text of a string literal: `\n` is a line break, `\"` a quote and
/// `\\` a backslash. Any other backslash is kept as it is, so that
/// `"C:\dossier"` still reads as written.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some('n')) => {
                out.push('\n');
                chars.next();
            }
            ('\\', Some(&next @ ('"' | '\\'))) => {
                out.push(next);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// Classifies a word with Java's character tables.
fn word(text: &str) -> Token<'_> {
    let letters = |rest: &str| {
        let mut chars = rest.chars();
        chars.next().is_some_and(java::is_letter) && chars.all(java::is_letter_or_digit)
    };
    if text.chars().all(java::is_digit) {
        Token::Int(text)
    } else if value::is_decimal(text) {
        Token::Float(text)
    } else if text.strip_prefix('$').is_some_and(letters) {
        Token::StrIdent(text)
    } else if letters(text) {
        Token::Ident(text)
    } else {
        Token::Error(text)
    }
}

/// The keyword a word spells, in lower case.
pub fn keyword(word: &str) -> Option<Keyword> {
    Some(match word {
        "affiche" => Keyword::Affiche,
        "charge" => Keyword::Charge,
        "debut" => Keyword::Debut,
        "defs" => Keyword::Defs,
        "efface" => Keyword::Efface,
        "entre" => Keyword::Entre,
        "fin" => Keyword::Fin,
        "lance" => Keyword::Lance,
        "liste" => Keyword::Liste,
        "procedure" => Keyword::Procedure,
        "retour" => Keyword::Retour,
        "sauve" => Keyword::Sauve,
        "si" => Keyword::Si,
        "stop" => Keyword::Stop,
        "vaen" => Keyword::Vaen,
        "var" => Keyword::Var,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str) -> Vec<Token<'_>> {
        lex(line).into_iter().map(|(token, _)| token).collect()
    }

    #[test]
    fn lexes_decimals() {
        use Token::*;
        assert_eq!(kinds("3.5 -0.25"), [Float("3.5"), Minus, Float("0.25")]);
        assert_eq!(kinds("1.5.3"), [Error("1.5.3")]);
        assert_eq!(kinds("3.5x"), [Error("3.5x")]);
        assert_eq!(kinds("3,5"), [Int("3"), Comma, Int("5")]);
        assert_eq!(kinds(".5"), [Error(".5")]);
    }

    #[test]
    fn lexes_expressions() {
        use Token::*;
        assert_eq!(
            kinds("x+-5*(y)"),
            [
                Ident("x"),
                Plus,
                Minus,
                Int("5"),
                Star,
                LParen,
                Ident("y"),
                RParen
            ]
        );
    }

    #[test]
    fn lexes_strings_and_variables() {
        use Token::*;
        assert_eq!(
            kinds(r#" "a + b = c" + $é2"#),
            [Str("a + b = c".into()), Plus, StrIdent("$é2")]
        );
    }

    #[test]
    fn unescapes_strings() {
        use Token::*;
        assert_eq!(kinds(r#""a\nb""#), [Str("a\nb".into())]);
        assert_eq!(kinds(r#""il dit \"oui\"""#), [Str("il dit \"oui\"".into())]);
        assert_eq!(kinds(r#""C:\dossier""#), [Str("C:\\dossier".into())]);
        assert_eq!(kinds(r#""a\\b""#), [Str("a\\b".into())]);
        assert_eq!(kinds(r#""a\"#), [Error(r#""a\"#)]);
    }

    #[test]
    fn printed_strings_read_back_the_same() {
        use crate::value::Value;
        for text in [
            "", "a\nb", "\\", "\\n", "\\\"", "C:\\x", "a\"b\"", "\\\\", "fin\\",
        ] {
            let literal = Value::Str(text.into()).literal();
            assert_eq!(kinds(&literal), [Token::Str(text.into())], "{literal}");
        }
    }

    #[test]
    fn lexes_unicode_digits_and_letters() {
        use Token::*;
        assert_eq!(kinds("١٢ Accentué"), [Int("١٢"), Ident("Accentué")]);
    }

    #[test]
    fn lexes_relations() {
        use Token::*;
        assert_eq!(kinds("<> < >= <= = >"), [Ne, Lt, Ge, Le, Eq, Gt]);
    }

    #[test]
    fn malformed_words_are_errors() {
        use Token::*;
        assert_eq!(kinds("2x"), [Error("2x")]);
        assert_eq!(kinds("\"abc"), [Error("\"abc")]);
    }

    #[test]
    fn blanks_separate() {
        use Token::*;
        assert_eq!(
            kinds("10\taffiche  5"),
            [Int("10"), Ident("affiche"), Int("5")]
        );
    }

    #[test]
    fn keywords() {
        assert_eq!(keyword("affiche"), Some(Keyword::Affiche));
        assert_eq!(keyword("Affiche"), None);
        assert_eq!(keyword("ſi"), None);
    }

    #[test]
    fn spans_locate_tokens() {
        let line = "charge  a b.lir";
        let tokens = lex(line);
        assert_eq!(&line[tokens[0].1.clone()], "charge");
        assert_eq!(tokens[1].1.start, 8);
    }

    #[test]
    fn lexes_braces_and_fields() {
        use Token::*;
        assert_eq!(
            kinds("{a: 1}"),
            [LBrace, Ident("a"), Colon, Int("1"), RBrace]
        );
        assert_eq!(kinds("$e.nom"), [StrIdent("$e"), Dot, Ident("nom")]);
        assert_eq!(
            kinds("$c[0].notes[1]"),
            [
                StrIdent("$c"),
                LBracket,
                Int("0"),
                RBracket,
                Dot,
                Ident("notes"),
                LBracket,
                Int("1"),
                RBracket
            ]
        );
        assert_eq!(
            kinds("$e.a.b"),
            [StrIdent("$e"), Dot, Ident("a"), Dot, Ident("b")]
        );
        assert_eq!(kinds("$e.2"), [StrIdent("$e"), Dot, Int("2")]);
        assert_eq!(kinds("$e."), [StrIdent("$e"), Dot]);
        assert_eq!(kinds("3.5"), [Float("3.5")]);
        assert_eq!(kinds("3."), [Error("3.")]);
        assert_eq!(kinds(".5"), [Error(".5")]);
        assert_eq!(kinds("3.5.1"), [Error("3.5.1")]);
        assert_eq!(kinds(r#""a.b""#), [Str("a.b".into())]);
    }

    #[test]
    fn lexes_comments() {
        use Token::*;
        assert_eq!(
            kinds("affiche 1 # un"),
            [Ident("affiche"), Int("1"), Comment("# un")]
        );
        assert_eq!(
            kinds(r##"affiche "#1" # deux"##),
            [Ident("affiche"), Str("#1".into()), Comment("# deux")]
        );
    }

    #[test]
    fn lexes_double_equals_and_bang_equals() {
        use Token::*;
        assert_eq!(
            kinds("$a==$b!=3"),
            [StrIdent("$a"), EqEq, StrIdent("$b"), BangEq, Int("3")]
        );
        assert_eq!(kinds(r#""a != b""#), [Str("a != b".into())]);
    }

    #[test]
    fn lexes_brackets_and_commas() {
        use Token::*;
        assert_eq!(
            kinds("$t[0]"),
            [StrIdent("$t"), LBracket, Int("0"), RBracket]
        );
        assert_eq!(
            kinds("[1,2]"),
            [LBracket, Int("1"), Comma, Int("2"), RBracket]
        );
        assert_eq!(kinds(r#""a, [b]""#), [Str("a, [b]".into())]);
        assert_eq!(
            kinds("$t@[1]"),
            [StrIdent("$t"), At, LBracket, Int("1"), RBracket]
        );
    }
}
