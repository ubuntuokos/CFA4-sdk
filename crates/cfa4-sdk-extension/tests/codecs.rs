// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hostile Protobuf, gRPC and Lua inputs.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_extension::{decode_protobuf, parse_grpc_frame, scan_lua_source};

#[test]
fn protobuf_varint_field_roundtrip() {
    // field 1, wire 0, value 150 => 0x08 0x96 0x01
    let fields = decode_protobuf(&[0x08, 0x96, 0x01]).unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].number, 1);
    assert_eq!(fields[0].wire, 0);
}

#[test]
fn protobuf_hostile_input_is_rejected() {
    assert!(decode_protobuf(&[0x08]).is_err());
    assert!(decode_protobuf(&[0x00, 0x01]).is_err());
    assert!(decode_protobuf(&[0x0b, 0x00]).is_err());
    assert!(decode_protobuf(&[0x0f]).is_err());
    let mut huge = vec![0x0a, 0x80, 0x80, 0x80, 0x80, 0x08];
    huge.extend(std::iter::repeat_n(0, 8));
    assert!(decode_protobuf(&huge).is_err());
}

#[test]
fn grpc_frame_is_accepted() {
    let mut frame = vec![0, 0, 0, 0, 3];
    frame.extend_from_slice(b"abc");
    let parsed = parse_grpc_frame(&frame).unwrap();
    assert!(!parsed.compressed);
    assert_eq!(parsed.payload, b"abc");
}

#[test]
fn grpc_hostile_input_is_rejected() {
    assert!(parse_grpc_frame(&[]).is_err());
    assert!(parse_grpc_frame(&[0, 0, 0, 0]).is_err());
    assert!(parse_grpc_frame(&[2, 0, 0, 0, 0]).is_err());
    assert!(parse_grpc_frame(&[0, 0, 0, 0, 2, b'a']).is_err());
    let mut oversized = vec![0, 0, 0x20, 0, 0];
    oversized.extend(std::iter::repeat_n(0, 16));
    assert!(parse_grpc_frame(&oversized).is_err());
}

#[test]
fn lua_safe_source_is_accepted() {
    let scan = scan_lua_source("local x = 1\nreturn x\n").unwrap();
    assert!(scan.identifiers >= 3);
}

#[test]
fn lua_hostile_source_is_rejected() {
    assert!(scan_lua_source("os.execute('id')").is_err());
    assert!(scan_lua_source("io.open('/etc/passwd')").is_err());
    assert!(scan_lua_source("require('socket')").is_err());
    assert!(scan_lua_source("package.loadlib('x','y')").is_err());
    assert!(scan_lua_source("debug.getinfo(1)").is_err());
    assert!(scan_lua_source("dofile('x')").is_err());
    assert!(scan_lua_source("\u{1b}Lua").is_err());
    assert!(scan_lua_source("\"unterminated").is_err());
}

#[test]
fn lua_forbidden_names_inside_strings_are_allowed() {
    assert!(scan_lua_source("local s = \"os.execute\"").is_ok());
    assert!(scan_lua_source("-- os.execute\nreturn 1").is_ok());
}
