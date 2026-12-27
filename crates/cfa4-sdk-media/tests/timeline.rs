// SPDX-License-Identifier: MIT OR Apache-2.0
//! Timeline JSON, EDL and OTIO-bridge round trips.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_media::{MediaError, Timeline, TimelineSegment};

fn sample() -> Timeline {
    let mut timeline = Timeline::new("demo", 24).unwrap();
    timeline
        .push(TimelineSegment::new("clip-a", 0, 24, "media-a").unwrap())
        .unwrap();
    timeline
        .push(TimelineSegment::new("clip-b", 24, 48, "media-b").unwrap())
        .unwrap();
    timeline
}

#[test]
fn timeline_json_round_trip() {
    let timeline = sample();
    let json = timeline.to_json().unwrap();
    let back = Timeline::from_json(&json).unwrap();
    assert_eq!(back, timeline);
}

#[test]
fn edl_round_trip() {
    let timeline = sample();
    let edl = timeline.to_edl().unwrap();
    assert!(edl.contains("TITLE: demo"));
    let back = Timeline::from_edl(&edl).unwrap();
    assert_eq!(back.segments().len(), 2);
    assert_eq!(back.segments()[0].source(), "media-a");
    assert_eq!(back.segments()[1].duration_ticks(), 48);
}

#[test]
fn otio_bridge_round_trip() {
    let timeline = sample();
    let otio = timeline.to_otio_json().unwrap();
    assert!(otio.contains("Timeline.1"));
    let back = Timeline::from_otio_json(&otio).unwrap();
    assert_eq!(back.name(), "demo");
    assert_eq!(back.segments().len(), 2);
    assert_eq!(back.segments()[1].source(), "media-b");
}

#[test]
fn empty_timeline_name_is_rejected() {
    assert!(Timeline::new("", 24).is_err());
}

#[test]
fn zero_duration_segment_is_rejected() {
    assert!(TimelineSegment::new("clip", 0, 0, "src").is_err());
}

#[test]
fn hostile_otio_json_is_rejected() {
    let err = Timeline::from_otio_json("{\"OTIO_SCHEMA\":\"Timeline.1\"}").unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
    assert!(Timeline::from_json("{not json").is_err());
}

#[test]
fn too_many_segments_are_rejected() {
    let mut timeline = Timeline::new("big", 24).unwrap();
    for i in 0..cfa4_sdk_media::MAX_SEGMENTS {
        timeline
            .push(TimelineSegment::new(format!("c{i}"), (i as i64) * 2, 2, "src").unwrap())
            .unwrap();
    }
    let err = timeline
        .push(TimelineSegment::new("overflow", 0, 2, "src").unwrap())
        .unwrap_err();
    assert!(matches!(err, MediaError::Invalid { .. }));
}
