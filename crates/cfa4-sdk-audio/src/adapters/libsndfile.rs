// SPDX-License-Identifier: MIT OR Apache-2.0
//! libsndfile adapter contract. The donor stays in a separate process.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// External-process libsndfile adapter. F5 never opens a sound file.
#[derive(Debug, Default, Clone, Copy)]
pub struct LibSndFileAdapter;

impl LibSndFileAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for LibSndFileAdapter {
    fn donor_id(&self) -> &'static str {
        "libsndfile"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("libsndfile is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsndfile"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsndfile"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsndfile"))
    }
}
