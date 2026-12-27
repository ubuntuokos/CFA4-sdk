// SPDX-License-Identifier: MIT OR Apache-2.0
//! Existing AU-nnn audio manifests stay unchanged.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

use cfa4_sdk_audio::{ALIGN_CAPABILITY_ID, PCM_F32_FORMAT, TTS_CAPABILITY_ID};

fn manifest(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/manifests")
        .join(name);
    fs::read_to_string(path).unwrap()
}

#[test]
fn existing_audio_manifests_are_unchanged() {
    let align = manifest("align-wav2vec2.toml");
    assert!(align.contains("id        = \"AU-037\""));
    assert!(align.contains("format = \"pcm-f32\""));
    assert!(align.contains("impl      = \"align-wav2vec2\""));
    let tts = manifest("tts-piper.toml");
    assert!(tts.contains("id        = \"AU-010\""));
    assert!(tts.contains("impl      = \"tts-piper\""));
    assert_eq!(ALIGN_CAPABILITY_ID, "AU-037");
    assert_eq!(TTS_CAPABILITY_ID, "AU-010");
    assert_eq!(PCM_F32_FORMAT, "pcm-f32");
}
