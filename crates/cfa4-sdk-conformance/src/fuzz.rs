// SPDX-License-Identifier: MIT OR Apache-2.0
//! A seeded byte-level mutator, so that a failing input can be reproduced.

/// xorshift64*: deterministic, not for security use.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A value in `0..bound`, or 0 if `bound` is 0.
    pub fn below(&mut self, bound: usize) -> usize {
        let bound = u64::try_from(bound).unwrap_or(u64::MAX);
        let value = self.next_u64().checked_rem(bound).unwrap_or(0);
        usize::try_from(value).unwrap_or(0)
    }
}

/// JSON fragments that reach further than random bytes.
const TOKENS: [&[u8]; 16] = [
    b"{",
    b"}",
    b"[",
    b"]",
    b"\"",
    b",",
    b":",
    b"null",
    b"true",
    b"-1",
    b"0.5",
    b"1e400",
    b"18446744073709551616",
    b"\\ud800",
    b"\"id\":1,",
    b"../",
];

/// One to four random edits of `input`.
pub fn mutate(input: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut out = input.to_vec();
    for _ in 0..=rng.below(4) {
        let at = rng.below(out.len().saturating_add(1));
        match rng.below(4) {
            0 => {
                if let Some(byte) = out.get_mut(at) {
                    *byte ^= 1 << rng.below(8);
                }
            }
            1 => {
                let end = at.saturating_add(rng.below(8)).min(out.len());
                out.drain(at.min(end)..end);
            }
            2 => {
                let end = at.saturating_add(rng.below(32)).min(out.len());
                let copy = out.get(at..end).unwrap_or_default().to_vec();
                out.splice(at..at, copy);
            }
            _ => {
                let token = TOKENS.get(rng.below(TOKENS.len())).copied();
                out.splice(at..at, token.unwrap_or_default().iter().copied());
            }
        }
    }
    out
}
