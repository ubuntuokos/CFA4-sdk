# SPDX-License-Identifier: MIT OR Apache-2.0
"""Image and matte descriptors. Input sizes are hostile."""

import math
import struct

MAX_WIDTH = 7680
MAX_HEIGHT = 4320
MAX_IMAGE_BYTES = 64 * 1024 * 1024


class VisionError(ValueError):
    """A vision descriptor or adapter call that the SDK rejects."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


class ImageFormat:
    GRAY8 = "gray8"
    RGB8 = "rgb8"
    RGBA8 = "rgba8"


_IMAGE_CHANNELS = {
    ImageFormat.GRAY8: 1,
    ImageFormat.RGB8: 3,
    ImageFormat.RGBA8: 4,
}


class MatteFormat:
    GRAY8 = "gray8"
    GRAY16 = "gray16"
    GRAY32F = "gray32f"


_MATTE_BPP = {
    MatteFormat.GRAY8: 1,
    MatteFormat.GRAY16: 2,
    MatteFormat.GRAY32F: 4,
}


def _checked_pixels(width, height):
    if not isinstance(width, int) or not isinstance(height, int):
        raise VisionError("image dimension must be an integer")
    if width <= 0 or height <= 0:
        raise VisionError("image dimension must be positive")
    if width > MAX_WIDTH or height > MAX_HEIGHT:
        raise VisionError("image dimension exceeds MAX_WIDTH/HEIGHT")
    pixels = width * height
    return pixels


class ImageBuffer:
    def __init__(self, width, height, image_format, data):
        expected = expected_image_len(width, height, image_format)
        payload = bytes(data)
        if len(payload) != expected:
            raise VisionError("image data length does not match size")
        self.width = width
        self.height = height
        self.format = image_format
        self.data = payload

    def invert_cpu(self):
        inverted = bytes(255 - value for value in self.data)
        return ImageBuffer(self.width, self.height, self.format, inverted)

    def to_matte_cpu(self):
        pixels = self.width * self.height
        if self.format == ImageFormat.GRAY8:
            data = self.data
        elif self.format in {ImageFormat.RGB8, ImageFormat.RGBA8}:
            stride = _IMAGE_CHANNELS[self.format]
            out = bytearray(pixels)
            for index in range(pixels):
                base = index * stride
                red = self.data[base]
                green = self.data[base + 1]
                blue = self.data[base + 2]
                out[index] = (red * 299 + green * 587 + blue * 114) // 1000
            data = bytes(out)
        else:
            raise VisionError("unknown image format")
        return MattePlane(self.width, self.height, MatteFormat.GRAY8, data)


def expected_image_len(width, height, image_format):
    channels = _IMAGE_CHANNELS.get(image_format)
    if channels is None:
        raise VisionError("unknown image format")
    pixels = _checked_pixels(width, height)
    size = pixels * channels
    if size > MAX_IMAGE_BYTES:
        raise VisionError("image exceeds MAX_IMAGE_BYTES")
    return size


class MattePlane:
    def __init__(self, width, height, matte_format, data):
        expected = expected_matte_len(width, height, matte_format)
        payload = bytes(data)
        if len(payload) != expected:
            raise VisionError("matte data length does not match size")
        if matte_format == MatteFormat.GRAY32F:
            _validate_gray32f(payload)
        self.width = width
        self.height = height
        self.format = matte_format
        self.data = payload

    def straight_alpha(self):
        return True


def expected_matte_len(width, height, matte_format):
    bpp = _MATTE_BPP.get(matte_format)
    if bpp is None:
        raise VisionError("unknown matte format")
    pixels = _checked_pixels(width, height)
    size = pixels * bpp
    if size > MAX_IMAGE_BYTES:
        raise VisionError("matte exceeds MAX_IMAGE_BYTES")
    return size


def _validate_gray32f(data):
    if len(data) % 4 != 0:
        raise VisionError("gray32f matte length is not aligned")
    for offset in range(0, len(data), 4):
        value = struct.unpack_from("<f", data, offset)[0]
        if not math.isfinite(value) or value < 0.0 or value > 1.0:
            raise VisionError("gray32f matte value must be finite and in 0..=1")
