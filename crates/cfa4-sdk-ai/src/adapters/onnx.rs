// SPDX-License-Identifier: MIT OR Apache-2.0
//! ONNX Runtime adapter contract. F3 never loads the donor runtime.

use cfa4_sdk_core::ConnectionKind;

use crate::AiResult;
use crate::backend::{BackendProbe, InferenceAdapter, refuse_donor, refuse_download, unavailable};
use crate::tensor::Tensor;

/// Optional-runtime ONNX Runtime adapter.
#[derive(Debug, Default, Clone, Copy)]
pub struct OnnxRuntimeAdapter;

impl OnnxRuntimeAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl InferenceAdapter for OnnxRuntimeAdapter {
    fn donor_id(&self) -> &'static str {
        "onnxruntime"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::OptionalRuntime
    }

    fn probe(&self) -> BackendProbe {
        unavailable("ONNX Runtime is not started by the SDK")
    }

    fn load_local(&self, _weights: &[u8]) -> AiResult<()> {
        Err(refuse_download())
    }

    fn infer(&self, _input: &Tensor) -> AiResult<Tensor> {
        Err(refuse_donor("ONNX Runtime"))
    }
}
