// SPDX-License-Identifier: MIT OR Apache-2.0
//! OpenTimelineIO adapter contract. Timeline JSON is handled locally; the
//! donor library is not linked.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, MediaAdapter, decode_otio, encode_otio, refuse_donor, unavailable};
use crate::{MediaResult, Timeline, VideoFrame};

/// OTIO bridge adapter. Encoding does not load the donor runtime.
#[derive(Debug, Default, Clone, Copy)]
pub struct OtioAdapter;

impl OtioAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn encode_timeline(&self, timeline: &Timeline) -> MediaResult<String> {
        encode_otio(timeline)
    }

    pub fn decode_timeline(&self, text: &str) -> MediaResult<Timeline> {
        decode_otio(text)
    }
}

impl MediaAdapter for OtioAdapter {
    fn donor_id(&self) -> &'static str {
        "opentimelineio"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("OpenTimelineIO runtime is not started by the SDK")
    }

    fn invert(&self, _frame: &VideoFrame) -> MediaResult<VideoFrame> {
        Err(refuse_donor("OpenTimelineIO"))
    }
}
