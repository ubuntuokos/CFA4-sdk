// SPDX-License-Identifier: MIT OR Apache-2.0
//! PipeWire adapter contract. The SDK never opens a PipeWire connection.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, AudioAdapter, refuse_donor, unavailable};
use crate::AudioResult;
use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::SynthNote;

/// Adapter-boundary PipeWire contract. F5 never starts the daemon.
#[derive(Debug, Default, Clone, Copy)]
pub struct PipeWireAdapter;

impl PipeWireAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for PipeWireAdapter {
    fn donor_id(&self) -> &'static str {
        "pipewire"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("PipeWire is not started by the SDK")
    }

    fn gain(&self, _buffer: &AudioBuffer, _factor: f32) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PipeWire"))
    }

    fn resample(&self, _buffer: &AudioBuffer, _target: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PipeWire"))
    }

    fn render(&self, _note: SynthNote, _sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        Err(refuse_donor("PipeWire"))
    }
}
