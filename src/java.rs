//! The bits of `java.lang.String`, `Character` and `Integer` semantics the
//! original interpreter relies on.
//!
//! The original works on UTF-16 `char`s: lengths are counted in code units, and
//! a character outside the BMP is two surrogates, which are neither letters,
//! digits nor whitespace. Strings stay Rust `String`s here; only the
//! classification and the counting follow Java.

use std::cmp::Ordering;

use crate::unicode_tables::{DIGIT_ZEROS, LETTERS, WHITESPACE};

fn bmp(c: char) -> Option<u16> {
    u16::try_from(u32::from(c)).ok()
}

fn in_ranges(ranges: &[(u16, u16)], unit: u16) -> bool {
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

/// `Character.isLetter(char)`.
pub fn is_letter(c: char) -> bool {
    bmp(c).is_some_and(|u| in_ranges(LETTERS, u))
}

/// `Character.digit(char, 10)`, as `Some(value)` when it is not -1.
pub fn digit(c: char) -> Option<u32> {
    let unit = bmp(c)?;
    let index = DIGIT_ZEROS.partition_point(|&zero| zero <= unit);
    let zero = DIGIT_ZEROS[..index].last()?;
    let value = u32::from(unit - zero);
    (value < 10).then_some(value)
}

/// `Character.isDigit(char)`.
pub fn is_digit(c: char) -> bool {
    digit(c).is_some()
}

/// `Character.isLetterOrDigit(char)`.
pub fn is_letter_or_digit(c: char) -> bool {
    is_letter(c) || is_digit(c)
}

/// `Character.isWhitespace(char)`.
pub fn is_whitespace(c: char) -> bool {
    bmp(c).is_some_and(|u| in_ranges(WHITESPACE, u))
}

/// `String.trim()`: strips every code unit up to U+0020 from both ends.
pub fn trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `String.isBlank()`.
pub fn is_blank(s: &str) -> bool {
    s.chars().all(is_whitespace)
}

/// `String.length()`: the length in UTF-16 code units.
pub fn len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `String.compareTo(String)`: lexicographic order of the UTF-16 code units.
pub fn compare(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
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
        for bad in [
            "",
            "+",
            "-",
            " 1",
            "1 ",
            "1_000",
            "0x10",
            "--1",
            "\u{1D7CF}",
        ] {
            assert_eq!(parse_int(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn character_classes_follow_java() {
        assert!(is_letter('é') && is_letter('ſ') && !is_letter('_') && !is_letter('1'));
        assert!(!is_letter('\u{1D400}')); // a letter, but outside the BMP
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
    fn lengths_and_order_are_in_utf16() {
        assert_eq!(len("é😀"), 3);
        // U+FF61 sorts after a surrogate pair in UTF-16, before it in UTF-8.
        assert_eq!(compare("\u{FF61}", "😀"), Ordering::Greater);
    }
}
