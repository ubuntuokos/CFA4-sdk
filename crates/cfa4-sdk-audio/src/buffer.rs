// SPDX-License-Identifier: MIT OR Apache-2.0
//! PCM buffers, channel layouts and sample rates. Every size from the
//! caller is hostile. The audio path never panics.

use crate::{AudioError, AudioResult};

/// Hard limits so a hostile descriptor cannot allocate without bound.
pub const MAX_CHANNELS: u16 = 32;
pub const MAX_FRAMES: u32 = 1_048_576;
pub const MAX_AUDIO_BYTES: usize = 64 * 1024 * 1024;
pub const MIN_SAMPLE_RATE: u32 = 8_000;
pub const MAX_SAMPLE_RATE: u32 = 384_000;

/// Packed PCM formats used by the reference path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PcmFormat {
    F32,
    I16,
    I32,
}

impl PcmFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::F32 => "pcm-f32",
            Self::I16 => "pcm-i16",
            Self::I32 => "pcm-i32",
        }
    }

    pub fn parse(value: &str) -> AudioResult<Self> {
        match value {
            "pcm-f32" => Ok(Self::F32),
            "pcm-i16" => Ok(Self::I16),
            "pcm-i32" => Ok(Self::I32),
            _ => Err(AudioError::invalid("unknown PCM format")),
        }
    }

    pub fn bytes_per_sample(self) -> usize {
        match self {
            Self::F32 | Self::I32 => 4,
            Self::I16 => 2,
        }
    }
}

/// Named channel layouts. Discrete keeps an explicit channel count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelLayout {
    Mono,
    Stereo,
    Surround51,
    Discrete(u16),
}

impl ChannelLayout {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mono => "mono",
            Self::Stereo => "stereo",
            Self::Surround51 => "5.1",
            Self::Discrete(_) => "discrete",
        }
    }

    pub fn parse(value: &str, channels: u16) -> AudioResult<Self> {
        match value {
            "mono" if channels == 1 => Ok(Self::Mono),
            "stereo" if channels == 2 => Ok(Self::Stereo),
            "5.1" if channels == 6 => Ok(Self::Surround51),
            "discrete" => Self::discrete(channels),
            "mono" | "stereo" | "5.1" => Err(AudioError::invalid(
                "channel layout does not match channel count",
            )),
            _ => Err(AudioError::invalid("unknown channel layout")),
        }
    }

    pub fn discrete(channels: u16) -> AudioResult<Self> {
        checked_channels(channels)?;
        Ok(Self::Discrete(channels))
    }

    pub fn channels(self) -> u16 {
        match self {
            Self::Mono => 1,
            Self::Stereo => 2,
            Self::Surround51 => 6,
            Self::Discrete(count) => count,
        }
    }
}

/// Validated sample rate in hertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SampleRate(u32);

impl SampleRate {
    pub fn new(hz: u32) -> AudioResult<Self> {
        if !(MIN_SAMPLE_RATE..=MAX_SAMPLE_RATE).contains(&hz) {
            return Err(AudioError::invalid("sample rate is out of range"));
        }
        Ok(Self(hz))
    }

    pub fn hz(self) -> u32 {
        self.0
    }
}

fn checked_channels(channels: u16) -> AudioResult<u16> {
    if channels == 0 || channels > MAX_CHANNELS {
        return Err(AudioError::invalid("channel count is out of range"));
    }
    Ok(channels)
}

fn checked_frames(frames: u32) -> AudioResult<u32> {
    if frames == 0 || frames > MAX_FRAMES {
        return Err(AudioError::invalid("frame count is out of range"));
    }
    Ok(frames)
}

fn checked_sample_count(frames: u32, channels: u16) -> AudioResult<usize> {
    let frames = checked_frames(frames)?;
    let channels = checked_channels(channels)?;
    (frames as usize)
        .checked_mul(channels as usize)
        .ok_or_else(|| AudioError::invalid("audio sample count overflowed"))
}

/// Interleaved host PCM buffer. Samples are stored as f32.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioBuffer {
    frames: u32,
    layout: ChannelLayout,
    sample_rate: SampleRate,
    format: PcmFormat,
    samples: Vec<f32>,
}

impl AudioBuffer {
    pub fn expected_len(frames: u32, layout: ChannelLayout) -> AudioResult<usize> {
        let samples = checked_sample_count(frames, layout.channels())?;
        let bytes = samples
            .checked_mul(PcmFormat::F32.bytes_per_sample())
            .ok_or_else(|| AudioError::invalid("audio byte count overflowed"))?;
        if bytes > MAX_AUDIO_BYTES {
            return Err(AudioError::invalid("audio buffer exceeds MAX_AUDIO_BYTES"));
        }
        Ok(samples)
    }

    pub fn new(
        frames: u32,
        layout: ChannelLayout,
        sample_rate: SampleRate,
        format: PcmFormat,
        samples: Vec<f32>,
    ) -> AudioResult<Self> {
        let expected = Self::expected_len(frames, layout)?;
        if samples.len() != expected {
            return Err(AudioError::invalid(
                "audio sample length does not match frames and channels",
            ));
        }
        validate_finite(&samples)?;
        Ok(Self {
            frames,
            layout,
            sample_rate,
            format,
            samples,
        })
    }

    pub fn frames(&self) -> u32 {
        self.frames
    }

    pub fn layout(&self) -> ChannelLayout {
        self.layout
    }

    pub fn channels(&self) -> u16 {
        self.layout.channels()
    }

    pub fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    pub fn format(&self) -> PcmFormat {
        self.format
    }

    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
}

fn validate_finite(samples: &[f32]) -> AudioResult<()> {
    for sample in samples {
        if !sample.is_finite() {
            return Err(AudioError::invalid("PCM sample must be finite"));
        }
    }
    Ok(())
}
