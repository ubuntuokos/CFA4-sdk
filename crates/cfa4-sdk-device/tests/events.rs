// SPDX-License-Identifier: MIT OR Apache-2.0
//! MIDI, OSC, V4L2, USB, PTP, HID and GenICam validators plus hostile input.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_device::{
    parse_genicam_feature, parse_hid_report, parse_midi, parse_osc, parse_ptp_container,
    parse_usb_device_descriptor, parse_v4l2_format,
};

#[test]
fn midi_note_on_is_accepted() {
    let message = parse_midi(&[0x90, 60, 100]).unwrap();
    assert_eq!(message.status, 0x90);
    assert_eq!(message.data, vec![60, 100]);
}

#[test]
fn midi_hostile_input_is_rejected() {
    assert!(parse_midi(&[]).is_err());
    assert!(parse_midi(&[0x90, 60]).is_err());
    assert!(parse_midi(&[0x90, 0x80, 1]).is_err());
    assert!(parse_midi(&[0x40, 1, 2]).is_err());
}

#[test]
fn osc_int_message_is_accepted() {
    let mut packet = Vec::new();
    packet.extend_from_slice(b"/gain\0\0\0");
    packet.extend_from_slice(b",i\0\0");
    packet.extend_from_slice(&7_i32.to_be_bytes());
    let message = parse_osc(&packet).unwrap();
    assert_eq!(message.address, "/gain");
    assert_eq!(message.ints, vec![7]);
}

#[test]
fn osc_hostile_input_is_rejected() {
    assert!(parse_osc(b"gain").is_err());
    assert!(parse_osc(b"/gain\0\0").is_err());
    let mut packet = Vec::new();
    packet.extend_from_slice(b"gain\0\0\0\0");
    packet.extend_from_slice(b",i\0\0");
    packet.extend_from_slice(&1_i32.to_be_bytes());
    assert!(parse_osc(&packet).is_err());
}

#[test]
fn v4l2_format_is_validated() {
    let format = parse_v4l2_format("YUYV", 1920, 1080).unwrap();
    assert_eq!(format.width, 1920);
    assert!(parse_v4l2_format("YUY", 1920, 1080).is_err());
    assert!(parse_v4l2_format("YUYV", 0, 1080).is_err());
}

#[test]
fn usb_descriptor_is_validated() {
    let mut bytes = [0_u8; 18];
    bytes[0] = 18;
    bytes[1] = 1;
    bytes[8] = 0x34;
    bytes[9] = 0x12;
    bytes[10] = 0x78;
    bytes[11] = 0x56;
    let descriptor = parse_usb_device_descriptor(&bytes).unwrap();
    assert_eq!(descriptor.vendor_id, 0x1234);
    assert_eq!(descriptor.product_id, 0x5678);
    assert!(parse_usb_device_descriptor(&bytes[..10]).is_err());
    bytes[1] = 2;
    assert!(parse_usb_device_descriptor(&bytes).is_err());
}

#[test]
fn ptp_container_is_validated() {
    let mut bytes = vec![0_u8; 12];
    bytes[0..4].copy_from_slice(&12_u32.to_le_bytes());
    bytes[4..6].copy_from_slice(&1_u16.to_le_bytes());
    bytes[6..8].copy_from_slice(&0x1001_u16.to_le_bytes());
    bytes[8..12].copy_from_slice(&9_u32.to_le_bytes());
    let container = parse_ptp_container(&bytes).unwrap();
    assert_eq!(container.container_type, 1);
    assert_eq!(container.transaction_id, 9);
    assert!(parse_ptp_container(&bytes[..8]).is_err());
    bytes[4] = 9;
    assert!(parse_ptp_container(&bytes).is_err());
}

#[test]
fn hid_and_genicam_hostile_input() {
    let report = parse_hid_report(&[1, 2, 3], true).unwrap();
    assert_eq!(report.report_id, Some(1));
    assert!(parse_hid_report(&[], false).is_err());
    assert!(parse_genicam_feature("Gain").is_ok());
    assert!(parse_genicam_feature("1Gain").is_err());
    assert!(parse_genicam_feature("").is_err());
}
