// SPDX-License-Identifier: MIT OR Apache-2.0
//! FluidSynth adapter contract. SoundFont files stay outside this SDK.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// External-process FluidSynth adapter. F5 never loads a SoundFont.
#[derive(Debug, Default, Clone, Copy)]
pub struct FluidSynthAdapter;

impl FluidSynthAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for FluidSynthAdapter {
    fn donor_id(&self) -> &'static str {
        "fluidsynth"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("FluidSynth is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("FluidSynth"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("FluidSynth"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("FluidSynth"))
    }
}
