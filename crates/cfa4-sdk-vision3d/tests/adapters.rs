// SPDX-License-Identifier: MIT OR Apache-2.0
//! Donor adapters stay behind a process boundary and never autostart.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_core::ConnectionKind;
use cfa4_sdk_vision3d::adapters::{
    AlembicAdapter, ColmapAdapter, CpuRefAdapter, EmbreeAdapter, KorniaAdapter, MaterialXAdapter,
    Open3dAdapter, OpenColorIoAdapter, OpenCvAdapter, OpenExrAdapter, OpenImageDenoiseAdapter,
    OpenImageIoAdapter, OpenUsdAdapter, VisionAdapter,
};
use cfa4_sdk_vision3d::{ImageBuffer, ImageFormat, VisionError};

fn sample() -> ImageBuffer {
    ImageBuffer::new(1, 1, ImageFormat::Rgb8, vec![1, 2, 3]).unwrap()
}

#[test]
fn cpu_reference_inverts_without_runtime() {
    let adapter = CpuRefAdapter::new();
    let probe = adapter.probe();
    assert!(probe.available);
    assert!(!probe.started_runtime);
    let out = adapter.invert(&sample()).unwrap();
    assert_eq!(out.data(), &[254, 253, 252]);
}

#[test]
fn donor_adapters_do_not_autostart() {
    let adapters: [&dyn VisionAdapter; 12] = [
        &OpenCvAdapter::new(),
        &KorniaAdapter::new(),
        &ColmapAdapter::new(),
        &Open3dAdapter::new(),
        &OpenUsdAdapter::new(),
        &OpenImageIoAdapter::new(),
        &OpenExrAdapter::new(),
        &OpenColorIoAdapter::new(),
        &MaterialXAdapter::new(),
        &AlembicAdapter::new(),
        &OpenImageDenoiseAdapter::new(),
        &EmbreeAdapter::new(),
    ];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.started_runtime, "{}", adapter.donor_id());
        let err = adapter.invert(&sample()).unwrap_err();
        assert!(matches!(err, VisionError::Unsupported { .. }));
    }
}

#[test]
fn colmap_is_external_process() {
    assert_eq!(
        ColmapAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(OpenCvAdapter::new().connection(), ConnectionKind::Adapter);
}
