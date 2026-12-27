# SPDX-License-Identifier: MIT OR Apache-2.0
"""Video frames, pixel formats and timestamps. Input sizes are hostile."""

MAX_WIDTH = 7680
MAX_HEIGHT = 4320
MAX_FRAME_BYTES = 64 * 1024 * 1024


class MediaError(ValueError):
    """A media descriptor or adapter call that the SDK rejects."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


class PixelFormat:
    GRAY8 = "gray8"
    RGB8 = "rgb8"
    RGBA8 = "rgba8"
    YUV420P = "yuv420p"


_PIXEL_FORMATS = {
    PixelFormat.GRAY8,
    PixelFormat.RGB8,
    PixelFormat.RGBA8,
    PixelFormat.YUV420P,
}


class RationalTime:
    def __init__(self, ticks, rate):
        if not isinstance(rate, int) or rate <= 0:
            raise MediaError("time rate must be positive")
        if not isinstance(ticks, int):
            raise MediaError("time ticks must be an integer")
        self.ticks = ticks
        self.rate = rate


class Timestamp:
    def __init__(self, ticks, rate):
        time = RationalTime(ticks, rate)
        self.ticks = time.ticks
        self.rate = time.rate


class Timecode:
    def __init__(self, hours, minutes, seconds, frames, fps, drop_frame=False):
        self.hours = hours
        self.minutes = minutes
        self.seconds = seconds
        self.frames = frames
        self.fps = fps
        self.drop_frame = drop_frame

    @classmethod
    def parse(cls, text, fps, drop_frame=False):
        if not isinstance(fps, int) or fps <= 0 or fps > 120:
            raise MediaError("timecode fps is out of range")
        if not isinstance(text, str):
            raise MediaError("timecode must be a string")
        if drop_frame:
            if ";" not in text:
                raise MediaError("drop-frame timecode needs ';'")
        elif ";" in text:
            raise MediaError("non-drop timecode must not use ';'")
        parts = text.replace(";", ":").split(":")
        if len(parts) != 4:
            raise MediaError("timecode must have four fields")
        hours = _tc_field(parts[0], 23)
        minutes = _tc_field(parts[1], 59)
        seconds = _tc_field(parts[2], 59)
        frames = _tc_field(parts[3], fps - 1)
        return cls(hours, minutes, seconds, frames, fps, drop_frame)

    @classmethod
    def from_ticks(cls, ticks, fps, drop_frame=False):
        if fps <= 0 or ticks < 0:
            raise MediaError("cannot build timecode from ticks")
        frames = ticks % fps
        total_seconds = ticks // fps
        seconds = total_seconds % 60
        total_minutes = total_seconds // 60
        minutes = total_minutes % 60
        hours = total_minutes // 60
        if hours > 23:
            raise MediaError("timecode hours overflow")
        return cls(hours, minutes, seconds, frames, fps, drop_frame)

    def to_ticks(self):
        return (
            (self.hours * 3600 + self.minutes * 60 + self.seconds) * self.fps
        ) + self.frames

    def to_smpte(self):
        sep = ";" if self.drop_frame else ":"
        return f"{self.hours:02d}:{self.minutes:02d}:{self.seconds:02d}{sep}{self.frames:02d}"


def _tc_field(text, maximum):
    if len(text) != 2 or not text.isdigit():
        raise MediaError("timecode field is not two digits")
    value = int(text)
    if value > maximum:
        raise MediaError("timecode field is out of range")
    return value


class VideoFrame:
    def __init__(self, width, height, format, timestamp, data):
        expected = self.expected_len(width, height, format)
        payload = bytes(data)
        if len(payload) != expected:
            raise MediaError("frame buffer length does not match")
        if not isinstance(timestamp, Timestamp):
            raise MediaError("timestamp is required")
        self.width = width
        self.height = height
        self.format = format
        self.timestamp = timestamp
        self.data = payload
        self.byte_len = expected

    @staticmethod
    def expected_len(width, height, format):
        if not isinstance(width, int) or not isinstance(height, int):
            raise MediaError("frame dimensions must be integers")
        if width <= 0 or height <= 0:
            raise MediaError("frame dimensions must be positive")
        if width > MAX_WIDTH or height > MAX_HEIGHT:
            raise MediaError("frame dimensions exceed the SDK limit")
        if format not in _PIXEL_FORMATS:
            raise MediaError("unknown pixel format")
        pixels = width * height
        if format == PixelFormat.GRAY8:
            nbytes = pixels
        elif format == PixelFormat.RGB8:
            nbytes = pixels * 3
        elif format == PixelFormat.RGBA8:
            nbytes = pixels * 4
        else:
            if width % 2 or height % 2:
                raise MediaError("yuv420p needs even dimensions")
            nbytes = pixels * 3 // 2
        if nbytes > MAX_FRAME_BYTES:
            raise MediaError("frame is larger than the SDK limit")
        return nbytes

    def invert_cpu(self):
        if self.format == PixelFormat.YUV420P:
            raise MediaError(
                "CPU invert of yuv420p is not a reference path", kind="unsupported"
            )
        data = bytearray(self.data)
        if self.format == PixelFormat.RGBA8:
            for i in range(0, len(data), 4):
                data[i] = 255 - data[i]
                data[i + 1] = 255 - data[i + 1]
                data[i + 2] = 255 - data[i + 2]
        else:
            for i, value in enumerate(data):
                data[i] = 255 - value
        return VideoFrame(
            self.width, self.height, self.format, self.timestamp, bytes(data)
        )
