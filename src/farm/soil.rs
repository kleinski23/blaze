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

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Earth {
    Grass,
    Dry,
    Dug,
    Wet,
}

impl Earth {
    fn surface(self) -> Vec4 {
        // Linear earth colour and the amount of plough relief.
        match self {
            // Dry earth lying flat, so a bed crumbles out into the grass without a dark rim.
            Self::Grass => Self::Dry.surface().with_w(0.0),
            Self::Dry => Vec4::new(0.32, 0.165, 0.066, 0.35),
            Self::Dug => Vec4::new(0.245, 0.100, 0.039, 1.0),
            Self::Wet => Vec4::new(0.119, 0.049, 0.026, 1.0),
        }
    }
}

/// One continuous surface per plot. Narrow blends keep watering local without tile seams.
pub(super) fn field(seed: u32, beds: &[Earth; 16], spacing: Vec2, tier: u8) -> Mesh {
    const N: u32 = 48;
    let mut points = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let blend = |v: f32| {
        let t = ((v - 0.34) / 0.32).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let sample = |x: usize, z: usize| beds[z.min(3) * 4 + x.min(3)].surface();
    for row in 0..=N {
        for column in 0..=N {
            let i = column as i32;
            let j = row as i32;
            let uv = Vec2::new(column as f32, row as f32) / N as f32;
            let jitter = Vec2::new(speck(i, j, seed), speck(j, i, seed + 1)) - 0.5;
            let p = (uv - 0.5) * 4. + jitter * 0.044;
            let flat = p * spacing;
            let (x, z) = (flat.x, flat.y);
            let drift = noise(x * 1.65, z * 2.4, seed + 2) - 0.5;
            let grain = speck(i, j, seed + 3) - 0.5;
            let pos = (p + 1.5 + jitter * 0.09).clamp(Vec2::ZERO, Vec2::splat(3.));
            let col = pos.x as usize;
            let line = pos.y as usize;
            let across = |r| sample(col, r).lerp(sample(col + 1, r), blend(pos.x.fract()));
            let surface = across(line).lerp(across(line + 1), blend(pos.y.fract()));
            // Carry the plough through the grass gap between unframed plots.
            let phase = (p.y + 0.095 * drift) * std::f32::consts::TAU;
            let crown = 0.5 - 0.5 * phase.cos();
            let mut ground = flat;
            let margin = if tier == 0 {
                let end = (p.x * 0.5).powi(5);
                ground.x += end * (0.236 + 0.085 * crown + 0.076 * drift);
                ground.y += (p.y * 0.5).powi(5) * (0.07 + 0.14 * drift);
                let edge = (2. - p.x.abs()).min(2. - p.y.abs() - 0.14 * end.abs());
                (edge + 0.055 * grain).clamp(0., 0.095) / 0.095
            } else {
                1.
            };
            let ridge = 0.5 - 0.5 * (3. * phase).cos();
            let lump = noise(x * 8., z * 9., seed + 4);
            let relief = 0.064 * crown + 0.017 * ridge;
            let height = -0.015
                + margin
                    * surface.w.min(0.25)
                    * 4.
                    * (0.019 + surface.w * relief + 0.024 * lump + 0.015 * grain);
            points.push([ground.x, height, ground.y]);
            let shade = 0.29 + 0.68 * crown + 0.19 * ridge + 0.27 * drift + 0.31 * grain;
            let mut tint = surface.truncate() * shade * if tier == 3 { 0.8 } else { 1. };
            if grain > 0.45 {
                tint += Vec3::new(0.055, 0.039, 0.022);
            }
            colors.push(tint.extend(1.).to_array());
            if column < N && row < N {
                let a = row * (N + 1) + column;
                let b = a + N + 1;
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    // Broken clods share the field draw call and sit on the actual ridge heights.
    for i in 0..points.len() {
        let [x, y, z] = points[i];
        let size = speck(i as i32, 83, seed);
        if y < 0.025 || size < 0.965 {
            continue;
        }
        let radius = 0.025 + (size - 0.965) * 0.85;
        let top = points.len() as u32;
        let earth = Vec4::from(colors[i]).truncate();
        points.push([x, y + radius * 0.74, z]);
        colors.push((earth * 1.34).extend(1.).to_array());
        for side in 0..5 {
            let dir = Vec2::from_angle(side as f32 * std::f32::consts::TAU / 5. + x * 13.);
            points.push([x + radius * dir.x, y - 0.012, z + radius * dir.y * 0.75]);
            colors.push((earth * 0.63).extend(1.).to_array());
            indices.extend([top, top + 1 + (side + 1) % 5, top + 1 + side]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// A low mound about a metre across, its surface near 0.065 at the middle. Dug soil has
/// furrows; undug ground is flatter, with patches of weeds.
pub(super) fn patch(seed: u32, dug: bool) -> Mesh {
    const RINGS: u32 = 9;
    const AROUND: u32 = 72;
    let angle = (speck(1, 2, seed) - 0.5) * 0.7;
    let across = Vec2::from_angle(angle);
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for ring in 0..=RINGS {
        let edge = ring as f32 / RINGS as f32;
        for step in 0..AROUND {
            let around = step as f32 / AROUND as f32 * std::f32::consts::TAU;
            // A rounded rectangle, so the beds of a plot meet in rows.
            let way = Vec2::from_angle(around) / Vec2::new(0.43, 0.38);
            let rim = (way.x.powi(4) + way.y.powi(4)).powf(-0.25);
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
            let fade = ((edge - 0.84) / 0.16).clamp(0.0, 1.0);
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
    fn ploughed_rows_cross_bed_boundaries_and_water_stays_local() {
        let spacing = super::super::grid::SIZE * 0.9;
        let mut beds = [Earth::Dug; 16];
        let dry = field(7, &beds, spacing, 0);
        beds[0] = Earth::Wet;
        let wet = field(7, &beds, spacing, 0);
        let points = dry
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert_eq!(
            points,
            wet.attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
        );
        let red = |mesh: &Mesh, i: usize| {
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("missing soil colours")
            };
            colors[i][0]
        };
        let mut crowns = 0;
        for (i, &[x, y, z]) in points.iter().enumerate() {
            let p = Vec2::new(x, z) / spacing;
            if (p.y + 1.5).abs() < 0.05 && p.x.abs() < 1.7 {
                assert!(y > 0.045);
                crowns += 1;
            }
            if p.max_element() < -1.3 && p.min_element() > -1.7 {
                assert!(red(&wet, i) < red(&dry, i));
            } else if p.max_element() > -0.7 {
                assert_eq!(red(&wet, i), red(&dry, i));
            }
        }
        assert!(crowns > 32);
    }

    #[test]
    fn soil_does_not_darken_toward_the_grass() {
        let mut beds = [Earth::Grass; 16];
        beds[5] = Earth::Dug;
        let brightness = |mesh: &Mesh| -> Vec<f32> {
            let Some(bevy::mesh::VertexAttributeValues::Float32x4(colors)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("missing soil colours")
            };
            // The clods come after the grid and differ with the relief.
            colors.iter().take(49 * 49).map(|c| c[0]).collect()
        };
        let lone = field(7, &beds, Vec2::ONE, 0);
        let full = field(7, &[Earth::Dug; 16], Vec2::ONE, 0);
        for (rim, dug) in brightness(&lone).iter().zip(brightness(&full)) {
            assert!(*rim >= dug - 1e-6);
        }
    }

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
