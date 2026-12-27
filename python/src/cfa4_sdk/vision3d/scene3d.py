# SPDX-License-Identifier: MIT OR Apache-2.0
"""3D scene, mesh, material and ray descriptors. Sizes are hostile."""

import math

from .image import VisionError

MAX_VERTICES = 1_000_000
MAX_INDICES = 3_000_000
MAX_MESHES = 1024


class Vec3:
    def __init__(self, x, y, z):
        for value in (x, y, z):
            if not isinstance(value, (int, float)) or not math.isfinite(value):
                raise VisionError("vector component must be finite")
        self.x = float(x)
        self.y = float(y)
        self.z = float(z)

    def sub(self, other):
        return Vec3(self.x - other.x, self.y - other.y, self.z - other.z)

    def cross(self, other):
        return Vec3(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )

    def dot(self, other):
        return self.x * other.x + self.y * other.y + self.z * other.z


class Mesh:
    def __init__(self, vertices, indices):
        verts = list(vertices)
        idxs = list(indices)
        if not verts or len(verts) > MAX_VERTICES:
            raise VisionError("mesh vertex count is out of range")
        if not idxs or len(idxs) > MAX_INDICES or len(idxs) % 3 != 0:
            raise VisionError("mesh index count is out of range")
        for vertex in verts:
            if not isinstance(vertex, Vec3):
                raise VisionError("mesh vertex must be Vec3")
        for index in idxs:
            if not isinstance(index, int) or index < 0 or index >= len(verts):
                raise VisionError("mesh index is out of range")
        self.vertices = verts
        self.indices = idxs


class Material:
    def __init__(self, name, base_color):
        if not isinstance(name, str) or not name or len(name) > 128:
            raise VisionError("material name length is out of range")
        color = list(base_color)
        if len(color) != 3:
            raise VisionError("material base colour must have three channels")
        for channel in color:
            if not isinstance(channel, (int, float)) or not math.isfinite(channel):
                raise VisionError("material base colour must be finite and in 0..=1")
            if channel < 0.0 or channel > 1.0:
                raise VisionError("material base colour must be finite and in 0..=1")
        self.name = name
        self.base_color = [float(channel) for channel in color]


class Scene3d:
    def __init__(self, meshes, materials):
        mesh_list = list(meshes)
        material_list = list(materials)
        if len(mesh_list) > MAX_MESHES or len(material_list) > MAX_MESHES:
            raise VisionError("scene mesh or material count is out of range")
        self.meshes = mesh_list
        self.materials = material_list


class Ray:
    def __init__(self, origin, direction):
        if not isinstance(origin, Vec3) or not isinstance(direction, Vec3):
            raise VisionError("ray origin and direction must be Vec3")
        length_sq = direction.dot(direction)
        if not math.isfinite(length_sq) or length_sq == 0.0:
            raise VisionError("ray direction must be non-zero")
        self.origin = origin
        self.direction = direction


class Hit:
    def __init__(self, t, mesh, triangle):
        self.t = t
        self.mesh = mesh
        self.triangle = triangle


def intersect_cpu(scene, ray):
    best = None
    for mesh_index, mesh in enumerate(scene.meshes):
        triangle_count = len(mesh.indices) // 3
        for triangle in range(triangle_count):
            base = triangle * 3
            v0 = mesh.vertices[mesh.indices[base]]
            v1 = mesh.vertices[mesh.indices[base + 1]]
            v2 = mesh.vertices[mesh.indices[base + 2]]
            t = _intersect_triangle(ray, v0, v1, v2)
            if t is not None and t > 0.0 and (best is None or t < best.t):
                best = Hit(t, mesh_index, triangle)
    return best


def _intersect_triangle(ray, v0, v1, v2):
    eps = 1.0e-6
    edge1 = v1.sub(v0)
    edge2 = v2.sub(v0)
    pvec = ray.direction.cross(edge2)
    det = edge1.dot(pvec)
    if abs(det) < eps:
        return None
    inv_det = 1.0 / det
    tvec = ray.origin.sub(v0)
    u = tvec.dot(pvec) * inv_det
    if u < 0.0 or u > 1.0:
        return None
    qvec = tvec.cross(edge1)
    v = ray.direction.dot(qvec) * inv_det
    if v < 0.0 or u + v > 1.0:
        return None
    t = edge2.dot(qvec) * inv_det
    if not math.isfinite(t):
        return None
    return t
