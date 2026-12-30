//! A low grassy shoal grown over any set of round footings, drawn as the islands are: meadow
//! on top, a sandy beach all round and a line of foam where the sea meets it. Colour and
//! planting come from noise in world space, so shoals knit wherever they meet.

use std::collections::{BTreeMap, BTreeSet};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::shore::WATER_LEVEL;
use crate::visual;

/// The spacing of the surface's grid.
const STEP: f32 = 0.12;
/// Where the rock's foot ends, under the sea.
const FOOT: f32 = -0.85;
const BUCKET: f32 = 2.0;

fn hash(x: i32, y: i32, salt: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ salt.wrapping_mul(0xcb1a_b31f);
    n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// Smooth noise from 0 to 1, three octaves turned against each other.
fn noise(at: Vec2, salt: u32) -> f32 {
    let turn = Vec2::from_angle(0.71);
    let (mut p, mut sum, mut weight) = (at, 0.0, 0.57);
    for octave in 0..3 {
        let cell = p.floor().as_ivec2();
        let t = p - p.floor();
        let t = t * t * (3.0 - 2.0 * t);
        let v = |x, y| hash(cell.x + x, cell.y + y, salt + octave);
        sum += weight
            * v(0, 0)
                .lerp(v(1, 0), t.x)
                .lerp(v(0, 1).lerp(v(1, 1), t.x), t.y);
        p = turn.rotate(p) * 2.13;
        weight *= 0.5;
    }
    sum
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

struct Shelf {
    buckets: BTreeMap<(i32, i32), Vec<(Vec2, f32)>>,
}

impl Shelf {
    fn new(footings: &[(Vec2, f32)]) -> Self {
        let mut buckets = BTreeMap::<_, Vec<_>>::new();
        for &(at, reach) in footings {
            let low = ((at - reach - 1.6) / BUCKET).floor().as_ivec2();
            let high = ((at + reach + 1.6) / BUCKET).floor().as_ivec2();
            for x in low.x..=high.x {
                for y in low.y..=high.y {
                    buckets.entry((x, y)).or_default().push((at, reach));
                }
            }
        }
        Self { buckets }
    }

    /// Metres outside the ragged edge; below zero on the rock. The edge only ever reaches
    /// further than the footings, so nobody walks on water.
    fn outside(&self, at: Vec2) -> f32 {
        let key = (at / BUCKET).floor().as_ivec2();
        let near = self.buckets.get(&(key.x, key.y)).map_or(1.0, |footings| {
            footings
                .iter()
                .map(|&(middle, reach)| at.distance(middle) - reach)
                // Melted together, so the circles leave no scalloped outline.
                .fold(1.0, |a: f32, b| {
                    let h = (0.5 - (b - a) / 0.9).clamp(0.0, 1.0);
                    a.lerp(b, h) - 0.45 * h * (1.0 - h)
                })
        });
        near - 0.75 * noise(at * 1.4, 3) - 0.18
    }

    /// Flat meadow to walk on, then a beach running down under the sea.
    fn height(&self, at: Vec2) -> f32 {
        let outside = self.outside(at);
        // The sea lies well below the land, so the beach has some way to fall.
        let beach = (WATER_LEVEL - 0.06) * smooth(-0.3, 0.12, outside);
        let swell = (noise(at * 2.4, 5) - 0.5) * 0.03 * smooth(-0.2, -0.5, outside);
        (beach + swell).min(0.015) + (FOOT - WATER_LEVEL + 0.06) * smooth(0.1, 0.5, outside)
    }

    /// The islands' own greens and sand.
    fn color(&self, at: Vec2, y: f32) -> [f32; 4] {
        let mix = |a: Vec3, b: Vec3, t: f32| a.lerp(b, t.clamp(0.0, 1.0));
        // A ragged line where the turf gives out onto the beach.
        let outside = self.outside(at) + (noise(at * 4.5, 13) - 0.5) * 0.24;
        let mut color = mix(
            Vec3::new(0.42, 0.57, 0.24),
            Vec3::new(0.58, 0.64, 0.27),
            smooth(0.35, 0.65, noise(at * 1.1, 17)),
        );
        color = mix(
            color,
            Vec3::new(0.93, 0.80, 0.55),
            smooth(-0.52, -0.42, outside),
        );
        color *= 0.94 + 0.12 * noise(at * 7.0, 31);
        // Wet at the waterline, and green with the sea below it.
        color = mix(
            color,
            Vec3::new(0.66, 0.52, 0.32),
            smooth(WATER_LEVEL + 0.06, WATER_LEVEL, y),
        );
        color = mix(
            color,
            Vec3::new(0.30, 0.36, 0.28),
            smooth(WATER_LEVEL - 0.05, -0.55, y),
        );
        Color::srgb(color.x, color.y, color.z)
            .to_linear()
            .to_f32_array()
    }
}

#[derive(Default)]
struct Draft {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Draft {
    fn point(&mut self, at: Vec3, normal: Vec3, color: [f32; 4]) -> u32 {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colors.push(color);
        self.positions.len() as u32 - 1
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// What stands on a shoal: model, ground point, size and turn.
type Plant = (&'static str, Vec3, f32, f32);

/// The ground with its foam, and everything growing on it.
fn draft(footings: &[(Vec2, f32)]) -> (Draft, Draft, Vec<Plant>) {
    let shelf = Shelf::new(footings);
    let mut cells = BTreeSet::new();
    for &(at, reach) in footings {
        let low = ((at - reach - 1.45) / STEP).floor().as_ivec2();
        let high = ((at + reach + 1.45) / STEP).ceil().as_ivec2();
        for x in low.x..high.x {
            for y in low.y..high.y {
                if shelf.outside(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * STEP) < 0.5 {
                    cells.insert((x, y));
                }
            }
        }
    }
    let (mut ground, mut foam) = (Draft::default(), Draft::default());
    let mut points = BTreeMap::new();
    let white = Color::srgba(0.93, 0.97, 0.94, 0.8)
        .to_linear()
        .to_f32_array();
    let surf = WATER_LEVEL + 0.012;
    for &(x, y) in &cells {
        // Round the cell, so that where it crosses the sea can be traced.
        let corners = [(x, y), (x, y + 1), (x + 1, y + 1), (x + 1, y)];
        let ids = corners.map(|key| {
            *points.entry(key).or_insert_with(|| {
                let at = IVec2::from(key).as_vec2() * STEP;
                let height = shelf.height(at);
                let slope =
                    |way: Vec2| shelf.height(at + way * 0.07) - shelf.height(at - way * 0.07);
                let normal = Vec3::new(-slope(Vec2::X), 0.14, -slope(Vec2::Y)).normalize();
                ground.point(
                    Vec3::new(at.x, height, at.y),
                    normal,
                    shelf.color(at, height),
                )
            })
        });
        let [a, b, c, d] = ids;
        ground.indices.extend([a, b, d, d, b, c]);

        let mut crossings = Vec::new();
        for i in 0..4 {
            let [from, to] =
                [ids[i], ids[(i + 1) % 4]].map(|id| Vec3::from(ground.positions[id as usize]));
            if (from.y > WATER_LEVEL) != (to.y > WATER_LEVEL) {
                crossings.push(from.lerp(to, (WATER_LEVEL - from.y) / (to.y - from.y)));
            }
        }
        for pair in crossings.chunks_exact(2) {
            let (from, to) = (pair[0].with_y(surf), pair[1].with_y(surf));
            let along = (to - from).normalize_or(Vec3::X);
            let wide = along.cross(Vec3::Y) * (0.055 + 0.04 * noise(from.xz() * 3.0, 37));
            let (from, to) = (from - along * 0.02, to + along * 0.02);
            let [a, b, c, d] = [from - wide, from + wide, to - wide, to + wide]
                .map(|at| foam.point(at, Vec3::Y, white));
            foam.indices.extend([a, b, c, c, b, d]);
        }
    }

    // Planting, sown on a jittered lattice fixed in the world.
    let mut plants = Vec::new();
    for &(x, y) in &cells {
        if x.rem_euclid(3) != 0 || y.rem_euclid(3) != 0 {
            continue;
        }
        let roll = |salt| hash(x, y, salt);
        let at = (IVec2::new(x, y).as_vec2() + Vec2::new(roll(41), roll(43)) * 3.0) * STEP;
        let outside = shelf.outside(at);
        let pick = roll(47);
        let (model, size) = if outside < -0.52 {
            // The turf: tufts for the most part.
            if pick < 0.55 {
                ("flora/tuft", 1.1 + 0.6 * roll(53))
            } else if pick < 0.70 {
                ("flora/seed-grass", 1.0 + 0.5 * roll(53))
            } else if pick < 0.76 {
                ("flora/fern", 0.8 + 0.4 * roll(53))
            } else if pick < 0.80 {
                ("flora/daisy", 0.9 + 0.4 * roll(53))
            } else {
                continue;
            }
        } else if outside < -0.05 && pick < 0.12 {
            ("flora/boulder", 0.35 + 0.4 * roll(53))
        } else if (-0.02..0.14).contains(&outside) && pick < 0.10 {
            ("world/reeds", 0.7 + 0.3 * roll(53))
        } else {
            continue;
        };
        let foot = Vec3::new(at.x, shelf.height(at) - 0.02, at.y);
        plants.push((model, foot, size, roll(59) * std::f32::consts::TAU));
    }
    (ground, foam, plants)
}

/// Grows a shoal over `footings`, as children of `parent`.
pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    parent: Entity,
    footings: &[(Vec2, f32)],
) {
    if footings.is_empty() {
        return;
    }
    let (ground, foam, plants) = draft(footings);
    for (draft, alpha) in [(ground, AlphaMode::Opaque), (foam, AlphaMode::Blend)] {
        if draft.indices.is_empty() {
            continue;
        }
        commands.spawn((
            Mesh3d(meshes.add(draft.mesh())),
            MeshMaterial3d(materials.add(StandardMaterial {
                perceptual_roughness: 0.95,
                reflectance: 0.1,
                alpha_mode: alpha,
                double_sided: true,
                cull_mode: None,
                ..default()
            })),
            ChildOf(parent),
        ));
    }
    for (model, at, size, turn) in plants {
        visual::scene(
            commands,
            assets,
            format!("farm/{model}.glb#Scene0"),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(size)),
            Some(parent),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_footings_make_one_flat_shoal_ringed_with_foam() {
        let footings = [(Vec2::ZERO, 0.62), (Vec2::new(0.92, 0.0), 0.62)];
        let shelf = Shelf::new(&footings);
        for i in 0..=20 {
            let at = Vec2::new(i as f32 * 0.046, 0.0);
            assert!(shelf.height(at) > -0.06, "{at}");
        }
        assert!(shelf.height(Vec2::new(3.0, 0.0)) < -0.5);
        let (ground, foam, _) = draft(&footings);
        assert!(!ground.indices.is_empty() && !foam.indices.is_empty());
    }
}
