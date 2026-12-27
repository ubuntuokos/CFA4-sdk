# SPDX-License-Identifier: MIT OR Apache-2.0
"""Media adapter contracts. Probe never starts a donor runtime."""

from .frame import MediaError
from .timeline import Timeline


class _DonorAdapter:
    donor_id = ""
    connection = "adapter"
    _label = ""

    def probe(self):
        return {
            "available": False,
            "started_runtime": False,
            "detail": f"{self._label} is not started by the SDK",
        }

    def invert(self, frame):
        raise MediaError(
            f"{self._label} stays behind an external adapter boundary; F2 does not start it",
            kind="unsupported",
        )


class CpuRefAdapter:
    donor_id = "cpu-ref"
    connection = "adapter"

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "CPU reference path",
        }

    def invert(self, frame):
        return frame.invert_cpu()


class GstreamerAdapter(_DonorAdapter):
    donor_id = "gstreamer"
    connection = "adapter"
    _label = "GStreamer"


class FfmpegAdapter(_DonorAdapter):
    donor_id = "ffmpeg"
    connection = "external_process"
    _label = "FFmpeg"


class MltAdapter(_DonorAdapter):
    donor_id = "mlt"
    connection = "external_process"
    _label = "MLT"


class OtioAdapter(_DonorAdapter):
    donor_id = "opentimelineio"
    connection = "adapter"
    _label = "OpenTimelineIO"

    def encode_timeline(self, timeline):
        return timeline.to_otio_json()

    def decode_timeline(self, text):
        return Timeline.from_otio_json(text)
