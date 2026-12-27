// SPDX-License-Identifier: MIT OR Apache-2.0
//! GStreamer adapter contract. No GStreamer headers or sources are linked.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, MediaAdapter, refuse_donor, unavailable};
use crate::{MediaResult, VideoFrame};

/// Optional GStreamer adapter. F2 records the contract only.
#[derive(Debug, Default, Clone, Copy)]
pub struct GstreamerAdapter;

impl GstreamerAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MediaAdapter for GstreamerAdapter {
    fn donor_id(&self) -> &'static str {
        "gstreamer"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("GStreamer is not started by the SDK")
    }

    fn invert(&self, _frame: &VideoFrame) -> MediaResult<VideoFrame> {
        Err(refuse_donor("GStreamer"))
    }
}
