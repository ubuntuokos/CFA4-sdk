// SPDX-License-Identifier: MIT OR Apache-2.0
//! Frame, pixel format, timestamp and hostile dimension checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_media::{MediaError, PixelFormat, RationalTime, Timecode, Timestamp, VideoFrame};

#[test]
fn rgb8_frame_round_trip_bytes() {
    let data = vec![1, 2, 3, 4, 5, 6];
    let frame = VideoFrame::new(
        2,
        1,
        PixelFormat::Rgb8,
        Timestamp::from_ticks(0, 24).unwrap(),
        data.clone(),
    )
    .unwrap();
    assert_eq!(frame.width(), 2);
    assert_eq!(frame.height(), 1);
    assert_eq!(frame.byte_len(), 6);
    assert_eq!(frame.data(), data.as_slice());
}

#[test]
fn zero_dimension_is_rejected() {
    let err = VideoFrame::new(
        0,
        1,
        PixelFormat::Rgb8,
        Timestamp::from_ticks(0, 24).unwrap(),
        Vec::new(),
    )
    .unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
}

#[test]
fn hostile_dimension_overflow_is_rejected() {
    let err = VideoFrame::expected_len(u32::MAX, u32::MAX, PixelFormat::Rgba8).unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
}

#[test]
fn oversized_frame_is_rejected() {
    let err = VideoFrame::new(
        8192,
        8192,
        PixelFormat::Rgba8,
        Timestamp::from_ticks(0, 1).unwrap(),
        vec![0; 16],
    )
    .unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
}

#[test]
fn mismatched_buffer_length_is_rejected() {
    let err = VideoFrame::new(
        2,
        2,
        PixelFormat::Rgb8,
        Timestamp::from_ticks(0, 24).unwrap(),
        vec![0; 3],
    )
    .unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
}

#[test]
fn timestamp_zero_rate_is_rejected() {
    assert!(Timestamp::from_ticks(1, 0).is_err());
    assert!(RationalTime::new(1, 0).is_err());
}

#[test]
fn timecode_round_trip() {
    let tc = Timecode::parse("01:02:03:04", 24, false).unwrap();
    assert_eq!(tc.to_smpte(), "01:02:03:04");
    let ticks = tc.to_ticks().unwrap();
    let back = Timecode::from_ticks(ticks, 24, false).unwrap();
    assert_eq!(back.to_smpte(), "01:02:03:04");
}

#[test]
fn drop_frame_separator_is_preserved() {
    let tc = Timecode::parse("00:01:00;02", 30, true).unwrap();
    assert_eq!(tc.to_smpte(), "00:01:00;02");
}

#[test]
fn invalid_timecode_is_rejected() {
    assert!(Timecode::parse("99:99:99:99", 24, false).is_err());
    assert!(Timecode::parse("not-a-timecode", 24, false).is_err());
}
