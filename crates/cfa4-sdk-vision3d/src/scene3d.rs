// SPDX-License-Identifier: MIT OR Apache-2.0
//! 3D scene, mesh, material and ray descriptors. Sizes are hostile.

use crate::{VisionError, VisionResult};

pub const MAX_VERTICES: usize = 1_000_000;
pub const MAX_INDICES: usize = 3_000_000;
pub const MAX_MESHES: usize = 1024;

/// Finite 3D vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> VisionResult<Self> {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Err(VisionError::invalid("vector component must be finite"));
        }
        Ok(Self { x, y, z })
    }

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

/// Triangle mesh. Indices address `vertices`.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    vertices: Vec<Vec3>,
    indices: Vec<u32>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vec3>, indices: Vec<u32>) -> VisionResult<Self> {
        if vertices.is_empty() || vertices.len() > MAX_VERTICES {
            return Err(VisionError::invalid("mesh vertex count is out of range"));
        }
        if indices.is_empty() || indices.len() > MAX_INDICES || indices.len() % 3 != 0 {
            return Err(VisionError::invalid("mesh index count is out of range"));
        }
        let vertex_count = u32::try_from(vertices.len())
            .map_err(|_| VisionError::invalid("mesh vertex count does not fit u32"))?;
        for index in &indices {
            if *index >= vertex_count {
                return Err(VisionError::invalid("mesh index is out of range"));
            }
        }
        Ok(Self { vertices, indices })
    }

    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }

    pub fn indices(&self) -> &[u32] {
        &self.indices
    }
}

/// Simple material descriptor. No MaterialX document is loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    name: String,
    base_color: [f32; 3],
}

impl Material {
    pub fn new(name: impl Into<String>, base_color: [f32; 3]) -> VisionResult<Self> {
        let name = name.into();
        if name.is_empty() || name.len() > 128 {
            return Err(VisionError::invalid("material name length is out of range"));
        }
        for channel in base_color {
            if !channel.is_finite() || !(0.0..=1.0).contains(&channel) {
                return Err(VisionError::invalid(
                    "material base colour must be finite and in 0..=1",
                ));
            }
        }
        Ok(Self { name, base_color })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn base_color(&self) -> [f32; 3] {
        self.base_color
    }
}

/// Scene of meshes and materials.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene3d {
    meshes: Vec<Mesh>,
    materials: Vec<Material>,
}

impl Scene3d {
    pub fn new(meshes: Vec<Mesh>, materials: Vec<Material>) -> VisionResult<Self> {
        if meshes.len() > MAX_MESHES || materials.len() > MAX_MESHES {
            return Err(VisionError::invalid(
                "scene mesh or material count is out of range",
            ));
        }
        Ok(Self { meshes, materials })
    }

    pub fn meshes(&self) -> &[Mesh] {
        &self.meshes
    }

    pub fn materials(&self) -> &[Material] {
        &self.materials
    }
}

/// Ray with a finite origin and direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> VisionResult<Self> {
        let length_sq = direction.dot(direction);
        if !length_sq.is_finite() || length_sq == 0.0 {
            return Err(VisionError::invalid("ray direction must be non-zero"));
        }
        Ok(Self { origin, direction })
    }

    pub fn origin(self) -> Vec3 {
        self.origin
    }

    pub fn direction(self) -> Vec3 {
        self.direction
    }
}

/// Closest hit of a CPU reference intersection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub t: f32,
    pub mesh: usize,
    pub triangle: usize,
}

/// CPU reference: Möller–Trumbore against every triangle. Embree is not used.
pub fn intersect_cpu(scene: &Scene3d, ray: &Ray) -> VisionResult<Option<Hit>> {
    let mut best: Option<Hit> = None;
    for (mesh_index, mesh) in scene.meshes().iter().enumerate() {
        let indices = mesh.indices();
        let vertices = mesh.vertices();
        let triangle_count = indices.len() / 3;
        for triangle in 0..triangle_count {
            let base = triangle
                .checked_mul(3)
                .ok_or_else(|| VisionError::invalid("triangle index overflowed"))?;
            let i0 = *indices
                .get(base)
                .ok_or_else(|| VisionError::invalid("triangle index is missing"))?
                as usize;
            let i1 = *indices
                .get(base + 1)
                .ok_or_else(|| VisionError::invalid("triangle index is missing"))?
                as usize;
            let i2 = *indices
                .get(base + 2)
                .ok_or_else(|| VisionError::invalid("triangle index is missing"))?
                as usize;
            let v0 = *vertices
                .get(i0)
                .ok_or_else(|| VisionError::invalid("triangle vertex is missing"))?;
            let v1 = *vertices
                .get(i1)
                .ok_or_else(|| VisionError::invalid("triangle vertex is missing"))?;
            let v2 = *vertices
                .get(i2)
                .ok_or_else(|| VisionError::invalid("triangle vertex is missing"))?;
            if let Some(t) = intersect_triangle(ray, v0, v1, v2) {
                let closer = match best {
                    Some(hit) => t < hit.t,
                    None => true,
                };
                if t > 0.0 && closer {
                    best = Some(Hit {
                        t,
                        mesh: mesh_index,
                        triangle,
                    });
                }
            }
        }
    }
    Ok(best)
}

fn intersect_triangle(ray: &Ray, v0: Vec3, v1: Vec3, v2: Vec3) -> Option<f32> {
    const EPS: f32 = 1.0e-6;
    let edge1 = v1.sub(v0);
    let edge2 = v2.sub(v0);
    let pvec = ray.direction.cross(edge2);
    let det = edge1.dot(pvec);
    if det.abs() < EPS {
        return None;
    }
    let inv_det = 1.0 / det;
    let tvec = ray.origin.sub(v0);
    let u = tvec.dot(pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qvec = tvec.cross(edge1);
    let v = ray.direction.dot(qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = edge2.dot(qvec) * inv_det;
    if t.is_finite() { Some(t) } else { None }
}
