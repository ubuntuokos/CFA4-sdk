// SPDX-License-Identifier: MIT OR Apache-2.0
//! Scene, mesh, material and CPU ray intersection. Hostile geometry fails.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_vision3d::adapters::{CpuRefAdapter, VisionAdapter};
use cfa4_sdk_vision3d::{Material, Mesh, Ray, Scene3d, Vec3, VisionError};

fn triangle() -> Mesh {
    Mesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0).unwrap(),
            Vec3::new(1.0, 0.0, 0.0).unwrap(),
            Vec3::new(0.0, 1.0, 0.0).unwrap(),
        ],
        vec![0, 1, 2],
    )
    .unwrap()
}

#[test]
fn cpu_ray_hits_triangle() {
    let scene = Scene3d::new(
        vec![triangle()],
        vec![Material::new("default", [1.0, 1.0, 1.0]).unwrap()],
    )
    .unwrap();
    let ray = Ray::new(
        Vec3::new(0.25, 0.25, 1.0).unwrap(),
        Vec3::new(0.0, 0.0, -1.0).unwrap(),
    )
    .unwrap();
    let hit = CpuRefAdapter::new()
        .intersect(&scene, &ray)
        .unwrap()
        .expect("hit");
    assert_eq!(hit.mesh, 0);
    assert_eq!(hit.triangle, 0);
    assert!(hit.t > 0.0);
}

#[test]
fn hostile_mesh_and_material_are_rejected() {
    assert!(Mesh::new(Vec::new(), vec![0, 1, 2]).is_err());
    assert!(Mesh::new(vec![Vec3::new(0.0, 0.0, 0.0).unwrap()], vec![0, 1, 2]).is_err());
    assert!(Vec3::new(f32::NAN, 0.0, 0.0).is_err());
    assert!(Material::new("x", [1.5, 0.0, 0.0]).is_err());
    let err = Ray::new(
        Vec3::new(0.0, 0.0, 0.0).unwrap(),
        Vec3::new(0.0, 0.0, 0.0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(err, VisionError::Invalid { .. }));
}
