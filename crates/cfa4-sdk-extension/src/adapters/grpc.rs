// SPDX-License-Identifier: MIT OR Apache-2.0
//! gRPC adapter contract and length-prefixed frame parser. The SDK never
//! opens a channel.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, ExtensionAdapter, refuse_donor, unavailable};
use crate::{ExtensionError, ExtensionResult};

/// Upper bound for one gRPC data frame payload.
pub const MAX_GRPC_FRAME: usize = 1_048_576;

/// Parsed gRPC length-prefixed message. Compression is recorded, not applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrpcFrame {
    pub compressed: bool,
    pub payload: Vec<u8>,
}

/// Parse one gRPC message: 1-byte compressed flag and 4-byte big-endian length.
pub fn parse_grpc_frame(bytes: &[u8]) -> ExtensionResult<GrpcFrame> {
    if bytes.len() < 5 {
        return Err(ExtensionError::invalid("gRPC frame is truncated"));
    }
    let flag = *bytes
        .first()
        .ok_or_else(|| ExtensionError::invalid("gRPC frame is truncated"))?;
    if flag > 1 {
        return Err(ExtensionError::invalid("gRPC compressed flag is invalid"));
    }
    let len_bytes = bytes
        .get(1..5)
        .ok_or_else(|| ExtensionError::invalid("gRPC frame is truncated"))?;
    let mut len_arr = [0_u8; 4];
    len_arr.copy_from_slice(len_bytes);
    let declared = u32::from_be_bytes(len_arr) as usize;
    if declared > MAX_GRPC_FRAME {
        return Err(ExtensionError::limit("gRPC frame exceeds the size limit"));
    }
    let payload = bytes
        .get(5..)
        .ok_or_else(|| ExtensionError::invalid("gRPC frame is truncated"))?;
    if payload.len() != declared {
        return Err(ExtensionError::invalid(
            "gRPC frame length does not match payload",
        ));
    }
    Ok(GrpcFrame {
        compressed: flag == 1,
        payload: payload.to_vec(),
    })
}

/// Adapter-boundary gRPC contract. F7 validates frames only.
#[derive(Debug, Default, Clone, Copy)]
pub struct GrpcAdapter;

impl GrpcAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for GrpcAdapter {
    fn donor_id(&self) -> &'static str {
        "grpc"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("gRPC channels are not opened by the SDK")
    }

    fn start(&self) -> ExtensionResult<()> {
        Err(refuse_donor("gRPC"))
    }
}
