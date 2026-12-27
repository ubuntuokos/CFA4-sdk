// SPDX-License-Identifier: MIT OR Apache-2.0
//! Host tensors for the CPU reference path. Every size is hostile.

use crate::{AiError, AiResult};

/// Maximum tensor rank.
pub const MAX_RANK: usize = 8;
/// Maximum tensor payload.
pub const MAX_TENSOR_BYTES: usize = 64 * 1024 * 1024;

/// Element type used by the F3 reference path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TensorDType {
    F32,
}

impl TensorDType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::F32 => "f32",
        }
    }

    pub fn parse(value: &str) -> AiResult<Self> {
        match value {
            "f32" => Ok(Self::F32),
            _ => Err(AiError::invalid("unknown tensor dtype")),
        }
    }

    pub fn element_bytes(self) -> usize {
        match self {
            Self::F32 => 4,
        }
    }
}

/// Dense host tensor.
#[derive(Debug, Clone, PartialEq)]
pub struct Tensor {
    shape: Vec<u32>,
    dtype: TensorDType,
    data: Vec<f32>,
}

impl Tensor {
    pub fn new(shape: Vec<u32>, dtype: TensorDType, data: Vec<f32>) -> AiResult<Self> {
        let expected = expected_len(&shape, dtype)?;
        if data.len() != expected {
            return Err(AiError::invalid("tensor data length does not match shape"));
        }
        Ok(Self { shape, dtype, data })
    }

    pub fn zeros(shape: Vec<u32>, dtype: TensorDType) -> AiResult<Self> {
        let expected = expected_len(&shape, dtype)?;
        Ok(Self {
            shape,
            dtype,
            data: vec![0.0; expected],
        })
    }

    pub fn shape(&self) -> &[u32] {
        &self.shape
    }

    pub fn dtype(&self) -> TensorDType {
        self.dtype
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// CPU reference: scale every element. Used by the sample worker.
    pub fn scale_cpu(&self, factor: f32) -> AiResult<Self> {
        if !factor.is_finite() {
            return Err(AiError::invalid("scale factor must be finite"));
        }
        let mut out = Vec::with_capacity(self.data.len());
        for value in &self.data {
            if !value.is_finite() {
                return Err(AiError::invalid("tensor value must be finite"));
            }
            let scaled = value * factor;
            if !scaled.is_finite() {
                return Err(AiError::invalid("scaled tensor value overflowed"));
            }
            out.push(scaled);
        }
        Self::new(self.shape.clone(), self.dtype, out)
    }
}

fn expected_len(shape: &[u32], dtype: TensorDType) -> AiResult<usize> {
    if shape.is_empty() || shape.len() > MAX_RANK {
        return Err(AiError::invalid("tensor rank is out of range"));
    }
    let mut elements: usize = 1;
    for dim in shape {
        if *dim == 0 {
            return Err(AiError::invalid("tensor dimension must be positive"));
        }
        elements = elements
            .checked_mul(*dim as usize)
            .ok_or_else(|| AiError::invalid("tensor element count overflowed"))?;
    }
    let bytes = elements
        .checked_mul(dtype.element_bytes())
        .ok_or_else(|| AiError::invalid("tensor byte count overflowed"))?;
    if bytes > MAX_TENSOR_BYTES {
        return Err(AiError::invalid("tensor exceeds MAX_TENSOR_BYTES"));
    }
    Ok(elements)
}
