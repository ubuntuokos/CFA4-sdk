// SPDX-License-Identifier: MIT OR Apache-2.0
//! Existing llama.cpp manifest v8 and protocol v5 stream stay unchanged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

use cfa4_sdk_ai::adapters::LlamaCppAdapter;
use cfa4_sdk_ai::{LLAMACPP_MANIFEST_VERSION, LLAMACPP_PROTOCOL_VERSION, LLAMACPP_STREAM_FEATURE};

#[test]
fn adapter_preserves_v5_stream_and_v8_manifest_contract() {
    let adapter = LlamaCppAdapter::new();
    assert_eq!(adapter.protocol_version(), 5);
    assert_eq!(adapter.manifest_version(), 8);
    assert_eq!(adapter.stream_feature(), "stream");
    assert_eq!(adapter.runtime_kind(), "llamacpp");
    assert_eq!(LLAMACPP_PROTOCOL_VERSION, 5);
    assert_eq!(LLAMACPP_MANIFEST_VERSION, 8);
    assert_eq!(LLAMACPP_STREAM_FEATURE, "stream");
}

#[test]
fn existing_llamacpp_manifest_is_unchanged() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/manifests/llm-llamacpp.toml");
    let text = fs::read_to_string(path).unwrap();
    assert!(text.contains("manifest_version = 8"));
    assert!(text.contains("kind      = \"llamacpp\""));
    assert!(text.contains("protocol  = 5"));
}
