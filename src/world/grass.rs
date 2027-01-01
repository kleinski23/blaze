//! The grassfield: short leafy tufts over all the open ground. It can be walked through and
//! built on but never cleared, so it parts around the farmer and makes way for whatever is
//! dug, set down or paved.

mod snow;
mod tracks;

use std::collections::HashSet;

pub(crate) use snow::{SnowCover, kick_up, snow, wear_off};
pub(crate) use tracks::Snowpack;

use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    light::NotShadowCaster,
    mesh::{
        AttributeQuantization, Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef,
        PrimitiveTopology, VertexAttributeValues, VertexFormat,
    },
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use super::{
    Land, bank, ground::Ground, height, mottle, past_turf, paths, relief, sculpt, sculpt::Sculpt,
    town,
};
use crate::{
    character::Player,
    farm::{self, Farm, Painted, Sites, Tile},
};

/// The ground the field covers.
const LOW: Vec2 = Vec2::new(-144.0, -46.0);
const HIGH: Vec2 = Vec2::new(16.0, 58.0);
/// One mesh is built for each square of this side, so a change only redraws its own.
const CHUNK: f32 = 4.0;
/// Tufts along each side of a chunk.
const ROWS: u32 = 40;
/// The same in low graphics, where blades are broader to cover for the ones left out.
const LOW_ROWS: u32 = 20;
/// How much broader.
const LOW_WIDTH: f32 = 2.0;
/// Chunks along each side of a mesh in low graphics. Every mesh costs the processor time each
/// frame, and the thinner grass leaves room to join them.
const LOW_SPAN: u32 = 2;
/// Squares nearer the camera than this, in metres, show every bend of their blades. The usual
/// view stands about 37 m off, where a blade is thinner than a pixel; the close one about 12 m.
const FINE_REACH: f32 = 22.0;
/// A fine square is kept until it is this far off, so the edge does not flicker.
const FINE_KEPT: f32 = 26.0;
/// Rows of a fine square sown each frame, so that walking does not hitch.
const FINE_ROWS: u32 = 8;
/// Grass stands this far about a point `AHEAD` of what the camera looks at, which is more than it
/// can see, and is let go `KEPT` farther out. The whole field would double the memory.
const SEEN: f32 = 56.0;
const AHEAD: f32 = 16.0;
const KEPT: f32 = 10.0;
/// More squares than this missing at once means the camera has jumped, not walked.
const JUMP: usize = 48;

pub(crate) type Meadow = ExtendedMaterial<StandardMaterial, Breeze>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Breeze {
    /// x and y: where the farmer stands. z: how hard the wind blows. w: how wet it is.
    #[uniform(100)]
    stir: Vec4,
    /// x: how much snow lies on the field. y: how strongly cloud shadows cross it.
    #[uniform(101)]
    snow: Vec4,
}

impl MaterialExtension for Breeze {
    fn vertex_shader() -> ShaderRef {
        "shaders/meadow.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        if crate::quality::low() {
            "shaders/meadow.wesl".into()
        } else {
            ShaderRef::Default
        }
    }

    // The blades move in the vertex shader, which a prepass or shadow pass would not follow.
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
        // A leaf is seen from either side, lit like the ground under it.
        descriptor.primitive.cull_mode = None;
        crate::quality::lighten(descriptor);
        Ok(())
    }
}

/// One square of the field.
#[derive(Component)]
pub(crate) struct Chunk {
    /// Its south-west corner.
    corner: Vec2,
    /// The plain blades it shows from afar.
    plain: Handle<Mesh>,
    /// Whether it shows its fine blades now. They are sown as the camera comes near and let go
    /// as it leaves: those of the whole field would fill a small graphics card's memory.
    fine: bool,
}

/// The field as it was last sown.
#[derive(Resource, Default)]
pub(crate) struct Sown {
    drawn: Option<(Cleared, Handle<Meadow>)>,
    /// The corners of the squares sown now, whether or not any grass came up.
    squares: HashSet<IVec2>,
}

/// A square whose fine blades are being sown, a few rows a frame.
pub(crate) struct Sowing {
    chunk: Entity,
    corner: Vec2,
    row: u32,
    blades: Blades,
}

/// The farmland that has been worked, where no grass grows.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Cleared {
    sculpt: Sculpt,
    painted: Painted,
    sites: Sites,
    houses: farm::Houses,
    beds: HashSet<usize>,
    /// The middles of the yard's ponds, which lie too low for grass to stay out of sight.
    ponds: Vec<Vec2>,
}

/// From a yard pond's middle to the outside of its stones.
const POND_RIM: f32 = 0.95;

struct Field<'a> {
    ground: Ground,
    spurs: Vec<[(f32, f32); 2]>,
    cleared: &'a Cleared,
    /// Rocks and trunks, which the grass grows long about.
    rocks: Vec<(Vec2, f32)>,
    /// Sown for low graphics.
    sparse: bool,
}

impl<'a> Field<'a> {
    fn new(cleared: &'a Cleared) -> Self {
        Self {
            ground: Ground::new(&cleared.sites),
            spurs: paths::spurs(&cleared.sites),
            cleared,
            sparse: crate::quality::low(),
            rocks: relief::boulder_rings()
                .chain(farm::pond::solids())
                .collect(),
        }
    }

    /// How tall the grass may stand at `at`, from nothing to its full height.
    fn growth_with_wear(&self, at: Vec2, worn: f32) -> f32 {
        let tile = self.cleared.painted.at(at);
        // Painted turf grows over the lane and swept ground it covers.
        let turf = tile.is_some_and(Tile::is_turf);
        let worn = if turf { 0.0 } else { worn };
        let verge = tile == Some(Tile::CrazyPaving);
        if tile.is_some_and(|tile| !tile.is_turf() && !verge)
            || worn >= 1.0
            // A ragged edge where the turf gives way to the beach.
            || bank::turf(at).is_none()
                && past_turf(at.x, at.y) - 6.0 * sculpt::dry(at) > super::frayed(at)
            // Between the planks of the quay.
            || farm::on_quay(at)
            || farm::pond::within(at) > -0.12
            || self.cleared.ponds.iter().any(|pond| at.distance(*pond) < POND_RIM)
            // Bare sand on a dug shore and on a new beach.
            || sculpt::wet_share(at) > 0.12
            || (past_turf(at.x, at.y) > -0.6 && sculpt::beach(at) > 0.45)
            || (!turf && self.ground.apron_at(at))
            || relief::steep(at)
            || relief::on_bridge(at)
            || self.cleared.sites.covers_ground(at, 0.05)
            || self.cleared.houses.covers(at, 0.08)
            || town::footprint(at)
            || [
                (farm::farmhouse_at(), 2.2),
                (farm::tower_at(), 1.0),
                farm::coop::clearing(),
                (farm::lighthouse_at(), 2.6),
                (farm::stand_at(), 1.3),
                (farm::lounge_at(), farm::LOUNGE_REACH),
            ]
            .iter()
            .any(|(site, clear)| at.distance(*site) < *clear)
        {
            return 0.0;
        }
        // Short, uneven clumps can root just inside exposed flagstone edges.
        let fringe = if verge {
            let patch = mottle(at.x * 3.4, at.y * 3.4);
            let reach = 0.05 + 0.14 * patch;
            if !farm::grid::SIDES.iter().any(|&side| {
                self.cleared
                    .painted
                    .at(at + side * reach)
                    .is_none_or(Tile::is_turf)
            }) {
                return 0.0;
            }
            0.45 + 0.45 * patch
        } else {
            1.0
        };
        // Short, dense turf meets the soil instead of a bare ring around every bed.
        let edge = if self.cleared.beds.is_empty() {
            f32::INFINITY
        } else {
            farm::worked_edge(at, |bed| self.cleared.beds.contains(&bed))
        };
        // Full lets the turf thin out toward swept earth as it does toward a lane.
        let worn = if turf || self.sparse {
            worn
        } else {
            worn.max(self.ground.swept(at))
        };
        let border = ((edge - 0.025) / 0.55).clamp(0.0, 1.0);
        let border = border * border * (3.0 - 2.0 * border);
        fringe * border * (1.0 - worn).powi(2)
    }

    #[cfg(test)]
    fn growth(&self, at: Vec2) -> f32 {
        self.growth_with_wear(at, paths::wear(at, &self.spurs))
    }

    /// How much longer the grass runs beside water and about rocks, where nobody mows.
    fn rank(&self, at: Vec2) -> (f32, f32) {
        let bank = ((farm::pond::within(at) + 1.8) / 1.8).clamp(0.0, 1.0);
        let patch = mottle(at.x * 0.45 + 13.0, at.y * 0.45);
        let town = if at.y > 24.0 {
            ((patch - 0.42) * 2.5).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let shore = past_turf(at.x, at.y) > -1.55;
        let rock = self
            .rocks
            .iter()
            .any(|(rock, girth)| at.distance(*rock) < girth + 0.35);
        if bank > 0.0 {
            (1.0 + bank * (0.65 + patch * 0.7), 1.0 + bank * 0.45)
        } else if rock || shore && mottle(at.x * 1.7, at.y * 1.7) > 0.45 {
            (1.65, 1.2)
        } else {
            (1.0 + town * 0.75, 1.0 + town * 0.35)
        }
    }

    fn rows(&self) -> u32 {
        if self.sparse { LOW_ROWS } else { ROWS }
    }

    /// Adds every chunk of the mesh at `block` to each of `sorts`.
    fn sow_block(&self, block: Vec2, sorts: &mut [Blades]) {
        if self.sparse {
            for corner in corners().filter(|&corner| self::block(corner, span(true)) == block) {
                self.sow(corner, 0..LOW_ROWS, sorts);
            }
        } else {
            self.sow(block, 0..ROWS, sorts);
        }
    }

    #[cfg(test)]
    fn mesh(&self, corner: Vec2) -> Option<Mesh> {
        let mut blades = [Blades::fine()];
        self.sow(corner, 0..ROWS, &mut blades);
        let [blades] = blades;
        blades.mesh(middle(corner)).map(|(mesh, _)| mesh)
    }

    /// Adds these rows of the square at `corner` to each of `sorts`.
    fn sow(&self, corner: Vec2, rows: std::ops::Range<u32>, sorts: &mut [Blades]) {
        let step = CHUNK / self.rows() as f32;
        let first_cell = (corner / step).round();
        let sample_origin = first_cell * step;
        let legs = paths::chunk_legs(sample_origin, sample_origin + CHUNK, &self.spurs);
        for row in rows {
            for column in 0..self.rows() {
                let cell = first_cell + Vec2::new(column as f32, row as f32);
                let random = |salt: f32| {
                    ((cell.x * 12.9898 + cell.y * 78.233 + salt).sin() * 43_758.547)
                        .fract()
                        .abs()
                };
                let at = (cell + Vec2::new(random(1.0), random(2.0))) * step;
                let worn = paths::chunk_wear(at, &legs);
                let growth = self.growth_with_wear(at, worn);
                if growth <= 0.025 {
                    continue;
                }
                // Broad drifts of long and short grass give the field its depth.
                let drift = mottle(at.x * 0.55 + 7.0, at.y * 0.55);
                let (rank, fullness) = self.rank(at);
                let tile = self.cleared.painted.at(at);
                let tall = (0.20 + 0.12 * drift + 0.05 * random(3.0)) * rank;
                let tall = tall.min(0.4 * rank.sqrt()) * growth;
                let tall = tall
                    * match tile {
                        Some(Tile::LongGrass) => 1.9,
                        Some(Tile::Clover) => 0.55,
                        _ => 1.0,
                    };
                // Taller banks still leave room for tips to bend clear of worked soil.
                let tall = if rank > 1.0 && !self.cleared.beds.is_empty() {
                    tall.min(
                        (farm::worked_edge(at, |bed| self.cleared.beds.contains(&bed)) / 1.4)
                            .max(0.0),
                    )
                } else {
                    tall
                };
                let plant = Tuft::new(at, tall, worn, fullness, random);
                for blades in &mut *sorts {
                    blades.tuft(&plant, random);
                    if tile == Some(Tile::Meadow) && random(4.0) < 0.14 {
                        blades.flower(at, tall * 1.1 + 0.03, random);
                    } else if tile == Some(Tile::Clover) && random(9.0) < 0.5 {
                        blades.clover(at, growth, random);
                    } else if tile == Some(Tile::LongGrass) && random(8.0) < 0.12 {
                        blades.seeds(at, tall * 1.1 + 0.05, random);
                    } else if growth > 0.8 && drift > 0.45 && random(4.0) < 0.012 {
                        blades.flower(at, tall * 1.1 + 0.03, random);
                    } else if drift > 0.55 && growth > 0.9 && random(8.0) < 0.02 {
                        blades.seeds(at, tall * 1.25 + 0.05, random);
                    } else if mottle(at.x * 0.8 + 31.0, at.y * 0.8) > 0.68 && random(9.0) < 0.3 {
                        blades.clover(at, growth, random);
                    }
                }
            }
        }
    }
}

/// The bent leaf covers 0.585 of its length times its root's width, a straight one half.
const PLAIN_WIDTH: f32 = 1.17;

/// What a tuft's blades share, however plainly they are drawn.
struct Tuft {
    at: Vec2,
    base: f32,
    tall: f32,
    fullness: f32,
    root: [f32; 4],
    middle: [f32; 4],
    tip: [f32; 4],
}

impl Tuft {
    fn new(at: Vec2, tall: f32, worn: f32, fullness: f32, random: impl Fn(f32) -> f32) -> Self {
        // The root takes the ground's own colour, so the field has no visible edge.
        // On the turf over the bank that is the meadow's, not the shore's beneath it.
        let turf = bank::turf(at);
        let from = turf.map_or(at.x, |_| farm::turf_line(at.y) - 0.6);
        let soil = super::earth(from, at.y, worn, 0.0);
        Self::on(
            soil,
            turf.unwrap_or_else(|| height(at.x, at.y)),
            at,
            tall,
            fullness,
            random,
        )
    }

    /// One on ground of this colour and height.
    fn on(
        soil: [f32; 4],
        base: f32,
        at: Vec2,
        tall: f32,
        fullness: f32,
        random: impl Fn(f32) -> f32,
    ) -> Self {
        let dry = mottle(at.x * 0.9, at.y * 0.9);
        let shade = |light: f32, warm: f32| {
            [
                soil[0] * light * (1.0 + warm),
                soil[1] * light,
                soil[2] * light * (1.0 - warm * 0.5),
                1.0,
            ]
        };
        // Broad swathes run sun-bleached and straw, others deep and blue-green.
        let swathe = mottle(at.x * 0.23 + 19.0, at.y * 0.23) - 0.5;
        let root = shade(0.82, -0.05);
        let middle = shade(1.13 + swathe * 0.38, dry * 0.10 + swathe * 0.20 - 0.06);
        let tip = shade(
            1.30 + swathe * 0.42 + 0.10 * random(5.0),
            dry * 0.30 + swathe * 0.34 - 0.04,
        );
        Self {
            at,
            base,
            tall,
            fullness,
            root,
            middle,
            tip,
        }
    }
}

#[derive(Default)]
struct Blades {
    /// Leaves out what cannot be seen from the usual view: the bend in each blade, and the
    /// shape of the smallest leaves and petals.
    plain: bool,
    /// How much broader than usual the plain blades are.
    broad: f32,
    /// Stands on flat ground of its own, not on the farm's hills.
    level: bool,
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    /// x: how freely this point moves. y: the blade's place in the breeze.
    sway: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Blades {
    fn plain() -> Self {
        Self {
            plain: true,
            broad: if crate::quality::low() {
                LOW_WIDTH
            } else {
                1.0
            },
            ..default()
        }
    }

    fn fine() -> Self {
        Self::default()
    }

    /// How high the ground lies at `at`.
    fn ground(&self, at: Vec2) -> f32 {
        if self.level {
            0.0
        } else {
            bank::turf(at).unwrap_or_else(|| height(at.x, at.y))
        }
    }

    fn point(&mut self, at: Vec3, color: [f32; 4], give: f32, phase: f32) -> u32 {
        self.positions.push(at.to_array());
        self.colors.push(color);
        self.sway.push([give, phase]);
        self.positions.len() as u32 - 1
    }

    /// A clump of pointed leaves, dark at the root and sunlit at the tip.
    fn tuft(&mut self, plant: &Tuft, random: impl Fn(f32) -> f32) {
        let Tuft {
            at,
            base,
            tall,
            fullness,
            root,
            middle,
            tip,
        } = *plant;
        for blade in 0..6 {
            let b = blade as f32;
            let way = Vec2::from_angle(b * 2.4 + random(6.0) * 6.3 + random(7.0 + b) * 0.8);
            let long = tall * (0.65 + 0.55 * random(12.0 + b));
            let wide = way.perp() * (0.006 + long * 0.021) * (tall / 0.2).min(1.0) * fullness;
            let foot = at + way * long * random(28.0 + b) * 0.23;
            let bend = foot + way * long * 0.22;
            let end = foot + way * long * 0.46;
            let up = |p: Vec2, y: f32| Vec3::new(p.x, base + y, p.y);
            let phase = random(20.0 + b);
            let freedom = (tall / 0.4).min(1.0);
            if self.plain {
                // One triangle, broader at the root to cover as much as the bent leaf does.
                let wide = wide * PLAIN_WIDTH * self.broad;
                let a = self.point(up(foot - wide, 0.0), root, 0.0, phase);
                let c = self.point(up(foot + wide, 0.0), root, 0.0, phase);
                let f = self.point(up(end, long), tip, freedom, phase);
                self.indices.extend([a, c, f]);
                continue;
            }
            let a = self.point(up(foot - wide, 0.0), root, 0.0, phase);
            let c = self.point(up(foot + wide, 0.0), root, 0.0, phase);
            let d = self.point(
                up(bend - wide * 0.55, long * 0.62),
                middle,
                0.52 * freedom,
                phase,
            );
            let e = self.point(
                up(bend + wide * 0.55, long * 0.62),
                middle,
                0.52 * freedom,
                phase,
            );
            let f = self.point(up(end, long), tip, freedom, phase);
            self.indices.extend([a, c, d, c, e, d, d, e, f]);
        }
    }

    /// A small wildflower standing just clear of the leaves.
    fn flower(&mut self, at: Vec2, tall: f32, random: impl Fn(f32) -> f32) {
        const PETALS: [[f32; 3]; 4] = [
            [0.97, 0.95, 0.88],
            [0.97, 0.95, 0.88],
            [0.96, 0.80, 0.28],
            [0.58, 0.52, 0.86],
        ];
        let [r, g, b] = PETALS[(random(30.0) * 4.0) as usize % 4];
        let petal = Color::srgb(r, g, b).to_linear();
        let petal = [petal.red, petal.green, petal.blue, 1.0];
        let heart = Color::srgb(0.90, 0.62, 0.16).to_linear();
        let heart = [heart.red, heart.green, heart.blue, 1.0];
        for bloom in 0..3 {
            let n = bloom as f32;
            let middle = at + Vec2::from_angle(n * 2.2 + random(31.0) * 6.0) * 0.07 * n;
            let y = self.ground(middle) + tall * (1.0 - n * 0.12);
            let hub = self.point(
                Vec3::new(middle.x, y + 0.006, middle.y),
                heart,
                0.9,
                random(32.0),
            );
            let points = if self.plain { 5 } else { 10 };
            let ring: Vec<u32> = (0..points)
                .map(|i| {
                    let reach = match i % 2 {
                        _ if self.plain => 0.026,
                        0 => 0.036,
                        _ => 0.014,
                    };
                    let turn = std::f32::consts::TAU / points as f32;
                    let out = middle + Vec2::from_angle(i as f32 * turn) * reach;
                    self.point(Vec3::new(out.x, y, out.y), petal, 0.9, random(32.0))
                })
                .collect();
            for i in 0..points {
                self.indices.extend([hub, ring[(i + 1) % points], ring[i]]);
            }
        }
    }

    /// Feathery seed heads standing above the longer grass.
    fn seeds(&mut self, at: Vec2, tall: f32, random: impl Fn(f32) -> f32) {
        let straw = Color::srgb(0.80, 0.69, 0.41).to_linear();
        let straw = [straw.red, straw.green, straw.blue, 1.0];
        let stem = [straw[0] * 0.5, straw[1] * 0.62, straw[2] * 0.5, 1.0];
        for n in 0..3 {
            let k = n as f32;
            let way = Vec2::from_angle(k * 2.3 + random(40.0) * 6.3);
            let foot = at + way * 0.025 * k;
            let top = foot + way * 0.05;
            let y = self.ground(foot);
            let high = tall * (1.0 - k * 0.14);
            let phase = random(41.0 + k);
            let side = way.perp();
            let up = |p: Vec2, h: f32| Vec3::new(p.x, y + h, p.y);
            let a = self.point(up(foot - side * 0.006, 0.0), stem, 0.0, phase);
            let b = self.point(up(foot + side * 0.006, 0.0), stem, 0.0, phase);
            let c = self.point(up(top, high), stem, 0.9, phase);
            let d = self.point(up(top - side * 0.020, high + 0.045), straw, 1.0, phase);
            let e = self.point(up(top + side * 0.020, high + 0.045), straw, 1.0, phase);
            let f = self.point(up(top + way * 0.015, high + 0.11), straw, 1.0, phase);
            self.indices.extend([a, b, c, c, e, d, d, e, f]);
        }
    }

    /// A low cushion of clover among the blades.
    fn clover(&mut self, at: Vec2, growth: f32, random: impl Fn(f32) -> f32) {
        let leaf = |light: f32| {
            let green = Color::srgb(0.27, 0.46, 0.21).to_linear();
            [
                green.red * light,
                green.green * light,
                green.blue * light,
                1.0,
            ]
        };
        for n in 0..5 {
            let k = n as f32;
            let middle = at + Vec2::from_angle(k * 2.4 + random(50.0) * 6.3) * 0.045 * k.sqrt();
            let y = self.ground(middle) + (0.07 + 0.04 * random(51.0 + k)) * growth;
            let phase = random(56.0 + k);
            let hub = self.point(Vec3::new(middle.x, y, middle.y), leaf(0.8), 0.3, phase);
            for i in 0..3 {
                let turn = i as f32 * 2.094 + k;
                if self.plain {
                    let light = 1.05 + 0.3 * random(60.0 + k);
                    let [a, c] = [-0.75, 0.75].map(|spread: f32| {
                        let out = middle + Vec2::from_angle(turn + spread) * 0.044;
                        self.point(Vec3::new(out.x, y + 0.008, out.y), leaf(light), 0.3, phase)
                    });
                    self.indices.extend([hub, c, a]);
                    continue;
                }
                let [a, b, c] = [-0.75, 0.0, 0.75].map(|spread: f32| {
                    let reach = if spread == 0.0 { 0.034 } else { 0.042 };
                    let out = middle + Vec2::from_angle(turn + spread) * reach;
                    let light = 1.05 + 0.3 * random(60.0 + k);
                    self.point(Vec3::new(out.x, y + 0.008, out.y), leaf(light), 0.3, phase)
                });
                self.indices.extend([hub, b, a, hub, c, b]);
            }
        }
    }

    /// Its mesh about `middle`, and the space it fills there, both in units of `REACH`.
    fn mesh(self, middle: Vec3) -> Option<(Mesh, Aabb)> {
        if self.indices.is_empty() {
            return None;
        }
        // Nothing reads a chunk back once the GPU has it, so keep no second copy in memory.
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        // The shader squares these again. A byte holds the dark greens far better this way.
        let colors: Vec<_> = self
            .colors
            .iter()
            .map(|color| color.map(|part| part.clamp(0.0, 1.0).sqrt()))
            .collect();
        // Every blade is lit like level ground, so the shader needs no normals.
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        let positions = self
            .positions
            .iter()
            .map(|&at| {
                let at = (Vec3::from(at) - middle) / REACH;
                (low, high) = (low.min(at), high.max(at));
                let [x, y, z] = at.to_array().map(|part| (part * 32_767.0).round() as i16);
                [x, y, z, 0]
            })
            .collect();
        // Not `compress_positions`: Bevy 0.20.1 forgets the bounds it unpacks with when a mesh
        // is kept only on the GPU, and in a browser every mesh with bounds costs three bind
        // groups a frame.
        mesh.insert_attribute(
            MeshVertexAttribute {
                format: VertexFormat::Snorm16x4,
                ..Mesh::ATTRIBUTE_POSITION
            },
            VertexAttributeValues::Snorm16x4(positions),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.sway);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        mesh.insert_indices(Indices::U32(self.indices));
        // Dense ground cover needs compact vertices to keep GPU memory in check.
        mesh.compress_indices();
        mesh.quantize_colors(AttributeQuantization::Unorm8)
            .expect("colors were just added");
        mesh.quantize_float32_attribute(Mesh::ATTRIBUTE_UV_0, AttributeQuantization::Unorm16)
            .expect("sway was just added");
        // Room for the wind, and for the petals the plain blades leave out.
        let room = Vec3::splat(0.12 / REACH);
        Some((mesh, Aabb::from_min_max(low - room, high + room)))
    }
}

/// Grass for flat ground somewhere other than the farm, over the squares from `low` to `high`:
/// each mesh, where it stands and the space it fills. `tall` says how high it grows at a spot,
/// nought where it does not, and `soil` what colour the ground is there.
pub(crate) fn verge(
    low: Vec2,
    high: Vec2,
    tall: impl Fn(Vec2) -> f32,
    soil: impl Fn(Vec2) -> Vec3,
) -> Vec<(Mesh, Transform, Aabb)> {
    let low_graphics = crate::quality::low();
    let (rows, span) = if low_graphics {
        (LOW_ROWS * LOW_SPAN, CHUNK * LOW_SPAN as f32)
    } else {
        (ROWS, CHUNK)
    };
    let step = span / rows as f32;
    let count = ((high - low) / span).ceil().as_ivec2();
    let mut squares = Vec::new();
    for square in 0..count.x * count.y {
        let corner = low + IVec2::new(square % count.x, square / count.x).as_vec2() * span;
        let mut blades = Blades {
            level: true,
            ..Blades::plain()
        };
        for spot in 0..rows * rows {
            let cell = (corner / step).round() + UVec2::new(spot % rows, spot / rows).as_vec2();
            let random = |salt: f32| {
                ((cell.x * 12.9898 + cell.y * 78.233 + salt).sin() * 43_758.547)
                    .fract()
                    .abs()
            };
            let at = (cell + Vec2::new(random(1.0), random(2.0))) * step;
            let tall = tall(at) * (0.8 + 0.4 * random(3.0));
            if tall < 0.02 {
                continue;
            }
            let soil = soil(at).extend(1.0).to_array();
            blades.tuft(&Tuft::on(soil, 0.0, at, tall, 1.0, random), random);
            if tall > 0.16 && random(4.0) < 0.03 {
                blades.flower(at, tall + 0.03, random);
            }
        }
        let middle = (corner + span / 2.0).extend(0.0).xzy();
        if let Some((mesh, bounds)) = blades.mesh(middle) {
            let at = Transform::from_translation(middle).with_scale(Vec3::splat(REACH));
            squares.push((mesh, at, bounds));
        }
    }
    squares
}

/// How far a square's points may lie from its middle, in metres. They are kept as fractions of
/// it, a quarter of a millimetre apart, in two thirds of the memory of floats.
const REACH: f32 = 8.0;

/// The point a square's blades are placed about, on the ground.
fn middle(corner: Vec2) -> Vec3 {
    let at = corner + CHUNK / 2.0;
    at.extend(height(at.x, at.y)).xzy()
}

/// The side of the square one mesh covers.
fn span(sparse: bool) -> f32 {
    CHUNK * if sparse { LOW_SPAN as f32 } else { 1.0 }
}

/// The corner of the mesh that holds the chunk at `corner`.
fn block(corner: Vec2, span: f32) -> Vec2 {
    LOW + ((corner - LOW) / span).floor() * span
}

fn corners() -> impl Iterator<Item = Vec2> {
    tiled(CHUNK)
}

/// The corners of the squares `span` wide that cover the field.
fn tiled(span: f32) -> impl Iterator<Item = Vec2> {
    let count = ((HIGH - LOW) / span).ceil().as_ivec2();
    (0..count.y).flat_map(move |row| {
        (0..count.x).map(move |column| LOW + Vec2::new(column as f32, row as f32) * span)
    })
}

fn changed_chunks(old: &Cleared, new: &Cleared) -> Vec<Vec2> {
    let mut areas: Vec<_> = paths::changed_spur_bounds(&old.sites, &new.sites).collect();
    for site in farm::Site::ALL {
        if old.sites.at(site) != new.sites.at(site) {
            for sites in [&old.sites, &new.sites] {
                areas.push(sites.grass_bounds(site));
            }
        }
    }
    if old.houses != new.houses {
        let changed = old.houses.bounds().chain(new.houses.bounds());
        areas.extend(changed);
    }
    areas.extend(
        old.sculpt
            .changes(&new.sculpt)
            .map(|cell| farm::PLOT_ORIGIN + farm::grid::center(cell))
            .map(|at| (at - 1.4, at + 1.4)),
    );
    areas.extend(
        old.painted
            .changes(&new.painted)
            .map(|cell| farm::PLOT_ORIGIN + farm::grid::center(cell))
            // A change reshapes the corners of the hexes beside it too.
            .map(|at| (at - 1.2, at + 1.2)),
    );
    areas.extend(
        old.beds
            .symmetric_difference(&new.beds)
            .map(|&bed| farm::bed_middle(bed))
            .map(|at| (at - 1.0, at + 1.0)),
    );
    areas.extend(
        old.ponds
            .iter()
            .filter(|pond| !new.ponds.contains(pond))
            .chain(new.ponds.iter().filter(|pond| !old.ponds.contains(pond)))
            .map(|&at| (at - POND_RIM, at + POND_RIM)),
    );
    corners()
        .filter(|&corner| {
            // The sampling grid uses floats and can round past the nominal chunk edge.
            areas.iter().any(|&(min, max)| {
                min.cmple(corner + CHUNK + 0.001).all() && max.cmpge(corner - 0.001).all()
            })
        })
        .collect()
}

/// The middle of the ground worth sowing: ahead of where `camera` looks.
fn outlook(camera: &Transform) -> Vec2 {
    let ahead = camera.forward();
    let down = (-ahead.y).max(0.2);
    let reach = (camera.translation.y.max(0.0) / down).min(60.0);
    camera.translation.xz() + ahead.xz() * reach + ahead.xz().normalize_or_zero() * AHEAD
}

/// Sows the field about the camera, a square or so a frame as it moves on, and redraws the
/// squares where land has been worked or built over.
pub(crate) fn tend(
    farm: Res<Farm>,
    cameras: Query<(&Transform, Option<&Projection>), With<super::YardCamera>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Meadow>>,
    mut sown: ResMut<Sown>,
    chunks: Query<(Entity, &Chunk)>,
) {
    let Sown { drawn, squares } = &mut *sown;
    let camera = cameras.single().ok();
    let middle_of_view = camera.map_or(Vec2::ZERO, |(at, _)| outlook(at));
    let frustum = camera
        .and_then(|(at, lens)| lens.map(|lens| lens.compute_frustum(&GlobalTransform::from(*at))));
    let span = span(crate::quality::low());
    let away = |corner: Vec2| (corner + span / 2.0).distance(middle_of_view);
    // WebGL prepares bindings even for invisible meshes. Keep a margin for hills,
    // walking and the next row of chunks, and a wider one before retiring them.
    let nearby = |corner: Vec2, extra: f32| {
        away(corner) <= SEEN + extra
            && frustum.as_ref().is_none_or(|view| {
                let centre = corner + span / 2.0;
                view.intersects_sphere(
                    &bevy::camera::primitives::Sphere {
                        center: Vec3::new(centre.x, 0.0, centre.y).into(),
                        radius: span * std::f32::consts::FRAC_1_SQRT_2 + REACH + extra,
                    },
                    false,
                )
            })
    };
    if drawn.is_some() {
        for (entity, chunk) in &chunks {
            if !nearby(chunk.corner, KEPT) {
                commands.entity(entity).despawn();
            }
        }
        squares.retain(|corner| nearby(corner.as_vec2(), KEPT));
    }
    let mut missing: Vec<Vec2> = tiled(span)
        .filter(|&corner| !squares.contains(&corner.as_ivec2()) && nearby(corner, 0.0))
        .collect();
    let worked = drawn.is_none() || farm.is_changed();
    if !worked && missing.is_empty() {
        return;
    }
    sculpt::show(farm.sculpt());
    #[cfg(target_arch = "wasm32")]
    let first_sowing = drawn.is_none();
    #[cfg(target_arch = "wasm32")]
    if first_sowing {
        crate::startup::mark("orchard:grass-start");
    }
    let old = drawn.take();
    // Dug up since: the squares that show it. Otherwise only ground coming into view is sown.
    let cleared = match old {
        Some((ref old, _)) if !worked => old.clone(),
        _ => Cleared {
            sculpt: farm.sculpt().clone(),
            painted: farm.painted().clone(),
            sites: *farm.sites(),
            houses: farm.houses().clone(),
            beds: farm.groomed_beds().collect(),
            ponds: farm.yard_ponds().collect(),
        },
    };
    let (mut dirty, material): (Vec<Vec2>, _) = match old.as_ref() {
        None => (
            Vec::new(),
            materials.add(Meadow {
                base: StandardMaterial {
                    perceptual_roughness: 0.95,
                    reflectance: 0.1,
                    cull_mode: None,
                    ..default()
                },
                extension: Breeze::default(),
            }),
        ),
        Some((old, material)) if *old == cleared => (Vec::new(), material.clone()),
        Some((old, material)) => (changed_chunks(old, &cleared), material.clone()),
    };
    dirty.retain(|&corner| squares.contains(&block(corner, span).as_ivec2()));
    // A step brings a few squares into view; a jump across the map, most of them.
    let batch = if old.is_none() {
        missing.len()
    } else if missing.len() > JUMP {
        JUMP / 4
    } else {
        1
    };
    missing.sort_by(|&a, &b| away(a).total_cmp(&away(b)));
    missing.truncate(batch);
    squares.extend(missing.iter().map(|corner| corner.as_ivec2()));
    dirty.extend(missing);
    #[cfg(target_arch = "wasm32")]
    if !first_sowing {
        crate::startup::mark_latest("orchard:grass-rebuild-start");
    }
    let field = Field::new(&cleared);
    // All corners come from the same integer-spaced grid.
    let mut dirty_grid = HashSet::new();
    let dirty: Vec<Vec2> = dirty
        .into_iter()
        .map(|corner| block(corner, span))
        .filter(|block| dirty_grid.insert(block.as_ivec2()))
        .collect();
    // A square seen up close stays fine through the change.
    let mut was_fine = HashSet::new();
    for (entity, chunk) in &chunks {
        let corner = chunk.corner.as_ivec2();
        if dirty_grid.contains(&corner) {
            if chunk.fine {
                was_fine.insert(corner);
            }
            commands.entity(entity).despawn();
        }
    }
    for corner in dirty {
        let fine = was_fine.contains(&corner.as_ivec2());
        let mut sorts = vec![Blades::plain()];
        if fine {
            sorts.push(Blades::fine());
        }
        field.sow_block(corner, &mut sorts);
        let middle = middle(corner + (span - CHUNK) / 2.0);
        let mut sorts = sorts.into_iter().filter_map(|blades| blades.mesh(middle));
        if let Some((plain, bounds)) = sorts.next() {
            let plain = meshes.add(plain);
            let shown = sorts
                .next()
                .map_or(plain.clone(), |(mesh, _)| meshes.add(mesh));
            commands.spawn((
                Land,
                Chunk {
                    corner,
                    plain,
                    fine,
                },
                NotShadowCaster,
                Mesh3d(shown),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(middle).with_scale(Vec3::splat(REACH)),
                bounds,
                NoAutoAabb,
            ));
        }
    }
    *drawn = Some((cleared, material));
    #[cfg(target_arch = "wasm32")]
    if first_sowing {
        crate::startup::mark("orchard:grass-finish");
    } else {
        crate::startup::mark_latest("orchard:grass-rebuild-finish");
    }
}

/// Shows the fine blades of the squares the camera is near, and lets go of those it has left.
pub(crate) fn refine(
    sown: Res<Sown>,
    time: Res<Time<Real>>,
    cameras: Query<&Transform, With<super::YardCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut chunks: Query<(Entity, &mut Chunk, &mut Mesh3d, &ViewVisibility)>,
    mut sowing: Local<Option<Sowing>>,
) {
    let (Some((cleared, _)), Ok(camera)) = (&sown.drawn, cameras.single()) else {
        return;
    };
    let away = |corner: Vec2| {
        let middle = corner + CHUNK / 2.0;
        camera
            .translation
            .distance(Vec3::new(middle.x, 0.0, middle.y))
    };
    let mut next: Option<(f32, Entity, Vec2)> = None;
    for (entity, mut chunk, mut mesh, seen) in &mut chunks {
        let far = away(chunk.corner);
        if chunk.fine {
            if far > FINE_KEPT {
                chunk.fine = false;
                mesh.0 = chunk.plain.clone();
            }
        } else if far < FINE_REACH && seen.get() && next.is_none_or(|(least, ..)| far < least) {
            next = Some((far, entity, chunk.corner));
        }
    }
    // Drop a square that has been dug over or left behind since it was begun.
    if sowing
        .as_ref()
        .is_some_and(|new| !chunks.contains(new.chunk) || away(new.corner) > FINE_KEPT)
    {
        *sowing = None;
    }
    if sowing.is_none() {
        let Some((_, chunk, corner)) = next else {
            return;
        };
        *sowing = Some(Sowing {
            chunk,
            corner,
            row: 0,
            blades: Blades::fine(),
        });
    }
    let Some(new) = sowing.as_mut() else {
        return;
    };
    // A slow frame has no smoothness to lose, and would take long over its squares.
    let rows = if time.delta_secs() > 0.05 {
        ROWS
    } else {
        FINE_ROWS
    };
    let end = (new.row + rows).min(ROWS);
    Field::new(cleared).sow(
        new.corner,
        new.row..end,
        std::slice::from_mut(&mut new.blades),
    );
    new.row = end;
    if end < ROWS {
        return;
    }
    let Some(done) = sowing.take() else {
        return;
    };
    if let Ok((_, mut chunk, mut shown, _)) = chunks.get_mut(done.chunk)
        && let Some((mesh, _)) = done.blades.mesh(middle(done.corner))
    {
        chunk.fine = true;
        shown.0 = meshes.add(mesh);
    }
}

/// Tells the breeze where the farmer is wading.
pub(crate) fn stir(farmer: Query<&Transform, With<Player>>, mut materials: ResMut<Assets<Meadow>>) {
    let at = farmer.single().map_or(Vec3::splat(1e6), |t| t.translation);
    let wind = if farm::calm() { 0.0 } else { 1.0 };
    let stir = Vec3::new(at.x, at.z, wind);
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, meadow)| meadow.extension.stir.truncate().distance_squared(stir) > 1e-5)
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut meadow) = materials.get_mut(id) {
            meadow.extension.stir = stir.extend(meadow.extension.stir.w);
        }
    }
}

/// Darkens the field in rain, frosts it in snow and lets cloud shadows cross it, along with the
/// rest of the scenery.
pub(crate) fn soak(materials: &mut Assets<Meadow>, wet: f32, snow: f32, shade: f32) {
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, meadow)| {
            meadow.extension.stir.w != wet
                || meadow.extension.snow.x != snow
                || meadow.extension.snow.y != shade
        })
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut meadow) = materials.get_mut(id) {
            meadow.extension.stir.w = wet;
            meadow.extension.snow.x = snow;
            meadow.extension.snow.y = shade;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::Site;

    fn field(cleared: &Cleared) -> Field<'_> {
        Field::new(cleared)
    }

    #[test]
    fn moving_a_site_only_rebuilds_chunks_near_either_site_and_spur() {
        let old = Cleared::default();
        let new = Cleared {
            sites: serde_json::from_str("[[-144,-44],[-174,-74],[-104,-98],[-212,14]]").unwrap(),
            ..Cleared::default()
        };
        let dirty = changed_chunks(&old, &new);
        assert!(!dirty.is_empty());
        assert!(
            dirty.len() < corners().count() / 20,
            "{} chunks",
            dirty.len()
        );
        let before = Field::new(&old);
        let after = Field::new(&new);
        let mut changed_samples = 0;
        for corner in corners() {
            for z in [0.0, 0.75, 1.5, 2.25, 3.0] {
                for x in [0.0, 0.75, 1.5, 2.25, 3.0] {
                    let at = corner + Vec2::new(x, z);
                    if before.growth(at) != after.growth(at)
                        || paths::wear(at, &before.spurs) != paths::wear(at, &after.spurs)
                    {
                        assert!(dirty.contains(&corner), "{at} in {corner}");
                        changed_samples += 1;
                    }
                }
            }
        }
        assert!(changed_samples > 0);
    }

    #[test]
    fn a_chunk_is_packed_small() {
        let cleared = Cleared::default();
        let field = field(&cleared);
        for mesh in corners().filter_map(|corner| field.mesh(corner)) {
            assert!(matches!(mesh.indices(), Some(Indices::U16(_))));
            assert_eq!(mesh.get_vertex_size(), 16);
        }
    }

    #[test]
    fn plain_grass_keeps_every_blade_at_a_fraction_of_the_cost() {
        let cleared = Cleared::default();
        let mut sorts = [Blades::plain(), Blades::fine()];
        field(&cleared).sow(Vec2::new(-12.0, 10.0), 0..ROWS, &mut sorts);
        let [plain, fine] = sorts;
        let (few, many) = (plain.indices.len(), fine.indices.len());
        assert!(few * 5 < many * 2, "{few} of {many}");
        assert!(plain.positions.len() * 3 < fine.positions.len() * 2);
        // As tall, and rooted over the same ground.
        let bounds = |blades: &Blades| {
            let points = blades.positions.iter().copied().map(Vec3::from_array);
            points.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            })
        };
        let ((low, high), (fine_low, fine_high)) = (bounds(&plain), bounds(&fine));
        assert!(low.abs_diff_eq(fine_low, 0.05) && high.abs_diff_eq(fine_high, 0.05));
    }

    #[test]
    fn low_graphics_sows_a_quarter_of_the_blades_in_a_quarter_of_the_meshes() {
        let cleared = Cleared::default();
        let sown = |sparse| {
            let field = Field {
                sparse,
                ..field(&cleared)
            };
            let blocks: HashSet<_> = tiled(span(sparse)).map(|at| at.as_ivec2()).collect();
            let mut blades = 0;
            for block in &blocks {
                let block = block.as_vec2();
                let mut sorts = [Blades::plain()];
                field.sow_block(block, &mut sorts);
                let [sort] = sorts;
                blades += sort.indices.len() / 3;
                // Everything has to lie within reach of the middle it is packed about.
                let middle = middle(block + (span(sparse) - CHUNK) / 2.0);
                for point in &sort.positions {
                    let off = (Vec3::from(*point) - middle).abs();
                    assert!(off.max_element() < REACH, "{point:?} from {middle}");
                }
            }
            (blocks.len(), blades)
        };
        let ((chunks, full), (blocks, low)) = (sown(false), sown(true));
        assert_eq!(chunks, blocks * 4);
        assert!(low * 5 > full && low * 3 < full, "{low} of {full}");
    }

    #[test]
    fn squares_turn_fine_near_the_camera_and_plain_again_behind_it() {
        let cleared = Cleared::default();
        let corner = Vec2::new(-12.0, 10.0);
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Time<Real>>()
            .insert_resource(Sown {
                drawn: Some((Cleared::default(), Handle::default())),
                ..default()
            })
            .add_systems(Update, refine);
        let plain = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(field(&cleared).mesh(corner).unwrap());
        let square = app
            .world_mut()
            .spawn((
                Chunk {
                    corner,
                    plain: plain.clone(),
                    fine: false,
                },
                Mesh3d(plain.clone()),
                ViewVisibility::default(),
            ))
            .id();
        bevy::camera::visibility::SetViewVisibility::set_visible(
            &mut app.world_mut().get_mut::<ViewVisibility>(square).unwrap(),
        );
        let camera = app
            .world_mut()
            .spawn((
                super::super::YardCamera,
                Transform::from_xyz(-10.0, 40.0, 12.0),
            ))
            .id();
        let look = |app: &mut App, height: f32| {
            app.world_mut()
                .get_mut::<Transform>(camera)
                .unwrap()
                .translation
                .y = height;
            for _ in 0..ROWS.div_ceil(FINE_ROWS) {
                app.update();
            }
            app.world().get::<Mesh3d>(square).unwrap().0 == plain
        };
        assert!(look(&mut app, 40.0), "plain from the usual view");
        assert!(!look(&mut app, 10.0), "fine up close");
        assert!(!look(&mut app, 24.0), "kept a little past where it turned");
        assert!(look(&mut app, 40.0), "plain again");
    }

    #[test]
    fn the_field_is_sown_about_the_camera_and_follows_it() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Meadow>>()
            .init_resource::<Farm>()
            .init_resource::<Sown>()
            .add_systems(Update, tend);
        let over = |x: f32| {
            Transform::from_xyz(x + 15.0, 22.0, 40.0).looking_at(Vec3::new(x, 0.0, 12.0), Vec3::Y)
        };
        let camera = app
            .world_mut()
            .spawn((
                super::super::YardCamera,
                over(0.0),
                Projection::Perspective(PerspectiveProjection {
                    fov: super::super::FOV,
                    aspect_ratio: 16.0 / 9.0,
                    ..default()
                }),
            ))
            .id();
        let squares = |app: &mut App, x: f32, frames: usize| {
            *app.world_mut().get_mut::<Transform>(camera).unwrap() = over(x);
            for _ in 0..frames {
                app.update();
            }
            let mut chunks = app.world_mut().query::<&Chunk>();
            let corners: HashSet<_> = chunks
                .iter(app.world())
                .map(|chunk| chunk.corner.as_ivec2())
                .collect();
            assert_eq!(
                corners.len(),
                chunks.iter(app.world()).count(),
                "none twice"
            );
            corners
        };
        let home = squares(&mut app, 0.0, 1);
        assert!(home.contains(&IVec2::new(-12, 10)));
        assert!(!home.contains(&IVec2::new(-44, 34)));
        assert!(home.len() < tiled(CHUNK).count() * 2 / 3, "{}", home.len());
        let town = squares(&mut app, -97.0, 120);
        assert!(town.contains(&IVec2::new(-100, 14)) && !town.contains(&IVec2::new(-12, 10)));
        assert!(squares(&mut app, 0.0, 120).contains(&IVec2::new(-12, 10)));
    }

    #[test]
    fn pond_banks_and_town_patches_have_taller_fuller_grass() {
        let cleared = Cleared::default();
        let meadow = field(&cleared);
        let (height, width) = meadow.rank(farm::pond::bank(0.0, 0.45));
        assert!(height > 1.5 && width > 1.25);
        assert_eq!(meadow.growth(farm::pond::bank(0.0, -0.5)), 0.0);
        let ranks: Vec<_> = (0..30)
            .map(|x| meadow.rank(Vec2::new(-40.0 + x as f32, 50.0)))
            .collect();
        assert!(
            ranks
                .iter()
                .any(|&(height, width)| height > 1.25 && width > 1.1)
        );
        assert!(ranks.iter().any(|&(height, _)| height < 1.1));
    }

    #[test]
    fn grass_reaches_the_open_verge_but_not_the_path_centre() {
        let cleared = Cleared {
            painted: serde_json::from_str(r#"[[-10,4,"CrazyPaving"],[-9,4,"CrazyPaving"]]"#)
                .unwrap(),
            ..default()
        };
        let field = field(&cleared);
        let at = farm::PLOT_ORIGIN + farm::grid::center(IVec2::new(-10, 4));
        let offset = Vec2::X * (farm::grid::WIDTH * 0.5 - 0.02);
        assert!(field.growth_with_wear(at - offset, 0.0) > 0.0);
        assert_eq!(field.growth_with_wear(at, 0.0), 0.0);
        assert_eq!(field.growth_with_wear(at + offset, 0.0), 0.0);
    }

    #[test]
    fn cloud_cover_changes_without_disturbing_wet_grass_or_snow() {
        let mut materials = Assets::<Meadow>::default();
        let handle = materials.add(Meadow::default());
        soak(&mut materials, 0.2, 0.5, 0.75);
        soak(&mut materials, 0.2, 0.5, 0.0);
        let breeze = &materials.get(&handle).unwrap().extension;
        assert_eq!(breeze.stir.w, 0.2);
        assert_eq!(breeze.snow.xy(), Vec2::new(0.5, 0.0));
    }

    #[test]
    fn open_meadow_has_continuous_dense_cover() {
        let cleared = Cleared::default();
        let mesh = field(&cleared).mesh(Vec2::new(-12.0, 10.0)).unwrap();
        assert!(
            mesh.count_vertices() > 22_000,
            "meadow should contain a dense underlayer"
        );
    }

    #[test]
    fn blades_are_slender_and_taper_from_root_to_tip() {
        let mut blades = Blades::default();
        let plant = Tuft::new(Vec2::new(-12.0, 10.0), 0.25, 0.0, 1.0, |_| 0.5);
        blades.tuft(&plant, |_| 0.5);
        for blade in blades.positions.as_chunks::<5>().0 {
            let points: Vec<Vec3> = blade.iter().copied().map(Vec3::from_array).collect();
            let width = points[0].distance(points[1]);
            assert!((0.021..0.025).contains(&width));
            assert!(points[2].distance(points[3]) < width);
            assert!(points[4].y - points[0].y > width * 10.0);
        }
    }

    #[test]
    fn grass_grows_on_open_ground_and_not_on_paths_buildings_or_worked_beds() {
        let mut cleared = Cleared::default();
        let meadow = Vec2::new(-12.0, 10.0);
        assert!(field(&cleared).growth(meadow) > 0.9);
        assert_eq!(field(&cleared).growth(Vec2::new(-8.5, -3.0)), 0.0);
        assert_eq!(field(&cleared).growth(farm::farmhouse_at()), 0.0);
        assert_eq!(
            field(&cleared).growth(cleared.sites.at(Site::Greenhouse)),
            0.0
        );
        // Digging a bed takes its grass with it.
        let bed = (0..)
            .find(|&bed| field(&cleared).growth(farm::bed_middle(bed)) > 0.0)
            .unwrap();
        let pond = Vec2::new(-8.0, 24.0);
        cleared.ponds.push(pond);
        assert_eq!(field(&cleared).growth(pond + Vec2::X * 0.8), 0.0);
        assert!(!changed_chunks(&Cleared::default(), &cleared).is_empty());
        cleared.beds.insert(bed);
        assert_eq!(field(&cleared).growth(farm::bed_middle(bed)), 0.0);
        for side in farm::grid::SIDES {
            let growth = field(&cleared).growth(farm::bed_middle(bed) + side * 0.55);
            assert!((0.0..0.5).contains(&growth));
        }
    }
}
