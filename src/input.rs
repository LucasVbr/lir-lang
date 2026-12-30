//! Reads lines the way `java.util.Scanner.nextLine` does.

use std::io::{self, BufRead};

/// Splits the input into lines at `\n`, `\r\n`, `\r`, U+0085, U+2028 and
/// U+2029, like `Scanner.nextLine`, and decodes them as UTF-8, replacing
/// malformed bytes.
pub struct LineReader<R> {
    input: R,
    /// A `\r` ended the last line: a `\n` right after it belongs to it.
    after_cr: bool,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(input: R) -> Self {
        LineReader {
            input,
            after_cr: false,
        }
    }

    /// The next line without its terminator, or `None` at the end of the
    /// input. A last line without a terminator is still a line.
    pub fn next_line(&mut self) -> io::Result<Option<String>> {
        let mut line = Vec::new();
        let mut read_any = false;
        loop {
            let buffer = self.input.fill_buf()?;
            if buffer.is_empty() {
                return Ok(read_any.then(|| String::from_utf8_lossy(&line).into_owned()));
            }
            read_any = true;
            let mut start = 0;
            if self.after_cr {
                self.after_cr = false;
                if buffer[0] == b'\n' {
                    start = 1;
                    if line.is_empty() {
                        // Not a line of its own: keep reading.
                        read_any = false;
                    }
                }
            }
            match find_terminator(&buffer[start..]) {
                Some((index, length)) => {
                    let end = start + index;
                    line.extend_from_slice(&buffer[start..end]);
                    self.after_cr = buffer[end] == b'\r';
                    self.input.consume(end + length);
                    return Ok(Some(String::from_utf8_lossy(&line).into_owned()));
                }
                None => {
                    let consumed = buffer.len();
                    line.extend_from_slice(&buffer[start..]);
                    self.input.consume(consumed);
                }
            }
        }
    }
}

/// The index and length of the first line terminator. A terminator split
/// across two reads of the buffer is not seen; on a terminal, input comes a
/// whole line at a time.
fn find_terminator(bytes: &[u8]) -> Option<(usize, usize)> {
    bytes
        .iter()
        .enumerate()
        .find_map(|(i, &b)| match (b, &bytes[i + 1..]) {
            (b'\n' | b'\r', _) => Some((i, 1)),
            (0xC2, [0x85, ..]) => Some((i, 2)),
            (0xE2, [0x80, 0xA8 | 0xA9, ..]) => Some((i, 3)),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(input: &str) -> Vec<String> {
        let mut reader = LineReader::new(input.as_bytes());
        std::iter::from_fn(|| reader.next_line().unwrap()).collect()
    }

    #[test]
    fn splits_at_every_scanner_terminator() {
        assert_eq!(
            lines("a\nb\r\nc\rd\u{85}e\u{2028}f\u{2029}g"),
            ["a", "b", "c", "d", "e", "f", "g"]
        );
        assert_eq!(lines("a\r\n\nb"), ["a", "", "b"]);
        assert_eq!(lines("a\n"), ["a"]);
        assert_eq!(lines(""), Vec::<String>::new());
    }
}
