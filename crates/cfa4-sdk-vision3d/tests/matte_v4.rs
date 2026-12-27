// SPDX-License-Identifier: MIT OR Apache-2.0
//! Protocol v4 matte/recurrent/seek contracts stay unchanged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

use cfa4_sdk_vision3d::{
    MATTE_FEATURE, MATTE_PROTOCOL_VERSION, RECURRENT_FEATURE, SEEK_FEATURE, STATE_STALE_ERROR,
};

fn repo_file(relative: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    fs::read_to_string(path).unwrap()
}

#[test]
fn v4_feature_constants_match_protocol() {
    assert_eq!(MATTE_PROTOCOL_VERSION, 4);
    assert_eq!(MATTE_FEATURE, "matte");
    assert_eq!(RECURRENT_FEATURE, "recurrent");
    assert_eq!(SEEK_FEATURE, "seek");
    assert_eq!(STATE_STALE_ERROR, "state_stale");
}

#[test]
fn protocol_schema_keeps_v4_matte_and_recurrent() {
    let schema = repo_file("schemas/protocol.schema.json");
    assert!(schema.contains("\"matte\""));
    assert!(schema.contains("\"recurrent\""));
    assert!(schema.contains("\"seek\""));
    assert!(schema.contains("gray8"));
    assert!(schema.contains("gray16"));
    assert!(schema.contains("gray32f"));
    assert!(schema.contains("state_stale"));
}

#[test]
fn existing_sequence_sample_is_unchanged() {
    let sample = repo_file("examples/messages/full.jsonl");
    assert!(sample.contains("\"sequence\":{\"clip\":\"clip_1\",\"scope\":\"full\",\"frame\":24,\"state\":\"recover\",\"warmup\":8}"));
    assert!(sample.contains("\"state\":{\"epoch\":3,\"frame\":47}"));
}
