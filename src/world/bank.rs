//! The edge of the land along the harbour, where there is no beach: turf that hangs over a face of soil, on two courses of
//! weathered stone that go down into the water.

use bevy::{asset::RenderAssetUsages, mesh::Indices, mesh::PrimitiveTopology, prelude::*};

use super::{mottle, sculpt};
use crate::farm::{coast, sands};

/// As much of the coast as the finely drawn ground covers, and some that is only seen from afar.
const REACH: (f32, f32) = (-62.0, 66.0);
const TURF: [f32; 3] = [0.25, 0.36, 0.085];
const SOIL: [f32; 3] = [0.38, 0.23, 0.12];
const ROCK: [f32; 3] = [0.47, 0.335, 0.20];

/// Which stone of a course `z` falls on, and how near its joints it is, from 0 in one to 1.
fn stone(z: f32, wide: f32, course: f32) -> (f32, f32) {
    // Joints wander, so no two stones are as wide.
    let along = z / wide + (mottle(z * 0.9 / wide, course * 17.0) - 0.5) * 0.9 + course * 0.37;
    let within = along.fract().abs();
    let joint = (within.min(1.0 - within) / 0.16).min(1.0);
    (along.floor(), joint * (2.0 - joint))
}

fn chance(stone: f32, salt: f32) -> f32 {
    ((stone * 127.1 + salt * 311.7).sin() * 43_758.547)
        .fract()
        .abs()
}

/// How far past the coast the turf hangs at `z`.
fn lip(z: f32) -> f32 {
    0.03 + 0.11 * mottle(z * 1.9, 3.0)
}

/// How high the turf lies at `at`, where it runs out over the bank, and nothing elsewhere.
pub(super) fn turf(at: Vec2) -> Option<f32> {
    let out = at.x - coast(at.y);
    let lip = lip(at.y);
    if !(-0.34..=lip).contains(&out) || !drawn(at.y) {
        return None;
    }
    Some(0.012 - 0.024 * (out + 0.34) / (lip + 0.34))
}

/// Whether the bank is drawn at `z`. Shaped ground has slopes of its own.
fn drawn(z: f32) -> bool {
    (REACH.0..=REACH.1).contains(&z) && sands(z) < 0.5 && !sculpt::near(Vec2::new(coast(z), z))
}

/// The face at `z`, from under the turf down to the sea bed: how far out, how high, what colour.
fn face(z: f32) -> [(f32, f32, [f32; 3]); 11] {
    let shade = |color: [f32; 3], by: f32| color.map(|c| c * by);
    let hang = mottle(z * 1.9, 3.0);
    let tuft = mottle(z * 6.1, 9.0);
    let lip = lip(z);
    let drop = -0.05 - 0.10 * tuft - 0.06 * hang;
    let green = 0.82 + 0.36 * mottle(z * 2.7, 21.0);
    let earth = 0.85 + 0.3 * mottle(z * 2.2, 31.0);
    let course = |wide: f32, index: f32| {
        let (id, joint) = stone(z, wide, index);
        let out = (0.13 * chance(id, index) + 0.07) * joint;
        let tone = (0.74 + 0.42 * chance(id, index + 5.0)) * (0.18 + 0.82 * joint);
        let warm = chance(id, index + 9.0) - 0.5;
        let rock = [
            ROCK[0] * tone * (1.0 + 0.10 * warm),
            ROCK[1] * tone,
            ROCK[2] * tone * (1.0 - 0.16 * warm),
        ];
        (out, 0.05 * chance(id, index + 2.0) * joint, rock)
    };
    let (upper, rise, pale) = course(0.62, 1.0);
    let (lower, swell, dark) = course(0.86, 2.0);
    [
        (-0.70, -0.06, shade(TURF, green)),
        (-0.34, 0.012, shade(TURF, green)),
        (lip, -0.012, shade(TURF, green * 1.06)),
        (lip + 0.03, drop, shade(TURF, green * 0.72)),
        (0.02, drop - 0.02, shade(SOIL, earth * 0.62)),
        (0.05, -0.215 + rise, shade(SOIL, earth)),
        (0.08 + upper, -0.235 + rise, shade(pale, 1.12)),
        (0.12 + upper, -0.385 + swell, shade(pale, 0.86)),
        (0.15 + lower, -0.405 + swell, shade(dark, 1.0)),
        // Wet and weedy from the waterline down.
        (0.21 + lower, -0.56, shade(dark, 0.52)),
        (0.42 + lower, -1.25, shade(dark, 0.34)),
    ]
}

pub(super) fn mesh() -> Mesh {
    let step = if crate::quality::low() { 0.24 } else { 0.10 };
    let count = ((REACH.1 - REACH.0) / step) as u32;
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    let mut before = false;
    for row in 0..=count {
        let z = REACH.0 + row as f32 * step;
        if !drawn(z) {
            before = false;
            continue;
        }
        let profile = face(z);
        let first = positions.len() as u32;
        let wide = profile.len() as u32;
        for (out, high, [r, g, b]) in profile {
            positions.push([coast(z) + out, high, z]);
            colors.push([r, g, b, super::LAND]);
        }
        if before {
            for i in 0..wide - 1 {
                let (a, b) = (first - wide + i, first + i);
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
        before = true;
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_normals();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_face_covers_the_ground_behind_it_and_reaches_the_sea() {
        for step in 0..600 {
            let z = -45.0 + step as f32 * 0.17;
            if !drawn(z) {
                continue;
            }
            let face = face(z);
            assert!(face.last().unwrap().1 < -1.0);
            for (out, high, _) in &face[2..10] {
                // The ground is never higher than the face in front of it.
                let ground = super::super::natural_height(coast(z) + out, z);
                assert!(ground < high + 0.03, "{z} {out}: {ground} over {high}");
            }
        }
    }

    #[test]
    fn the_face_looks_out_to_sea() {
        let mesh = mesh();
        let normals = mesh
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(bevy::mesh::VertexAttributeValues::as_float3)
            .unwrap();
        let out = normals.iter().map(|n| n[0]).sum::<f32>() / normals.len() as f32;
        assert!(out > 0.3, "{out}");
    }
}
