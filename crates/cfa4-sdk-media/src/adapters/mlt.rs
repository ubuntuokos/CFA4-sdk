// SPDX-License-Identifier: MIT OR Apache-2.0
//! MLT adapter contract. The donor stays in a separate process.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, MediaAdapter, refuse_donor, unavailable};
use crate::{MediaResult, VideoFrame};

/// External-process MLT adapter. F2 never spawns `melt`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MltAdapter;

impl MltAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl MediaAdapter for MltAdapter {
    fn donor_id(&self) -> &'static str {
        "mlt"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("MLT is not started by the SDK")
    }

    fn invert(&self, _frame: &VideoFrame) -> MediaResult<VideoFrame> {
        Err(refuse_donor("MLT"))
    }
}
