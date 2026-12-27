// SPDX-License-Identifier: MIT OR Apache-2.0
//! Donor adapters stay behind a process boundary and never open hardware.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_core::ConnectionKind;
use cfa4_sdk_device::adapters::{
    DeviceAdapter, GenicamAdapter, HidapiAdapter, LibcameraAdapter, Libgphoto2Adapter,
    LibusbAdapter, MidiAdapter, MockDeviceAdapter, OscAdapter, PtpAdapter, V4l2Adapter,
};
use cfa4_sdk_device::{DeviceCapability, DeviceDescriptor, DeviceError, DeviceKind, HostGrant};

fn camera() -> DeviceDescriptor {
    DeviceDescriptor::new(
        "cam-1",
        "device-mock",
        DeviceKind::Camera,
        "Mock camera",
        vec![DeviceCapability::new("capture").unwrap()],
    )
    .unwrap()
}

#[test]
fn mock_adapter_discovers_without_opening() {
    let mut adapter = MockDeviceAdapter::new();
    adapter.insert(camera()).unwrap();
    let probe = adapter.probe();
    assert!(probe.available);
    assert!(!probe.opened_device);
    assert_eq!(adapter.discover().unwrap().len(), 1);
    let grant = HostGrant::new("cam-1", "token-1").unwrap();
    let session = adapter.bind(camera(), Some(grant)).unwrap();
    assert_eq!(session.descriptor().id(), "cam-1");
}

#[test]
fn mock_adapter_denies_missing_grant() {
    let adapter = MockDeviceAdapter::new();
    let err = adapter.bind(camera(), None).unwrap_err();
    assert!(matches!(err, DeviceError::Denied { .. }));
}

#[test]
fn donor_adapters_do_not_open_devices() {
    let adapters: [&dyn DeviceAdapter; 9] = [
        &LibcameraAdapter::new(),
        &Libgphoto2Adapter::new(),
        &V4l2Adapter::new(),
        &GenicamAdapter::new(),
        &LibusbAdapter::new(),
        &HidapiAdapter::new(),
        &MidiAdapter::new(),
        &OscAdapter::new(),
        &PtpAdapter::new(),
    ];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.opened_device, "{}", adapter.donor_id());
        let err = adapter.discover().unwrap_err();
        assert!(matches!(err, DeviceError::Unsupported { .. }));
        let denied = adapter.bind(camera(), None).unwrap_err();
        assert!(matches!(denied, DeviceError::Denied { .. }));
    }
}

#[test]
fn lgpl_donors_are_external_process() {
    assert_eq!(
        LibcameraAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        Libgphoto2Adapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        LibusbAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(V4l2Adapter::new().connection(), ConnectionKind::Adapter);
    assert_eq!(HidapiAdapter::new().connection(), ConnectionKind::Adapter);
}
