// SPDX-License-Identifier: MIT OR Apache-2.0
//! Timeline segments and an EDL / OTIO JSON bridge. The OTIO mapping uses
//! the public schema names; it does not link or copy OpenTimelineIO.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::frame::Timecode;
use crate::{MediaError, MediaResult};

/// Maximum clips on one timeline. Hostile documents cannot grow without bound.
pub const MAX_SEGMENTS: usize = 4096;
const MAX_NAME: usize = 128;
const MAX_JSON_BYTES: usize = 1_048_576;

/// One editorial clip on a single video track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineSegment {
    id: String,
    start_ticks: i64,
    duration_ticks: i64,
    source: String,
}

impl TimelineSegment {
    pub fn new(
        id: impl Into<String>,
        start_ticks: i64,
        duration_ticks: i64,
        source: impl Into<String>,
    ) -> MediaResult<Self> {
        let segment = Self {
            id: id.into(),
            start_ticks,
            duration_ticks,
            source: source.into(),
        };
        segment.validate()?;
        Ok(segment)
    }

    fn validate(&self) -> MediaResult<()> {
        if self.id.is_empty() || self.id.chars().count() > MAX_NAME {
            return Err(MediaError::invalid("segment id is empty or too long"));
        }
        if self.source.is_empty() || self.source.chars().count() > MAX_NAME {
            return Err(MediaError::invalid("segment source is empty or too long"));
        }
        if self.start_ticks < 0 {
            return Err(MediaError::invalid("segment start must not be negative"));
        }
        if self.duration_ticks <= 0 {
            return Err(MediaError::invalid("segment duration must be positive"));
        }
        self.start_ticks
            .checked_add(self.duration_ticks)
            .ok_or_else(|| MediaError::invalid("segment end overflow"))?;
        Ok(())
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn start_ticks(&self) -> i64 {
        self.start_ticks
    }

    pub fn duration_ticks(&self) -> i64 {
        self.duration_ticks
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

/// Single-track timeline used by the EDL/OTIO bridge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    name: String,
    rate: u32,
    segments: Vec<TimelineSegment>,
}

impl Timeline {
    pub fn new(name: impl Into<String>, rate: u32) -> MediaResult<Self> {
        let timeline = Self {
            name: name.into(),
            rate,
            segments: Vec::new(),
        };
        timeline.validate_header()?;
        Ok(timeline)
    }

    fn validate_header(&self) -> MediaResult<()> {
        if self.name.is_empty() || self.name.chars().count() > MAX_NAME {
            return Err(MediaError::invalid("timeline name is empty or too long"));
        }
        if self.rate == 0 || self.rate > 120 {
            return Err(MediaError::invalid("timeline rate is out of range"));
        }
        Ok(())
    }

    fn validate(&self) -> MediaResult<()> {
        self.validate_header()?;
        if self.segments.len() > MAX_SEGMENTS {
            return Err(MediaError::invalid("too many timeline segments"));
        }
        for segment in &self.segments {
            segment.validate()?;
        }
        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn segments(&self) -> &[TimelineSegment] {
        &self.segments
    }

    pub fn push(&mut self, segment: TimelineSegment) -> MediaResult<()> {
        if self.segments.len() >= MAX_SEGMENTS {
            return Err(MediaError::invalid("too many timeline segments"));
        }
        segment.validate()?;
        self.segments.push(segment);
        Ok(())
    }

    pub fn to_json(&self) -> MediaResult<String> {
        self.validate()?;
        serde_json::to_string(self).map_err(|e| MediaError::invalid(e.to_string()))
    }

    pub fn from_json(text: &str) -> MediaResult<Self> {
        if text.len() > MAX_JSON_BYTES {
            return Err(MediaError::invalid("timeline JSON is too large"));
        }
        let timeline: Self =
            serde_json::from_str(text).map_err(|e| MediaError::invalid(e.to_string()))?;
        timeline.validate()?;
        Ok(timeline)
    }

    pub fn to_edl(&self) -> MediaResult<String> {
        self.validate()?;
        let fps = u8::try_from(self.rate)
            .map_err(|_| MediaError::invalid("timeline rate does not fit timecode"))?;
        let mut out = format!(
            "TITLE: {}\nFCM: NON-DROP FRAME\nRATE: {}\n",
            self.name, self.rate
        );
        for (index, segment) in self.segments.iter().enumerate() {
            let start = Timecode::from_ticks(segment.start_ticks, fps, false)?;
            let end_ticks = segment
                .start_ticks
                .checked_add(segment.duration_ticks)
                .ok_or_else(|| MediaError::invalid("segment end overflow"))?;
            let end = Timecode::from_ticks(end_ticks, fps, false)?;
            let event = index.saturating_add(1);
            out.push_str(&format!(
                "{event:03}  {:<8} V     C        {} {} {} {}\n",
                truncate_reel(segment.id()),
                start.to_smpte(),
                end.to_smpte(),
                start.to_smpte(),
                end.to_smpte()
            ));
            out.push_str(&format!("* FROM CLIP NAME: {}\n", segment.source()));
        }
        Ok(out)
    }

    pub fn from_edl(text: &str) -> MediaResult<Self> {
        if text.len() > MAX_JSON_BYTES {
            return Err(MediaError::invalid("EDL is too large"));
        }
        let mut name = String::from("edl");
        let mut rate = 24u32;
        let mut pending: Option<(String, i64, i64)> = None;
        let mut timeline = Timeline::new("edl", 24)?;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(rest) = line.strip_prefix("TITLE:") {
                name = rest.trim().to_string();
                continue;
            }
            if let Some(rest) = line.strip_prefix("RATE:") {
                rate = rest
                    .trim()
                    .parse()
                    .map_err(|_| MediaError::invalid("EDL rate is invalid"))?;
                continue;
            }
            if line.starts_with("FCM:") {
                continue;
            }
            if let Some(rest) = line.strip_prefix("* FROM CLIP NAME:") {
                let (id, start, duration) = pending
                    .take()
                    .ok_or_else(|| MediaError::invalid("EDL clip name without an event"))?;
                timeline.push(TimelineSegment::new(id, start, duration, rest.trim())?)?;
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 8 {
                let reel = parts.get(1).copied().unwrap_or("clip");
                let src_in = parts.get(4).copied().unwrap_or("");
                let src_out = parts.get(5).copied().unwrap_or("");
                let fps = u8::try_from(rate)
                    .map_err(|_| MediaError::invalid("EDL rate does not fit timecode"))?;
                let start = Timecode::parse(src_in, fps, false)?.to_ticks()?;
                let end = Timecode::parse(src_out, fps, false)?.to_ticks()?;
                let duration = end
                    .checked_sub(start)
                    .ok_or_else(|| MediaError::invalid("EDL duration overflow"))?;
                pending = Some((reel.to_string(), start, duration));
            }
        }
        if pending.is_some() {
            return Err(MediaError::invalid("EDL event is missing a clip name"));
        }
        timeline.name = name;
        timeline.rate = rate;
        timeline.validate()?;
        Ok(timeline)
    }

    pub fn to_otio_json(&self) -> MediaResult<String> {
        self.validate()?;
        let children: Vec<Value> = self
            .segments
            .iter()
            .map(|segment| {
                json!({
                    "OTIO_SCHEMA": "Clip.1",
                    "name": segment.id,
                    "source": segment.source,
                    "source_range": {
                        "OTIO_SCHEMA": "TimeRange.1",
                        "start_time": {
                            "OTIO_SCHEMA": "RationalTime.1",
                            "value": segment.start_ticks,
                            "rate": self.rate
                        },
                        "duration": {
                            "OTIO_SCHEMA": "RationalTime.1",
                            "value": segment.duration_ticks,
                            "rate": self.rate
                        }
                    }
                })
            })
            .collect();
        let document = json!({
            "OTIO_SCHEMA": "Timeline.1",
            "name": self.name,
            "tracks": {
                "OTIO_SCHEMA": "Stack.1",
                "children": [{
                    "OTIO_SCHEMA": "Track.1",
                    "kind": "Video",
                    "children": children
                }]
            }
        });
        serde_json::to_string(&document).map_err(|e| MediaError::invalid(e.to_string()))
    }

    pub fn from_otio_json(text: &str) -> MediaResult<Self> {
        if text.len() > MAX_JSON_BYTES {
            return Err(MediaError::invalid("OTIO JSON is too large"));
        }
        let value: Value =
            serde_json::from_str(text).map_err(|e| MediaError::invalid(e.to_string()))?;
        if value.get("OTIO_SCHEMA").and_then(Value::as_str) != Some("Timeline.1") {
            return Err(MediaError::invalid("OTIO document is not a Timeline.1"));
        }
        let name = value
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| MediaError::invalid("OTIO timeline name missing"))?;
        let tracks = value
            .get("tracks")
            .ok_or_else(|| MediaError::invalid("OTIO tracks missing"))?;
        let track = tracks
            .get("children")
            .and_then(Value::as_array)
            .and_then(|items| items.first())
            .ok_or_else(|| MediaError::invalid("OTIO video track missing"))?;
        let clips = track
            .get("children")
            .and_then(Value::as_array)
            .ok_or_else(|| MediaError::invalid("OTIO clips missing"))?;
        if clips.len() > MAX_SEGMENTS {
            return Err(MediaError::invalid("too many timeline segments"));
        }
        let mut rate = 24u32;
        let mut timeline = Timeline::new(name, 24)?;
        for clip in clips {
            let id = clip
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| MediaError::invalid("OTIO clip name missing"))?;
            let source = clip.get("source").and_then(Value::as_str).unwrap_or(id);
            let range = clip
                .get("source_range")
                .ok_or_else(|| MediaError::invalid("OTIO source_range missing"))?;
            let start = rational_value(range.get("start_time"))?;
            let duration = rational_value(range.get("duration"))?;
            if let Some(clip_rate) = range
                .get("duration")
                .and_then(|v| v.get("rate"))
                .and_then(Value::as_u64)
            {
                rate = u32::try_from(clip_rate)
                    .map_err(|_| MediaError::invalid("OTIO rate overflow"))?;
            }
            timeline.push(TimelineSegment::new(id, start, duration, source)?)?;
        }
        timeline.rate = rate;
        timeline.validate()?;
        Ok(timeline)
    }
}

fn rational_value(value: Option<&Value>) -> MediaResult<i64> {
    value
        .and_then(|item| item.get("value"))
        .and_then(Value::as_i64)
        .ok_or_else(|| MediaError::invalid("OTIO rational time missing"))
}

fn truncate_reel(id: &str) -> String {
    id.chars().take(8).collect()
}
