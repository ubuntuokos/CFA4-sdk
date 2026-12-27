// SPDX-License-Identifier: MIT OR Apache-2.0
//! DSP and synthesiser contracts. The CPU reference path never panics.

use crate::buffer::{AudioBuffer, ChannelLayout, MAX_FRAMES, PcmFormat, SampleRate};
use crate::{AudioError, AudioResult};

/// Host-side DSP processor. Donor runtimes stay behind the adapter boundary.
pub trait DspProcessor {
    fn gain(&self, buffer: &AudioBuffer, factor: f32) -> AudioResult<AudioBuffer>;
    fn resample(&self, buffer: &AudioBuffer, target: SampleRate) -> AudioResult<AudioBuffer>;
}

/// One synthesiser event. Frequency and duration come from the caller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SynthNote {
    pub frequency_hz: f32,
    pub duration_frames: u32,
    pub amplitude: f32,
}

impl SynthNote {
    pub fn new(frequency_hz: f32, duration_frames: u32, amplitude: f32) -> AudioResult<Self> {
        if !frequency_hz.is_finite() || frequency_hz <= 0.0 {
            return Err(AudioError::invalid(
                "synth frequency must be finite and positive",
            ));
        }
        if duration_frames == 0 || duration_frames > MAX_FRAMES {
            return Err(AudioError::invalid("synth duration is out of range"));
        }
        if !amplitude.is_finite() {
            return Err(AudioError::invalid("synth amplitude must be finite"));
        }
        Ok(Self {
            frequency_hz,
            duration_frames,
            amplitude,
        })
    }
}

/// Host-side synthesiser. FluidSynth stays behind an external process.
pub trait Synthesizer {
    fn render(&self, note: SynthNote, sample_rate: SampleRate) -> AudioResult<AudioBuffer>;
}

/// CPU reference gain. Rejects non-finite factors and overflowed samples.
pub fn apply_gain_cpu(buffer: &AudioBuffer, factor: f32) -> AudioResult<AudioBuffer> {
    if !factor.is_finite() {
        return Err(AudioError::invalid("gain factor must be finite"));
    }
    let mut out = Vec::with_capacity(buffer.samples().len());
    for sample in buffer.samples() {
        let scaled = *sample * factor;
        if !scaled.is_finite() {
            return Err(AudioError::invalid("gained PCM sample overflowed"));
        }
        out.push(scaled);
    }
    AudioBuffer::new(
        buffer.frames(),
        buffer.layout(),
        buffer.sample_rate(),
        buffer.format(),
        out,
    )
}

/// CPU linear resample. Output length is bounded by `MAX_FRAMES`.
pub fn resample_linear_cpu(buffer: &AudioBuffer, target: SampleRate) -> AudioResult<AudioBuffer> {
    if buffer.sample_rate() == target {
        return Ok(buffer.clone());
    }
    let src_rate = u64::from(buffer.sample_rate().hz());
    let dst_rate = u64::from(target.hz());
    let src_frames = u64::from(buffer.frames());
    let dst_frames_u64 = src_frames
        .checked_mul(dst_rate)
        .and_then(|value| value.checked_div(src_rate))
        .ok_or_else(|| AudioError::invalid("resample frame count overflowed"))?;
    if dst_frames_u64 == 0 {
        return Err(AudioError::invalid("resample produced no frames"));
    }
    let dst_frames = u32::try_from(dst_frames_u64)
        .map_err(|_| AudioError::invalid("resample frame count does not fit u32"))?;
    if dst_frames > MAX_FRAMES {
        return Err(AudioError::invalid("resample exceeds MAX_FRAMES"));
    }
    let channels = usize::from(buffer.channels());
    let expected = AudioBuffer::expected_len(dst_frames, buffer.layout())?;
    let mut out = vec![0.0f32; expected];
    let last_src = buffer.frames().saturating_sub(1);
    for dst_index in 0..dst_frames {
        let src_pos = f64::from(dst_index) * (src_rate as f64) / (dst_rate as f64);
        if !src_pos.is_finite() {
            return Err(AudioError::invalid("resample position is not finite"));
        }
        let left = src_pos.floor();
        let frac = (src_pos - left) as f32;
        let left_frame = if left < 0.0 {
            0
        } else if left > f64::from(last_src) {
            last_src
        } else {
            left as u32
        };
        let right_frame = left_frame.saturating_add(1).min(last_src);
        for channel in 0..channels {
            let left_sample = sample_at(buffer, left_frame, channel)?;
            let right_sample = sample_at(buffer, right_frame, channel)?;
            let mixed = left_sample + (right_sample - left_sample) * frac;
            if !mixed.is_finite() {
                return Err(AudioError::invalid("resampled PCM sample is not finite"));
            }
            let out_index = (dst_index as usize)
                .checked_mul(channels)
                .and_then(|base| base.checked_add(channel))
                .ok_or_else(|| AudioError::invalid("resample index overflowed"))?;
            let slot = out
                .get_mut(out_index)
                .ok_or_else(|| AudioError::invalid("resample output is truncated"))?;
            *slot = mixed;
        }
    }
    AudioBuffer::new(dst_frames, buffer.layout(), target, buffer.format(), out)
}

/// CPU sine renderer for the synthesiser reference path.
pub fn render_sine_cpu(note: SynthNote, sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
    let layout = ChannelLayout::Mono;
    let expected = AudioBuffer::expected_len(note.duration_frames, layout)?;
    let mut samples = Vec::with_capacity(expected);
    let rate = sample_rate.hz() as f32;
    if rate == 0.0 {
        return Err(AudioError::invalid("sample rate is out of range"));
    }
    for frame in 0..note.duration_frames {
        let phase = (frame as f32) * note.frequency_hz / rate;
        let sample = (phase * std::f32::consts::TAU).sin() * note.amplitude;
        if !sample.is_finite() {
            return Err(AudioError::invalid("synth sample is not finite"));
        }
        samples.push(sample);
    }
    AudioBuffer::new(
        note.duration_frames,
        layout,
        sample_rate,
        PcmFormat::F32,
        samples,
    )
}

fn sample_at(buffer: &AudioBuffer, frame: u32, channel: usize) -> AudioResult<f32> {
    let channels = usize::from(buffer.channels());
    let index = (frame as usize)
        .checked_mul(channels)
        .and_then(|base| base.checked_add(channel))
        .ok_or_else(|| AudioError::invalid("PCM index overflowed"))?;
    buffer
        .samples()
        .get(index)
        .copied()
        .ok_or_else(|| AudioError::invalid("PCM sample is truncated"))
}

/// CPU reference DSP processor.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefDsp;

impl DspProcessor for CpuRefDsp {
    fn gain(&self, buffer: &AudioBuffer, factor: f32) -> AudioResult<AudioBuffer> {
        apply_gain_cpu(buffer, factor)
    }

    fn resample(&self, buffer: &AudioBuffer, target: SampleRate) -> AudioResult<AudioBuffer> {
        resample_linear_cpu(buffer, target)
    }
}

/// CPU reference synthesiser.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefSynth;

impl Synthesizer for CpuRefSynth {
    fn render(&self, note: SynthNote, sample_rate: SampleRate) -> AudioResult<AudioBuffer> {
        render_sine_cpu(note, sample_rate)
    }
}
