// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts: CPU reference path works; donor adapters stay behind
//! a process boundary and never start an external runtime on their own.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_core::ConnectionKind;
use cfa4_sdk_media::adapters::{
    CpuRefAdapter, FfmpegAdapter, GstreamerAdapter, MediaAdapter, MltAdapter, OtioAdapter,
};
use cfa4_sdk_media::{MediaError, PixelFormat, Timestamp, VideoFrame};

fn rgb_frame() -> VideoFrame {
    VideoFrame::new(
        1,
        1,
        PixelFormat::Rgb8,
        Timestamp::from_ticks(0, 24).unwrap(),
        vec![10, 20, 30],
    )
    .unwrap()
}

#[test]
fn cpu_ref_inverts_without_external_binary() {
    let adapter = CpuRefAdapter::new();
    assert_eq!(adapter.donor_id(), "cpu-ref");
    assert!(adapter.probe().available);
    let out = adapter.invert(&rgb_frame()).unwrap();
    assert_eq!(out.data(), &[245, 235, 225]);
}

#[test]
fn donor_adapters_do_not_autostart_runtime() {
    let adapters: [&dyn MediaAdapter; 4] = [
        &GstreamerAdapter::new(),
        &FfmpegAdapter::new(),
        &MltAdapter::new(),
        &OtioAdapter::new(),
    ];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.started_runtime, "{}", adapter.donor_id());
        let err = adapter.invert(&rgb_frame()).unwrap_err();
        assert!(matches!(err, MediaError::Unsupported { .. }));
    }
}

#[test]
fn ffmpeg_and_mlt_are_external_process_adapters() {
    assert_eq!(
        FfmpegAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        MltAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
}

#[test]
fn gstreamer_and_otio_are_adapter_connections() {
    assert_eq!(
        GstreamerAdapter::new().connection(),
        ConnectionKind::Adapter
    );
    assert_eq!(OtioAdapter::new().connection(), ConnectionKind::Adapter);
}

#[test]
fn otio_adapter_round_trips_timeline_json_locally() {
    let adapter = OtioAdapter::new();
    let mut timeline = cfa4_sdk_media::Timeline::new("otio-demo", 25).unwrap();
    timeline
        .push(cfa4_sdk_media::TimelineSegment::new("a", 0, 25, "src").unwrap())
        .unwrap();
    let encoded = adapter.encode_timeline(&timeline).unwrap();
    let decoded = adapter.decode_timeline(&encoded).unwrap();
    assert_eq!(decoded.segments()[0].source(), "src");
}
