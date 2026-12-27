// SPDX-License-Identifier: MIT OR Apache-2.0
//! Rubber Band adapter contract. Donor code stays in a separate process.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// External-process Rubber Band adapter. F5 never starts the donor.
#[derive(Debug, Default, Clone, Copy)]
pub struct RubberBandAdapter;

impl RubberBandAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for RubberBandAdapter {
    fn donor_id(&self) -> &'static str {
        "rubberband"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("Rubber Band is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("Rubber Band"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("Rubber Band"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("Rubber Band"))
    }
}
