//! The snow lying on open ground: a sheet raised from the terrain that thickens while it is
//! winter and thins again after. Each vertex says how much may settle on its spot; how deep
//! the fall is so far is one number for the whole map, so lying snow costs nothing to keep.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};

use super::{
    CHUNK, Cleared, Field, changed_chunks, corners,
    tracks::{self, Snowpack},
};
use crate::{
    character::Player,
    farm::{self, Farm},
    world::{Land, height, mottle, past_coast, paths, relief, sculpt, town},
};

/// How deep the snow ever gets, in metres: over the ankle, with grass tips still showing.
const DEEPEST: f32 = 0.14;
/// Seconds of snowfall to reach it, and seconds to melt away.
const PILING: f32 = 180.0;
const MELTING: f32 = 25.0;
/// How often fresh snow settles into the marks, and by how much: a print lasts about
/// two and a half minutes.
const SETTLING: f32 = 1.8;
const SETTLES: u8 = 3;
/// How many sheets are built a frame, so that the first fall does not stall the game.
const BUILDS: usize = 16;
/// Quads along each side of a chunk, a quarter of a metre each.
const CELLS: u32 = 24;

pub(crate) type SnowCover = ExtendedMaterial<StandardMaterial, Drift>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Drift {
    /// x: how deep the fall is, in metres. y and z: the corner of the square the marks cover.
    #[uniform(100)]
    depth: Vec4,
    /// How hard each spot has been trodden.
    #[texture(101)]
    #[sampler(102)]
    marks: Handle<Image>,
}

impl MaterialExtension for Drift {
    fn vertex_shader() -> ShaderRef {
        "shaders/snow.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/snow.wesl".into()
    }

    // The sheet rises in the vertex shader, which a prepass or shadow pass would not follow.
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        _: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        Ok(())
    }
}

#[derive(Component)]
pub(crate) struct Sheet(Vec2);

impl Field<'_> {
    /// How much of the fall settles at `at`: none on water, walls or worked beds, less where
    /// feet and paving are, so that lanes and roads still read.
    fn settles(&self, at: Vec2) -> f32 {
        if past_coast(at.x, at.y) - 6.0 * sculpt::dry(at) > -0.7
            || farm::pond::within(at) > -0.12
            || sculpt::wet_share(at) > 0.12
            || relief::steep(at)
            || relief::on_bridge(at)
            || self.cleared.sites.covers_ground(at, 0.05)
            || (at.y > 24.0 && town::footprint(at))
            || [
                (farm::farmhouse_at(), 2.2),
                (farm::tower_at(), 1.0),
                (farm::lighthouse_at(), 2.6),
            ]
            .iter()
            .any(|(site, clear)| at.distance(*site) < *clear)
        {
            return 0.0;
        }
        let bed = if self.cleared.beds.is_empty() {
            1.0
        } else {
            let edge = farm::worked_edge(at, |bed| self.cleared.beds.contains(&bed));
            ((edge - 0.025) / 0.3).clamp(0.0, 1.0)
        };
        let paved = self.cleared.painted.at(at).is_some_and(|tile| !tile.is_turf());
        let trodden = if paved {
            0.45
        } else {
            1.0 - 0.55 * paths::wear(at, &self.spurs)
        };
        bed * trodden * (0.85 + 0.3 * mottle(at.x * 0.7 + 3.0, at.y * 0.7))
    }

    /// The sheet over one chunk, or nothing where no snow can lie.
    fn snow_mesh(&self, corner: Vec2) -> Option<Mesh> {
        const SIDE: usize = CELLS as usize + 1;
        let step = CHUNK / CELLS as f32;
        // One ring beyond the chunk, so that neighbouring sheets slope alike at their seam.
        let around: Vec<f32> = (0..(SIDE + 2) * (SIDE + 2))
            .map(|i| {
                let cell = Vec2::new((i % (SIDE + 2)) as f32, (i / (SIDE + 2)) as f32);
                self.settles(corner + (cell - 1.0) * step)
            })
            .collect();
        let cover = |x: usize, z: usize| around[z * (SIDE + 2) + x];
        if around.iter().all(|&cover| cover <= 0.0) {
            return None;
        }
        let mut positions = Vec::with_capacity(SIDE * SIDE);
        let mut slopes = Vec::with_capacity(SIDE * SIDE);
        let mut covers = Vec::with_capacity(SIDE * SIDE);
        let mut shades = Vec::with_capacity(SIDE * SIDE);
        for z in 0..SIDE {
            for x in 0..SIDE {
                let at = corner + Vec2::new(x as f32, z as f32) * step;
                positions.push([at.x, height(at.x, at.y), at.y]);
                covers.push([cover(x + 1, z + 1), 0.0]);
                // How the cover falls away, which the shader turns into the sheet's lie.
                slopes.push([
                    (cover(x + 2, z + 1) - cover(x, z + 1)) / (2.0 * step),
                    (cover(x + 1, z + 2) - cover(x + 1, z)) / (2.0 * step),
                ]);
                // Thinner snow is greyer, so that lanes and roads show as they cross the field.
                let thin = 1.0 - cover(x + 1, z + 1).min(1.0);
                let light = 0.94 + 0.08 * mottle(at.x * 1.3, at.y * 1.3 + 9.0) - 0.22 * thin;
                let white = Color::srgb(0.80 * light, 0.84 * light, 0.90 * light).to_linear();
                shades.push([white.red, white.green, white.blue, 1.0]);
            }
        }
        let mut indices = Vec::new();
        for z in 0..SIDE - 1 {
            for x in 0..SIDE - 1 {
                if [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)]
                    .iter()
                    .all(|&(x, z)| cover(x + 1, z + 1) <= 0.0)
                {
                    continue;
                }
                let a = (z * SIDE + x) as u16;
                let (b, c) = (a + 1, a + SIDE as u16);
                indices.extend([a, c, b, b, c, c + 1]);
            }
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        let up = vec![[0.0, 1.0, 0.0]; positions.len()];
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, up);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, covers);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, slopes);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shades);
        mesh.insert_indices(Indices::U16(indices));
        Some(mesh)
    }
}

/// The depth after `seconds` more of winter, or of thaw.
fn pile(depth: f32, winter: bool, seconds: f32) -> f32 {
    if winter {
        (depth + seconds * DEEPEST / PILING).min(DEEPEST)
    } else {
        (depth - seconds * DEEPEST / MELTING).max(0.0)
    }
}

/// A grid of marks as the shader reads it.
fn map(side: usize, marks: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: side as u32,
            height: side as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        marks,
        TextureFormat::R8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

#[derive(Default)]
pub(crate) struct Lying {
    depth: f32,
    started: bool,
    settling: f32,
    drawn: Option<(Cleared, Handle<SnowCover>)>,
    /// The sheets still to build, the nearest to the farmer last.
    waiting: Vec<Vec2>,
    /// The squares that have been walked, each with its own material to carry its marks.
    trodden: HashMap<IVec2, (Handle<SnowCover>, Handle<Image>)>,
}

/// Piles the snow up and melts it, presses the farmer's steps into it, and keeps the sheets
/// in step with what has been dug, built and paved. Nothing is built until there is snow.
#[allow(clippy::too_many_arguments)]
pub(crate) fn snow(
    farm: Res<Farm>,
    time: Res<Time>,
    mut pack: ResMut<Snowpack>,
    farmer: Query<&Transform, With<Player>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SnowCover>>,
    mut lying: Local<Lying>,
    mut sheets: Query<(Entity, &Sheet, &mut MeshMaterial3d<SnowCover>)>,
) {
    let winter = crate::weather::winter();
    if !lying.started {
        lying.started = true;
        // A farm opened in winter has had its snowfall already.
        lying.depth = if winter { DEEPEST } else { 0.0 };
    } else {
        lying.depth = pile(lying.depth, winter, time.delta_secs());
    }
    pack.depth = lying.depth;
    if lying.depth <= 0.0 {
        if lying.drawn.take().is_some() {
            for (entity, ..) in &sheets {
                commands.entity(entity).despawn();
            }
            lying.trodden.clear();
            lying.waiting.clear();
            *pack = Snowpack::default();
        }
        return;
    }

    // The farmer's steps, wherever their feet are on the ground and not on a deck or seat.
    let afoot = !farm.is_diving() && !farm.is_sailing() && !farm.is_indoors();
    match farmer.single() {
        Ok(farmer) if afoot => {
            let at = farmer.translation.xz();
            if (farmer.translation.y - height(at.x, at.y)).abs() < 0.12 {
                let paved = farm.painted().at(at).is_some_and(|tile| !tile.is_turf());
                pack.walk(at, paved);
            } else {
                pack.lift();
            }
        }
        _ => pack.lift(),
    }
    if winter {
        lying.settling += time.delta_secs();
        if lying.settling >= SETTLING {
            lying.settling -= SETTLING;
            pack.refill(SETTLES);
        }
    }

    // Stepped, so that the materials are uploaded a few times a second at most.
    let depth = (lying.depth * 500.0).ceil() / 500.0;
    let cover = |depth: f32, corner: Vec2, marks: Handle<Image>| SnowCover {
        base: StandardMaterial {
            perceptual_roughness: 0.85,
            reflectance: 0.2,
            ..default()
        },
        extension: Drift {
            depth: Vec4::new(depth, corner.x, corner.y, 0.0),
            marks,
        },
    };
    let blank = match &lying.drawn {
        Some((_, blank)) => blank.clone(),
        None => materials.add(cover(depth, Vec2::ZERO, images.add(map(1, vec![0])))),
    };

    // Squares that have filled in go back to sharing the blank map.
    let filled: Vec<_> = lying
        .trodden
        .keys()
        .filter(|&key| !pack.marks.contains_key(key))
        .copied()
        .collect();
    for key in filled {
        lying.trodden.remove(&key);
        for (_, sheet, mut material) in &mut sheets {
            if tracks::key(sheet.0) == key {
                material.0 = blank.clone();
            }
        }
    }
    for key in std::mem::take(&mut pack.stale) {
        let Some(marks) = pack.marks.get(&key) else {
            continue;
        };
        if let Some((material, image)) = lying.trodden.get(&key) {
            if let Some(mut image) = images.get_mut(image) {
                image.data = Some(marks.clone());
            }
            // The material holds the old upload until it is written to.
            if let Some(mut cover) = materials.get_mut(material) {
                let _: &mut SnowCover = &mut cover;
            }
        } else {
            let image = images.add(map(tracks::SIDE, marks.clone()));
            let material = materials.add(cover(depth, tracks::corner(key), image.clone()));
            for (_, sheet, mut worn) in &mut sheets {
                if tracks::key(sheet.0) == key {
                    worn.0 = material.clone();
                }
            }
            lying.trodden.insert(key, (material, image));
        }
    }

    if lying.drawn.is_none() || farm.is_changed() {
        let cleared = Cleared {
            sculpt: farm.sculpt().clone(),
            painted: farm.painted().clone(),
            sites: *farm.sites(),
            houses: farm.houses().clone(),
            beds: farm.groomed_beds().collect(),
            ponds: farm.yard_ponds().collect(),
        };
        let dirty = match &lying.drawn {
            None => corners().collect(),
            Some((old, _)) if *old == cleared => Vec::new(),
            Some((old, _)) => changed_chunks(old, &cleared),
        };
        if !dirty.is_empty() {
            for corner in dirty {
                if !lying.waiting.contains(&corner) {
                    lying.waiting.push(corner);
                }
            }
            let near = farmer.single().map_or(Vec2::ZERO, |at| at.translation.xz());
            let far = |corner: &Vec2| (*corner + CHUNK / 2.0).distance_squared(near);
            lying.waiting.sort_by(|a, b| far(b).total_cmp(&far(a)));
        }
        lying.drawn = Some((cleared, blank.clone()));
    }

    // A few sheets a frame, those about the farmer first.
    let next = lying.waiting.len().saturating_sub(BUILDS);
    let building = lying.waiting.split_off(next);
    if let Some((cleared, _)) = &lying.drawn
        && !building.is_empty()
    {
        for (entity, sheet, _) in &sheets {
            if building.contains(&sheet.0) {
                commands.entity(entity).despawn();
            }
        }
        let field = Field::new(cleared);
        for corner in building {
            if let Some(mesh) = field.snow_mesh(corner) {
                let material = lying
                    .trodden
                    .get(&tracks::key(corner))
                    .map_or_else(|| blank.clone(), |(material, _)| material.clone());
                commands.spawn((
                    Land,
                    Sheet(corner),
                    NotShadowCaster,
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material),
                ));
            }
        }
    }

    for handle in std::iter::once(&blank).chain(lying.trodden.values().map(|(cover, _)| cover)) {
        if materials
            .get(handle)
            .is_some_and(|cover| cover.extension.depth.x != depth)
            && let Some(mut cover) = materials.get_mut(handle)
        {
            cover.extension.depth.x = depth;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snow_piles_slowly_melts_faster_and_stays_in_bounds() {
        assert_eq!(pile(0.0, true, PILING / 2.0), DEEPEST / 2.0);
        assert_eq!(pile(DEEPEST, true, 60.0), DEEPEST);
        assert_eq!(pile(DEEPEST, false, MELTING), 0.0);
        assert_eq!(pile(0.0, false, 1.0), 0.0);
    }

    #[test]
    fn snow_lies_on_open_ground_thinner_on_lanes_and_not_on_water_or_beds() {
        let mut cleared = Cleared::default();
        let meadow = Vec2::new(-12.0, 10.0);
        let open = Field::new(&cleared).settles(meadow);
        assert!(open > 0.8);
        assert_eq!(Field::new(&cleared).settles(farm::farmhouse_at()), 0.0);
        assert_eq!(
            Field::new(&cleared).settles(farm::pond::bank(0.0, -0.5)),
            0.0
        );
        let bed = (0..)
            .find(|&bed| Field::new(&cleared).settles(farm::bed_middle(bed)) > 0.0)
            .unwrap();
        cleared.beds.insert(bed);
        assert_eq!(Field::new(&cleared).settles(farm::bed_middle(bed)), 0.0);
    }

    #[test]
    fn a_sheet_fits_short_indices() {
        let cleared = Cleared::default();
        let mesh = Field::new(&cleared)
            .snow_mesh(Vec2::new(-16.0, 8.0))
            .unwrap();
        assert!(matches!(mesh.indices(), Some(Indices::U16(_))));
        assert_eq!(mesh.count_vertices(), ((CELLS + 1) * (CELLS + 1)) as usize);
    }
}
