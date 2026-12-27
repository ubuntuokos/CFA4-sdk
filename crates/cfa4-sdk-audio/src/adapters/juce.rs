// SPDX-License-Identifier: MIT OR Apache-2.0
//! JUCE adapter contract. Donor code stays in a separate process.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// External-process JUCE adapter. F5 never starts a JUCE host.
#[derive(Debug, Default, Clone, Copy)]
pub struct JuceAdapter;

impl JuceAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for JuceAdapter {
    fn donor_id(&self) -> &'static str {
        "juce"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("JUCE is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("JUCE"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("JUCE"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("JUCE"))
    }
}
