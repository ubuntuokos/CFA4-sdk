// SPDX-License-Identifier: MIT OR Apache-2.0
//! Image and matte descriptors. Every size from the caller is hostile.
//! Matte formats match protocol v4: gray8 / gray16 / gray32f, straight
//! alpha, 0..=1.

use crate::{VisionError, VisionResult};

/// Hard limits so a hostile descriptor cannot allocate without bound.
pub const MAX_WIDTH: u32 = 7680;
pub const MAX_HEIGHT: u32 = 4320;
pub const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Packed CPU image formats used by the reference path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Gray8,
    Rgb8,
    Rgba8,
}

impl ImageFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gray8 => "gray8",
            Self::Rgb8 => "rgb8",
            Self::Rgba8 => "rgba8",
        }
    }

    pub fn parse(value: &str) -> VisionResult<Self> {
        match value {
            "gray8" => Ok(Self::Gray8),
            "rgb8" => Ok(Self::Rgb8),
            "rgba8" => Ok(Self::Rgba8),
            _ => Err(VisionError::invalid("unknown image format")),
        }
    }

    pub fn channels(self) -> usize {
        match self {
            Self::Gray8 => 1,
            Self::Rgb8 => 3,
            Self::Rgba8 => 4,
        }
    }
}

/// Protocol v4 matte formats. Straight alpha, 0..=1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatteFormat {
    Gray8,
    Gray16,
    Gray32f,
}

impl MatteFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gray8 => "gray8",
            Self::Gray16 => "gray16",
            Self::Gray32f => "gray32f",
        }
    }

    pub fn parse(value: &str) -> VisionResult<Self> {
        match value {
            "gray8" => Ok(Self::Gray8),
            "gray16" => Ok(Self::Gray16),
            "gray32f" => Ok(Self::Gray32f),
            _ => Err(VisionError::invalid("unknown matte format")),
        }
    }

    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Gray8 => 1,
            Self::Gray16 => 2,
            Self::Gray32f => 4,
        }
    }
}

fn checked_pixels(width: u32, height: u32) -> VisionResult<usize> {
    if width == 0 || height == 0 {
        return Err(VisionError::invalid("image dimension must be positive"));
    }
    if width > MAX_WIDTH || height > MAX_HEIGHT {
        return Err(VisionError::invalid(
            "image dimension exceeds MAX_WIDTH/HEIGHT",
        ));
    }
    (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| VisionError::invalid("image pixel count overflowed"))
}

/// Dense host image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageBuffer {
    width: u32,
    height: u32,
    format: ImageFormat,
    data: Vec<u8>,
}

impl ImageBuffer {
    pub fn expected_len(width: u32, height: u32, format: ImageFormat) -> VisionResult<usize> {
        let pixels = checked_pixels(width, height)?;
        let bytes = pixels
            .checked_mul(format.channels())
            .ok_or_else(|| VisionError::invalid("image byte count overflowed"))?;
        if bytes > MAX_IMAGE_BYTES {
            return Err(VisionError::invalid("image exceeds MAX_IMAGE_BYTES"));
        }
        Ok(bytes)
    }

    pub fn new(width: u32, height: u32, format: ImageFormat, data: Vec<u8>) -> VisionResult<Self> {
        let expected = Self::expected_len(width, height, format)?;
        if data.len() != expected {
            return Err(VisionError::invalid(
                "image data length does not match size",
            ));
        }
        Ok(Self {
            width,
            height,
            format,
            data,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> ImageFormat {
        self.format
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// CPU reference invert for 8-bit packed formats.
    pub fn invert_cpu(&self) -> VisionResult<Self> {
        let mut out = Vec::with_capacity(self.data.len());
        for value in &self.data {
            out.push(255u8.saturating_sub(*value));
        }
        Self::new(self.width, self.height, self.format, out)
    }

    /// CPU reference: Rec. 601 luma as a gray8 matte, straight alpha.
    pub fn to_matte_cpu(&self) -> VisionResult<MattePlane> {
        let pixels = checked_pixels(self.width, self.height)?;
        let mut data = Vec::with_capacity(pixels);
        match self.format {
            ImageFormat::Gray8 => data.extend_from_slice(&self.data),
            ImageFormat::Rgb8 | ImageFormat::Rgba8 => {
                let stride = self.format.channels();
                for pixel in self.data.chunks_exact(stride) {
                    let r = *pixel
                        .first()
                        .ok_or_else(|| VisionError::invalid("rgb pixel is truncated"))?;
                    let g = *pixel
                        .get(1)
                        .ok_or_else(|| VisionError::invalid("rgb pixel is truncated"))?;
                    let b = *pixel
                        .get(2)
                        .ok_or_else(|| VisionError::invalid("rgb pixel is truncated"))?;
                    let luma =
                        (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
                    let luma_u8 = u8::try_from(luma)
                        .map_err(|_| VisionError::invalid("luma does not fit gray8"))?;
                    data.push(luma_u8);
                }
            }
        }
        MattePlane::new(self.width, self.height, MatteFormat::Gray8, data)
    }
}

/// Protocol v4 gray matte. Values represent straight alpha in 0..=1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MattePlane {
    width: u32,
    height: u32,
    format: MatteFormat,
    data: Vec<u8>,
}

impl MattePlane {
    pub fn expected_len(width: u32, height: u32, format: MatteFormat) -> VisionResult<usize> {
        let pixels = checked_pixels(width, height)?;
        let bytes = pixels
            .checked_mul(format.bytes_per_pixel())
            .ok_or_else(|| VisionError::invalid("matte byte count overflowed"))?;
        if bytes > MAX_IMAGE_BYTES {
            return Err(VisionError::invalid("matte exceeds MAX_IMAGE_BYTES"));
        }
        Ok(bytes)
    }

    pub fn new(width: u32, height: u32, format: MatteFormat, data: Vec<u8>) -> VisionResult<Self> {
        let expected = Self::expected_len(width, height, format)?;
        if data.len() != expected {
            return Err(VisionError::invalid(
                "matte data length does not match size",
            ));
        }
        if format == MatteFormat::Gray32f {
            validate_gray32f(&data)?;
        }
        Ok(Self {
            width,
            height,
            format,
            data,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn format(&self) -> MatteFormat {
        self.format
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Straight alpha is required by protocol v4. Premultiplied input is rejected
    /// by this descriptor; callers must convert before constructing a plane.
    pub fn straight_alpha(&self) -> bool {
        true
    }
}

fn validate_gray32f(data: &[u8]) -> VisionResult<()> {
    if data.len() % 4 != 0 {
        return Err(VisionError::invalid("gray32f matte length is not aligned"));
    }
    for chunk in data.chunks_exact(4) {
        let bytes: [u8; 4] = chunk
            .try_into()
            .map_err(|_| VisionError::invalid("gray32f sample is truncated"))?;
        let value = f32::from_le_bytes(bytes);
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(VisionError::invalid(
                "gray32f matte value must be finite and in 0..=1",
            ));
        }
    }
    Ok(())
}
