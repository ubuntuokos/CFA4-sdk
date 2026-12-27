// SPDX-License-Identifier: MIT OR Apache-2.0
//! MIDI adapter contract. The SDK never opens an ALSA sequencer.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary MIDI contract. F6 validates messages only.
#[derive(Debug, Default, Clone, Copy)]
pub struct MidiAdapter;

impl MidiAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for MidiAdapter {
    fn donor_id(&self) -> &'static str {
        "midi"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("MIDI ports are not opened by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("MIDI"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("MIDI"))
    }
}
