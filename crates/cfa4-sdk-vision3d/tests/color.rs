// SPDX-License-Identifier: MIT OR Apache-2.0
//! Colour, EXR channel and identity transform checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_vision3d::{ColorSpace, ColorTransform, ExrChannel, ExrSampleType, VisionError};

#[test]
fn identity_transform_keeps_rgb() {
    let transform = ColorTransform::new(ColorSpace::Rec709, ColorSpace::Rec709);
    assert_eq!(transform.apply_cpu_rgb8([1, 2, 3]).unwrap(), [1, 2, 3]);
}

#[test]
fn non_identity_transform_is_unsupported() {
    let transform = ColorTransform::new(ColorSpace::Rec709, ColorSpace::Linear);
    let err = transform.apply_cpu_rgb8([1, 2, 3]).unwrap_err();
    assert!(matches!(err, VisionError::Unsupported { .. }));
}

#[test]
fn hostile_exr_channel_name_is_rejected() {
    assert!(ExrChannel::new("", ExrSampleType::Half).is_err());
    assert!(ColorSpace::parse("not-a-space").is_err());
}
