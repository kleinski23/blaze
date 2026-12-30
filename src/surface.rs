//! Normal and roughness maps for the scenery: eight small tiling reliefs, made at startup, that
//! `grain.wesl` lays over every surface by what its colour and shine say it is made of.

use std::f32::consts::TAU;

use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

/// The one set of maps every paint shares.
pub(crate) const MAPS: Handle<Image> = uuid_handle!("5e0b7a52-93b4-4d3c-8f7e-2a61c4d9b017");

pub(crate) fn lay(mut images: ResMut<Assets<Image>>) {
    // Low graphics never reads them, but WebGL 2 still wants an array in the slot.
    let side = if crate::quality::low() { 1 } else { SIDE };
    images
        .insert(&MAPS, maps(side))
        .expect("a fixed handle always has room");
}

const SIDE: usize = 256;
/// Eight, not six: WebGL 2 would take six layers for a cube.
const LAYERS: usize = 8;

fn speck(x: i32, y: i32, seed: i32) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_274_126_177)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
    h = (h ^ (h >> 16)).wrapping_mul(2_654_435_769);
    (h >> 8) as f32 / 16_777_216.0
}

/// Smooth noise with `across` and `down` cells to the tile, so that it meets itself at the edges.
fn noise(u: f32, v: f32, across: i32, down: i32, seed: i32) -> f32 {
    let (x, y) = (u * across as f32, v * down as f32);
    let (ix, iy) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(x - ix), ease(y - iy));
    let at = |dx: i32, dy: i32| {
        speck(
            (ix as i32 + dx).rem_euclid(across),
            (iy as i32 + dy).rem_euclid(down),
            seed,
        )
    };
    at(0, 0)
        .lerp(at(1, 0), fx)
        .lerp(at(0, 1).lerp(at(1, 1), fx), fy)
}

fn rough(u: f32, v: f32, cells: i32, seed: i32) -> f32 {
    noise(u, v, cells, cells, seed) * 0.5
        + noise(u, v, cells * 2, cells * 2, seed + 1) * 0.27
        + noise(u, v, cells * 4, cells * 4, seed + 2) * 0.15
        + noise(u, v, cells * 8, cells * 8, seed + 3) * 0.08
}

/// How far `u`, `v` is from the nearest and the second nearest of the scattered points.
fn cells(u: f32, v: f32, count: i32, seed: i32) -> (f32, f32) {
    let (x, y) = (u * count as f32, v * count as f32);
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut near, mut next) = (9.0_f32, 9.0_f32);
    for cy in iy - 1..=iy + 1 {
        for cx in ix - 1..=ix + 1 {
            let (tx, ty) = (cx.rem_euclid(count), cy.rem_euclid(count));
            let px = cx as f32 + 0.15 + 0.7 * speck(tx, ty, seed);
            let py = cy as f32 + 0.15 + 0.7 * speck(tx, ty, seed + 9);
            let out = (px - x).hypot(py - y);
            if out < near {
                (near, next) = (out, near);
            } else {
                next = next.min(out);
            }
        }
    }
    (near, next)
}

/// How high the topmost of the scattered blades stands at `u`, `v`. Each is short, straight and
/// pointed, and lies its own way: noise drawn out into blades joins up into worms.
fn blades(u: f32, v: f32, count: i32, seed: i32) -> f32 {
    let spot = Vec2::new(u, v) * count as f32;
    let cell = spot.floor().as_ivec2();
    let mut top = 0.0_f32;
    for cy in cell.y - 1..=cell.y + 1 {
        for cx in cell.x - 1..=cell.x + 1 {
            let (tx, ty) = (cx.rem_euclid(count), cy.rem_euclid(count));
            for blade in 0..3 {
                let roll = |salt: i32| speck(tx, ty, seed + blade * 7 + salt);
                let root = Vec2::new(cx as f32 + roll(0), cy as f32 + roll(1));
                let way = Vec2::from_angle((roll(2) - 0.5) * 2.4 + TAU * 0.25);
                let out = spot - root;
                let along = out.dot(way) / (0.6 + 0.35 * roll(3));
                if (0.0..1.0).contains(&along) {
                    let half = 0.13 * (1.0 - along * along);
                    let across = out.perp_dot(way).abs() / half.max(0.001);
                    top = top.max(
                        (1.0 - across * across) * (0.45 + 0.55 * roll(4)) * step(0.0, 0.2, along),
                    );
                }
            }
        }
    }
    top
}

fn step(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The height and the roughness of layer `layer` at a spot, each from 0 to 1. The order matches
/// `grain.wesl`.
fn relief(layer: usize, u: f32, v: f32) -> (f32, f32) {
    match layer {
        // Trodden earth, with grit where feet have not smoothed it.
        0 => {
            let (near, _) = cells(u, v, 46, 3);
            let loose = step(0.48, 0.72, rough(u, v, 7, 5));
            let grit = step(0.36, 0.05, near) * loose;
            let packed = rough(u, v, 7, 11);
            (
                packed * 0.80 + grit * 0.12,
                0.88 - 0.25 * step(0.6, 0.35, packed),
            )
        }
        // Wood: long grain that bends about knots. The models bring their own boards.
        1 => {
            let bend = noise(u, v, 3, 5, 21) * 0.09;
            let rings = ((v + bend) * TAU * 14.0).sin() * 0.5 + 0.5;
            let fibre = noise(u, v, 5, 96, 23) * 0.6 + noise(u, v, 9, 128, 24) * 0.4;
            (rings * 0.30 + fibre * 0.70, 0.45 + 0.4 * fibre)
        }
        // Weathered stone: chipped and pitted. The models bring their own joints.
        2 => {
            let chips = rough(u, v, 12, 33);
            let (near, _) = cells(u, v, 34, 31);
            let pit = step(0.30, 0.05, near) * step(0.5, 0.7, noise(u, v, 13, 13, 35));
            (0.15 + chips * 0.8 - pit * 0.15, 0.62 + 0.3 * chips)
        }
        // Plaster and fired clay, with the sweep of the trowel.
        3 => {
            let sweep = noise(u + noise(u, v, 4, 4, 41) * 0.12, v, 4, 11, 42);
            (sweep * 0.6 + rough(u, v, 16, 43) * 0.4, 0.55 + 0.35 * sweep)
        }
        // Leaves: overlapping, each with a waxy face and a raised rib.
        4 => {
            let (near, next) = cells(u, v, 20, 51);
            let leaf = step(0.0, 0.3, next - near);
            let rib = step(0.10, 0.0, near);
            let face = 1.0 - near * 0.9;
            (
                leaf * 0.55 * face + rib * 0.2 + rough(u, v, 10, 53) * 0.25,
                0.40 + 0.35 * (1.0 - leaf),
            )
        }
        // Metal, brushed along and dented by hand.
        5 => {
            let brush = noise(u, v, 4, 128, 61);
            let (dent, _) = cells(u, v, 11, 63);
            (
                dent * 0.55 + brush * 0.2,
                0.25 + 0.4 * brush + 0.2 * rough(u, v, 5, 65),
            )
        }
        // Woven cloth.
        6 => {
            let (warp, weft) = ((u * TAU * 32.0).sin(), (v * TAU * 32.0).sin());
            let over = if warp * weft > 0.0 {
                warp.abs()
            } else {
                weft.abs()
            };
            (over * 0.7 + rough(u, v, 8, 71) * 0.3, 0.75 + 0.2 * over)
        }
        // Turf: tufts, and the short separate blades lying over one another in them.
        _ => {
            let blades = blades(u, v, 24, 83);
            let tufts = rough(u, v, 9, 85);
            (blades * 0.40 + tufts * 0.60, 0.92 - 0.2 * blades)
        }
    }
}

/// How steep each layer is made.
const STEEP: [f32; LAYERS] = [6.0, 4.0, 6.0, 4.0, 8.0, 2.2, 3.0, 4.0];

/// Red and green: which way the surface leans. Blue: how rough. Alpha: how high it stands.
fn maps(full: usize) -> Image {
    let mut data = Vec::with_capacity(LAYERS * full * full * 4 * 4 / 3 + 64);
    let mut levels = 0;
    for (layer, steep) in STEEP.iter().enumerate() {
        let spots: Vec<(f32, f32)> = (0..full * full)
            .map(|i| {
                let at = |t: usize| (t as f32 + 0.5) / full as f32;
                relief(layer, at(i % full), at(i / full))
            })
            .collect();
        let height = |x: usize, y: usize| spots[y % full * full + x % full].0;
        let mut picture: Vec<[f32; 4]> = (0..full * full)
            .map(|i| {
                let (x, y) = (i % full, i / full);
                let lean = Vec2::new(
                    height(x + full - 1, y) - height(x + 1, y),
                    height(x, y + full - 1) - height(x, y + 1),
                ) * *steep;
                let normal = lean.extend(1.0).normalize();
                [
                    normal.x * 0.5 + 0.5,
                    normal.y * 0.5 + 0.5,
                    spots[i].1,
                    spots[i].0,
                ]
            })
            .collect();
        let mut side = full;
        levels = 0;
        loop {
            data.extend(
                picture
                    .iter()
                    .flatten()
                    .map(|value| (value.clamp(0.0, 1.0) * 255.0 + 0.5) as u8),
            );
            levels += 1;
            if side == 1 {
                break;
            }
            let half = side / 2;
            picture = (0..half * half)
                .map(|i| {
                    let at = (i / half * 2) * side + i % half * 2;
                    std::array::from_fn(|c| {
                        (picture[at][c]
                            + picture[at + 1][c]
                            + picture[at + side][c]
                            + picture[at + side + 1][c])
                            / 4.0
                    })
                })
                .collect();
            side = half;
        }
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: full as u32,
            height: full as u32,
            depth_or_array_layers: LAYERS as u32,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turf_has_detail_in_both_directions() {
        let mut variation = Vec2::ZERO;
        let step = 1.0 / SIDE as f32;
        for i in 0..SIDE * SIDE {
            let u = (i % SIDE) as f32 * step;
            let v = (i / SIDE) as f32 * step;
            let height = relief(7, u, v).0;
            variation.x += (relief(7, u + step, v).0 - height).abs();
            variation.y += (relief(7, u, v + step).0 - height).abs();
        }
        assert!(
            variation.max_element() < 1.5 * variation.min_element(),
            "{variation}"
        );
    }

    #[test]
    fn every_layer_has_all_its_sizes() {
        let image = maps(SIDE);
        let texels: usize = (0..9).map(|level| (SIDE >> level).pow(2)).sum();
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        assert_eq!(image.data.unwrap().len(), texels * LAYERS * 4);
    }

    #[test]
    fn a_tile_meets_itself_at_its_edges() {
        for layer in 0..LAYERS {
            for i in 0..32 {
                let v = i as f32 / 32.0;
                let (left, right) = (relief(layer, 0.0, v), relief(layer, 0.9999, v));
                assert!((left.0 - right.0).abs() < 0.05, "{layer} {v}");
            }
        }
    }
}
