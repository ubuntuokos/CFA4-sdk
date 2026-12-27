// SPDX-License-Identifier: MIT OR Apache-2.0
//! llama.cpp adapter contract. Existing manifest v8 and protocol v5 stream
//! stay unchanged. F3 never starts a llama.cpp child process.

use cfa4_sdk_core::ConnectionKind;

use crate::backend::{BackendProbe, InferenceAdapter, refuse_donor, refuse_download, unavailable};
use crate::tensor::Tensor;
use crate::{
    AiResult, LLAMACPP_MANIFEST_VERSION, LLAMACPP_PROTOCOL_VERSION, LLAMACPP_STREAM_FEATURE,
};

/// External-process llama.cpp adapter.
#[derive(Debug, Default, Clone, Copy)]
pub struct LlamaCppAdapter;

impl LlamaCppAdapter {
    pub fn new() -> Self {
        Self
    }

    pub fn protocol_version(&self) -> u32 {
        LLAMACPP_PROTOCOL_VERSION
    }

    pub fn manifest_version(&self) -> u32 {
        LLAMACPP_MANIFEST_VERSION
    }

    pub fn stream_feature(&self) -> &'static str {
        LLAMACPP_STREAM_FEATURE
    }

    pub fn runtime_kind(&self) -> &'static str {
        "llamacpp"
    }
}

impl InferenceAdapter for LlamaCppAdapter {
    fn donor_id(&self) -> &'static str {
        "llamacpp"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> BackendProbe {
        unavailable("llama.cpp is not started by the SDK")
    }

    fn load_local(&self, _weights: &[u8]) -> AiResult<()> {
        Err(refuse_download())
    }

    fn infer(&self, _input: &Tensor) -> AiResult<Tensor> {
        Err(refuse_donor("llama.cpp"))
    }
}
