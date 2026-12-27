# SPDX-License-Identifier: MIT OR Apache-2.0
"""Timeline segments and an EDL / OTIO JSON bridge."""

import json

from .frame import MediaError, Timecode

MAX_SEGMENTS = 4096
_MAX_NAME = 128
_MAX_JSON_BYTES = 1_048_576


class TimelineSegment:
    def __init__(self, id, start_ticks, duration_ticks, source):
        self.id = id
        self.start_ticks = start_ticks
        self.duration_ticks = duration_ticks
        self.source = source
        self.validate()

    def validate(self):
        if not isinstance(self.id, str) or not self.id or len(self.id) > _MAX_NAME:
            raise MediaError("segment id is empty or too long")
        if (
            not isinstance(self.source, str)
            or not self.source
            or len(self.source) > _MAX_NAME
        ):
            raise MediaError("segment source is empty or too long")
        if not isinstance(self.start_ticks, int) or self.start_ticks < 0:
            raise MediaError("segment start must not be negative")
        if not isinstance(self.duration_ticks, int) or self.duration_ticks <= 0:
            raise MediaError("segment duration must be positive")

    def to_dict(self):
        return {
            "id": self.id,
            "start_ticks": self.start_ticks,
            "duration_ticks": self.duration_ticks,
            "source": self.source,
        }


class Timeline:
    def __init__(self, name, rate):
        self.name = name
        self.rate = rate
        self.segments = []
        self._validate_header()

    def _validate_header(self):
        if (
            not isinstance(self.name, str)
            or not self.name
            or len(self.name) > _MAX_NAME
        ):
            raise MediaError("timeline name is empty or too long")
        if not isinstance(self.rate, int) or self.rate <= 0 or self.rate > 120:
            raise MediaError("timeline rate is out of range")

    def validate(self):
        self._validate_header()
        if len(self.segments) > MAX_SEGMENTS:
            raise MediaError("too many timeline segments")
        for segment in self.segments:
            segment.validate()

    def push(self, segment):
        if len(self.segments) >= MAX_SEGMENTS:
            raise MediaError("too many timeline segments")
        segment.validate()
        self.segments.append(segment)

    def to_dict(self):
        return {
            "name": self.name,
            "rate": self.rate,
            "segments": [segment.to_dict() for segment in self.segments],
        }

    def to_json(self):
        self.validate()
        return json.dumps(self.to_dict(), separators=(",", ":"), sort_keys=True)

    @classmethod
    def from_json(cls, text):
        if not isinstance(text, str) or len(text.encode("utf-8")) > _MAX_JSON_BYTES:
            raise MediaError("timeline JSON is too large")
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            raise MediaError(f"timeline JSON is invalid: {exc}") from None
        if not isinstance(data, dict):
            raise MediaError("timeline JSON must be an object")
        timeline = cls(data.get("name"), data.get("rate"))
        for item in data.get("segments") or []:
            timeline.push(
                TimelineSegment(
                    item.get("id"),
                    item.get("start_ticks"),
                    item.get("duration_ticks"),
                    item.get("source"),
                )
            )
        timeline.validate()
        return timeline

    def to_edl(self):
        self.validate()
        lines = [
            f"TITLE: {self.name}",
            "FCM: NON-DROP FRAME",
            f"RATE: {self.rate}",
        ]
        for index, segment in enumerate(self.segments, 1):
            start = Timecode.from_ticks(segment.start_ticks, self.rate, False)
            end = Timecode.from_ticks(
                segment.start_ticks + segment.duration_ticks, self.rate, False
            )
            reel = segment.id[:8]
            lines.append(
                f"{index:03d}  {reel:<8} V     C        "
                f"{start.to_smpte()} {end.to_smpte()} {start.to_smpte()} {end.to_smpte()}"
            )
            lines.append(f"* FROM CLIP NAME: {segment.source}")
        return "\n".join(lines) + "\n"

    @classmethod
    def from_edl(cls, text):
        if not isinstance(text, str) or len(text.encode("utf-8")) > _MAX_JSON_BYTES:
            raise MediaError("EDL is too large")
        name = "edl"
        rate = 24
        pending = None
        timeline = cls("edl", 24)
        for raw in text.splitlines():
            line = raw.strip()
            if not line:
                continue
            if line.startswith("TITLE:"):
                name = line.split(":", 1)[1].strip()
                continue
            if line.startswith("RATE:"):
                try:
                    rate = int(line.split(":", 1)[1].strip())
                except ValueError as exc:
                    raise MediaError("EDL rate is invalid") from exc
                continue
            if line.startswith("FCM:"):
                continue
            if line.startswith("* FROM CLIP NAME:"):
                if pending is None:
                    raise MediaError("EDL clip name without an event")
                reel, start, duration = pending
                pending = None
                timeline.push(
                    TimelineSegment(
                        reel, start, duration, line.split(":", 1)[1].strip()
                    )
                )
                continue
            parts = line.split()
            if len(parts) >= 8:
                start = Timecode.parse(parts[4], rate, False).to_ticks()
                end = Timecode.parse(parts[5], rate, False).to_ticks()
                pending = (parts[1], start, end - start)
        if pending is not None:
            raise MediaError("EDL event is missing a clip name")
        timeline.name = name
        timeline.rate = rate
        timeline.validate()
        return timeline

    def to_otio_json(self):
        self.validate()
        children = []
        for segment in self.segments:
            children.append(
                {
                    "OTIO_SCHEMA": "Clip.1",
                    "name": segment.id,
                    "source": segment.source,
                    "source_range": {
                        "OTIO_SCHEMA": "TimeRange.1",
                        "start_time": {
                            "OTIO_SCHEMA": "RationalTime.1",
                            "value": segment.start_ticks,
                            "rate": self.rate,
                        },
                        "duration": {
                            "OTIO_SCHEMA": "RationalTime.1",
                            "value": segment.duration_ticks,
                            "rate": self.rate,
                        },
                    },
                }
            )
        document = {
            "OTIO_SCHEMA": "Timeline.1",
            "name": self.name,
            "tracks": {
                "OTIO_SCHEMA": "Stack.1",
                "children": [
                    {
                        "OTIO_SCHEMA": "Track.1",
                        "kind": "Video",
                        "children": children,
                    }
                ],
            },
        }
        return json.dumps(document, separators=(",", ":"), sort_keys=True)

    @classmethod
    def from_otio_json(cls, text):
        if not isinstance(text, str) or len(text.encode("utf-8")) > _MAX_JSON_BYTES:
            raise MediaError("OTIO JSON is too large")
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            raise MediaError(f"OTIO JSON is invalid: {exc}") from None
        if not isinstance(data, dict) or data.get("OTIO_SCHEMA") != "Timeline.1":
            raise MediaError("OTIO document is not a Timeline.1")
        tracks = data.get("tracks") or {}
        children = tracks.get("children") if isinstance(tracks, dict) else None
        if not children:
            raise MediaError("OTIO video track missing")
        track = children[0]
        clips = track.get("children") if isinstance(track, dict) else None
        if not isinstance(clips, list):
            raise MediaError("OTIO clips missing")
        if len(clips) > MAX_SEGMENTS:
            raise MediaError("too many timeline segments")
        rate = 24
        timeline = cls(data.get("name"), 24)
        for clip in clips:
            if not isinstance(clip, dict):
                raise MediaError("OTIO clip is invalid")
            source_range = clip.get("source_range") or {}
            start = (source_range.get("start_time") or {}).get("value")
            duration_obj = source_range.get("duration") or {}
            duration = duration_obj.get("value")
            if "rate" in duration_obj:
                rate = duration_obj["rate"]
            name = clip.get("name")
            source = clip.get("source") or name
            timeline.push(TimelineSegment(name, start, duration, source))
        timeline.rate = rate
        timeline.validate()
        return timeline
