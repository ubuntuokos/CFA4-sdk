// SPDX-License-Identifier: MIT OR Apache-2.0
//! Descriptor, grant and permission-boundary checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_device::{
    DeviceCapability, DeviceDescriptor, DeviceError, DeviceKind, DeviceSession, HostGrant,
    MockDiscovery,
};

fn camera() -> DeviceDescriptor {
    DeviceDescriptor::new(
        "cam-1",
        "libcamera",
        DeviceKind::Camera,
        "Mock camera",
        vec![DeviceCapability::new("capture").unwrap()],
    )
    .unwrap()
}

#[test]
fn descriptor_round_trip() {
    let descriptor = camera();
    assert_eq!(descriptor.id(), "cam-1");
    assert_eq!(descriptor.kind().as_str(), "camera");
    assert_eq!(DeviceKind::parse("midi").unwrap(), DeviceKind::Midi);
}

#[test]
fn missing_grant_is_denied() {
    let err = DeviceSession::bind(camera(), None).unwrap_err();
    assert!(matches!(err, DeviceError::Denied { .. }));
}

#[test]
fn mismatched_grant_is_denied() {
    let grant = HostGrant::new("other-cam", "token-1").unwrap();
    let err = DeviceSession::bind(camera(), Some(grant)).unwrap_err();
    assert!(matches!(err, DeviceError::Denied { .. }));
}

#[test]
fn matching_grant_binds_without_opening() {
    let grant = HostGrant::new("cam-1", "token-1").unwrap();
    let session = DeviceSession::bind(camera(), Some(grant)).unwrap();
    assert_eq!(session.query_capabilities().len(), 1);
}

#[test]
fn hostile_descriptor_fields_are_rejected() {
    assert!(DeviceDescriptor::new("", "libcamera", DeviceKind::Camera, "x", vec![]).is_err());
    assert!(DeviceDescriptor::new("cam 1", "libcamera", DeviceKind::Camera, "x", vec![]).is_err());
    assert!(HostGrant::new("cam-1", "").is_err());
    assert!(DeviceKind::parse("gpu").is_err());
}

#[test]
fn mock_discovery_lists_inserted_devices() {
    let mut discovery = MockDiscovery::new();
    discovery.insert(camera()).unwrap();
    assert_eq!(discovery.list().len(), 1);
}
