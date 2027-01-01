// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hostile input against the Rust SDK: nothing panics, nothing out of bounds
//! is accepted, and whatever is accepted survives another round trip.
#![allow(clippy::panic, clippy::unwrap_used)]

use cfa4_ai_protocol::{Buffer, MAX_BUFFER_LEN, SHM_PREFIX, decode, encode};
use cfa4_sdk_conformance::{Rng, check_line, mutate};

const SESSION: &str = include_str!("../../../examples/messages/session.jsonl");
const FULL: &str = include_str!("../../../examples/messages/full.jsonl");
const ROUNDS: u32 = 4000;

#[test]
fn fuzzed_lines_never_panic_and_stay_stable() {
    let mut rng = Rng::new(0xCFA4);
    for line in SESSION.lines().chain(FULL.lines()) {
        for _ in 0..ROUNDS {
            let input = mutate(line.as_bytes(), &mut rng);
            if let Ok(message) = decode(&input) {
                let encoded = encode(&message).unwrap();
                assert_eq!(
                    decode(&encoded).unwrap(),
                    message,
                    "{}",
                    String::from_utf8_lossy(&input)
                );
            }
        }
    }
}

#[test]
fn hostile_lines_are_rejected() {
    let deep = [b"[".repeat(100_000), b"]".repeat(100_000)].concat();
    let cases: [&[u8]; 8] = [
        &deep,
        b"",
        b"\xff\xfe",
        b"\xef\xbb\xbf{\"type\":\"shutdown\",\"id\":1}",
        br#"{"type":"shutdown","id":1,"id":2}"#,
        br#"{"type":"shutdown","id":NaN}"#,
        br#"{"type":"shutdown","id":18446744073709551616}"#,
        br#"{"type":"shutdown","id":1}{"type":"shutdown","id":2}"#,
    ];
    for case in cases {
        assert!(!check_line(case).ok, "{}", String::from_utf8_lossy(case));
    }
}

#[test]
fn shared_memory_names_cannot_leave_dev_shm() {
    let run = SESSION
        .lines()
        .find(|line| line.contains("\"shm\""))
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(run).unwrap();
    let name = value["inputs"]["src"]["shm"].as_str().unwrap().to_owned();
    assert!(check_line(run.as_bytes()).ok);
    for bad in [
        "/etc/passwd".to_owned(),
        format!("{SHM_PREFIX}../etc/passwd"),
        format!("{SHM_PREFIX}a/b"),
        format!("{SHM_PREFIX}{}", "a".repeat(65)),
        SHM_PREFIX.to_owned(),
    ] {
        let line = run.replace(&name, &bad);
        assert!(!check_line(line.as_bytes()).ok, "{bad} accepted");
    }
}

#[test]
fn buffer_bounds_do_not_overflow() {
    let line = SESSION
        .lines()
        .find(|line| line.contains("\"shm\""))
        .unwrap();
    let value: serde_json::Value = serde_json::from_str(line).unwrap();
    let mut buffer: Buffer = serde_json::from_value(value["inputs"]["src"].clone()).unwrap();
    buffer.offset = u64::MAX;
    buffer.len = MAX_BUFFER_LEN;
    assert!(!buffer.fits(u64::MAX));
}
