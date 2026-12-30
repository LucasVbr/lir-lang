//! The bits of `java.lang.String`, `Character` and `Integer` semantics the
//! original interpreter relies on.
//!
//! Unlike the original, which works on UTF-16 `char`s, this works on
//! characters (code points): lengths count characters, and a character outside
//! the BMP is classified as a whole.

use std::cmp::Ordering;

use crate::unicode_tables::{DIGIT_ZEROS, LETTERS, WHITESPACE};

fn in_ranges(ranges: &[(u32, u32)], c: char) -> bool {
    let unit = u32::from(c);
    ranges
        .binary_search_by(|&(start, end)| {
            if end < unit {
                Ordering::Less
            } else if start > unit {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

/// `Character.isLetter(int)`.
pub fn is_letter(c: char) -> bool {
    in_ranges(LETTERS, c)
}

/// `Character.digit(int, 10)`, as `Some(value)` when it is not -1.
pub fn digit(c: char) -> Option<u32> {
    let unit = u32::from(c);
    let index = DIGIT_ZEROS.partition_point(|&zero| zero <= unit);
    let zero = DIGIT_ZEROS[..index].last()?;
    let value = unit - zero;
    (value < 10).then_some(value)
}

/// `Character.isDigit(int)`.
pub fn is_digit(c: char) -> bool {
    digit(c).is_some()
}

/// `Character.isLetterOrDigit(int)`.
pub fn is_letter_or_digit(c: char) -> bool {
    is_letter(c) || is_digit(c)
}

/// `Character.isWhitespace(int)`.
pub fn is_whitespace(c: char) -> bool {
    in_ranges(WHITESPACE, c)
}

/// `String.trim()`: strips every character up to U+0020 from both ends.
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `String.isBlank()`.
pub fn is_blank(s: &str) -> bool {
    s.chars().all(is_whitespace)
}

/// The length in characters, where the original counts UTF-16 code units.
pub fn len(s: &str) -> usize {
    s.chars().count()
}

/// `Integer.parseInt(String)`, as `None` where Java throws
/// `NumberFormatException`. Like Java, it takes an optional sign and any
/// Unicode decimal digits, and rejects values outside `i32`.
pub fn parse_int(s: &str) -> Option<i32> {
    let mut chars = s.chars().peekable();
    let first = *chars.peek()?;
    let mut negative = false;
    let mut limit = -i32::MAX;
    if first < '0' {
        match first {
            '-' => {
                negative = true;
                limit = i32::MIN;
            }
            '+' => {}
            _ => return None,
        }
        chars.next();
        chars.peek()?;
    }
    // Accumulates negatively, as Java does, so that i32::MIN fits.
    let multiple_min = limit / 10;
    let mut result: i32 = 0;
    for c in chars {
        let d = i32::try_from(digit(c)?).ok()?;
        if result < multiple_min {
            return None;
        }
        result *= 10;
        if result < limit + d {
            return None;
        }
        result -= d;
    }
    Some(if negative { result } else { -result })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_follows_java() {
        assert_eq!(parse_int("42"), Some(42));
        assert_eq!(parse_int("+42"), Some(42));
        assert_eq!(parse_int("-0042"), Some(-42));
        assert_eq!(parse_int("2147483647"), Some(i32::MAX));
        assert_eq!(parse_int("-2147483648"), Some(i32::MIN));
        assert_eq!(parse_int("2147483648"), None);
        assert_eq!(parse_int("-2147483649"), None);
        assert_eq!(parse_int("\u{661}\u{660}"), Some(10)); // Arabic-Indic "10"
        assert_eq!(parse_int("\u{1D7CF}"), Some(1)); // mathematical bold one
        for bad in ["", "+", "-", " 1", "1 ", "1_000", "0x10", "--1"] {
            assert_eq!(parse_int(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn character_classes_follow_java() {
        assert!(is_letter('é') && is_letter('ſ') && !is_letter('_') && !is_letter('1'));
        assert!(is_letter('\u{1D400}') && !is_letter('😀'));
        assert!(is_digit('7') && is_digit('\u{966}') && !is_digit('a'));
        assert!(is_whitespace(' ') && is_whitespace('\u{2003}'));
        assert!(!is_whitespace('\u{a0}') && !is_whitespace('\u{200b}'));
    }

    #[test]
    fn trim_and_blank_follow_java() {
        assert_eq!(trim("\u{1} a \t"), "a");
        assert_eq!(trim("\u{2003}a"), "\u{2003}a");
        assert!(is_blank("") && is_blank(" \u{2003}\t"));
        assert!(!is_blank("\u{a0}"));
    }

    #[test]
    fn lengths_are_in_characters() {
        assert_eq!(len("é😀"), 2);
    }
}
