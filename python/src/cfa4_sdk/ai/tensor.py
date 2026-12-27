# SPDX-License-Identifier: MIT OR Apache-2.0
"""Host tensors for the CPU reference path. Every size is hostile."""

import math

from .device import AiError

MAX_RANK = 8
MAX_TENSOR_BYTES = 64 * 1024 * 1024


class TensorDType:
    F32 = "f32"


class Tensor:
    def __init__(self, shape, dtype, data):
        expected = _expected_len(shape, dtype)
        values = list(data)
        if len(values) != expected:
            raise AiError("tensor data length does not match shape")
        self.shape = list(shape)
        self.dtype = dtype
        self.data = values

    @classmethod
    def zeros(cls, shape, dtype):
        expected = _expected_len(shape, dtype)
        return cls(shape, dtype, [0.0] * expected)

    def scale_cpu(self, factor):
        if not isinstance(factor, (int, float)) or not math.isfinite(factor):
            raise AiError("scale factor must be finite")
        out = []
        for value in self.data:
            if not isinstance(value, (int, float)) or not math.isfinite(value):
                raise AiError("tensor value must be finite")
            scaled = float(value) * float(factor)
            if not math.isfinite(scaled):
                raise AiError("scaled tensor value overflowed")
            out.append(scaled)
        return Tensor(self.shape, self.dtype, out)


def _expected_len(shape, dtype):
    if dtype != TensorDType.F32:
        raise AiError("unknown tensor dtype")
    if not isinstance(shape, (list, tuple)) or not shape or len(shape) > MAX_RANK:
        raise AiError("tensor rank is out of range")
    elements = 1
    for dim in shape:
        if not isinstance(dim, int) or dim <= 0:
            raise AiError("tensor dimension must be positive")
        elements *= dim
        if elements > MAX_TENSOR_BYTES // 4:
            raise AiError("tensor exceeds MAX_TENSOR_BYTES")
    bytes_needed = elements * 4
    if bytes_needed > MAX_TENSOR_BYTES:
        raise AiError("tensor exceeds MAX_TENSOR_BYTES")
    return elements
