// SPDX-License-Identifier: GPL-3.0-or-later
//! Line framing and token comparison for the download sidecar's IPC contract
//! (`docs/dev/DOWNLOADS_IPC.md`).
//!
//! The contract is one UTF-8 JSON object per line, at most 1 MiB. This crate owns the two rules
//! that are easy to get wrong and expensive to get wrong: a line that is too long must be refused
//! without buffering it, and a token comparison must not leak its answer through timing.

/// The largest message the contract allows, in bytes (1 MiB).
pub const MAX_MESSAGE: usize = 1024 * 1024;

/// Why a line could not be accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// The line is longer than [`MAX_MESSAGE`]; the caller must close the connection.
    TooLong,
    /// The bytes are not valid UTF-8.
    NotUtf8,
}

/// Splits a byte stream into contract-sized lines.
///
/// The reader is fed one chunk at a time and returns at most one line per call, so a peer that
/// never sends a newline cannot make the sidecar grow without bound: once the buffer passes
/// [`MAX_MESSAGE`] the frame is refused and the buffer is cleared.
#[derive(Debug, Default)]
pub struct LineFramer {
    buffer: Vec<u8>,
}

impl LineFramer {
    /// A framer with an empty buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Bytes buffered but not yet returned as a line.
    #[must_use]
    pub fn buffered(&self) -> usize {
        self.buffer.len()
    }

    /// Adds `chunk` and returns the next complete line, without its `\n`.
    ///
    /// A trailing `\r` is removed so a client that sends CRLF is still understood. The returned
    /// string is owned, so the caller can hold it while the framer keeps reading.
    ///
    /// # Errors
    ///
    /// [`FrameError::TooLong`] when the pending line exceeds [`MAX_MESSAGE`], and
    /// [`FrameError::NotUtf8`] when the line is not valid UTF-8. Both leave the framer empty.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Option<String>, FrameError> {
        self.buffer.extend_from_slice(chunk);

        let Some(position) = self.buffer.iter().position(|byte| *byte == b'\n') else {
            if self.buffer.len() > MAX_MESSAGE {
                self.buffer.clear();
                return Err(FrameError::TooLong);
            }

            return Ok(None);
        };

        if position > MAX_MESSAGE {
            self.buffer.clear();
            return Err(FrameError::TooLong);
        }

        let mut line: Vec<u8> = self.buffer.drain(..=position).collect();
        line.pop();

        if line.last() == Some(&b'\r') {
            line.pop();
        }

        String::from_utf8(line)
            .map(Some)
            .map_err(|_| FrameError::NotUtf8)
    }
}

/// Compares two tokens without leaking where they differ.
///
/// The length is compared first (a length difference is not a secret), then every byte is folded
/// into one accumulator so the loop always runs over the whole token.
#[must_use]
pub fn token_matches(expected: &str, presented: &str) -> bool {
    let expected = expected.as_bytes();
    let presented = presented.as_bytes();

    if expected.len() != presented.len() {
        return false;
    }

    let mut difference = 0_u8;

    for (left, right) in expected.iter().zip(presented.iter()) {
        difference |= left ^ right;
    }

    difference == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_line_is_returned_without_its_newline() {
        let mut framer = LineFramer::new();

        assert_eq!(
            framer.push(b"{\"type\":\"hello\"}\n").expect("valid"),
            Some("{\"type\":\"hello\"}".to_owned())
        );
        assert_eq!(framer.buffered(), 0);
    }

    #[test]
    fn a_line_split_across_chunks_is_reassembled() {
        let mut framer = LineFramer::new();

        assert_eq!(framer.push(b"{\"type\":").expect("valid"), None);
        assert_eq!(framer.push(b"\"hello\"}").expect("valid"), None);
        assert_eq!(
            framer.push(b"\n").expect("valid"),
            Some("{\"type\":\"hello\"}".to_owned())
        );
    }

    #[test]
    fn crlf_is_accepted() {
        let mut framer = LineFramer::new();

        assert_eq!(
            framer.push(b"{\"type\":\"hello\"}\r\n").expect("valid"),
            Some("{\"type\":\"hello\"}".to_owned())
        );
    }

    #[test]
    fn two_lines_in_one_chunk_are_returned_one_at_a_time() {
        let mut framer = LineFramer::new();

        assert_eq!(
            framer.push(b"one\ntwo\n").expect("valid"),
            Some("one".to_owned())
        );
        assert_eq!(framer.push(b"").expect("valid"), Some("two".to_owned()));
        assert_eq!(framer.push(b"").expect("valid"), None);
    }

    #[test]
    fn a_line_at_the_limit_is_accepted() {
        let mut framer = LineFramer::new();
        let mut line = vec![b'a'; MAX_MESSAGE];
        line.push(b'\n');

        let result = framer.push(&line).expect("a line at the limit is allowed");

        assert_eq!(result.map(|value| value.len()), Some(MAX_MESSAGE));
    }

    #[test]
    fn a_line_over_the_limit_is_refused_and_the_buffer_is_cleared() {
        let mut framer = LineFramer::new();
        let line = vec![b'a'; MAX_MESSAGE + 1];

        assert_eq!(framer.push(&line), Err(FrameError::TooLong));
        assert_eq!(framer.buffered(), 0);
    }

    #[test]
    fn an_endless_line_without_a_newline_is_refused() {
        let mut framer = LineFramer::new();
        let chunk = vec![b'a'; 64 * 1024];
        let mut refused = false;

        for _ in 0..32 {
            match framer.push(&chunk) {
                Ok(None) => {}
                Err(FrameError::TooLong) => {
                    refused = true;
                    break;
                }
                other => panic!("unexpected result: {other:?}"),
            }
        }

        assert!(refused, "a line with no newline must be refused");
        assert_eq!(framer.buffered(), 0);
    }

    #[test]
    fn invalid_utf8_is_refused() {
        let mut framer = LineFramer::new();

        assert_eq!(framer.push(b"\xff\xfe\n"), Err(FrameError::NotUtf8));
    }

    #[test]
    fn tokens_match_only_when_identical() {
        assert!(token_matches("abc123", "abc123"));
        assert!(!token_matches("abc123", "abc124"));
        assert!(!token_matches("abc123", "abc12"));
        assert!(!token_matches("", "a"));
        assert!(token_matches("", ""));
    }
}
