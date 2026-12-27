# SPDX-License-Identifier: MIT OR Apache-2.0
"""Vision adapter contracts. Probe never starts a donor runtime."""

from .image import VisionError
from .scene3d import intersect_cpu


class CpuRefAdapter:
    donor_id = "cpu-ref"
    connection = "adapter"

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "CPU reference path",
        }

    def invert(self, image):
        return image.invert_cpu()

    def intersect(self, scene, ray):
        return intersect_cpu(scene, ray)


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

    def invert(self, image):
        raise VisionError(
            f"{self._label} stays behind an external adapter boundary; F4 does not start it",
            kind="unsupported",
        )

    def intersect(self, scene, ray):
        raise VisionError(
            f"{self._label} stays behind an external adapter boundary; F4 does not start it",
            kind="unsupported",
        )


class OpenCvAdapter(_DonorAdapter):
    donor_id = "opencv"
    _label = "OpenCV"


class KorniaAdapter(_DonorAdapter):
    donor_id = "kornia"
    _label = "Kornia"


class ColmapAdapter(_DonorAdapter):
    donor_id = "colmap"
    connection = "external_process"
    _label = "COLMAP"


class Open3dAdapter(_DonorAdapter):
    donor_id = "open3d"
    _label = "Open3D"


class OpenUsdAdapter(_DonorAdapter):
    donor_id = "openusd"
    _label = "OpenUSD"


class OpenImageIoAdapter(_DonorAdapter):
    donor_id = "openimageio"
    _label = "OpenImageIO"


class OpenExrAdapter(_DonorAdapter):
    donor_id = "openexr"
    _label = "OpenEXR"


class OpenColorIoAdapter(_DonorAdapter):
    donor_id = "opencolorio"
    _label = "OpenColorIO"


class MaterialXAdapter(_DonorAdapter):
    donor_id = "materialx"
    _label = "MaterialX"


class AlembicAdapter(_DonorAdapter):
    donor_id = "alembic"
    _label = "Alembic"


class OpenImageDenoiseAdapter(_DonorAdapter):
    donor_id = "openimagedenoise"
    _label = "OpenImageDenoise"


class EmbreeAdapter(_DonorAdapter):
    donor_id = "embree"
    _label = "Embree"
