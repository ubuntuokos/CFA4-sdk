// SPDX-License-Identifier: MIT OR Apache-2.0
//! CPU reference backend, device probe and vendor-neutral fallback.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_ai::adapters::CudaAdapter;
use cfa4_sdk_ai::{
    ComputeBackend, CpuRefBackend, CpuRefInference, DeviceProbe, DeviceVendor, InferenceAdapter,
    MemoryDescriptor, MemoryKind, negotiate_backend,
};

#[test]
fn cpu_probe_lists_only_cpu_without_gpu_evidence() {
    let devices = DeviceProbe::new().enumerate().unwrap();
    assert_eq!(devices.len(), 1);
    let cpu = devices.first().expect("cpu device");
    assert_eq!(cpu.vendor(), DeviceVendor::Cpu);
    assert_eq!(cpu.id(), "cpu-0");
}

#[test]
fn cpu_backend_allocates_host_memory() {
    let backend = CpuRefBackend::new();
    assert!(backend.probe().available);
    assert!(!backend.probe().started_runtime);
    let memory = MemoryDescriptor::new(MemoryKind::Host, 16, "cpu-0").unwrap();
    assert_eq!(backend.allocate(&memory).unwrap().len(), 16);
}

#[test]
fn hostile_memory_is_rejected() {
    assert!(MemoryDescriptor::new(MemoryKind::Host, 0, "cpu-0").is_err());
    assert!(MemoryDescriptor::new(MemoryKind::Host, 64 * 1024 * 1024 + 1, "cpu-0").is_err());
}

#[test]
fn gpu_request_falls_back_to_cpu_when_unmeasured() {
    let cpu = CpuRefBackend::new();
    let cuda = CudaAdapter::new();
    let chosen = negotiate_backend(DeviceVendor::Nvidia, &cpu, Some(&cuda)).unwrap();
    assert_eq!(chosen.backend_id(), "cpu-ref");
    assert_eq!(chosen.vendor(), DeviceVendor::Cpu);
}

#[test]
fn cpu_inference_scales_without_download() {
    let adapter = CpuRefInference::new();
    adapter.load_local(&[1, 2, 3]).unwrap();
    let input =
        cfa4_sdk_ai::Tensor::new(vec![2], cfa4_sdk_ai::TensorDType::F32, vec![1.0, 2.0]).unwrap();
    let out = adapter.infer(&input).unwrap();
    assert_eq!(out.data(), &[2.0, 4.0]);
}

#[test]
fn nvidia_path_requires_cpu_fallback_flag() {
    assert!(DeviceProbe::cpu_fallback_required(&[DeviceVendor::Nvidia]));
    assert!(!DeviceProbe::cpu_fallback_required(&[DeviceVendor::Cpu]));
}
