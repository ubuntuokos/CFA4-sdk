// SPDX-License-Identifier: MIT OR Apache-2.0
//! RNNoise adapter contract. Model files are never downloaded.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// Adapter-boundary RNNoise contract. F5 never loads a model.
#[derive(Debug, Default, Clone, Copy)]
pub struct RnnoiseAdapter;

impl RnnoiseAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for RnnoiseAdapter {
    fn donor_id(&self) -> &'static str {
        "rnnoise"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("RNNoise is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("RNNoise"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("RNNoise"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("RNNoise"))
    }
}
