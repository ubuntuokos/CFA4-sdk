// SPDX-License-Identifier: MIT OR Apache-2.0
//! Tensor bounds and CPU scale. Hostile sizes must fail.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_ai::{AiError, Tensor, TensorDType};

#[test]
fn scale_cpu_doubles_values() {
    let tensor = Tensor::new(vec![2], TensorDType::F32, vec![1.5, -2.0]).unwrap();
    let out = tensor.scale_cpu(2.0).unwrap();
    assert_eq!(out.data(), &[3.0, -4.0]);
}

#[test]
fn hostile_shapes_are_rejected() {
    assert!(Tensor::new(vec![], TensorDType::F32, vec![]).is_err());
    assert!(Tensor::new(vec![0], TensorDType::F32, vec![]).is_err());
    assert!(Tensor::new(vec![2], TensorDType::F32, vec![1.0]).is_err());
    assert!(Tensor::zeros(vec![u32::MAX, u32::MAX, u32::MAX], TensorDType::F32).is_err());
}

#[test]
fn non_finite_values_are_rejected() {
    let tensor = Tensor::new(vec![1], TensorDType::F32, vec![f32::NAN]).unwrap();
    let err = tensor.scale_cpu(2.0).unwrap_err();
    assert!(matches!(err, AiError::Invalid { .. }));
}
