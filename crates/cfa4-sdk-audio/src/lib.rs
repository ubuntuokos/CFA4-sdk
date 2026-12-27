// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 Audio SDK: PCM buffers, channel layouts, sample rates, DSP and
//! synthesiser contracts plus adapter contracts for the F5 donors.
//! Donor source never enters this crate. External runtimes are never
//! started automatically and models are never downloaded.
//!
//! Existing AU-nnn audio manifests (`AU-037`, `AU-010`) stay unchanged.

pub mod adapters;
mod buffer;
mod dsp;

use std::fmt;

pub use buffer::{
    AudioBuffer, ChannelLayout, MAX_AUDIO_BYTES, MAX_CHANNELS, MAX_FRAMES, MAX_SAMPLE_RATE,
    MIN_SAMPLE_RATE, PcmFormat, SampleRate,
};
pub use dsp::{
    CpuRefDsp, CpuRefSynth, DspProcessor, SynthNote, Synthesizer, apply_gain_cpu, render_sine_cpu,
    resample_linear_cpu,
};

/// Recoverable audio SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioError {
    Invalid { message: String },
    Unsupported { message: String },
}

impl AudioError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message } | Self::Unsupported { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for AudioError {}

pub type AudioResult<T> = Result<T, AudioError>;

/// Existing alignment capability that F5 must leave unchanged.
pub const ALIGN_CAPABILITY_ID: &str = "AU-037";
/// Existing Piper TTS capability that F5 must leave unchanged.
pub const TTS_CAPABILITY_ID: &str = "AU-010";
/// Protocol PCM format used by the existing wav2vec2 audio manifest.
pub const PCM_F32_FORMAT: &str = "pcm-f32";
