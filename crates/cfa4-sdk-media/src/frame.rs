// SPDX-License-Identifier: MIT OR Apache-2.0
//! Video frames, pixel formats, timestamps and timecode. Every size from
//! the caller is treated as hostile.

use crate::{MediaError, MediaResult};

/// Hard limits so a hostile descriptor cannot allocate without bound.
pub const MAX_WIDTH: u32 = 7680;
pub const MAX_HEIGHT: u32 = 4320;
pub const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;

/// Packed CPU pixel formats used by the reference path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    Gray8,
    Rgb8,
    Rgba8,
    Yuv420p,
}

impl PixelFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gray8 => "gray8",
            Self::Rgb8 => "rgb8",
            Self::Rgba8 => "rgba8",
            Self::Yuv420p => "yuv420p",
        }
    }

    pub fn parse(value: &str) -> MediaResult<Self> {
        match value {
            "gray8" => Ok(Self::Gray8),
            "rgb8" => Ok(Self::Rgb8),
            "rgba8" => Ok(Self::Rgba8),
            "yuv420p" => Ok(Self::Yuv420p),
            _ => Err(MediaError::invalid("unknown pixel format")),
        }
    }
}

/// Integer ticks over a positive rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RationalTime {
    ticks: i64,
    rate: u32,
}

impl RationalTime {
    pub fn new(ticks: i64, rate: u32) -> MediaResult<Self> {
        if rate == 0 {
            return Err(MediaError::invalid("time rate must be positive"));
        }
        Ok(Self { ticks, rate })
    }

    pub fn ticks(self) -> i64 {
        self.ticks
    }

    pub fn rate(self) -> u32 {
        self.rate
    }
}

/// Presentation timestamp of one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timestamp {
    time: RationalTime,
}

impl Timestamp {
    pub fn from_ticks(ticks: i64, rate: u32) -> MediaResult<Self> {
        Ok(Self {
            time: RationalTime::new(ticks, rate)?,
        })
    }

    pub fn ticks(self) -> i64 {
        self.time.ticks()
    }

    pub fn rate(self) -> u32 {
        self.time.rate()
    }
}

/// SMPTE-style timecode. Drop-frame uses `;` before frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timecode {
    hours: u8,
    minutes: u8,
    seconds: u8,
    frames: u8,
    fps: u8,
    drop_frame: bool,
}

impl Timecode {
    pub fn parse(text: &str, fps: u8, drop_frame: bool) -> MediaResult<Self> {
        if fps == 0 || fps > 120 {
            return Err(MediaError::invalid("timecode fps is out of range"));
        }
        let parts: Vec<&str> = text.split([':', ';']).collect();
        if parts.len() != 4 {
            return Err(MediaError::invalid("timecode must have four fields"));
        }
        if drop_frame {
            if !text.contains(';') {
                return Err(MediaError::invalid("drop-frame timecode needs ';'"));
            }
        } else if text.contains(';') {
            return Err(MediaError::invalid("non-drop timecode must not use ';'"));
        }
        let hours = parse_tc_field(parts.first().copied(), 23)?;
        let minutes = parse_tc_field(parts.get(1).copied(), 59)?;
        let seconds = parse_tc_field(parts.get(2).copied(), 59)?;
        let frames = parse_tc_field(parts.get(3).copied(), fps.saturating_sub(1))?;
        Ok(Self {
            hours,
            minutes,
            seconds,
            frames,
            fps,
            drop_frame,
        })
    }

    pub fn from_ticks(ticks: i64, fps: u8, drop_frame: bool) -> MediaResult<Self> {
        if fps == 0 || ticks < 0 {
            return Err(MediaError::invalid("cannot build timecode from ticks"));
        }
        let fps_i = i64::from(fps);
        let frames_total = ticks;
        let frames = u8::try_from(frames_total % fps_i)
            .map_err(|_| MediaError::invalid("timecode frames overflow"))?;
        let total_seconds = frames_total / fps_i;
        let seconds = u8::try_from(total_seconds % 60)
            .map_err(|_| MediaError::invalid("timecode seconds overflow"))?;
        let total_minutes = total_seconds / 60;
        let minutes = u8::try_from(total_minutes % 60)
            .map_err(|_| MediaError::invalid("timecode minutes overflow"))?;
        let hours = u8::try_from(total_minutes / 60)
            .map_err(|_| MediaError::invalid("timecode hours overflow"))?;
        if hours > 23 {
            return Err(MediaError::invalid("timecode hours overflow"));
        }
        Ok(Self {
            hours,
            minutes,
            seconds,
            frames,
            fps,
            drop_frame,
        })
    }

    pub fn to_ticks(self) -> MediaResult<i64> {
        let fps = i64::from(self.fps);
        let hours = i64::from(self.hours);
        let minutes = i64::from(self.minutes);
        let seconds = i64::from(self.seconds);
        let frames = i64::from(self.frames);
        hours
            .checked_mul(3600)
            .and_then(|v| v.checked_add(minutes.checked_mul(60)?))
            .and_then(|v| v.checked_add(seconds))
            .and_then(|v| v.checked_mul(fps))
            .and_then(|v| v.checked_add(frames))
            .ok_or_else(|| MediaError::invalid("timecode tick overflow"))
    }

    pub fn to_smpte(self) -> String {
        let sep = if self.drop_frame { ';' } else { ':' };
        format!(
            "{:02}:{:02}:{:02}{}{:02}",
            self.hours, self.minutes, self.seconds, sep, self.frames
        )
    }
}

fn parse_tc_field(value: Option<&str>, max: u8) -> MediaResult<u8> {
    let text = value.ok_or_else(|| MediaError::invalid("timecode field missing"))?;
    if text.len() != 2 || !text.chars().all(|c| c.is_ascii_digit()) {
        return Err(MediaError::invalid("timecode field is not two digits"));
    }
    let parsed: u8 = text
        .parse()
        .map_err(|_| MediaError::invalid("timecode field is not a number"))?;
    if parsed > max {
        return Err(MediaError::invalid("timecode field is out of range"));
    }
    Ok(parsed)
}

/// Owned CPU video frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFrame {
    width: u32,
    height: u32,
    format: PixelFormat,
    timestamp: Timestamp,
    data: Vec<u8>,
}

impl VideoFrame {
    pub fn expected_len(width: u32, height: u32, format: PixelFormat) -> MediaResult<usize> {
        if width == 0 || height == 0 {
            return Err(MediaError::invalid("frame dimensions must be positive"));
        }
        if width > MAX_WIDTH || height > MAX_HEIGHT {
            return Err(MediaError::invalid("frame dimensions exceed the SDK limit"));
        }
        let pixels = u64::from(width)
            .checked_mul(u64::from(height))
            .ok_or_else(|| MediaError::invalid("frame pixel count overflow"))?;
        let bytes = match format {
            PixelFormat::Gray8 => pixels,
            PixelFormat::Rgb8 => pixels
                .checked_mul(3)
                .ok_or_else(|| MediaError::invalid("frame byte count overflow"))?,
            PixelFormat::Rgba8 => pixels
                .checked_mul(4)
                .ok_or_else(|| MediaError::invalid("frame byte count overflow"))?,
            PixelFormat::Yuv420p => {
                if width % 2 != 0 || height % 2 != 0 {
                    return Err(MediaError::invalid("yuv420p needs even dimensions"));
                }
                pixels
                    .checked_mul(3)
                    .and_then(|v| v.checked_div(2))
                    .ok_or_else(|| MediaError::invalid("frame byte count overflow"))?
            }
        };
        let bytes =
            usize::try_from(bytes).map_err(|_| MediaError::invalid("frame byte count overflow"))?;
        if bytes > MAX_FRAME_BYTES {
            return Err(MediaError::invalid("frame is larger than the SDK limit"));
        }
        Ok(bytes)
    }

    pub fn new(
        width: u32,
        height: u32,
        format: PixelFormat,
        timestamp: Timestamp,
        data: Vec<u8>,
    ) -> MediaResult<Self> {
        let expected = Self::expected_len(width, height, format)?;
        if data.len() != expected {
            return Err(MediaError::invalid("frame buffer length does not match"));
        }
        Ok(Self {
            width,
            height,
            format,
            timestamp,
            data,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> PixelFormat {
        self.format
    }

    pub fn timestamp(&self) -> Timestamp {
        self.timestamp
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn byte_len(&self) -> usize {
        self.data.len()
    }

    /// CPU invert of 8-bit colour channels. Alpha is left unchanged.
    pub fn invert_cpu(&self) -> MediaResult<Self> {
        let mut data = self.data.clone();
        match self.format {
            PixelFormat::Gray8 => {
                for byte in &mut data {
                    *byte = 255 - *byte;
                }
            }
            PixelFormat::Rgb8 => {
                for byte in &mut data {
                    *byte = 255 - *byte;
                }
            }
            PixelFormat::Rgba8 => {
                for chunk in data.chunks_exact_mut(4) {
                    if let Some(r) = chunk.get_mut(0) {
                        *r = 255 - *r;
                    }
                    if let Some(g) = chunk.get_mut(1) {
                        *g = 255 - *g;
                    }
                    if let Some(b) = chunk.get_mut(2) {
                        *b = 255 - *b;
                    }
                }
            }
            PixelFormat::Yuv420p => {
                return Err(MediaError::unsupported(
                    "CPU invert of yuv420p is not a reference path",
                ));
            }
        }
        Self::new(self.width, self.height, self.format, self.timestamp, data)
    }
}
