# SPDX-License-Identifier: MIT OR Apache-2.0
"""CPU reference AI worker. It scales an f32 tensor without any donor binary.

This example never starts ONNX Runtime, llama.cpp or a GPU runtime, and it
never downloads a model.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.ai import CpuRefInference, Tensor, TensorDType  # noqa: E402


def scale_f32(values):
    tensor = Tensor([len(values)], TensorDType.F32, values)
    adapter = CpuRefInference()
    adapter.load_local(b"local-ref")
    return adapter.infer(tensor)


def main():
    adapter = CpuRefInference()
    probe = adapter.probe()
    if not probe["available"] or probe["started_runtime"]:
        raise SystemExit("CPU reference path is unavailable")
    out = scale_f32([1.0, 2.0])
    sys.stdout.write(",".join(str(value) for value in out.data) + "\n")


if __name__ == "__main__":
    main()
