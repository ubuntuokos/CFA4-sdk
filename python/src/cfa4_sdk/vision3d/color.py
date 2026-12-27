# SPDX-License-Identifier: MIT OR Apache-2.0
"""Colour and EXR channel descriptors. OCIO/EXR runtimes stay outside."""

from .image import VisionError


class ColorSpace:
    REC709 = "rec709"
    LINEAR = "linear"
    ACESCG = "acescg"
    RAW = "raw"


_SPACES = {ColorSpace.REC709, ColorSpace.LINEAR, ColorSpace.ACESCG, ColorSpace.RAW}


class ExrSampleType:
    HALF = "half"
    FLOAT = "float"
    UINT = "uint"


_SAMPLES = {ExrSampleType.HALF, ExrSampleType.FLOAT, ExrSampleType.UINT}


class ExrChannel:
    def __init__(self, name, sample):
        if not isinstance(name, str) or not name or len(name) > 64:
            raise VisionError("EXR channel name length is out of range")
        if sample not in _SAMPLES:
            raise VisionError("unknown EXR sample type")
        self.name = name
        self.sample = sample


class ColorTransform:
    def __init__(self, source, destination):
        if source not in _SPACES or destination not in _SPACES:
            raise VisionError("unknown colour space")
        self.source = source
        self.destination = destination

    def apply_cpu_rgb8(self, rgb):
        if not isinstance(rgb, (list, tuple)) or len(rgb) != 3:
            raise VisionError("rgb8 sample must have three channels")
        values = []
        for channel in rgb:
            if not isinstance(channel, int) or channel < 0 or channel > 255:
                raise VisionError("rgb8 channel is out of range")
            values.append(channel)
        if self.source == self.destination:
            return values
        raise VisionError(
            "non-identity colour transform needs an external OCIO worker",
            kind="unsupported",
        )
