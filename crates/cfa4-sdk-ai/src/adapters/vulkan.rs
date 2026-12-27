// SPDX-License-Identifier: MIT OR Apache-2.0
//! Vulkan Compute adapter contract. Vendor-neutral GPU path; F3 does not
//! create a Vulkan instance.

use cfa4_sdk_core::ConnectionKind;

use crate::AiResult;
use crate::backend::{BackendProbe, ComputeBackend, refuse_donor, unavailable};
use crate::device::{DeviceDescriptor, DeviceVendor, MemoryDescriptor};

/// Optional Vulkan Compute backend adapter.
#[derive(Debug, Default, Clone, Copy)]
pub struct VulkanComputeAdapter;

impl VulkanComputeAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    pub fn donor_id(&self) -> &'static str {
        "vulkan-compute"
    }
}

impl ComputeBackend for VulkanComputeAdapter {
    fn backend_id(&self) -> &'static str {
        "vulkan-compute"
    }

    fn vendor(&self) -> DeviceVendor {
        // Vulkan is vendor-neutral; the descriptor uses CPU until a measured
        // device is supplied by a later worker.
        DeviceVendor::Cpu
    }

    fn probe(&self) -> BackendProbe {
        unavailable("Vulkan Compute is not started by the SDK")
    }

    fn devices(&self) -> AiResult<Vec<DeviceDescriptor>> {
        Ok(Vec::new())
    }

    fn allocate(&self, _memory: &MemoryDescriptor) -> AiResult<Vec<u8>> {
        Err(refuse_donor("Vulkan Compute"))
    }
}
