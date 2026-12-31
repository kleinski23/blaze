//! Paints the land, roads and buildings of the town being played over the painted land of the
//! map, as `assets/farm/ui/town-map.js` does in the browser. Change both together.
use super::map::place;
use crate::{
    farm::Tile,
    world::{relief, town},
};
use bevy::prelude::*;

pub(super) const LAND: &str = "farm/ui/map/valley.webp";
/// Pixels of the painted land in a map unit.
const SCALE: f32 = 2.;
/// Map units in a metre.
const METRE: f32 = 6.5;
/// The build menu's pictures leave this much room round what they show.
const MARGIN: f32 = 1.3;
const TREES: [&str; 3] = ["oak-tree", "apple-tree", "young-oak"];

const EARTH: u32 = 0x7a5a34;
const WORN: u32 = 0xe2c48d;
const INK: u32 = 0x3a261c;

struct Picture {
    image: Handle<Image>,
    foot: Vec2,
    side: f32,
}

/// The land and what stands on it, kept until every picture has loaded.
pub(super) struct Sheet {
    land: Handle<Image>,
    pictures: Vec<Picture>,
    painted: bool,
}

impl Sheet {
    fn new(assets: &AssetServer) -> Self {
        let mut standing = standing();
        standing.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        Self {
            land: assets.load(LAND),
            pictures: standing
                .into_iter()
                .map(|(path, at, side)| Picture {
                    image: assets.load(path),
                    foot: place(at),
                    side,
                })
                .collect(),
            painted: false,
        }
    }
}

/// The picture of each thing on the map, where it stands and the side of its box in map units.
fn standing() -> Vec<(String, Vec2, f32)> {
    let built = |name: &str, at, width| (format!("farm/ui/build/{name}.webp"), at, width * MARGIN);
    let drawn = |name: &str, at, width| (format!("farm/ui/map/{name}.webp"), at, width);
    let farm = town::structure;
    let mut all = vec![
        built("stone-fountain", town::fountain(), 26.),
        drawn("farmhouse", farm("farmhouse"), 50.),
        drawn("tower", farm("tower"), 34.),
        built("fire-pit", farm("campfire"), 24.),
        built("greenhouse-4x4", farm("greenhouse"), 44.),
        built("florist", farm("nursery"), 40.),
        built("tool-house", farm("shed"), 38.),
        built("potting-shed", farm("terrace"), 38.),
        built("cabin", farm("coop"), 34.),
        built("general-store", farm("stand"), 38.),
    ];
    all.extend(town::buildings().iter().map(|b| built(&b.model, b.at, 46.)));
    all.extend(
        town::trees()
            .iter()
            .enumerate()
            .map(|(i, &(x, z, size, ..))| built(TREES[i % 3], Vec2::new(x, z), 18. + 8. * size)),
    );
    for (i, (model, at, scale)) in town::objects().enumerate() {
        if model.ends_with("-tree") {
            all.push(built(TREES[i % 3], at, 22. * scale));
        } else if model.starts_with("upgrades/shop-") {
            all.push(built("general-store", at, 38. * scale));
        }
    }
    all
}

/// What a road surface looks like from afar.
fn surface(tile: Tile) -> u32 {
    match tile {
        Tile::Dirt => 0xc9a26c,
        Tile::Gravel => 0xb3a78e,
        Tile::Sand => 0xe2c98f,
        Tile::Cobble => 0x958f86,
        Tile::Stone => 0xb9ad97,
        Tile::CrazyPaving => 0xb08d6c,
        Tile::Slate => 0x5f6a78,
        Tile::Brick => 0xb06045,
        Tile::Herringbone => 0xa8553b,
        Tile::EdgedBrick => 0xb3694d,
        Tile::Terracotta => 0xc0683f,
        Tile::Victorian => 0x8c6a5c,
        Tile::Marble => 0xddd8cc,
        Tile::Planks => 0x96683f,
        Tile::Decking => 0x7d5232,
        Tile::Sleepers => 0x8f7658,
        Tile::LogRounds => 0xa9824f,
        Tile::SteppingStones => 0xa9a596,
        Tile::Grass | Tile::Meadow | Tile::Clover | Tile::LongGrass => WORN,
    }
}

/// Paints the town onto the land once everything has loaded.
pub(super) fn paint(
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut sheet: Local<Option<Sheet>>,
) {
    let sheet = sheet.get_or_insert_with(|| Sheet::new(&assets));
    let waiting = |image| !assets.is_loaded(image) && !assets.load_state(image).is_failed();
    if sheet.painted || waiting(&sheet.land) || sheet.pictures.iter().any(|p| waiting(&p.image)) {
        return;
    }
    sheet.painted = true;
    // Taken out while it is painted, so the pictures can be read.
    let Some((size, mut data)) = images
        .get_mut(&sheet.land)
        .and_then(|mut land| Some((land.size(), land.data.take()?)))
    else {
        return;
    };
    let mut canvas = Canvas {
        data: &mut data,
        size,
    };
    lay(&mut canvas);
    for picture in &sheet.pictures {
        if let Some(image) = images.get(&picture.image)
            && let Some(pixels) = &image.data
        {
            canvas.stamp(pixels, image.size(), picture.foot, picture.side);
        }
    }
    if let Some(mut land) = images.get_mut(&sheet.land) {
        land.data = Some(data);
    }
}

/// The lie of the land, the roads and the lighthouse.
fn lay(canvas: &mut Canvas) {
    let land = town::land();
    for &(x, z, radius, height) in &land.hills {
        canvas.rise(Vec2::new(x, z), radius, height);
    }
    for &(x, z, radius, height, _) in &land.plateaus {
        canvas.rise(Vec2::new(x, z), radius + 1., height);
    }
    let way = |points: &[(f32, f32)]| {
        points
            .windows(2)
            .map(|ends| (place(ends[0].into()), place(ends[1].into())))
            .collect::<Vec<_>>()
    };
    for (color, width) in [(0x8b8a55, 15.), (0x6f6a42, 10.), (0x59532f, 4.)] {
        for (from, to) in land.ravines.iter().flat_map(|points| way(points)) {
            canvas.line(from, to, width, color, 1.);
        }
    }
    for (color, width) in [(EARTH, 10.), (WORN, 8.)] {
        for (from, to) in town::paths().iter().flat_map(|points| way(points)) {
            canvas.line(from, to, width, color, 1.);
        }
    }
    for road in town::laid().roads() {
        let (from, to) = road.ends();
        canvas.line(place(from), place(to), 8., surface(road.tile), 1.);
    }
    for (at, across) in relief::bridges() {
        let (at, side) = (place(at), across.perp());
        for (length, width, color) in [(12.5, 11., 0x4a2f1a), (11.5, 9., 0xa87443)] {
            for step in -(length as i32)..=length as i32 {
                let plank = at + across * step as f32;
                let color = if width == 9. && step % 4 == 0 {
                    0x4a2f1a
                } else {
                    color
                };
                canvas.line(
                    plank - side * width / 2.,
                    plank + side * width / 2.,
                    1.2,
                    color,
                    1.,
                );
            }
        }
    }
    canvas.lighthouse(place(town::structure("lighthouse")));
}

struct Canvas<'a> {
    data: &'a mut [u8],
    size: UVec2,
}

impl Canvas<'_> {
    fn blend(&mut self, x: u32, y: u32, color: Vec3, alpha: f32) {
        let at = ((y * self.size.x + x) * 4) as usize;
        for (value, to) in self.data[at..at + 3].iter_mut().zip(color.to_array()) {
            *value = (f32::from(*value)).lerp(to, alpha.clamp(0., 1.)).round() as u8;
        }
    }

    /// Calls `ink` for each pixel within a box in map units, with the pixel's middle on the map.
    fn cover(&mut self, low: Vec2, high: Vec2, ink: impl Fn(Vec2) -> (Vec3, f32)) {
        let edge = self.size.as_vec2();
        let low = (low * SCALE).floor().clamp(Vec2::ZERO, edge).as_uvec2();
        let high = (high * SCALE).ceil().clamp(Vec2::ZERO, edge).as_uvec2();
        for y in low.y..high.y {
            for x in low.x..high.x {
                let (color, alpha) = ink((UVec2::new(x, y).as_vec2() + 0.5) / SCALE);
                if alpha > 0. {
                    self.blend(x, y, color, alpha);
                }
            }
        }
    }

    /// A line with round ends.
    fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: u32, alpha: f32) {
        let (along, half) = (to - from, width / 2.);
        let color = rgb(color);
        self.cover(from.min(to) - half - 1., from.max(to) + half + 1., |at| {
            let share = (at - from).dot(along) / along.length_squared().max(1e-6);
            let gap = at.distance(from + along * share.clamp(0., 1.));
            (color, ((half - gap) * SCALE + 0.5).clamp(0., 1.) * alpha)
        });
    }

    /// A hill lit from the north-west, or a hollow, with short strokes of ink down a hill.
    fn rise(&mut self, at: Vec2, radius: f32, height: f32) {
        let (middle, r) = (place(at), radius * METRE * 0.9);
        let (light, stops): (f32, &[(f32, u32, f32)]) = if height > 0. {
            (
                0.36,
                &[
                    (0., 0xe0dca0, 0.75),
                    (0.45, 0xb9bd7c, 0.3),
                    (0.8, 0x57633a, 0.5),
                    (1., 0x57633a, 0.),
                ],
            )
        } else {
            (
                0.62,
                &[
                    (0., 0x6d6a45, 0.45),
                    (0.6, 0x6d6a45, 0.3),
                    (1., 0xd9d49a, 0.),
                ],
            )
        };
        let lit = middle + (light - 0.5) * 2. * r;
        self.cover(middle - r, middle + r, |at| {
            let share = (at.distance(lit) / (r * 2. * 0.62)).min(1.);
            let next = stops.partition_point(|stop| stop.0 < share).max(1);
            let (from, to) = (stops[next - 1], stops[next]);
            let t = (share - from.0) / (to.0 - from.0);
            let rim = ((r - at.distance(middle)) * SCALE + 0.5).clamp(0., 1.);
            (rgb(from.1).lerp(rgb(to.1), t), from.2.lerp(to.2, t) * rim)
        });
        if height > 0. {
            let count = (r * 0.6).round() as usize;
            for i in 0..count {
                let way = Vec2::from_angle(-0.35 + i as f32 / count as f32 * 2.3);
                let foot = 0.74 + (i % 3) as f32 * 0.05;
                self.line(
                    middle + way * r * 0.58,
                    middle + way * r * foot,
                    0.8,
                    0x4b4a2a,
                    (0.15 + height * 0.15).min(0.6),
                );
            }
        }
    }

    fn lighthouse(&mut self, foot: Vec2) {
        let (cream, red) = (rgb(0xefe2c8), rgb(0xb23a2c));
        self.cover(foot - Vec2::new(8., 38.), foot + Vec2::new(8., 2.), |at| {
            let up = foot.y - at.y;
            // Half its width at this height: the tower, its lamp room and its roof.
            let half = match up {
                0.0..26.0 => 5. - 2. * up / 26.,
                26.0..32.0 => 2.5,
                32.0..36.0 => 36. - up,
                _ => 0.,
            };
            let gap = ((at.x - foot.x).abs() - half).max(-up).max(up - 36.);
            let color = match up {
                _ if gap > -0.5 => rgb(INK),
                0.0..9.0 | 17.0..26.0 | 32.0.. => red,
                26.0..32.0 => rgb(0xffd670),
                _ => cream,
            };
            (color, ((0.5 - gap) * SCALE).clamp(0., 1.))
        });
    }

    /// A picture in a square box whose bottom edge is just below the spot it stands on.
    fn stamp(&mut self, pixels: &[u8], size: UVec2, foot: Vec2, side: f32) {
        let from = size.as_vec2();
        let shown = from * side / from.max_element();
        let low = Vec2::new(foot.x - shown.x / 2., foot.y + side * 0.14 - shown.y);
        // Pixels of the picture in one of the map's, each way.
        let step = from.x / (shown.x * SCALE);
        let taps = step.ceil().max(1.) as i32;
        self.cover(low, low + shown, |at| {
            let mut sum = Vec4::ZERO;
            for tap in 0..taps * taps {
                let nudge = Vec2::new((tap % taps) as f32, (tap / taps) as f32);
                let nudge = ((nudge + 0.5) / taps as f32 - 0.5) * step;
                let spot = ((at - low) / shown * from + nudge).floor();
                if spot.min_element() < 0. || spot.x >= from.x || spot.y >= from.y {
                    continue;
                }
                let index = (spot.y as usize * size.x as usize + spot.x as usize) * 4;
                let Some(&[r, g, b, a]) = pixels.get(index..index + 4) else {
                    continue;
                };
                let alpha = f32::from(a) / 255.;
                sum += (Vec3::new(r.into(), g.into(), b.into()) * alpha).extend(alpha);
            }
            let alpha = sum.w / (taps * taps) as f32;
            (sum.truncate() / sum.w.max(1e-6), alpha)
        });
    }
}

fn rgb(hex: u32) -> Vec3 {
    let [_, r, g, b] = hex.to_be_bytes();
    Vec3::new(r.into(), g.into(), b.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_on_the_map_has_a_picture() {
        let all = standing();
        assert!(all.len() > town::buildings().len() + 10);
        for (path, ..) in all {
            assert!(
                std::path::Path::new("assets").join(&path).is_file(),
                "{path}"
            );
        }
    }

    #[test]
    fn roads_and_buildings_are_painted_where_they_stand() {
        let size = UVec2::new(2800, 1560);
        let mut data = vec![0; (size.x * size.y * 4) as usize];
        let mut canvas = Canvas {
            data: &mut data,
            size,
        };
        lay(&mut canvas);
        let spot = place(town::buildings()[0].at);
        canvas.stamp(&[200, 10, 20, 255], UVec2::ONE, spot, 40.);
        let at = |spot: Vec2| {
            let pixel = (spot * SCALE).as_uvec2();
            let index = ((pixel.y * size.x + pixel.x) * 4) as usize;
            [data[index], data[index + 1], data[index + 2]]
        };
        assert_eq!(at(spot - Vec2::Y * 10.), [200, 10, 20]);
        let worn = town::paths()[0][0];
        assert_ne!(at(place(worn.into())), [0; 3]);
        // The open sea stays as it was painted.
        assert_eq!(at(place(Vec2::new(60., 0.))), [0; 3]);
    }
}
