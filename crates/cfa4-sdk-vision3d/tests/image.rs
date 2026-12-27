// SPDX-License-Identifier: MIT OR Apache-2.0
//! Image, matte and hostile dimension checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_vision3d::{ImageBuffer, ImageFormat, MatteFormat, MattePlane, VisionError};

#[test]
fn rgb8_invert_round_trip() {
    let image = ImageBuffer::new(1, 1, ImageFormat::Rgb8, vec![10, 20, 30]).unwrap();
    let inverted = image.invert_cpu().unwrap();
    assert_eq!(inverted.data(), &[245, 235, 225]);
}

#[test]
fn rgb8_to_gray8_matte() {
    let image = ImageBuffer::new(1, 1, ImageFormat::Rgb8, vec![255, 255, 255]).unwrap();
    let matte = image.to_matte_cpu().unwrap();
    assert_eq!(matte.format(), MatteFormat::Gray8);
    assert!(matte.straight_alpha());
    assert_eq!(matte.data(), &[255]);
}

#[test]
fn hostile_image_sizes_are_rejected() {
    assert!(ImageBuffer::new(0, 1, ImageFormat::Rgb8, Vec::new()).is_err());
    assert!(ImageBuffer::expected_len(u32::MAX, u32::MAX, ImageFormat::Rgba8).is_err());
    assert!(ImageBuffer::new(1, 1, ImageFormat::Rgb8, vec![1, 2]).is_err());
}

#[test]
fn gray32f_out_of_range_is_rejected() {
    let nan = f32::NAN.to_le_bytes().to_vec();
    let err = MattePlane::new(1, 1, MatteFormat::Gray32f, nan).unwrap_err();
    assert!(matches!(err, VisionError::Invalid { .. }));
    let over = 1.5f32.to_le_bytes().to_vec();
    assert!(MattePlane::new(1, 1, MatteFormat::Gray32f, over).is_err());
}

#[test]
fn v4_matte_formats_parse() {
    assert_eq!(MatteFormat::parse("gray8").unwrap(), MatteFormat::Gray8);
    assert_eq!(MatteFormat::parse("gray16").unwrap(), MatteFormat::Gray16);
    assert_eq!(MatteFormat::parse("gray32f").unwrap(), MatteFormat::Gray32f);
}
