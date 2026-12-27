// SPDX-License-Identifier: MIT OR Apache-2.0
//! PortAudio adapter contract. The SDK never opens an audio device.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// Adapter-boundary PortAudio contract. F5 never opens a device.
#[derive(Debug, Default, Clone, Copy)]
pub struct PortAudioAdapter;

impl PortAudioAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for PortAudioAdapter {
    fn donor_id(&self) -> &'static str {
        "portaudio"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("PortAudio is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PortAudio"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PortAudio"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PortAudio"))
    }
}
