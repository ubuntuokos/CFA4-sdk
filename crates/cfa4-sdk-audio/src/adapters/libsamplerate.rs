// SPDX-License-Identifier: MIT OR Apache-2.0
//! libsamplerate adapter contract. The SDK never links the donor.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// Adapter-boundary libsamplerate contract. F5 uses its own CPU resample.
#[derive(Debug, Default, Clone, Copy)]
pub struct LibSampleRateAdapter;

impl LibSampleRateAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for LibSampleRateAdapter {
    fn donor_id(&self) -> &'static str {
        "libsamplerate"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("libsamplerate is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsamplerate"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsamplerate"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("libsamplerate"))
    }
}
