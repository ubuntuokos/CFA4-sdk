// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 Vision and 3D SDK: image, colour, scene, geometry, material and
//! ray descriptors plus adapter contracts. Donor source never enters this
//! crate. External runtimes are never started automatically.
//!
//! Protocol v4 `matte` / `recurrent` / `seek` stay unchanged. This crate
//! only describes the same gray matte formats and sequence features.

pub mod adapters;
mod color;
mod image;
mod scene3d;

use std::fmt;

pub use color::{ColorSpace, ColorTransform, ExrChannel, ExrSampleType};
pub use image::{
    ImageBuffer, ImageFormat, MAX_HEIGHT, MAX_IMAGE_BYTES, MAX_WIDTH, MatteFormat, MattePlane,
};
pub use scene3d::{Hit, MAX_INDICES, MAX_MESHES, MAX_VERTICES, Material, Mesh, Ray, Scene3d, Vec3};

/// Recoverable vision SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisionError {
    Invalid { message: String },
    Unsupported { message: String },
}

impl VisionError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }
}

impl fmt::Display for VisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message } | Self::Unsupported { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for VisionError {}

pub type VisionResult<T> = Result<T, VisionError>;

/// Protocol version that introduced matte, recurrent and seek.
pub const MATTE_PROTOCOL_VERSION: u32 = 4;
/// Protocol v4 feature: gray matte output, straight alpha, 0..=1.
pub const MATTE_FEATURE: &str = "matte";
/// Protocol v4 feature: state between frames, honours `run.sequence`.
pub const RECURRENT_FEATURE: &str = "recurrent";
/// Protocol v4 feature: restart from reset or recover.
pub const SEEK_FEATURE: &str = "seek";
/// Protocol v4 error when recurrent state does not match the request.
pub const STATE_STALE_ERROR: &str = "state_stale";
