//! The hexes of the farm worn bare: paths, the yard, the fire ring and the aprons.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use bevy::prelude::*;

use super::{aprons, earth, height, in_camp, land_mesh, mottle, past_coast, paths, sculpt};
use crate::farm::{PLOT_ORIGIN as FARM_ORIGIN, Painted, Sites, Tile, grid, road};
const PLOT_ORIGIN: Vec2 = Vec2::new(-1.55, 0.64);

/// How far a tile's soft rim reaches into the grass.
const RIM: f32 = 0.18;

/// The hex holding `at`, on the same grid as the garden beds.
fn cell(at: Vec2) -> IVec2 {
    grid::cell_at(at - PLOT_ORIGIN)
}

fn middle(cell: IVec2) -> Vec2 {
    PLOT_ORIGIN + grid::center(cell)
}

/// The hexes a path runs through, in the order it meets them.
fn crossed(path: &[(f32, f32)]) -> Vec<IVec2> {
    let mut cells = Vec::new();
    for leg in path.windows(2) {
        let (from, to) = (Vec2::from(leg[0]), Vec2::from(leg[1]));
        let steps = (from.distance(to) / 0.05).ceil() as u32;
        for step in 0..=steps {
            let next = cell(from.lerp(to, step as f32 / steps.max(1) as f32));
            if cells.last() != Some(&next) {
                cells.push(next);
            }
        }
    }
    cells
}

/// Even intervals on each leg, including its endpoints and every bend.
#[cfg(test)]
pub(super) fn walk(path: &[(f32, f32)]) -> Vec<Vec2> {
    let mut points = Vec::new();
    for leg in path.windows(2) {
        let (a, b) = (Vec2::from(leg[0]), Vec2::from(leg[1]));
        let count = (a.distance(b) / grid::WIDTH).round().max(1.0) as u32;
        points.extend((0..count).map(|i| a.lerp(b, i as f32 / count as f32)));
    }
    points.extend(path.last().copied().map(Vec2::from));
    points
}

pub(super) struct Ground {
    paths: HashSet<IVec2>,
    spurs: Vec<[(f32, f32); 2]>,
    aprons: Vec<(Vec2, f32)>,
    /// Whether the first farmyard's trodden middle is there. A new one has its own.
    yard: bool,
}

impl Ground {
    pub(super) fn new(sites: &Sites) -> Self {
        let spurs = paths::spurs(sites);
        Self {
            paths: paths::fixed()
                .iter()
                .map(Vec::as_slice)
                .chain(spurs.iter().map(<[_; 2]>::as_slice))
                .flat_map(crossed)
                .collect(),
            spurs,
            aprons: aprons().into_iter().chain(sites.aprons()).collect(),
            yard: super::town::first_farmhouse(),
        }
    }

    pub(super) fn on_path(&self, at: Vec2) -> bool {
        self.paths.contains(&cell(at))
    }

    /// Whether `at` lies on a swept yard or apron.
    pub(super) fn apron_at(&self, at: Vec2) -> bool {
        if crate::quality::low() {
            self.apron(cell(at))
        } else {
            self.swept(at) > 0.5
        }
    }

    /// How bare the swept ground is at `at`, from grass (0) to earth (1). It wanders about its
    /// outline instead of keeping to the hexes.
    pub(super) fn swept(&self, at: Vec2) -> f32 {
        if past_coast(at.x, at.y) >= -0.45 {
            return 0.0;
        }
        // Metres inside a rounded outline, near enough at its edge.
        let oval = |from: Vec2, radii: Vec2| (1.0 - (from / radii).length()) * radii.min_element();
        let inside = self
            .aprons
            .iter()
            .map(|(site, size)| size - at.distance(*site))
            .chain(
                self.yard
                    .then(|| oval(at - Vec2::new(-0.3, -0.9), Vec2::new(2.7, 1.5))),
            )
            .chain([super::camp_depth(at)])
            .fold(f32::MIN, f32::max);
        if inside < -0.6 {
            return 0.0;
        }
        let wander = (mottle(at.x * 1.3 + 7.0, at.y * 1.3) - 0.5) * 0.55
            + (mottle(at.x * 4.1, at.y * 4.1 + 3.0) - 0.5) * 0.22;
        let t = ((inside + wander + 0.2) / 0.4).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    fn apron(&self, cell: IVec2) -> bool {
        let at = middle(cell);
        // The beach is the terrain's own.
        past_coast(at.x, at.y) < -0.45
            && (self.yard && ((at.x + 0.3) / 2.7).powi(2) + ((at.y + 0.9) / 1.5).powi(2) < 1.0
                || in_camp(at)
                || self
                    .aprons
                    .iter()
                    .any(|(site, size)| at.distance(*site) < *size))
    }

    /// Whether the town laid stones or litter on or beside the hex.
    pub(super) fn stony(&self, cell: IVec2) -> bool {
        std::iter::once(Vec2::ZERO)
            .chain(grid::SIDES)
            .map(|side| painted_middle(cell) + side * grid::SIZE)
            .any(|at| self.on_path(at) || self.apron_at(at))
    }

    /// One tile for each bare hex, with a soft rim on the sides that meet grass.
    pub(super) fn tiles(&self) -> Mesh {
        if !crate::quality::low() {
            return self.earthen();
        }
        let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        let mut vertex = |at: Vec2, lift: f32, worn: f32, tone: f32| {
            positions.push([at.x, height(at.x, at.y) + lift, at.y]);
            colors.push(earth(at.x, at.y, worn, tone));
            positions.len() as u32 - 1
        };
        // A little wander, shared by the tiles that meet at a point, so no gap opens.
        let ragged = |at: Vec2| {
            at + Vec2::new(
                mottle(at.x * 3.1, at.y * 3.1) - 0.5,
                mottle(at.x * 3.1 + 19.0, at.y * 3.1) - 0.5,
            ) * 0.09
        };
        let (low, high) = (cell(Vec2::new(-31.0, -30.0)), cell(Vec2::new(8.0, 30.0)));
        for row in low.y..=high.y {
            for column in low.x - 1..=high.x + 1 {
                let here = IVec2::new(column, row);
                if !self.apron(here) {
                    continue;
                }
                let centre = middle(here);
                let tone = mottle(column as f32 * 7.3, row as f32 * 5.9) - 0.5;
                let hub = vertex(centre, 0.007, 1.0, tone);
                for side in grid::SIDES {
                    let along = side.perp() * grid::SIZE / 2.0;
                    let edge = centre + side * grid::SIZE / 2.0;
                    // Corner, middle, corner.
                    let points = [edge - along, edge, edge + along].map(ragged);
                    let inner = points.map(|at| vertex(at, 0.007, 1.0, tone));
                    indices.extend([hub, inner[1], inner[0], hub, inner[2], inner[1]]);
                    if self.apron(cell(centre + side * grid::SIZE)) {
                        continue;
                    }
                    let outer = points.map(|at| {
                        let out = at + (at - centre).normalize_or_zero() * RIM;
                        vertex(out, 0.004, paths::wear(out, &self.spurs), 0.0)
                    });
                    for i in 0..2 {
                        indices.extend([inner[i], inner[i + 1], outer[i]]);
                        indices.extend([inner[i + 1], outer[i + 1], outer[i]]);
                    }
                }
            }
        }
        land_mesh(positions, colors, indices)
    }

    /// Full's bare earth: one fine sheet that fades into the meadow along `swept`'s outline.
    fn earthen(&self) -> Mesh {
        const STEP: f32 = 0.2;
        const LOW: Vec2 = Vec2::new(-31.0, -30.0);
        const SIDE: (usize, usize) = (196, 301);
        let at = |x: usize, z: usize| LOW + Vec2::new(x as f32, z as f32) * STEP;
        let bare: Vec<f32> = (0..SIDE.0 * SIDE.1)
            .map(|i| self.swept(at(i % SIDE.0, i / SIDE.0)))
            .collect();
        let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
        let mut laid = HashMap::new();
        for z in 0..SIDE.1 - 1 {
            for x in 0..SIDE.0 - 1 {
                let corners = [(x, z), (x, z + 1), (x + 1, z), (x + 1, z + 1)];
                if corners.iter().all(|&(x, z)| bare[z * SIDE.0 + x] <= 0.0) {
                    continue;
                }
                let [a, b, c, d] = corners.map(|(x, z)| {
                    *laid.entry((x, z)).or_insert_with(|| {
                        let (at, worn) = (at(x, z), bare[z * SIDE.0 + x]);
                        positions.push([at.x, height(at.x, at.y) + 0.004 + 0.003 * worn, at.y]);
                        let worn = worn.max(paths::wear(at, &self.spurs));
                        colors.push(earth(at.x, at.y, worn, 0.0));
                        positions.len() as u32 - 1
                    })
                });
                indices.extend([a, b, c, c, b, d]);
            }
        }
        land_mesh(positions, colors, indices)
    }
}

/// The water standing in dug hexes. Each is drawn wide, and the banks hide the rest.
pub(super) fn water(sculpt: &sculpt::Sculpt) -> Option<Mesh> {
    const SURFACE: f32 = -0.22;
    const RINGS: [f32; 6] = [0.0, 0.24, 0.42, 0.56, 0.68, 0.8];
    const SPOKES: u32 = 24;
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    // Foam where it barely covers the sand, turquoise in the shallows, then deep blue.
    let shade = |at: Vec2| {
        let depth = SURFACE - height(at.x, at.y);
        let lap = (mottle(at.x * 5.0, at.y * 5.0) - 0.5) * 0.04;
        let [foam, shallow, deep] = [
            Color::srgb(0.82, 0.90, 0.86),
            Color::srgb(0.30, 0.60, 0.58),
            Color::srgb(0.11, 0.33, 0.45),
        ]
        .map(|color| Vec4::from_array(color.to_linear().to_f32_array()));
        let water = shallow.lerp(deep, ((depth - 0.1) / 0.35).clamp(0.0, 1.0));
        foam.lerp(water, ((depth + lap - 0.02) / 0.09).clamp(0.0, 1.0))
            .to_array()
    };
    for (cell, level) in sculpt.cells() {
        if level != sculpt::WATER {
            continue;
        }
        let centre = painted_middle(cell);
        let first = positions.len() as u32;
        for (ring, &out) in RINGS.iter().enumerate() {
            for spoke in 0..if ring == 0 { 1 } else { SPOKES } {
                let turn = spoke as f32 * std::f32::consts::TAU / SPOKES as f32;
                let at = centre + Vec2::from_angle(turn) * out * grid::WIDTH;
                positions.push([at.x, SURFACE, at.y]);
                colors.push(shade(at));
            }
        }
        let on = |ring: u32, spoke: u32| first + 1 + (ring - 1) * SPOKES + spoke % SPOKES;
        for spoke in 0..SPOKES {
            indices.extend([first, on(1, spoke + 1), on(1, spoke)]);
            for ring in 1..RINGS.len() as u32 - 1 {
                indices.extend([on(ring, spoke), on(ring, spoke + 1), on(ring + 1, spoke)]);
                indices.extend([
                    on(ring, spoke + 1),
                    on(ring + 1, spoke + 1),
                    on(ring + 1, spoke),
                ]);
            }
        }
    }
    (!positions.is_empty()).then(|| land_mesh(positions, colors, indices))
}

/// The middle of a painted hex, which is numbered as the farm numbers them.
fn painted_middle(cell: IVec2) -> Vec2 {
    FARM_ORIGIN + grid::center(cell)
}

/// The colour under a surface's loose pieces.
fn base(tile: Tile, at: Vec2, tone: f32) -> [f32; 4] {
    match tile {
        Tile::Grass => earth(at.x, at.y, 0.0, 0.0),
        Tile::Meadow => tint(earth(at.x, at.y, 0.0, 0.0), [1.15, 1.08, 0.9]),
        Tile::Clover => tint(earth(at.x, at.y, 0.0, 0.0), [0.72, 0.92, 0.85]),
        Tile::LongGrass => tint(earth(at.x, at.y, 0.0, 0.0), [1.05, 0.9, 0.7]),
        Tile::Sand => [
            0.56 + tone * 0.05,
            0.42 + tone * 0.04,
            0.22 + tone * 0.02,
            1.0,
        ],
        // Earth between the cobbles, mortar between bricks, shadow between boards.
        Tile::Cobble => [0.11, 0.09, 0.06, 1.0],
        Tile::Brick => [0.34, 0.27, 0.19, 1.0],
        Tile::Planks => [0.045, 0.025, 0.012, 1.0],
        Tile::Dirt => earth(at.x, at.y, 1.0, tone),
        // Mortar under the flags.
        Tile::Stone => [0.30, 0.27, 0.22, 1.0],
        Tile::Gravel => [0.46 + tone * 0.04, 0.41 + tone * 0.04, 0.33, 1.0],
        // Grout under the laid tiles.
        Tile::Terracotta => [0.11, 0.035, 0.022, 1.0],
        Tile::Victorian => [0.12, 0.08, 0.065, 1.0],
        Tile::EdgedBrick | Tile::Herringbone => [0.34, 0.27, 0.19, 1.0],
        Tile::Marble => [0.40, 0.38, 0.34, 1.0],
        Tile::LogRounds => earth(at.x, at.y, 1.0, tone),
        Tile::SteppingStones => earth(at.x, at.y, 0.0, 0.0),
        Tile::Sleepers => [0.38, 0.33, 0.26, 1.0],
        Tile::Decking => [0.045, 0.025, 0.012, 1.0],
        Tile::CrazyPaving => [0.32, 0.21, 0.13, 1.0],
        Tile::Slate => [0.035, 0.040, 0.048, 1.0],
    }
}

/// Which of two surfaces spills over the other where they meet.
fn rank(tile: Tile) -> u8 {
    match tile {
        Tile::Grass | Tile::Meadow | Tile::Clover | Tile::LongGrass => 0,
        Tile::Sand => 1,
        Tile::Dirt => 2,
        Tile::Gravel => 3,
        Tile::Cobble => 4,
        Tile::Stone => 5,
        Tile::Brick => 6,
        Tile::Planks => 7,
        Tile::Terracotta => 8,
        Tile::Victorian => 9,
        Tile::EdgedBrick => 10,
        Tile::Herringbone => 11,
        Tile::Marble => 12,
        Tile::LogRounds => 13,
        Tile::SteppingStones => 14,
        Tile::Sleepers => 15,
        Tile::Decking => 16,
        Tile::CrazyPaving => 17,
        Tile::Slate => 18,
    }
}

/// The kerb along the sides of a laid road.
fn kerb(tile: Tile) -> Option<[f32; 4]> {
    match tile {
        Tile::Cobble | Tile::Stone => Some([0.19, 0.17, 0.13, 1.0]),
        Tile::Brick => Some([0.20, 0.07, 0.04, 1.0]),
        Tile::Planks => Some([0.09, 0.048, 0.022, 1.0]),
        _ => None,
    }
}

const BLACK: [f32; 4] = [0.018, 0.018, 0.022, 1.0];
const CREAM: [f32; 4] = [0.72, 0.56, 0.27, 1.0];
const SLATE: [f32; 4] = [0.050, 0.060, 0.082, 1.0];
const RED: [f32; 4] = [0.30, 0.055, 0.028, 1.0];
const BRICK: [f32; 4] = [0.36, 0.11, 0.06, 1.0];
const GRANITE: [f32; 4] = [0.33, 0.32, 0.29, 1.0];
const PALE: [f32; 4] = [0.46, 0.43, 0.36, 1.0];
const BRASS: [f32; 4] = [0.46, 0.29, 0.07, 1.0];
const WOOD: [f32; 4] = [0.25, 0.13, 0.055, 1.0];
const TIMBER: [f32; 4] = [0.11, 0.058, 0.03, 1.0];

/// The patterned border just inside a surface's edge: its width and the colour under it.
fn trim(tile: Tile) -> Option<(f32, [f32; 4])> {
    match tile {
        Tile::Terracotta => Some((0.17, BLACK)),
        Tile::Victorian => Some((0.14, SLATE)),
        Tile::EdgedBrick => Some((0.14, [0.22, 0.19, 0.14, 1.0])),
        Tile::Herringbone => Some((0.13, [0.20, 0.13, 0.09, 1.0])),
        Tile::Marble => Some((0.12, [0.035, 0.095, 0.072, 1.0])),
        Tile::Decking => Some((0.12, [0.07, 0.035, 0.016, 1.0])),
        Tile::Slate => Some((0.13, [0.14, 0.12, 0.09, 1.0])),
        _ => None,
    }
}

fn shaded(color: [f32; 4], by: f32) -> [f32; 4] {
    tint(color, [by; 3])
}

/// A flat convex piece, wound to face up however its points run.
fn flat(
    points: &[Vec2],
    lift: f32,
    color: [f32; 4],
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    let corners: Vec<u32> = points.iter().map(|&at| vertex(at, lift, color)).collect();
    // Each triangle is wound on its own: a piece trimmed at a road's end may fold.
    for i in 1..points.len().saturating_sub(1) {
        if (points[i] - points[0]).perp_dot(points[i + 1] - points[0]) >= 0.0 {
            indices.extend([corners[0], corners[i + 1], corners[i]]);
        } else {
            indices.extend([corners[0], corners[i], corners[i + 1]]);
        }
    }
}

/// One run of border, from `ends[0]` to `ends[1]` and reaching `inward` from that edge.
/// The pattern is fitted to the run in whole repeats, so runs join up.
fn border(
    tile: Tile,
    length: f32,
    at: &dyn Fn(f32, f32) -> Vec2,
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    let Some((width, ground)) = trim(tile) else {
        return;
    };
    // `at` is a point `share` of the way along the run and `deep` in from its edge.
    let seed = at(0.0, 0.0);
    let strip = |from: f32, to: f32, near: f32, far: f32| {
        [at(from, near), at(to, near), at(to, far), at(from, far)]
    };
    // In short lengths, so that a bent run stays bent.
    let spans = (length / 0.1).ceil().max(1.0) as u32;
    let band = |near, far, lift, color, vertex: &mut _, indices: &mut _| {
        for i in 0..spans {
            let [from, to] = [i, i + 1].map(|i| i as f32 / spans as f32);
            flat(&strip(from, to, near, far), lift, color, vertex, indices);
        }
    };
    band(0.0, width, 0.047, ground, vertex, indices);
    let repeat = |every: f32, piece: &mut dyn FnMut(f32, f32, u32)| {
        let count = (length / every).round().max(1.0) as u32;
        let step = 1.0 / count as f32;
        for i in 0..count {
            piece(i as f32 * step, step, i);
        }
    };
    let gap = 0.006 / length.max(0.05);
    match tile {
        Tile::Terracotta => repeat(0.11, &mut |from, step, _| {
            let middle = from + step / 2.0;
            let points = [
                at(from, 0.085),
                at(middle, 0.03),
                at(from + step, 0.085),
                at(middle, 0.14),
            ];
            flat(&points, 0.0485, CREAM, vertex, indices);
        }),
        Tile::Victorian => band(0.095, 0.118, 0.0485, CREAM, vertex, indices),
        Tile::Marble => band(0.092, 0.107, 0.0485, BRASS, vertex, indices),
        // Long beams framing the boards.
        Tile::Decking => repeat(0.5, &mut |from, step, _| {
            let points = strip(from + gap, from + step - gap, 0.012, width - 0.012);
            flat(&points, 0.0485, [0.20, 0.10, 0.042, 1.0], vertex, indices);
        }),
        // Dressed stone blocks.
        Tile::Slate => repeat(0.24, &mut |from, step, i| {
            let shade = 0.9 + mottle(seed.x * 9.0 + i as f32, seed.y * 9.0) * 0.2;
            let points = strip(from + gap, from + step - gap, 0.008, width - 0.012);
            flat(&points, 0.0485, shaded(PALE, shade), vertex, indices);
        }),
        // Granite setts laid end to end.
        Tile::EdgedBrick => repeat(0.17, &mut |from, step, i| {
            let shade = 0.86 + mottle(seed.x * 9.0 + i as f32, seed.y * 9.0) * 0.3;
            let points = strip(from + gap, from + step - gap, 0.008, width - 0.014);
            flat(&points, 0.0485, shaded(GRANITE, shade), vertex, indices);
        }),
        // A soldier course: bricks standing side by side.
        Tile::Herringbone => repeat(0.085, &mut |from, step, i| {
            let shade = 0.55 + mottle(seed.x * 9.0, seed.y * 9.0 + i as f32) * 0.25;
            let points = strip(from + gap, from + step - gap, 0.006, width - 0.01);
            flat(&points, 0.0485, shaded(BRICK, shade), vertex, indices);
        }),
        _ => {}
    }
}

/// Whether a surface's boards or courses turn with the road they are on.
fn follows(tile: Tile) -> bool {
    matches!(tile, Tile::EdgedBrick | Tile::Sleepers | Tile::Decking)
}

/// What roads lay along their own line: borders, and courses that follow the bend.
fn dress_roads(
    painted: &Painted,
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    for order in 0..painted.roads().len() {
        if follows(painted.roads()[order].tile) {
            courses(painted, order, vertex, indices);
        }
        frame(painted, order, vertex, indices);
    }
}

fn courses(
    painted: &Painted,
    order: usize,
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    let roads = painted.roads();
    let road = roads[order];
    let tile = road.tile;
    let width = trim(tile).map_or(0.06, |(width, _)| width);
    let field = road::HALF - width;
    // Courses run on into a turn, and stop short of the border at a flat end.
    let [low, high] = [0, 1].map(|end| {
        if painted.joined(order, end) {
            -field
        } else {
            width
        }
    });
    // Courses across, the step along, each piece's length and half its width, and colour.
    let (lanes, step, long, half, color) = match tile {
        Tile::Decking => (1, 0.13, 0.118, field - 0.006, WOOD),
        Tile::Sleepers => (1, 0.30, 0.17, field - 0.03, TIMBER),
        _ => (6, 0.22, 0.208, field / 6.0 - 0.006, BRICK),
    };
    let length = road.length().max(0.01);
    let lift = 0.043 + (order % 16) as f32 * 0.0001;
    for lane in 0..lanes {
        let across = -field + (lane as f32 + 0.5) * field * 2.0 / lanes as f32;
        let mut from = low - if lane % 2 == 0 { 0.0 } else { step / 2.0 };
        let mut index = 0;
        while from < length - high {
            let corner = |along: f32, side: f32| {
                let share = along.clamp(low, (length - high).max(low)) / length;
                let way = (road.along(share + 0.002) - road.along(share - 0.002))
                    .normalize_or(Vec2::X)
                    .perp();
                let at = road.along(share) + way * (across + side);
                let middle = road.nearest(at);
                middle + (at - middle).clamp_length_max(field)
            };
            let points = [
                corner(from, -half),
                corner(from + long, -half),
                corner(from + long, half),
                corner(from, half),
            ];
            let middle = points.iter().sum::<Vec2>() / 4.0;
            // A later road lays its own over the crossing.
            let covered = roads[order + 1..].iter().any(|later| {
                let reach = if later.tile == tile {
                    field
                } else {
                    road::HALF
                };
                later.nearest(middle).distance(middle) < reach
            });
            if !covered {
                let shade = 0.8 + mottle(lane as f32 * 3.1, index as f32 * 1.7) * 0.45;
                flat(&points, lift, shaded(color, shade), vertex, indices);
            }
            from += step;
            index += 1;
        }
    }
}

/// The border round the whole outline of a road, mitred where it meets another, so that
/// a turn or a junction at any angle reads as one path.
fn frame(
    painted: &Painted,
    order: usize,
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    let roads = painted.roads();
    let road = roads[order];
    let tile = road.tile;
    let Some((width, _)) = trim(tile) else {
        return;
    };
    let length = road.length().max(0.01);
    // Round the turn where another road meets this one, straight across where none does.
    let round = [0, 1].map(|end| painted.joined(order, end));
    let [near, far] = round.map(|round| {
        if round {
            std::f32::consts::PI * road::HALF
        } else {
            2.0 * road::HALF
        }
    });
    let around = 2.0 * length + near + far;
    let normal = |share: f32| {
        (road.along(share + 0.002) - road.along(share - 0.002))
            .normalize_or(Vec2::X)
            .perp()
    };
    let cap = |end: usize, side: Vec2, share: f32, deep: f32| {
        let out = road::HALF - deep;
        let middle = road.along(end as f32);
        if round[end] {
            middle + Vec2::from_angle(-share * std::f32::consts::PI).rotate(side) * out
        } else {
            middle + side * out * (1.0 - 2.0 * share) + side.perp() * deep
        }
    };
    // Up one side, across the far end, back down the other and across the near end.
    let edge = |u: f32, deep: f32| {
        let u = u.rem_euclid(around);
        let out = road::HALF - deep;
        if u < length {
            road.along(u / length) + normal(u / length) * out
        } else if u < length + far {
            cap(1, normal(1.0), (u - length) / far, deep)
        } else if u < 2.0 * length + far {
            let share = 1.0 - (u - length - far) / length;
            road.along(share) - normal(share) * out
        } else {
            cap(0, -normal(0.0), (u - 2.0 * length - far) / near, deep)
        }
    };
    let open = |u: f32, deep: f32| {
        let at = edge(u, deep);
        let inner = road::HALF - deep;
        let hidden = roads.iter().enumerate().any(|(other, way)| {
            if painted.past_end(other, at).is_some() {
                return false;
            }
            let far = way.nearest(at).distance(at);
            // Where two share an edge, the earlier one keeps it.
            (other > order && far < inner - 0.005)
                || (other < order && way.tile == tile && far <= inner + 0.005)
        });
        !hidden && painted.surface(edge(u, -0.03)) != Some(tile)
    };
    // Where the border stops near `from`, at one depth; `out` leads away from the run.
    let stop = |from: f32, out: f32, deep: f32| {
        let was = open(from, deep);
        let way = if was { out } else { -out };
        let mut near = from;
        for _ in 0..40 {
            let next = near + way * 0.02;
            if open(next, deep) != was {
                let (mut shown, mut gone) = if was { (near, next) } else { (next, near) };
                for _ in 0..8 {
                    let middle = (shown + gone) / 2.0;
                    if open(middle, deep) {
                        shown = middle;
                    } else {
                        gone = middle;
                    }
                }
                return shown;
            }
            near = next;
        }
        from
    };
    let count = (around / 0.03).ceil() as usize;
    let step = around / count as f32;
    let shown: Vec<bool> = (0..count)
        .map(|i| open(i as f32 * step, width / 2.0))
        .collect();
    let mut lay = |from: f32, to: f32, ends: [[f32; 2]; 2]| {
        border(
            tile,
            to - from,
            &|share, deep| {
                let [a, b] = ends.map(|end| end[0] + (end[1] - end[0]) * (deep / width));
                edge(a + (b - a) * share, deep)
            },
            vertex,
            indices,
        );
    };
    let Some(start) = shown.iter().position(|shown| !shown) else {
        lay(0.0, around, [[0.0; 2], [around; 2]]);
        return;
    };
    let mut first = None;
    for i in start..=start + count {
        let here = shown[i % count] && i < start + count;
        match (first, here) {
            (None, true) => first = Some(i),
            (Some(from), false) => {
                first = None;
                let (from, to) = (from as f32 * step, (i - 1) as f32 * step);
                let ends = [(from, -1.0), (to, 1.0)]
                    .map(|(at, out)| [0.0, width].map(|deep| stop(at, out, deep)));
                if to > from {
                    lay(from, to, ends);
                }
            }
            _ => {}
        }
    }
}

/// The painted hexes and the roads over them, laid just above the worn ground. Their
/// loose pieces are set out across the whole map, so no hex or road end shows in them.
pub(super) fn painted(painted: &Painted, spurs: &[[(f32, f32); 2]]) -> Mesh {
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    let mut vertex = |at: Vec2, lift: f32, color: [f32; 4]| {
        positions.push([at.x, height(at.x, at.y) + lift, at.y]);
        colors.push(color);
        positions.len() as u32 - 1
    };
    let worn = |at: Vec2| earth(at.x, at.y, paths::wear(at, spurs), 0.0);
    let shapes = shapes(painted);
    for shape in shapes.values().flatten() {
        let tile = shape.tile;
        let lift = 0.03 + f32::from(rank(tile)) * 0.00015;
        // One tone for every hex of a surface, so none stands out as a hexagon.
        let corners: Vec<u32> = shape
            .points
            .iter()
            .map(|&at| vertex(at, lift, base(tile, at, 0.0)))
            .collect();
        for i in 1..corners.len() - 1 {
            indices.extend([corners[0], corners[i + 1], corners[i]]);
        }
    }
    outline(painted, &shapes, &worn, &mut vertex, &mut indices);
    for (order, road) in painted.roads().iter().enumerate() {
        let tile = road.tile;
        let lift = 0.033 + order as f32 * 0.00008;
        let points = road.points();
        let kerbed = kerb(tile);
        let edge = road::HALF + if kerbed.is_some() { 0.07 } else { 0.0 };
        // A strip out from the middle line on both sides, rounded off where another road
        // meets it and square where none does.
        let mut band = |from: f32, to: f32, high: [f32; 2], color: [Option<[f32; 4]>; 2]| {
            let mut quad = |corners: [Vec2; 4]| {
                let [a, b, c, d] = std::array::from_fn(|i| {
                    let (at, far) = (corners[i], i / 2);
                    let color = color[far].unwrap_or_else(|| {
                        if far == 1 && from >= edge {
                            worn(at)
                        } else {
                            base(tile, at, 0.0)
                        }
                    });
                    vertex(at, high[far], color)
                });
                // Wound to face up whichever side of the line it is on.
                if (corners[3] - corners[0]).perp_dot(corners[2] - corners[0]) < 0.0 {
                    indices.extend([a, b, c, b, d, c]);
                } else {
                    indices.extend([a, c, b, b, c, d]);
                }
            };
            for pair in points.windows(2) {
                let normal = (pair[1] - pair[0]).normalize_or_zero().perp();
                for side in [normal, -normal] {
                    quad([
                        pair[0] + side * from,
                        pair[1] + side * from,
                        pair[0] + side * to,
                        pair[1] + side * to,
                    ]);
                }
            }
            let ends = [points[0], points[points.len() - 1]];
            for (i, (end, out)) in ends.into_iter().zip(road.outward()).enumerate() {
                if !painted.joined(order, i) {
                    if from >= road::HALF {
                        let [near, far] = [from, to].map(|deep| end + out * (deep - road::HALF));
                        let side = out.perp();
                        quad([
                            near - side * from,
                            near + side * from,
                            far - side * to,
                            far + side * to,
                        ]);
                        for side in [side, -side] {
                            quad([
                                end + side * from,
                                near + side * from,
                                end + side * to,
                                far + side * to,
                            ]);
                        }
                    }
                    continue;
                }
                for step in 0..24 {
                    let [a, b] = [step, step + 1]
                        .map(|step| Vec2::from_angle(step as f32 * std::f32::consts::TAU / 24.0));
                    quad([end + a * from, end + b * from, end + a * to, end + b * to]);
                }
            }
        };
        band(0.0, road::HALF, [lift; 2], [None; 2]);
        if let Some(color) = kerbed {
            band(road::HALF, edge, [0.0322; 2], [Some(color); 2]);
        }
        let near = kerbed.or(trim(tile).map(|(_, color)| color));
        band(edge, edge + RIM, [0.022, 0.015], [near, None]);
    }
    pieces(painted, &shapes, &mut vertex, &mut indices);
    dress_roads(painted, &mut vertex, &mut indices);
    super::crossing::draw(&mut positions, &mut colors, &mut indices);
    land_mesh(positions, colors, indices)
}

/// The town's own laid roads, less whatever has been `painted` over them since.
pub(super) fn town_roads(painted: &Painted, spurs: &[[(f32, f32); 2]]) -> Mesh {
    let mut mesh = self::painted(super::town::laid(), spurs);
    if painted.is_empty() {
        return mesh;
    }
    let (Some(positions), Some(indices)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(bevy::mesh::VertexAttributeValues::as_float3),
        mesh.indices(),
    ) else {
        return mesh;
    };
    let corners: Vec<u32> = indices.iter().map(|i| i as u32).collect();
    let bare = corners
        .chunks_exact(3)
        .filter(|face| {
            let middle = face
                .iter()
                .map(|&i| Vec3::from(positions[i as usize]).xz())
                .sum::<Vec2>()
                / 3.0;
            painted.at(middle).is_none()
        })
        .flatten()
        .copied()
        .collect();
    mesh.insert_indices(bevy::mesh::Indices::U32(bare));
    mesh
}

/// Part of a brushed surface: the middle of a cell, or one of its corners.
struct Shape {
    tile: Tile,
    points: Vec<Vec2>,
    /// What lies across each side, from the point of the same number to the next.
    beyond: Vec<Option<Tile>>,
}

/// The brushed surfaces cut into convex parts, filed by the cell each is in.
fn shapes(painted: &Painted) -> BTreeMap<(i32, i32), Vec<Shape>> {
    let near: BTreeSet<(i32, i32)> = painted
        .tiles()
        .flat_map(|(cell, _)| std::iter::once(cell).chain(grid::around(cell)))
        .map(|cell| (cell.x, cell.y))
        .collect();
    near.into_iter()
        .map(|key| {
            let cell = IVec2::from(key);
            let centre = painted_middle(cell);
            // A point on `side`, `along` quarters of the cell toward the next side.
            let edge = |side: usize, along: f32| {
                centre
                    + (grid::SIDES[side % 4] / 2.0 + grid::SIDES[(side + 1) % 4] * along / 4.0)
                        * grid::SIZE
            };
            let own = painted.on(cell);
            let corners: [_; 4] = std::array::from_fn(|i| painted.corner(cell, i));
            let mut shapes = Vec::new();
            if let Some(tile) = own {
                shapes.push(Shape {
                    tile,
                    points: (0..4)
                        .flat_map(|i| [edge(i, 1.0), edge(i + 1, -1.0)])
                        .collect(),
                    beyond: (0..4)
                        .flat_map(|i| [corners[i], painted.on(grid::beside(cell, i + 1))])
                        .collect(),
                });
            }
            for (i, &here) in corners.iter().enumerate() {
                let Some(tile) = here else {
                    continue;
                };
                // The same corner as the cells on its two sides see it.
                let next = painted.corner(grid::beside(cell, i), (i + 1) % 4);
                let last = painted.corner(grid::beside(cell, i + 1), (i + 3) % 4);
                shapes.push(Shape {
                    tile,
                    points: vec![edge(i, 1.0), edge(i, 2.0), edge(i + 1, -1.0)],
                    beyond: vec![next, last, own],
                });
            }
            (key, shapes)
        })
        .collect()
}

/// The kerb and soft rim around each brushed surface, mitred so that no gap opens.
fn outline(
    painted: &Painted,
    shapes: &BTreeMap<(i32, i32), Vec<Shape>>,
    worn: &impl Fn(Vec2) -> [f32; 4],
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    let level = |tile: Option<Tile>| tile.map_or(-1, |tile| i16::from(rank(tile)));
    let mut edges = Vec::new();
    for shape in shapes.values().flatten() {
        let inside = shape.points.iter().sum::<Vec2>() / shape.points.len() as f32;
        for (i, &other) in shape.beyond.iter().enumerate() {
            // The higher of two surfaces draws the edge between them.
            if other == Some(shape.tile) || level(other) > level(Some(shape.tile)) {
                continue;
            }
            let ends = [shape.points[i], shape.points[(i + 1) % shape.points.len()]];
            let middle = (ends[0] + ends[1]) / 2.0;
            // A road laid over the edge has its own.
            if painted.road_at(middle).is_some() {
                continue;
            }
            let mut normal = (ends[1] - ends[0]).normalize_or_zero().perp();
            if normal.dot(middle - inside) < 0.0 {
                normal = -normal;
            }
            edges.push((shape.tile, other, ends, normal));
        }
    }
    let key = |tile: Tile, at: Vec2| (rank(tile), (at * 200.0).round().as_ivec2().to_array());
    let mut turns: HashMap<_, Vec2> = HashMap::new();
    for &(tile, _, ends, normal) in &edges {
        for end in ends {
            *turns.entry(key(tile, end)).or_default() += normal;
        }
    }
    for (tile, other, ends, normal) in edges {
        let out = ends.map(|end| {
            let way = turns[&key(tile, end)].normalize_or(normal);
            way / way.dot(normal).max(0.5)
        });
        let kerbed = kerb(tile);
        let width = if kerbed.is_some() { 0.07 } else { 0.0 };
        let mut strip = |from: f32, to: f32, lift: [f32; 2], color: [Option<[f32; 4]>; 2]| {
            let points = [
                ends[0] + out[0] * from,
                ends[1] + out[1] * from,
                ends[0] + out[0] * to,
                ends[1] + out[1] * to,
            ];
            let [a, b, c, d] = std::array::from_fn(|i| {
                let at = points[i];
                let shade = color[i / 2].unwrap_or_else(|| match other {
                    Some(other) => base(other, at, 0.0),
                    None => worn(at),
                });
                vertex(at, lift[i / 2], shade)
            });
            // Wound to face up whichever way the edge runs.
            if (points[1] - points[0]).perp_dot(points[2] - points[0]) < 0.0 {
                indices.extend([a, b, c, b, d, c]);
            } else {
                indices.extend([a, c, b, b, c, d]);
            }
        };
        let lift = 0.03 + f32::from(rank(tile)) * 0.00015;
        if let Some(color) = kerbed {
            // Over the stones of whatever lies beside it.
            strip(0.0, width, [0.049; 2], [Some(color); 2]);
        }
        let low = if other.is_some() {
            lift - 0.0001
        } else {
            0.016
        };
        let near = kerbed
            .or(trim(tile).map(|(_, color)| color))
            .or(Some(base(tile, ends[0], 0.0)));
        strip(width, width + RIM, [lift, low], [near, None]);
        border(
            tile,
            ends[0].distance(ends[1]),
            &|share, deep| ends[0].lerp(ends[1], share) - out[0].lerp(out[1], share) * deep,
            vertex,
            indices,
        );
    }
}

/// What is left of the convex `subject` inside the convex `window`.
fn clip(subject: &[Vec2], window: &[Vec2]) -> Vec<Vec2> {
    let inside = window.iter().sum::<Vec2>() / window.len() as f32;
    let mut kept = subject.to_vec();
    for i in 0..window.len() {
        let (a, b) = (window[i], window[(i + 1) % window.len()]);
        let mut normal = (b - a).perp();
        if normal.dot(inside - a) < 0.0 {
            normal = -normal;
        }
        let from = std::mem::take(&mut kept);
        for (j, &point) in from.iter().enumerate() {
            let next = from[(j + 1) % from.len()];
            let [here, there] = [point, next].map(|at| normal.dot(at - a));
            if here >= 0.0 {
                kept.push(point);
            }
            if (here >= 0.0) != (there >= 0.0) {
                kept.push(point.lerp(next, here / (here - there)));
            }
        }
    }
    kept
}

/// Stones, pebbles, bricks and boards, on one layout per surface across the map.
fn pieces(
    painted: &Painted,
    shapes: &BTreeMap<(i32, i32), Vec<Shape>>,
    vertex: &mut impl FnMut(Vec2, f32, [f32; 4]) -> u32,
    indices: &mut Vec<u32>,
) {
    // Each surface's spacing, piece size and how far a piece may stray.
    let layout = |tile: Tile| match tile {
        Tile::Cobble => Some((Vec2::new(0.2, 0.175), 0.1, 0.045)),
        Tile::Stone => Some((Vec2::new(0.33, 0.29), 0.16, 0.025)),
        Tile::Gravel => Some((Vec2::new(0.2, 0.175), 0.045, 0.14)),
        Tile::Sand => Some((Vec2::new(0.4, 0.35), 0.022, 0.3)),
        Tile::Brick => Some((Vec2::new(0.22, 0.11), 0.0, 0.0)),
        Tile::Planks => Some((Vec2::new(0.46, 0.15), 0.0, 0.0)),
        // Diamonds sit in rows half a tile apart.
        Tile::Terracotta => Some((Vec2::new(0.26, 0.13), 0.0, 0.0)),
        Tile::Victorian => Some((Vec2::new(0.24, 0.12), 0.0, 0.0)),
        Tile::EdgedBrick => Some((Vec2::new(0.22, 0.11), 0.0, 0.0)),
        Tile::Herringbone => Some((Vec2::splat(0.085), 0.0, 0.0)),
        Tile::Marble => Some((Vec2::splat(0.34), 0.0, 0.0)),
        Tile::LogRounds => Some((Vec2::new(0.25, 0.22), 0.0, 0.02)),
        Tile::SteppingStones => Some((Vec2::new(0.44, 0.38), 0.0, 0.04)),
        Tile::Sleepers => Some((Vec2::new(0.6, 0.3), 0.0, 0.0)),
        Tile::Decking => Some((Vec2::new(0.46, 0.14), 0.0, 0.0)),
        Tile::CrazyPaving => Some((Vec2::new(0.36, 0.32), 0.0, 0.0)),
        Tile::Slate => Some((Vec2::new(0.42, 0.28), 0.0, 0.0)),
        _ => None,
    };
    let areas = painted
        .tiles()
        .map(|(cell, tile)| (tile, painted_middle(cell), grid::WIDTH))
        .chain(painted.roads().iter().flat_map(|road| {
            road.points()
                .into_iter()
                .step_by(3)
                .chain([road.along(1.0)])
                .map(|at| (road.tile, at, road::HALF + 0.1))
        }));
    let mut laid = HashSet::new();
    for (tile, centre, reach) in areas {
        let Some((size, radius, stray)) = layout(tile) else {
            continue;
        };
        let low = ((centre - reach) / size).floor().as_ivec2();
        let high = ((centre + reach) / size).ceil().as_ivec2();
        for row in low.y - 1..=high.y {
            let stagger = if matches!(tile, Tile::Herringbone | Tile::Marble) {
                0.0
            } else {
                row.rem_euclid(2) as f32 * 0.5
            };
            for column in low.x - 1..=high.x {
                if laid.contains(&(rank(tile), column, row)) {
                    continue;
                }
                let grid = Vec2::new(column as f32 + stagger, row as f32) * size;
                let random = |salt: f32| mottle(grid.x * 17.0 + salt, grid.y * 13.0);
                let at = grid + (Vec2::new(random(1.3), random(7.9)) - 0.5) * stray * 2.0;
                laid.insert((rank(tile), column, row));
                let over = painted.road_at(at);
                let road = over.map(|index| painted.roads()[index]);
                // Courses that turn with a road are laid along it instead.
                if road.is_some_and(|road| road.tile != tile || follows(tile)) {
                    continue;
                }
                // The pieces' outlines and colours.
                let (lift, parts) = if let Some(parts) =
                    slab(tile, at, size, column, row, random(0.0))
                {
                    (0.043, parts)
                } else if matches!(tile, Tile::Cobble | Tile::Stone | Tile::Gravel | Tile::Sand) {
                    let light = 0.50 + random(2.0) * 0.14;
                    let color = match tile {
                        Tile::Cobble => [light * 0.55, light * 0.52, light * 0.45, 1.0],
                        _ => [light, light * 0.95, light * 0.84, 1.0],
                    };
                    let ring: [Vec2; 6] = std::array::from_fn(|corner| {
                        let turn = corner as f32 * std::f32::consts::TAU / 6.0 + random(3.0);
                        let reach = radius * (0.82 + random(4.0 + corner as f32) * 0.3);
                        at + Vec2::from_angle(turn) * reach
                    });
                    (0.044, vec![(ring.to_vec(), color)])
                } else {
                    continue;
                };
                let parts = if crate::quality::low() {
                    parts
                } else {
                    worked(tile, parts, random(9.0))
                };
                for (layer, (mut piece, color)) in parts.into_iter().enumerate() {
                    let lift = lift + layer as f32 * 0.0007;
                    let mut lay = |points: &[Vec2]| {
                        let corners: Vec<u32> =
                            points.iter().map(|&at| vertex(at, lift, color)).collect();
                        for i in 1..corners.len().saturating_sub(1) {
                            // Trimming to a bend can fold a sliver over.
                            let [out, along] = [i, i + 1].map(|i| points[i] - points[0]);
                            if out.perp_dot(along) > 0.0 {
                                indices.extend([corners[0], corners[i + 1], corners[i]]);
                            }
                        }
                    };
                    // Keep flags whole along open verges, with smaller stones beyond.
                    // Other paving still cuts them at the shared boundary.
                    if tile == Tile::CrazyPaving
                        && piece.len() >= 3
                        && piece
                            .iter()
                            .all(|&p| painted.at(p).is_none_or(|t| t == tile || t.is_turf()))
                    {
                        let centre = piece.iter().sum::<Vec2>() / piece.len() as f32;
                        if painted.at(centre) == Some(tile) {
                            lay(&piece);
                        } else if random(4.1) < 0.55
                            && piece.iter().any(|&p| painted.at(p) == Some(tile))
                        {
                            let scale = 0.30 + random(5.7) * 0.35;
                            for point in &mut piece {
                                *point = centre.lerp(*point, scale);
                            }
                            lay(&piece);
                        }
                        continue;
                    }
                    if let Some((index, road)) = over.zip(road) {
                        // The road's sides trim its pieces, but not where another joins it.
                        for point in &mut piece {
                            let inside =
                                painted.roads().iter().enumerate().any(|(i, way)| {
                                    way.tile == tile && painted.road_covers(i, *point)
                                });
                            if !inside {
                                if let Some((end, by)) = painted.past_end(index, *point) {
                                    *point -= road.outward()[end] * by;
                                }
                                let middle = road.nearest(*point);
                                *point = middle + (*point - middle).clamp_length_max(road::HALF);
                            }
                        }
                        lay(&piece);
                        continue;
                    }
                    // A brushed surface cuts them at its outline.
                    let cell = grid::cell_at(at - FARM_ORIGIN);
                    for near in std::iter::once(cell).chain(grid::around(cell)) {
                        for shape in shapes.get(&(near.x, near.y)).into_iter().flatten() {
                            if shape.tile == tile {
                                lay(&clip(&piece, &shape.points));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A piece's outline and colour.
type Part = (Vec<Vec2>, [f32; 4]);

/// The same pieces with softened corners, a worn edge in shade round each and light
/// along the far side. Boards also show their grain.
fn worked(tile: Tile, mut parts: Vec<Part>, roll: f32) -> Vec<Part> {
    // How far the corners are rounded, and how wide the edge is.
    let (soft, edge) = match tile {
        Tile::Cobble | Tile::Stone | Tile::SteppingStones => (0.05, 0.016),
        Tile::Gravel => (0.02, 0.008),
        Tile::CrazyPaving => (0.035, 0.012),
        Tile::Sand => return parts,
        _ => (0.012, 0.007),
    };
    if parts.is_empty() {
        return parts;
    }
    let (outline, color) = parts.remove(0);
    let outline = rounded(&outline, soft);
    let face = inset(&outline, edge);
    let away = Vec2::new(-0.3, -0.95) * edge * 0.45;
    let lit = face.iter().map(|&at| at + away).collect();
    let mut worked = vec![
        (outline.clone(), shaded(color, 0.6)),
        // Pale stone has little room to brighten.
        (lit, shaded(color, 1.28 - 0.22 * color[0].min(1.0))),
        (face, color),
    ];
    if matches!(tile, Tile::Planks | Tile::Decking | Tile::Sleepers) {
        let low = outline.iter().copied().reduce(Vec2::min).unwrap();
        let size = outline.iter().copied().reduce(Vec2::max).unwrap() - low;
        for (from, to, across) in [(0.06, 0.62, 0.3), (0.34, 0.94, 0.66)] {
            let across = across + (roll - 0.5) * 0.24;
            let streak = [(from, 0.0), (to, 0.02), (to, 0.05), (from, 0.06)]
                .map(|(x, y)| low + Vec2::new(x, across + y) * size);
            worked.push((streak.to_vec(), shaded(color, 0.78)));
        }
    }
    worked.extend(parts);
    worked
}

/// A convex outline with each corner cut back by up to `soft`.
fn rounded(points: &[Vec2], soft: f32) -> Vec<Vec2> {
    let count = points.len();
    (0..count)
        .flat_map(|i| {
            let at = points[i];
            [points[(i + count - 1) % count], points[(i + 1) % count]].map(|next| {
                let way = next - at;
                at + way.normalize_or_zero() * (way.length() * 0.3).min(soft)
            })
        })
        .collect()
}

/// A convex outline drawn in by `by` on every side.
fn inset(points: &[Vec2], by: f32) -> Vec<Vec2> {
    let count = points.len();
    let centre = points.iter().sum::<Vec2>() / count.max(1) as f32;
    (0..count)
        .map(|i| {
            let at = points[i];
            let [before, after] = [
                at - points[(i + count - 1) % count],
                points[(i + 1) % count] - at,
            ]
            .map(|side| {
                let inward = side.perp().normalize_or_zero();
                inward * (centre - at).dot(inward).signum()
            });
            at + (before + after) / (1.0 + before.dot(after)).max(0.5) * by
        })
        .collect()
}

/// A cut tile, brick or board, for the surfaces laid with them.
fn slab(tile: Tile, at: Vec2, size: Vec2, column: i32, row: i32, roll: f32) -> Option<Vec<Part>> {
    let tone = 0.82 + roll * 0.36;
    let rect = |low: Vec2, high: Vec2| {
        vec![
            low,
            Vec2::new(high.x, low.y),
            high,
            Vec2::new(low.x, high.y),
        ]
    };
    let centred = |half: Vec2| rect(at - half, at + half);
    let diamond = |half: f32| {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .map(|way| at + way * half)
            .to_vec()
    };
    // A rough round of `sides`, each corner up to `rough` of the radius short.
    let round = |radius: f32, sides: u32, rough: f32| -> Vec<Vec2> {
        (0..sides)
            .map(|i| {
                let turn = i as f32 / sides as f32 * std::f32::consts::TAU + roll * 9.0;
                let short = mottle(at.x * 31.0 + i as f32 * 5.3, at.y * 29.0) * rough;
                at + Vec2::from_angle(turn) * radius * (1.0 - short)
            })
            .collect()
    };
    let one = |points, color| Some(vec![(points, color)]);
    match tile {
        Tile::Brick | Tile::EdgedBrick => one(centred(size / 2.0 - 0.008), shaded(BRICK, tone)),
        Tile::Planks | Tile::Decking => one(centred(size / 2.0 - 0.008), shaded(WOOD, tone)),
        Tile::Sleepers => one(centred(Vec2::new(0.27, 0.085)), shaded(TIMBER, tone)),
        Tile::Terracotta => one(diamond(size.y - 0.008), shaded(RED, 0.9 + roll * 0.2)),
        Tile::Victorian => {
            let color = if row.rem_euclid(2) == 0 { RED } else { SLATE };
            one(diamond(size.y - 0.007), shaded(color, 0.88 + roll * 0.24))
        }
        Tile::Marble => {
            let pale = if (column + row).rem_euclid(2) == 0 {
                [0.74, 0.71, 0.66, 1.0]
            } else {
                [0.52, 0.53, 0.52, 1.0]
            };
            one(
                centred(size / 2.0 - 0.004),
                shaded(pale, 0.94 + roll * 0.12),
            )
        }
        Tile::Slate => one(centred(size / 2.0 - 0.006), shaded(SLATE, 0.8 + roll * 0.6)),
        // Sawn ends of timber: bark, pale wood and the heart.
        Tile::LogRounds => {
            let radius = 0.09 + roll * 0.035;
            Some(vec![
                (round(radius, 12, 0.08), shaded(TIMBER, tone)),
                (round(radius * 0.76, 12, 0.08), [0.42, 0.25, 0.11, 1.0]),
                (round(radius * 0.22, 8, 0.2), [0.24, 0.13, 0.055, 1.0]),
            ])
        }
        Tile::SteppingStones => one(round(0.19, 9, 0.28), shaded(PALE, 0.85 + roll * 0.3)),
        // Broken flags fitted together: each takes the ground nearest its own middle.
        Tile::CrazyPaving => {
            let site = |column: i32, row: i32| {
                let stagger = row.rem_euclid(2) as f32 * 0.5;
                let grid = Vec2::new(column as f32 + stagger, row as f32) * size;
                let off = Vec2::new(
                    mottle(grid.x * 23.0, grid.y * 19.0),
                    mottle(grid.x * 11.0 + 4.0, grid.y * 37.0),
                );
                grid + (off - 0.5) * size * 0.72
            };
            let here = site(column, row);
            let mut flag = centred(size * 1.5);
            for (across, along) in (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y))) {
                if (across, along) == (0, 0) {
                    continue;
                }
                // Keep this side of the line halfway to the neighbour.
                let way = site(column + across, row + along) - here;
                let (middle, side) = (here + way / 2.0, way.perp().normalize_or_zero() * 2.0);
                let back = -way.normalize_or_zero() * 2.0;
                flag = clip(
                    &flag,
                    &[
                        middle - side,
                        middle + side,
                        middle + side + back,
                        middle - side + back,
                    ],
                );
            }
            let middle = flag.iter().sum::<Vec2>() / flag.len().max(1) as f32;
            for point in &mut flag {
                *point += (middle - *point).clamp_length_max(0.009);
            }
            let stone = match mottle(here.x * 41.0, here.y) {
                hue if hue < 0.3 => [0.43, 0.42, 0.44, 1.0],
                hue if hue > 0.7 => [0.51, 0.42, 0.32, 1.0],
                _ => PALE,
            };
            one(flag, shaded(stone, 0.90 + roll * 0.20))
        }
        // Bricks twice as long as wide, turned about each other.
        Tile::Herringbone => {
            let long = match (column - row).rem_euclid(4) {
                0 => Vec2::new(2.0, 1.0),
                3 => Vec2::new(1.0, 2.0),
                _ => return None,
            };
            let low = at + 0.006;
            one(rect(low, at + long * size - 0.006), shaded(BRICK, tone))
        }
        _ => None,
    }
}

fn tint(color: [f32; 4], by: [f32; 3]) -> [f32; 4] {
    [
        color[0] * by[0],
        color[1] * by[1],
        color[2] * by[2],
        color[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flagstones_cross_the_open_verge_but_stop_at_dirt() {
        let laid: Painted = serde_json::from_str(
            r#"[[-1,0,"CrazyPaving"],[0,0,"CrazyPaving"],[1,0,"CrazyPaving"],
                [-1,1,"Dirt"],[0,1,"Dirt"],[1,1,"Dirt"]]"#,
        )
        .unwrap();
        let mesh = painted_mesh(&laid);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let mut overhang = false;
        // Shared vertices belong to both surfaces. Check inside each triangle.
        let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
        for &[a, b, c] in indices.as_chunks::<3>().0 {
            let [x, y, z] = positions[a];
            if (y - height(x, z) - 0.043).abs() >= 0.0001 {
                continue;
            }
            let points = [a, b, c].map(|i| Vec2::new(positions[i][0], positions[i][2]));
            let centre = points.iter().sum::<Vec2>() / 3.0;
            for point in points {
                let at = point.lerp(centre, 0.01);
                overhang |= laid.at(at).is_none();
                assert_ne!(laid.at(at), Some(Tile::Dirt), "{at:?}");
            }
        }
        assert!(overhang);
    }

    #[test]
    fn fitted_flags_leave_narrow_joints_and_vary_in_shape() {
        let size = Vec2::new(0.36, 0.32);
        let mut area = 0.0;
        let mut sides = HashSet::new();
        for row in -8_i32..8 {
            for column in -8..8 {
                let x = column as f32 + row.rem_euclid(2) as f32 * 0.5;
                let at = Vec2::new(x, row as f32) * size;
                let parts = slab(Tile::CrazyPaving, at, size, column, row, 0.5).unwrap();
                let flag = &parts[0].0;
                assert!(flag.len() >= 3);
                sides.insert(flag.len());
                for (a, b) in flag.iter().zip(flag.iter().cycle().skip(1)) {
                    area += (*a - at).perp_dot(*b - at) * 0.5;
                }
            }
        }
        let coverage = area / (256.0 * size.x * size.y);
        assert!((0.90..0.97).contains(&coverage), "{coverage}");
        assert!(sides.len() >= 4);
    }

    #[test]
    fn bordered_surfaces_are_laid_and_face_up() {
        for tile in Tile::ALL.iter().filter(|&&tile| trim(tile).is_some()) {
            let painted: Painted = serde_json::from_str(&format!(
                r#"{{"tiles":[[0,0,"{tile:?}"],[1,0,"{tile:?}"]],
                "roads":[{{"tile":"{tile:?}","from":[0,300],"to":[300,400],"sweep":60}}]}}"#
            ))
            .unwrap();
            let mesh = painted_mesh(&painted);
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let indices: Vec<usize> = mesh.indices().unwrap().iter().collect();
            let down = indices
                .chunks(3)
                .filter(|face| {
                    let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(positions[face[i]]));
                    (b - a).cross(c - a).y < -1e-5
                })
                .count();
            assert_eq!(down, 0, "{tile:?}");
            assert!(indices.len() > 1500, "{tile:?}");
        }
    }

    #[test]
    fn borders_mitre_where_roads_meet_at_any_angle() {
        for to in ["[300,300]", "[512,212]", "[500,0]", "[88,212]"] {
            let painted: Painted = serde_json::from_str(&format!(
                r#"{{"tiles":[],"roads":[
                {{"tile":"Victorian","from":[0,0],"to":[300,0],"sweep":0}},
                {{"tile":"Victorian","from":[300,0],"to":{to},"sweep":0}}]}}"#
            ))
            .unwrap();
            let mesh = painted_mesh(&painted);
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            // The border's own layer keeps to the outline of the two together.
            let strays = positions
                .iter()
                .filter(|p| (p[1] - height(p[0], p[2]) - 0.047).abs() < 0.0001)
                .filter(|p| {
                    let at = Vec2::new(p[0], p[2]);
                    let deep = painted
                        .roads()
                        .iter()
                        .enumerate()
                        .map(|(index, road)| {
                            // A flat end is an edge as well as the two sides.
                            [0, 1]
                                .into_iter()
                                .filter(|&end| !painted.joined(index, end))
                                .map(|end| (road.along(end as f32) - at).dot(road.outward()[end]))
                                .fold(road::HALF - road.nearest(at).distance(at), f32::min)
                        })
                        .fold(f32::MIN, f32::max);
                    deep > 0.14 + 0.03
                })
                .count();
            assert_eq!(strays, 0, "{to}");
        }
    }

    fn painted_mesh(laid: &Painted) -> Mesh {
        painted(laid, &[])
    }

    #[test]
    fn paths_run_cell_to_touching_cell() {
        for path in paths::fixed() {
            for pair in crossed(path).windows(2) {
                let gap = grid::reach(middle(pair[0]) - middle(pair[1]));
                assert!(gap < grid::WIDTH + 0.01, "{pair:?}");
            }
        }
    }

    #[test]
    fn path_hexes_are_bare_the_far_field_is_not_and_tiles_face_up() {
        let ground = Ground::new(&Sites::default());
        let bare = |at| ground.on_path(at) || ground.apron(cell(at));
        assert!(bare(Vec2::from(paths::fixed()[2][5])));
        assert_eq!(paths::wear(Vec2::from(paths::fixed()[2][5]), &[]), 1.0);
        assert!(!bare(Vec2::new(-13.0, 8.0)));
        let mesh = ground.tiles();
        let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        assert!(
            normals
                .as_float3()
                .unwrap()
                .iter()
                .all(|normal| normal[1] > 0.9)
        );
    }
}
