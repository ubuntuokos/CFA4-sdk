// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for audio donors. Probe never starts a runtime.

mod fluidsynth;
mod juce;
mod libsamplerate;
mod libsndfile;
mod pipewire;
mod portaudio;
mod rnnoise;
mod rubberband;

use cfa4_sdk_core::ConnectionKind;

use crate::buffer::{AudioBuffer, SampleRate};
use crate::dsp::{SynthNote, apply_gain_cpu, render_sine_cpu, resample_linear_cpu};
use crate::{AudioError, AudioResult};

pub use fluidsynth::FluidSynthAdapter;
pub use juce::JuceAdapter;
pub use libsamplerate::LibSampleRateAdapter;
pub use libsndfile::LibSndFileAdapter;
pub use pipewire::PipeWireAdapter;
pub use portaudio::PortAudioAdapter;
pub use rnnoise::RnnoiseAdapter;
pub use rubberband::RubberBandAdapter;

/// Result of a local probe. `started_runtime` stays false in F5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProbe {
    pub available: bool,
    pub started_runtime: bool,
    pub detail: String,
}

/// Common adapter surface. Implementations never download a donor SDK.
pub trait AudioAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> ConnectionKind;
    fn probe(&self) -> AdapterProbe;
    fn gain(&self, buffer: &AudioBuffer, factor: f32) -> AudioResult<AudioBuffer>;
    fn resample(&self, buffer: &AudioBuffer, target: SampleRate) -> AudioResult<AudioBuffer>;
    fn render(&self, note: SynthNote, sample_rate: SampleRate) -> AudioResult<AudioBuffer>;
}

pub(crate) fn unavailable(detail: &str) -> AdapterProbe {
    AdapterProbe {
        available: false,
        started_runtime: false,
        detail: detail.to_string(),
    }
}

pub(crate) fn refuse_donor(name: &str) -> AudioError {
    AudioError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F5 does not start it"
    ))
}

/// In-process CPU reference adapter. Needs no donor binary.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefAdapter;

impl CpuRefAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl AudioAdapter for CpuRefAdapter {
    fn donor_id(&self) -> &'static str {
        "cpu-ref"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        AdapterProbe {
            available: true,
            started_runtime: false,
            detail: "CPU reference path".into(),
        }
    }

    fn gain(&self, buffer: &AudioBuffer, factor: f32) -> AudioResult<AudioBuffer> {
        apply_gain_cpu(buffer, factor)
    }

    fn resample(&self, buffer: &AudioBuffer, target: SampleRate) -> AudioResult<AudioBuffer> {
        resample_linear_cpu(buffer, target)
    }

    fn render(&self, note: SynthNote, sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        render_sine_cpu(note, sample_rate)
    }
}
