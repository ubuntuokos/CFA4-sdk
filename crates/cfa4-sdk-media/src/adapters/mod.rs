// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for media donors. Probe never starts a runtime.

mod ffmpeg;
mod gstreamer;
mod mlt;
mod otio;

use cfa4_sdk_core::ConnectionKind;

use crate::{MediaError, MediaResult, Timeline, VideoFrame};

pub use ffmpeg::FfmpegAdapter;
pub use gstreamer::GstreamerAdapter;
pub use mlt::MltAdapter;
pub use otio::OtioAdapter;

/// Result of a local probe. `started_runtime` stays false unless a later
/// explicit process launch is added by a worker, which F2 does not do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProbe {
    pub available: bool,
    pub started_runtime: bool,
    pub detail: String,
}

/// Common adapter surface. Implementations never download a donor SDK.
pub trait MediaAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> ConnectionKind;
    fn probe(&self) -> AdapterProbe;
    fn invert(&self, frame: &VideoFrame) -> MediaResult<VideoFrame>;
}

fn unavailable(detail: &str) -> AdapterProbe {
    AdapterProbe {
        available: false,
        started_runtime: false,
        detail: detail.to_string(),
    }
}

fn refuse_donor(name: &str) -> MediaError {
    MediaError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F2 does not start it"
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

impl MediaAdapter for CpuRefAdapter {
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

    fn invert(&self, frame: &VideoFrame) -> MediaResult<VideoFrame> {
        frame.invert_cpu()
    }
}

/// Shared timeline helpers used by the OTIO adapter.
pub fn encode_otio(timeline: &Timeline) -> MediaResult<String> {
    timeline.to_otio_json()
}

pub fn decode_otio(text: &str) -> MediaResult<Timeline> {
    Timeline::from_otio_json(text)
}
