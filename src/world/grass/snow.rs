//! The snow lying on open ground: a sheet raised from the terrain that thickens while it is
//! winter and thins again after. Each vertex says how much may settle on its spot; how deep
//! the fall is so far is one number for the whole map, so lying snow costs nothing to keep.

use std::collections::VecDeque;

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

use super::{CHUNK, Cleared, Field, changed_chunks, corners, tracks::Snowpack};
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
const SETTLING: f32 = 4.0;
const SETTLES: u8 = 7;
/// How many squares have their marks uploaded a frame, so that a long trail filling in does
/// not stall the game.
const UPLOADS: usize = 6;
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
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::quality::lighten(descriptor);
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
            || town::footprint(at)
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
        let paved = self
            .cleared
            .painted
            .at(at)
            .is_some_and(|tile| !tile.is_turf())
            || town::laid().at(at).is_some();
        let trodden = if paved {
            0.45
        } else {
            let worn = paths::wear(at, &self.spurs);
            if self.sparse {
                1.0 - 0.55 * worn
            } else {
                // Full clears the lanes and the yard to slush.
                1.0 - 0.80 * worn.max(0.75 * self.ground.swept(at))
            }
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
                let slush = if self.sparse {
                    0.0
                } else {
                    (thin * 1.25 - 0.1).clamp(0.0, 0.85)
                };
                let [r, g, b] = [(0.80, 0.50), (0.84, 0.43), (0.90, 0.38)]
                    .map(|(snow, earth): (f32, f32)| (snow * light).lerp(earth, slush));
                let white = Color::srgb(r, g, b).to_linear();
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

/// A boot print lying on the snow, which fills in and goes.
#[derive(Component)]
pub(crate) struct Print {
    age: f32,
}

/// Prints stand this many seconds, shrinking away over the last few.
const PRINT_LIFE: f32 = 150.0;
const PRINT_FADE: f32 = 25.0;
/// The most prints kept at once, and the least snow that takes one.
const PRINTS: usize = 500;
const PRINTS_FROM: f32 = 0.03;

/// A boot's sole pressed into the snow, long on x: snow banked in a low lip all round, walls
/// that slope down into a hollow floor, and a fringe that melts into the ground about it.
fn shoe() -> Mesh {
    const POINTS: usize = 28;
    // The sole's outline: broad at the forefoot, narrower at the heel.
    let outline = |angle: f32, grow: f32| {
        let along = angle.cos() * 0.145 * grow;
        let broad = 0.040 + 0.016 * ((along / grow + 0.05) / 0.19).clamp(0.0, 1.0);
        [along - 0.012 * grow, angle.sin() * broad * grow]
    };
    // How far out from the outline, how high above the snow's surface, and the colour.
    let rings = [
        (1.60, 0.000, [0.86, 0.90, 1.0, 0.0]),
        (1.22, 0.032, [0.98, 0.99, 1.0, 0.96]),
        (0.95, 0.014, [0.66, 0.74, 0.95, 1.0]),
        (0.78, 0.003, [0.36, 0.45, 0.76, 1.0]),
    ];
    let mut positions: Vec<[f32; 3]> = vec![[-0.012, 0.003, 0.0]];
    let mut colors: Vec<[f32; 4]> = vec![[0.34, 0.43, 0.74, 1.0]];
    for (grow, height, color) in rings.iter().rev() {
        for point in 0..POINTS {
            let [x, z] = outline(point as f32 / POINTS as f32 * std::f32::consts::TAU, *grow);
            positions.push([x, *height, z]);
            colors.push(*color);
        }
    }
    let ring = |index: usize| 1 + index * POINTS;
    let mut indices: Vec<u32> = Vec::new();
    // The floor, as a fan, then a band between each pair of rings.
    for point in 0..POINTS {
        let next = (point + 1) % POINTS;
        indices.extend([0, (ring(0) + next) as u32, (ring(0) + point) as u32]);
    }
    for index in 0..rings.len() - 1 {
        for point in 0..POINTS {
            let next = (point + 1) % POINTS;
            let (inner, outer) = (ring(index), ring(index + 1));
            let quad = [
                (inner + point) as u32,
                (inner + next) as u32,
                (outer + point) as u32,
                (outer + next) as u32,
            ];
            indices.extend([quad[0], quad[1], quad[2], quad[1], quad[3], quad[2]]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

fn trodden_snow() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        depth_bias: 4.0,
        ..default()
    }
}

/// Ages the prints, shrinks them away at the end, and clears them when the snow has gone.
pub(crate) fn wear_off(
    time: Res<Time>,
    pack: Res<Snowpack>,
    mut commands: Commands,
    mut prints: Query<(Entity, &mut Print, &mut Transform)>,
) {
    let melted = pack.depth <= 0.0;
    for (entity, mut print, mut at) in &mut prints {
        print.age += time.delta_secs();
        if melted || print.age >= PRINT_LIFE {
            commands.entity(entity).despawn();
        } else if print.age > PRINT_LIFE - PRINT_FADE {
            at.scale = Vec3::splat((PRINT_LIFE - print.age) / PRINT_FADE);
        }
    }
}

/// A fleck of snow thrown up by a boot.
#[derive(Component)]
pub(crate) struct Puff {
    age: f32,
    drift: Vec3,
}

/// How long a fleck flies, in seconds.
const PUFFING: f32 = 0.45;

/// Kicks a few flecks up and back from every foot that has come down, and lets them fall.
pub(crate) fn kick_up(
    time: Res<Time>,
    mut pack: ResMut<Snowpack>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut shared: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut flecks: Query<(Entity, &mut Puff, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut fleck, mut at) in &mut flecks {
        fleck.age += dt;
        if fleck.age >= PUFFING {
            commands.entity(entity).despawn();
            continue;
        }
        let drift = fleck.drift;
        at.translation += drift * dt;
        fleck.drift.y -= 2.4 * dt;
        at.scale = Vec3::splat(1.0 - fleck.age / PUFFING);
    }
    let kicks = std::mem::take(&mut pack.puffs);
    if kicks.is_empty() {
        return;
    }
    let (mesh, material) = shared.get_or_insert_with(|| {
        (
            meshes.add(Sphere::new(0.018).mesh().ico(1).unwrap()),
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.92, 0.95, 1.0),
                unlit: true,
                ..default()
            }),
        )
    });
    for (foot, way) in kicks.into_iter().rev().take(2) {
        for fleck in 0..5 {
            let spread = (fleck as f32 - 2.0) * 0.5;
            let out = way.perp() * spread * 0.12 - way * (0.3 + 0.05 * fleck as f32);
            commands.spawn((
                Puff {
                    age: 0.0,
                    drift: Vec3::new(out.x, 0.55 + 0.08 * (fleck % 3) as f32, out.y),
                },
                NotShadowCaster,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(foot.x, height(foot.x, foot.y) + 0.1, foot.y),
            ));
        }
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
    /// The boots' prints standing now, oldest first, and the mesh and paint they share.
    prints: VecDeque<Entity>,
    shoe: Option<(Handle<Mesh>, Handle<StandardMaterial>)>,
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
    mut paints: ResMut<Assets<StandardMaterial>>,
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
            lying.waiting.clear();
            *pack = Snowpack::default();
        }
        return;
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

    // Each step the gait has just taken leaves a print at the foot, level with the snow there.
    let kicks = std::mem::take(&mut pack.kicks);
    let state = &mut *lying;
    if let (Some((cleared, _)), false) = (&state.drawn, kicks.is_empty()) {
        let field = Field::new(cleared);
        let (mesh, paint) = state
            .shoe
            .get_or_insert_with(|| (meshes.add(shoe()), paints.add(trodden_snow())))
            .clone();
        let mut made = Vec::new();
        for (foot, way) in kicks {
            let lie = state.depth * field.settles(foot);
            if lie < PRINTS_FROM {
                continue;
            }
            let turn = Quat::from_rotation_y(-way.y.atan2(way.x));
            made.push(
                commands
                    .spawn((
                        Print { age: 0.0 },
                        NotShadowCaster,
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(paint.clone()),
                        Transform::from_xyz(foot.x, height(foot.x, foot.y) + lie - 0.012, foot.y)
                            .with_rotation(turn),
                    ))
                    .id(),
            );
        }
        state.prints.extend(made);
        while state.prints.len() > PRINTS {
            if let Some(old) = state.prints.pop_front() {
                commands.entity(old).despawn();
            }
        }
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
                let material = blank.clone();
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

    for handle in std::iter::once(&blank) {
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
