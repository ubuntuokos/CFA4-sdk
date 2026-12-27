// SPDX-License-Identifier: MIT OR Apache-2.0
//! Donor adapters stay behind a process boundary and never autostart.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_ai::adapters::{
    CudaAdapter, CuvsAdapter, DeepStreamAdapter, LlamaCppAdapter, MiGraphXAdapter,
    NvImageCodecAdapter, NvidiaOpticalFlowAdapter, OnnxRuntimeAdapter, OpenVinoAdapter,
    RocmHipAdapter, TensorRtAdapter, TensorRtLlmAdapter, VulkanComputeAdapter,
};
use cfa4_sdk_ai::{AiError, ComputeBackend, InferenceAdapter, Tensor, TensorDType};
use cfa4_sdk_core::ConnectionKind;

fn sample() -> Tensor {
    Tensor::new(vec![1], TensorDType::F32, vec![1.0]).unwrap()
}

#[test]
fn inference_donors_do_not_autostart_or_download() {
    let adapters: [&dyn InferenceAdapter; 2] =
        [&OnnxRuntimeAdapter::new(), &LlamaCppAdapter::new()];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.started_runtime, "{}", adapter.donor_id());
        assert!(adapter.load_local(&[1]).is_err());
        let err = adapter.infer(&sample()).unwrap_err();
        assert!(matches!(err, AiError::Unsupported { .. }));
    }
}

#[test]
fn gpu_backends_do_not_claim_hardware() {
    let backends: [&dyn ComputeBackend; 11] = [
        &CudaAdapter::new(),
        &RocmHipAdapter::new(),
        &MiGraphXAdapter::new(),
        &OpenVinoAdapter::new(),
        &TensorRtAdapter::new(),
        &TensorRtLlmAdapter::new(),
        &DeepStreamAdapter::new(),
        &CuvsAdapter::new(),
        &NvImageCodecAdapter::new(),
        &NvidiaOpticalFlowAdapter::new(),
        &VulkanComputeAdapter::new(),
    ];
    for backend in backends {
        let probe = backend.probe();
        assert!(!probe.available, "{}", backend.backend_id());
        assert!(!probe.started_runtime, "{}", backend.backend_id());
        assert!(backend.devices().unwrap().is_empty());
    }
}

#[test]
fn connection_kinds_match_the_registry() {
    assert_eq!(
        OnnxRuntimeAdapter::new().connection(),
        ConnectionKind::OptionalRuntime
    );
    assert_eq!(
        LlamaCppAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        DeepStreamAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        VulkanComputeAdapter::new().connection(),
        ConnectionKind::Adapter
    );
    assert_eq!(
        CudaAdapter::new().connection(),
        ConnectionKind::OptionalRuntime
    );
}
