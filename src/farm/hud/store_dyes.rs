//! Pictures of dyed clothes, put together as `assets/farm/ui/store-dyes.js` does. Each item has a
//! strip of squares: the farmer with the item's areas black, then each area alone in white. Light
//! adds up, so the first square plus every area times its colour is the picture in those colours.
//! A print gives an area two colours, and another picture says where on the print the cloth lies.
use crate::{
    character::villagers::hex,
    farm::store::{CATALOG, Item, Put},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::collections::{BTreeMap, HashMap};

/// One repeat of a print, small enough that a picture this size does not sparkle.
const REPEAT: usize = 64;

pub(super) struct Wish {
    pub(super) item: &'static Item,
    pub(super) colors: BTreeMap<String, String>,
    pub(super) prints: BTreeMap<String, Put>,
    pub(super) step: usize,
}

#[derive(Default)]
pub(super) struct Dyer {
    made: HashMap<String, Handle<Image>>,
    /// Kept, so that the next colour does not read them again.
    files: HashMap<String, Handle<Image>>,
    waiting: Vec<Handle<Image>>,
}

fn load(
    files: &mut HashMap<String, Handle<Image>>,
    assets: &AssetServer,
    name: &str,
) -> Handle<Image> {
    let handle = files
        .entry(name.to_owned())
        .or_insert_with(|| assets.load(format!("farm/store/{name}")));
    handle.clone()
}

/// The size of a picture and its bytes, four to a point or one. Smaller copies may follow.
struct Points<'a> {
    wide: usize,
    high: usize,
    each: usize,
    data: &'a [u8],
}

fn points(image: &Image) -> Option<Points<'_>> {
    let Extent3d { width, height, .. } = image.texture_descriptor.size;
    let each = match image.texture_descriptor.format {
        TextureFormat::R8Unorm => 1,
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => 4,
        _ => return None,
    };
    let (wide, high) = (width as usize, height as usize);
    let data = image.data.as_deref()?;
    (data.len() >= wide * high * each).then_some(Points {
        wide,
        high,
        each,
        data,
    })
}

/// How much of a print's ink lies at each point of one repeat.
fn repeat(image: &Image) -> Option<Vec<f32>> {
    let print = points(image)?;
    let (x, y) = (print.wide / REPEAT, print.high / REPEAT);
    if x == 0 || y == 0 {
        return None;
    }
    let share = |at: usize| {
        let (left, top) = (at % REPEAT * x, at / REPEAT * y);
        let spots = (0..x * y).map(|i| (top + i / x) * print.wide + left + i % x);
        let sum: f32 = spots
            .map(|spot| f32::from(print.data[spot * print.each]))
            .sum();
        sum / (x * y) as f32 / 255.
    };
    Some((0..REPEAT * REPEAT).map(share).collect())
}

fn light(byte: u8) -> f32 {
    let c = f32::from(byte) / 255.;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn shown(c: f32) -> u8 {
    let c = c.clamp(0., 1.);
    let c = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    };
    (c * 255.).round() as u8
}

fn parts(code: &str) -> [f32; 3] {
    let color = hex(code).to_linear();
    [color.red, color.green, color.blue]
}

fn image(wide: usize, high: usize, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: wide as u32,
            height: high as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// An area's colour, and its print's.
type Dye = ([f32; 3], Option<(Vec<f32>, [f32; 3])>);

fn dyed(plain: &Image, strip: &Image, map: Option<&Image>, dyes: &[Dye]) -> Option<Image> {
    let (plain, strip) = (points(plain)?, points(strip)?);
    let map = match map {
        Some(map) => Some(points(map)?),
        None => None,
    };
    let fits = plain.each == 4
        && strip.each == 4
        && strip.high == plain.high
        && strip.wide == plain.wide * (dyes.len() + 1)
        && map
            .as_ref()
            .is_none_or(|map| map.each == 4 && (map.wide, map.high) == (plain.wide, plain.high));
    if !fits {
        return None;
    }
    let linear: [f32; 256] = std::array::from_fn(|byte| light(byte as u8));
    let mut data = vec![0; plain.wide * plain.high * 4];
    for (at, point) in data.chunks_exact_mut(4).enumerate() {
        let alpha = plain.data[at * 4 + 3];
        if alpha == 0 {
            continue;
        }
        let tile = map.as_ref().and_then(|map| {
            let spot = &map.data[at * 4..];
            // Blue marks cloth that takes a print.
            let of = |byte: u8| usize::from(byte) * REPEAT / 256;
            (spot[2] > 127).then(|| of(spot[0]) + (REPEAT - 1 - of(spot[1])) * REPEAT)
        });
        let row = at / plain.wide * strip.wide + at % plain.wide;
        for c in 0..3 {
            let mut sum = linear[usize::from(strip.data[row * 4 + c])];
            for (k, (cloth, print)) in dyes.iter().enumerate() {
                let mut dye = cloth[c];
                if let (Some(tile), Some((share, ink))) = (tile, print) {
                    dye += (ink[c] - dye) * share[tile];
                }
                sum += linear[usize::from(strip.data[(row + (k + 1) * plain.wide) * 4 + c])] * dye;
            }
            // The strip lies on black, so a soft edge is already darkened there.
            point[c] = shown(sum * 255. / f32::from(alpha));
        }
        point[3] = alpha;
    }
    Some(image(plain.wide, plain.high, data))
}

impl Dyer {
    /// Whether everything that was waited for is there now.
    pub(super) fn arrived(&mut self, images: &Assets<Image>) -> bool {
        if self.waiting.is_empty() || self.waiting.iter().any(|file| !images.contains(file)) {
            return false;
        }
        self.waiting.clear();
        true
    }

    /// An item in these colours, or as it came while the files for that are on their way.
    pub(super) fn picture(
        &mut self,
        wish: &Wish,
        assets: &AssetServer,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        let Wish {
            item,
            colors,
            prints,
            step,
        } = wish;
        let design = &CATALOG.designs[*step].id;
        let file = if design.is_empty() {
            item.id.clone()
        } else {
            format!("{}-{design}", item.id)
        };
        let plain = load(&mut self.files, assets, &format!("{file}.webp"));
        let first = |(area, _): &(String, String)| colors.get(area) == item.colors.get(area);
        if prints.is_empty() && item.areas.iter().all(first) {
            return plain;
        }
        let key = format!("{file} {colors:?} {prints:?}");
        if let Some(made) = self.made.get(&key) {
            return made.clone();
        }
        let strip = load(&mut self.files, assets, &format!("{file}-dye.webp"));
        let mut needs = vec![plain.clone(), strip.clone()];
        let map = (!prints.is_empty()).then(|| {
            // A design that only glows lies on the print as the first one does.
            let laid = if item.relaid(*step) { &file } else { &item.id };
            load(&mut self.files, assets, &format!("{laid}-print.webp"))
        });
        needs.extend(map.clone());
        for put in prints.values() {
            let name = format!("prints/{}.png", put.print);
            needs.push(load(&mut self.files, assets, &name));
        }
        if needs.iter().any(|file| !images.contains(file)) {
            self.waiting.extend(needs);
            return plain;
        }
        let dyes: Vec<Dye> = item
            .areas
            .iter()
            .map(|(area, _)| {
                let print = prints.get(area).and_then(|put| {
                    let file = &self.files[&format!("prints/{}.png", put.print)];
                    Some((repeat(images.get(file)?)?, parts(&put.color)))
                });
                (parts(&colors[area]), print)
            })
            .collect();
        let map = map.as_ref().and_then(|map| images.get(map));
        let made = images
            .get(&plain)
            .zip(images.get(&strip))
            .and_then(|(plain, strip)| dyed(plain, strip, map, &dyes));
        let Some(made) = made else { return plain };
        if self.made.len() >= 60 {
            self.made.clear();
        }
        let made = images.add(made);
        self.made.insert(key, made.clone());
        made
    }

    /// One repeat of a print in its two colours.
    pub(super) fn swatch(
        &mut self,
        (print, cloth, ink): (&str, &str, &str),
        assets: &AssetServer,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        let key = format!("{print} {cloth} {ink}");
        if let Some(made) = self.made.get(&key) {
            return Some(made.clone());
        }
        let file = load(&mut self.files, assets, &format!("prints/{print}.png"));
        let Some(found) = images.get(&file) else {
            self.waiting.push(file);
            return None;
        };
        let (cloth, ink) = (parts(cloth), parts(ink));
        let data = repeat(found)?
            .into_iter()
            .flat_map(|share| {
                let mix = |c: usize| shown(cloth[c] + (ink[c] - cloth[c]) * share);
                [mix(0), mix(1), mix(2), 255]
            })
            .collect();
        let made = images.add(image(REPEAT, REPEAT, data));
        self.made.insert(key, made.clone());
        Some(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_area_takes_its_dye_and_the_rest_stays() {
        let plain = image(2, 1, vec![9, 9, 9, 255, 200, 100, 50, 255]);
        // The second point is not cloth: all its light is in the first square.
        let strip = image(
            4,
            1,
            [
                [0, 0, 0, 255],
                [200, 100, 50, 255],
                [255, 255, 255, 255],
                [0, 0, 0, 255],
            ]
            .concat(),
        );
        let made = dyed(&plain, &strip, None, &[(parts("#4f8a4a"), None)]).unwrap();
        let data = made.data.unwrap();
        assert_eq!(data[..4], [0x4f, 0x8a, 0x4a, 255]);
        assert_eq!(data[4..], [200, 100, 50, 255]);
    }
}
