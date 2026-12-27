// SPDX-License-Identifier: MIT OR Apache-2.0
//! Protocol Buffers adapter contract and bounded wire decoder. The SDK
//! never runs `protoc` and never loads generated donor code.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, ExtensionAdapter, refuse_donor, unavailable};
use crate::{ExtensionError, ExtensionResult};

/// Upper bound for one protobuf message.
pub const MAX_PROTO_BYTES: usize = 1_048_576;
/// Upper bound for decoded fields.
pub const MAX_PROTO_FIELDS: usize = 4_096;

/// One decoded protobuf field. Groups and unknown wire types are rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtoField {
    pub number: u32,
    pub wire: u8,
    pub value: Vec<u8>,
}

/// Decode a protobuf message with hostile-input bounds.
pub fn decode_protobuf(bytes: &[u8]) -> ExtensionResult<Vec<ProtoField>> {
    if bytes.len() > MAX_PROTO_BYTES {
        return Err(ExtensionError::limit(
            "protobuf message exceeds the size limit",
        ));
    }
    let mut offset = 0;
    let mut fields = Vec::new();
    while offset < bytes.len() {
        if fields.len() >= MAX_PROTO_FIELDS {
            return Err(ExtensionError::limit("too many protobuf fields"));
        }
        let (key, next) = read_varint(bytes, offset)?;
        offset = next;
        let number = (key >> 3) as u32;
        let wire = (key & 0x07) as u8;
        if number == 0 {
            return Err(ExtensionError::invalid("protobuf field number is zero"));
        }
        let value = match wire {
            0 => {
                let (varint, after) = read_varint(bytes, offset)?;
                offset = after;
                varint.to_le_bytes().to_vec()
            }
            1 => take(bytes, &mut offset, 8)?,
            2 => {
                let (len, after) = read_varint(bytes, offset)?;
                offset = after;
                let len = usize::try_from(len)
                    .map_err(|_| ExtensionError::invalid("protobuf length is invalid"))?;
                if len > MAX_PROTO_BYTES {
                    return Err(ExtensionError::limit(
                        "protobuf length-delimited field is too large",
                    ));
                }
                take(bytes, &mut offset, len)?
            }
            5 => take(bytes, &mut offset, 4)?,
            _ => {
                return Err(ExtensionError::invalid("protobuf wire type is unsupported"));
            }
        };
        fields.push(ProtoField {
            number,
            wire,
            value,
        });
    }
    Ok(fields)
}

fn read_varint(bytes: &[u8], mut offset: usize) -> ExtensionResult<(u64, usize)> {
    let mut value = 0_u64;
    for shift in 0..10 {
        let byte = *bytes
            .get(offset)
            .ok_or_else(|| ExtensionError::invalid("protobuf varint is truncated"))?;
        offset = offset
            .checked_add(1)
            .ok_or_else(|| ExtensionError::invalid("protobuf offset overflow"))?;
        let low = u64::from(byte & 0x7f);
        let shifted = low
            .checked_shl(shift * 7)
            .ok_or_else(|| ExtensionError::invalid("protobuf varint overflow"))?;
        value |= shifted;
        if byte & 0x80 == 0 {
            return Ok((value, offset));
        }
    }
    Err(ExtensionError::invalid("protobuf varint is too long"))
}

fn take(bytes: &[u8], offset: &mut usize, len: usize) -> ExtensionResult<Vec<u8>> {
    let end = offset
        .checked_add(len)
        .ok_or_else(|| ExtensionError::invalid("protobuf offset overflow"))?;
    let slice = bytes
        .get(*offset..end)
        .ok_or_else(|| ExtensionError::invalid("protobuf field is truncated"))?;
    *offset = end;
    Ok(slice.to_vec())
}

/// Adapter-boundary Protocol Buffers contract. F7 validates wire format only.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProtobufAdapter;

impl ProtobufAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for ProtobufAdapter {
    fn donor_id(&self) -> &'static str {
        "protobuf"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("protoc is not started by the SDK")
    }

    fn start(&self) -> ExtensionResult<()> {
        Err(refuse_donor("Protocol Buffers"))
    }
}
