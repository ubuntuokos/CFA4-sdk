// SPDX-License-Identifier: MIT OR Apache-2.0
//! Conformance checks for the CFA4 worker protocol.
//!
//! [`check_line`] gives the Rust verdict on one line; `tests/test_conformance_parity.py`
//! compares it with the Python SDK on the same bytes. [`mutate`] is a seeded,
//! dependency-free fuzzer and [`bench`] the CPU reference benchmark.

pub mod bench;
mod fuzz;

use std::io::{self, BufRead, Read};

use cfa4_ai_protocol::{MAX_LINE_BYTES, ProtocolError, decode, encode};
use serde::Serialize;

pub use fuzz::{Rng, mutate};

/// What the Rust SDK says about one line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Verdict {
    pub ok: bool,
    /// `"line_too_long"`, `"json"` or `"invalid"` for a rejected line.
    pub code: Option<&'static str>,
    /// The accepted message, re-encoded.
    pub canonical: Option<serde_json::Value>,
}

impl Verdict {
    fn rejected(error: &ProtocolError) -> Self {
        let code = match error {
            ProtocolError::LineTooLong => "line_too_long",
            ProtocolError::Invalid(_) => "invalid",
            ProtocolError::Json(_) | ProtocolError::Truncated | ProtocolError::Io(_) => "json",
        };
        Self {
            ok: false,
            code: Some(code),
            canonical: None,
        }
    }
}

/// Decodes one line and, if it is accepted, encodes it again.
pub fn check_line(line: &[u8]) -> Verdict {
    let encoded = match decode(line).and_then(|message| encode(&message)) {
        Ok(encoded) => encoded,
        Err(error) => return Verdict::rejected(&error),
    };
    match serde_json::from_slice(&encoded) {
        Ok(canonical) => Verdict {
            ok: true,
            code: None,
            canonical: Some(canonical),
        },
        Err(error) => Verdict::rejected(&ProtocolError::Json(error)),
    }
}

/// Reads one line of a case file without ever buffering more than the protocol
/// limit: the rest of a longer line is skipped, and the returned bytes are still
/// long enough to be rejected as too long. `None` at the end of the stream.
pub fn read_case<R: BufRead>(reader: &mut R) -> io::Result<Option<Vec<u8>>> {
    let limit = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    let mut line = Vec::new();
    if reader.by_ref().take(limit).read_until(b'\n', &mut line)? == 0 {
        return Ok(None);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
    } else if line.len() >= MAX_LINE_BYTES {
        reader.skip_until(b'\n')?;
    }
    Ok(Some(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts_name_the_reason() {
        assert!(check_line(br#"{"type":"shutdown","id":1}"#).ok);
        assert_eq!(check_line(b"not json").code, Some("json"));
        assert_eq!(
            check_line(br#"{"type":"shutdown","id":9007199254740992}"#).code,
            Some("invalid")
        );
        assert_eq!(
            check_line(&vec![b' '; MAX_LINE_BYTES]).code,
            Some("line_too_long")
        );
    }

    #[test]
    fn over_long_cases_are_skipped_to_the_next_line() -> io::Result<()> {
        let mut input = vec![b'x'; MAX_LINE_BYTES * 2];
        input.extend_from_slice(b"\nnext\n");
        let mut reader = &input[..];
        let first = read_case(&mut reader)?.map(|line| line.len());
        assert_eq!(first, Some(MAX_LINE_BYTES));
        assert_eq!(read_case(&mut reader)?, Some(b"next".to_vec()));
        assert_eq!(read_case(&mut reader)?, None);
        Ok(())
    }
}
