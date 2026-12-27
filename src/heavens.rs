//! The light of the whole sky. An HDR picture of it, with its clouds, the glow about the sun and
//! the ground below, is painted from the hour and the weather, blurred once for every roughness,
//! and lights and is mirrored by everything in view. WebGL 2 cannot do the blurring on the
//! graphics card, so it is done here, and only when the sky has changed.

use std::f32::consts::{PI, TAU};

use bevy::{
    asset::{RenderAssetUsages, uuid_handle},
    image::ImageSampler,
    light::{AmbientLight, EnvironmentMapLight},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor,
        TextureViewDimension,
    },
};

use crate::{farm::Farm, world::YardCamera};

const SHARP: Handle<Image> = uuid_handle!("0d6f0e0b-7c0e-4a52-9d54-3f1b8e7a6c21");
const MATT: Handle<Image> = uuid_handle!("b8f3a1d4-52c9-4e1f-8a06-91c7d2e4f530");

/// Texels along a side of the sharpest picture, and how often it is halved.
const SIDE: usize = 64;
const LEVELS: usize = 7;
const SOFT: usize = 8;
/// Directions gathered for each texel of the blurred pictures.
const GATHER: usize = 24;
/// Seconds between one painting and the next, however fast the sky changes.
const REST: f32 = 1.5;

/// What the sky is painted from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sky {
    ambient: Vec3,
    air: Vec3,
    sun: Vec3,
    toward: Vec3,
    cloud: f32,
    /// In a room the light comes in at the windows.
    indoors: bool,
}

impl Sky {
    /// Whether the difference would show.
    fn far_from(&self, other: &Self) -> bool {
        let apart = |a: Vec3, b: Vec3| a.distance(b) > 0.02 * (a.length() + b.length());
        self.indoors != other.indoors
            || apart(self.ambient, other.ambient)
            || apart(self.air, other.air)
            || apart(self.sun, other.sun)
            || self.toward.distance(other.toward) > 0.02
            || (self.cloud - other.cloud).abs() > 0.05
    }

    /// The light arriving from `way`, where 1 is what the ambient light alone would give.
    fn light(&self, way: Vec3) -> Vec3 {
        if self.indoors {
            return self.room(way);
        }
        let up = way.y;
        let ground = {
            // The meadow throws back some of the sun and sky, greener than it came.
            let bounce = self.ambient * 0.5 + self.sun * self.toward.y.max(0.0) * 0.32;
            bounce * Vec3::new(0.44, 0.46, 0.24)
        };
        if up < -0.04 {
            return ground;
        }
        let rise = up.max(0.0).powf(0.55);
        let horizon = self.ambient * 0.62 + self.air * self.ambient.max_element() * 0.75;
        let mut sky = horizon.lerp(self.ambient * Vec3::new(0.84, 0.95, 1.12), rise);
        // Heaped clouds, whiter on the side toward the sun.
        let flat = Vec2::new(way.x, way.z) / (up.max(0.0) + 0.22);
        let heap = billow(flat * 1.7);
        let cover = 0.56 - 0.30 * self.cloud;
        let there = smooth(cover, cover + 0.16, heap) * smooth(0.02, 0.22, up);
        let facing = way.dot(self.toward) * 0.5 + 0.5;
        let lit = self.ambient * 0.9 + self.sun * (0.12 + 0.34 * facing * facing);
        sky = sky.lerp(lit * (1.0 - 0.45 * self.cloud), there * 0.85);
        // The glow of the air about the sun. The disc itself is a lamp of its own.
        let near = way.dot(self.toward).max(0.0);
        sky += self.sun * (1.0 - 0.8 * self.cloud) * (0.10 * near.powi(6) + 0.9 * near.powi(60));
        // Far trees stand along the horizon.
        let round = way.z.atan2(way.x);
        let trees = 0.05 + 0.07 * billow(Vec2::new(round.cos(), round.sin()) * 4.0);
        let wood = self.ambient * Vec3::new(0.16, 0.21, 0.13) + ground * 0.25;
        wood.lerp(sky, smooth(trees - 0.03, trees + 0.03, up))
    }

    /// Plastered walls with tall windows in them, over a wooden floor.
    fn room(&self, way: Vec3) -> Vec3 {
        let wall = self.ambient * Vec3::new(0.92, 0.84, 0.74);
        if way.y < -0.35 {
            return self.ambient * Vec3::new(0.62, 0.42, 0.26);
        }
        let round = (way.z.atan2(way.x) / TAU + 0.5) * 6.0;
        let pane = smooth(0.32, 0.26, (round.fract() - 0.5).abs())
            * smooth(0.02, 0.08, way.y)
            * smooth(0.72, 0.64, way.y);
        let above = wall * (0.85 + 0.35 * way.y);
        above.lerp(self.ambient * Vec3::new(2.6, 2.8, 3.0), pane)
    }
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn billow(at: Vec2) -> f32 {
    use crate::world::mottle;
    mottle(at.x + 3.1, at.y + 7.7) * 0.55
        + mottle(at.x * 2.3 + 11.0, at.y * 2.3) * 0.29
        + mottle(at.x * 5.1, at.y * 5.1 + 5.0) * 0.16
}

/// The way a texel of a cube map looks, in the world. Bevy mirrors cube maps front to back.
fn way(face: usize, x: usize, y: usize, side: usize) -> Vec3 {
    let u = 2.0 * (x as f32 + 0.5) / side as f32 - 1.0;
    let v = 2.0 * (y as f32 + 0.5) / side as f32 - 1.0;
    let at = match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    };
    (at * Vec3::new(1.0, 1.0, -1.0)).normalize()
}

/// The texel of one level that `way` falls on.
fn texel(way: Vec3, side: usize) -> usize {
    let at = way * Vec3::new(1.0, 1.0, -1.0);
    let size = at.abs();
    let (face, u, v, long) = if size.x >= size.y && size.x >= size.z {
        if at.x > 0.0 {
            (0, -at.z, -at.y, size.x)
        } else {
            (1, at.z, -at.y, size.x)
        }
    } else if size.y >= size.z {
        if at.y > 0.0 {
            (2, at.x, at.z, size.y)
        } else {
            (3, at.x, -at.z, size.y)
        }
    } else if at.z > 0.0 {
        (4, at.x, -at.y, size.z)
    } else {
        (5, -at.x, -at.y, size.z)
    };
    let along = |t: f32| (((t / long * 0.5 + 0.5) * side as f32) as usize).min(side - 1);
    (face * side + along(v)) * side + along(u)
}

fn every_texel(side: usize) -> impl Iterator<Item = Vec3> {
    (0..6 * side * side).map(move |i| way(i / (side * side), i % side, i / side % side, side))
}

/// The same picture at half the size.
fn halve(picture: &[Vec3], side: usize) -> Vec<Vec3> {
    let half = side / 2;
    (0..6 * half * half)
        .map(|i| {
            let (face, x, y) = (i / (half * half), i % half * 2, i / half % half * 2);
            let at = (face * side + y) * side + x;
            (picture[at] + picture[at + 1] + picture[at + side] + picture[at + side + 1]) / 4.0
        })
        .collect()
}

/// Spreads `index` evenly over the unit square.
fn scatter(index: usize) -> (f32, f32) {
    (
        (index as f32 + 0.5) / GATHER as f32,
        (index as u32).reverse_bits() as f32 / 4_294_967_296.0,
    )
}

/// The picture as a surface this rough mirrors it, by the GGX lobe Bevy lights with.
fn blur(chain: &[Vec<Vec3>], level: usize) -> Vec<Vec3> {
    let rough = level as f32 / (LEVELS - 1) as f32;
    let a2 = rough.powi(4);
    let from = level.saturating_sub(1).max(1);
    let sharp = &chain[from];
    let lobe: Vec<(Vec3, f32)> = (0..GATHER)
        .filter_map(|index| {
            let (u, v) = scatter(index);
            let cos = ((1.0 - u) / (1.0 + (a2 - 1.0) * u)).sqrt();
            let sin = (1.0 - cos * cos).max(0.0).sqrt();
            let half = Vec3::new(sin * (TAU * v).cos(), sin * (TAU * v).sin(), cos);
            let light = 2.0 * half.z * half - Vec3::Z;
            (light.z > 0.0).then_some((light, light.z))
        })
        .collect();
    every_texel(SIDE >> level)
        .map(|normal| {
            let (side, other) = normal.any_orthonormal_pair();
            let (sum, weight) = lobe
                .iter()
                .fold((Vec3::ZERO, 0.0), |(sum, total), (at, w)| {
                    let light = side * at.x + other * at.y + normal * at.z;
                    (sum + sharp[texel(light, SIDE >> from)] * *w, total + w)
                });
            sum / weight
        })
        .collect()
}

/// The first nine spherical harmonics, already weighted for a matt surface.
fn harmonics(n: Vec3) -> [f32; 9] {
    let (one, two) = (2.0 / 3.0, 0.25);
    [
        0.282_095,
        0.488_603 * n.y * one,
        0.488_603 * n.z * one,
        0.488_603 * n.x * one,
        1.092_548 * n.x * n.y * two,
        1.092_548 * n.y * n.z * two,
        0.315_392 * (3.0 * n.z * n.z - 1.0) * two,
        1.092_548 * n.x * n.z * two,
        0.546_274 * (n.x * n.x - n.y * n.y) * two,
    ]
}

/// The light a matt surface gathers from the whole picture.
fn matt(picture: &[Vec3], side: usize) -> Vec<Vec3> {
    let mut sums = [Vec3::ZERO; 9];
    let mut whole = 0.0;
    for (way, light) in every_texel(side).zip(picture) {
        // Texels near a cube's corners cover less of the sky.
        let share = way.abs().max_element().powi(3);
        whole += share;
        let plain = harmonics(way);
        for (index, sum) in sums.iter_mut().enumerate() {
            // `harmonics` carries the matt weights once, and they belong only to the second use.
            let weight = [1.0, 1.5, 4.0][usize::from(index > 0) + usize::from(index > 3)];
            *sum += *light * plain[index] * weight * share;
        }
    }
    every_texel(SOFT)
        .map(|normal| {
            harmonics(normal)
                .iter()
                .zip(&sums)
                .fold(Vec3::ZERO, |light, (basis, sum)| light + *sum * *basis)
                * (4.0 * PI / whole)
        })
        .map(|light| light.max(Vec3::ZERO))
        .collect()
}

/// A sixteen-bit float, as the graphics card stores one.
fn half(value: f32) -> u16 {
    let value = value.clamp(0.0, 60_000.0);
    if value < 6.2e-5 {
        return (value * 16_777_216.0) as u16;
    }
    let bits = value.to_bits();
    ((((bits >> 23) & 0xFF) - 112) << 10 | ((bits >> 13) & 0x3FF)) as u16
}

/// Packs a chain of pictures, each face with all its sizes in turn.
fn cube(chain: &[Vec<Vec3>], side: usize) -> Image {
    let mut data = Vec::new();
    for face in 0..6 {
        for (level, picture) in chain.iter().enumerate() {
            let count = (side >> level) * (side >> level);
            for light in &picture[face * count..(face + 1) * count] {
                for value in [light.x, light.y, light.z, 1.0] {
                    data.extend(half(value).to_le_bytes());
                }
            }
        }
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: side as u32,
            height: side as u32,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = chain.len() as u32;
    image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST;
    image.sampler = ImageSampler::linear();
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

/// The sky as rough things mirror it, and as matt ones gather it.
fn paint(sky: &Sky) -> (Image, Image) {
    let mut chain = vec![
        every_texel(SIDE)
            .map(|way| sky.light(way))
            .collect::<Vec<_>>(),
    ];
    for level in 1..LEVELS {
        chain.push(halve(&chain[level - 1], SIDE >> (level - 1)));
    }
    let soft = matt(&chain[2], SIDE >> 2);
    let blurred: Vec<_> = (0..LEVELS)
        .map(|level| {
            if level == 0 {
                chain[0].clone()
            } else {
                blur(&chain, level)
            }
        })
        .collect();
    (cube(&blurred, SIDE), cube(&[soft], SOFT))
}

#[derive(Default)]
pub(crate) struct Painted {
    sky: Option<Sky>,
    when: f32,
}

/// Paints the sky the hour and the weather call for, and lights every camera's view with it in
/// place of the even light it stands for.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn heavens(
    mut commands: Commands,
    time: Res<Time<Real>>,
    farm: Option<Res<Farm>>,
    ambient: Res<GlobalAmbientLight>,
    air: Res<ClearColor>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    mut cameras: Query<(Entity, Option<&mut EnvironmentMapLight>), With<YardCamera>>,
    mut images: ResMut<Assets<Image>>,
    mut painted: Local<Painted>,
) {
    if cameras.is_empty() {
        return;
    }
    // The brightest: a stage of its own may be lit while the farm's sun waits.
    let Some((sun, place)) = suns
        .iter()
        .max_by(|a, b| a.0.illuminance.total_cmp(&b.0.illuminance))
    else {
        return;
    };
    let brightness = ambient.brightness.max(1.0);
    let sky = Sky {
        ambient: ambient.color.to_linear().to_vec3(),
        air: air.0.to_linear().to_vec3(),
        // What a matt white field would throw back, against the sky's own light.
        sun: sun.color.to_linear().to_vec3() * sun.illuminance / PI / brightness,
        toward: place.back().as_vec3(),
        cloud: crate::weather::at(time.elapsed_secs()).cloud,
        indoors: farm.is_some_and(|farm| farm.is_indoors()),
    };
    // By day the sun does the lighting and the sky only fills, so that shadows have some depth.
    let brightness = brightness * (1.0 - 0.28 * smooth(200.0, 950.0, brightness));
    let now = time.elapsed_secs();
    let stale = painted.sky.is_none_or(|old| {
        old.indoors != sky.indoors || (old.far_from(&sky) && now - painted.when > REST)
    });
    if stale {
        painted.sky = Some(sky);
        painted.when = now;
        // Painted over in place: a new picture would leave a moment of darkness while it loads.
        let (sharp, soft) = paint(&sky);
        for (handle, picture) in [(&SHARP, sharp), (&MATT, soft)] {
            images
                .insert(handle, picture)
                .expect("a fixed handle always has room");
        }
    }
    for (camera, light) in &mut cameras {
        match light {
            Some(mut light) => {
                if light.intensity != brightness {
                    light.intensity = brightness;
                }
            }
            None => {
                commands.entity(camera).insert((
                    EnvironmentMapLight {
                        diffuse_map: MATT,
                        specular_map: SHARP,
                        intensity: brightness,
                        ..default()
                    },
                    // The painted sky stands in for the even light.
                    AmbientLight {
                        brightness: 0.0,
                        ..default()
                    },
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: Sky = Sky {
        ambient: Vec3::ONE,
        air: Vec3::new(0.35, 0.5, 0.6),
        sun: Vec3::splat(2.5),
        toward: Vec3::new(0.3, 0.9, 0.3),
        cloud: 0.0,
        indoors: false,
    };

    #[test]
    fn a_texel_looks_the_way_it_is_found_from() {
        for side in [2, 8, 64] {
            for (index, way) in every_texel(side).enumerate() {
                assert_eq!(texel(way, side), index);
            }
        }
    }

    #[test]
    fn an_even_sky_lights_everything_evenly() {
        let even = vec![Vec3::splat(2.0); 6 * 16 * 16];
        for light in matt(&even, 16) {
            assert!(light.distance(Vec3::splat(2.0)) < 0.05, "{light}");
        }
    }

    #[test]
    fn what_faces_the_sky_is_lit_most() {
        let picture: Vec<_> = every_texel(16).map(|way| NOON.light(way)).collect();
        let soft = matt(&picture, 16);
        let above = soft[texel(Vec3::Y, SOFT)].element_sum();
        let below = soft[texel(Vec3::NEG_Y, SOFT)].element_sum();
        assert!(above > below * 1.5, "{above} {below}");
    }

    #[test]
    fn halves_keep_their_value() {
        for (value, bits) in [(0.0, 0), (1.0, 0x3C00), (0.5, 0x3800), (2.0, 0x4000)] {
            assert_eq!(half(value), bits);
        }
    }

    #[test]
    fn every_size_of_every_face_is_packed() {
        let (sharp, soft) = paint(&NOON);
        let texels: usize = (0..LEVELS).map(|level| (SIDE >> level).pow(2)).sum();
        assert_eq!(sharp.data.unwrap().len(), texels * 6 * 8);
        assert_eq!(soft.data.unwrap().len(), SOFT * SOFT * 6 * 8);
    }
}
