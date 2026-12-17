//! Hand-dug soil: each bed gets its own ragged outline, furrows and clods.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Repeatable noise in [0, 1].
fn speck(x: i32, z: i32, seed: u32) -> f32 {
    let mut value = (x as u32).wrapping_mul(374_761_393)
        ^ (z as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_246_822_519);
    value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
    (value >> 16) as f32 / 65_535.0
}

fn noise(x: f32, z: f32, seed: u32) -> f32 {
    let (cell_x, cell_z) = (x.floor() as i32, z.floor() as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - x.floor()), ease(z - z.floor()));
    let near = speck(cell_x, cell_z, seed).lerp(speck(cell_x + 1, cell_z, seed), u);
    let far = speck(cell_x, cell_z + 1, seed).lerp(speck(cell_x + 1, cell_z + 1, seed), u);
    near.lerp(far, v)
}

/// A low mound about a metre across, its surface near 0.065 at the middle. Dug soil has
/// furrows; undug ground is flatter, with patches of weeds.
pub(super) fn patch(seed: u32, dug: bool) -> Mesh {
    const RINGS: u32 = 9;
    // Twelve steps to each side of the hex, so every corner gets a vertex.
    const AROUND: u32 = 72;
    let angle = (speck(1, 2, seed) - 0.5) * 0.7;
    let across = Vec2::from_angle(angle);
    let face = std::f32::consts::FRAC_PI_3;
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for ring in 0..=RINGS {
        let edge = ring as f32 / RINGS as f32;
        for step in 0..AROUND {
            let around = step as f32 / AROUND as f32 * std::f32::consts::TAU;
            // How far the rim lies this way: furthest toward the north and south points.
            let from_side = (around + face * 0.5).rem_euclid(face) - face * 0.5;
            let rim = 0.45 / from_side.cos();
            let ruffle = 0.95 + 0.08 * noise(around * 3.2 + 9.0, edge * 2.0, seed);
            let flat = Vec2::from_angle(around) * edge * rim * ruffle;
            let clod = noise(flat.x * 13.0, flat.y * 13.0, seed + 1) - 0.5;
            let wander = noise(flat.x * 4.0, flat.y * 4.0, seed + 2);
            let furrow = (flat.dot(across) * 31.0 + wander * 2.2).sin();
            let mound = 1.0 - edge.powi(4);
            let relief = if dug {
                furrow * 0.010 + clod * 0.012
            } else {
                clod * 0.012
            };
            let height = mound * (0.052 + relief) - 0.004;
            positions.push([flat.x, height, flat.y]);
            let mottle = 0.80 + 0.40 * noise(flat.x * 7.0, flat.y * 7.0, seed + 3);
            let trough = if dug { 1.0 + furrow * 0.12 } else { 1.0 };
            let shade = mottle * trough * (1.0 + clod * 0.20);
            let weedy = !dug && noise(flat.x * 6.0, flat.y * 6.0, seed + 4) > 0.64;
            let tint = if weedy {
                [0.72, 1.35, 0.60]
            } else {
                [1.0, 1.0, 1.0]
            };
            let fade = ((edge - 0.76) / 0.24).clamp(0.0, 1.0);
            let alpha = 1.0 - fade * fade * (3.0 - 2.0 * fade);
            colors.push([tint[0] * shade, tint[1] * shade, tint[2] * shade, alpha]);
        }
    }
    let mut indices = Vec::new();
    for ring in 0..RINGS {
        for step in 0..AROUND {
            let next = (step + 1) % AROUND;
            let (inner, outer) = (ring * AROUND, (ring + 1) * AROUND);
            indices.extend([inner + step, outer + next, outer + step]);
            // The innermost ring is a single point, so its other triangle is empty.
            if ring > 0 {
                indices.extend([inner + step, inner + next, outer + next]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soil_fades_only_at_the_rim() {
        let mesh = patch(3, true);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let bevy::mesh::VertexAttributeValues::Float32x4(colors) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap()
        else {
            panic!("soil needs vertex colours");
        };
        for (position, color) in positions.iter().zip(colors) {
            let radius = Vec2::new(position[0], position[2]).length();
            if radius < 0.3 {
                assert_eq!(color[3], 1.0);
            }
            assert!((0.0..=1.0).contains(&color[3]));
        }
        assert!(colors.iter().any(|color| color[3] == 0.0));
    }

    #[test]
    fn every_bed_is_its_own_patch_and_faces_up() {
        let (first, second) = (patch(3, true), patch(4, true));
        let positions = |mesh: &Mesh| {
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(|values| values.as_float3())
                .unwrap()
                .to_vec()
        };
        assert_ne!(positions(&first), positions(&second));
        let normals = first
            .attribute(Mesh::ATTRIBUTE_NORMAL)
            .and_then(|values| values.as_float3())
            .unwrap();
        assert!(normals.iter().all(|normal| normal[1] > 0.0));
    }
}
