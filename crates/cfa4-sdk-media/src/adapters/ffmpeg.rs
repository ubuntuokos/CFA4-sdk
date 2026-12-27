// SPDX-License-Identifier: MIT OR Apache-2.0
//! FFmpeg adapter contract. The donor stays in a separate process.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, MediaAdapter, refuse_donor, unavailable};
use crate::{MediaResult, VideoFrame};

/// External-process FFmpeg adapter. F2 never spawns `ffmpeg`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FfmpegAdapter;

impl FfmpegAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MediaAdapter for FfmpegAdapter {
    fn donor_id(&self) -> &'static str {
        "ffmpeg"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("FFmpeg is not started by the SDK")
    }

    fn invert(&self, _frame: &VideoFrame) -> MediaResult<VideoFrame> {
        Err(refuse_donor("FFmpeg"))
    }
}
