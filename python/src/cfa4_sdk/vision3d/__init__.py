# SPDX-License-Identifier: MIT OR Apache-2.0
"""CFA4 Vision and 3D SDK for Python: image, colour, scene and adapters."""

from .adapters import (
    AlembicAdapter,
    ColmapAdapter,
    CpuRefAdapter,
    EmbreeAdapter,
    KorniaAdapter,
    MaterialXAdapter,
    Open3dAdapter,
    OpenColorIoAdapter,
    OpenCvAdapter,
    OpenExrAdapter,
    OpenImageDenoiseAdapter,
    OpenImageIoAdapter,
    OpenUsdAdapter,
)
from .color import ColorSpace, ColorTransform, ExrChannel, ExrSampleType
from .image import (
    MAX_HEIGHT,
    MAX_IMAGE_BYTES,
    MAX_WIDTH,
    ImageBuffer,
    ImageFormat,
    MatteFormat,
    MattePlane,
    VisionError,
)
from .scene3d import (
    MAX_INDICES,
    MAX_MESHES,
    MAX_VERTICES,
    Hit,
    Material,
    Mesh,
    Ray,
    Scene3d,
    Vec3,
    intersect_cpu,
)

MATTE_PROTOCOL_VERSION = 4
MATTE_FEATURE = "matte"
RECURRENT_FEATURE = "recurrent"
SEEK_FEATURE = "seek"
STATE_STALE_ERROR = "state_stale"

__all__ = [
    "MATTE_FEATURE",
    "MATTE_PROTOCOL_VERSION",
    "MAX_HEIGHT",
    "MAX_IMAGE_BYTES",
    "MAX_INDICES",
    "MAX_MESHES",
    "MAX_VERTICES",
    "MAX_WIDTH",
    "RECURRENT_FEATURE",
    "SEEK_FEATURE",
    "STATE_STALE_ERROR",
    "AlembicAdapter",
    "ColmapAdapter",
    "ColorSpace",
    "ColorTransform",
    "CpuRefAdapter",
    "EmbreeAdapter",
    "ExrChannel",
    "ExrSampleType",
    "Hit",
    "ImageBuffer",
    "ImageFormat",
    "KorniaAdapter",
    "Material",
    "MaterialXAdapter",
    "MatteFormat",
    "MattePlane",
    "Mesh",
    "Open3dAdapter",
    "OpenColorIoAdapter",
    "OpenCvAdapter",
    "OpenExrAdapter",
    "OpenImageDenoiseAdapter",
    "OpenImageIoAdapter",
    "OpenUsdAdapter",
    "Ray",
    "Scene3d",
    "Vec3",
    "VisionError",
    "intersect_cpu",
]
