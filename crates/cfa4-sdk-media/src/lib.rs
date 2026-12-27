// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 Media SDK: frame and timeline descriptors plus donor adapter
//! contracts. Donor source never enters this crate. External runtimes are
//! never started automatically.

pub mod adapters;
mod frame;
mod timeline;

use std::fmt;

pub use frame::{
    MAX_FRAME_BYTES, MAX_HEIGHT, MAX_WIDTH, PixelFormat, RationalTime, Timecode, Timestamp,
    VideoFrame,
};
pub use timeline::{MAX_SEGMENTS, Timeline, TimelineSegment};

/// Recoverable media SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaError {
    Invalid { message: String },
    Unsupported { message: String },
}

impl MediaError {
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

impl fmt::Display for MediaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message } | Self::Unsupported { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for MediaError {}

pub type MediaResult<T> = Result<T, MediaError>;
