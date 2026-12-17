//! The hexes of the farm worn bare: paths, the yard, the fire ring and the aprons.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use bevy::prelude::*;

use super::{aprons, earth, height, in_camp, land_mesh, mottle, past_coast, paths, sculpt};
use crate::farm::{PLOT_ORIGIN as FARM_ORIGIN, Painted, Sites, Tile, hex, road};
const PLOT_ORIGIN: Vec2 = Vec2::new(-1.55, 0.64);

/// How far a tile's soft rim reaches into the grass.
const RIM: f32 = 0.18;

/// The hex holding `at`, on the same grid as the garden beds.
fn cell(at: Vec2) -> IVec2 {
    hex::cell_at(at - PLOT_ORIGIN)
}

fn middle(cell: IVec2) -> Vec2 {
    PLOT_ORIGIN + hex::center(cell)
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
        let count = (a.distance(b) / hex::WIDTH).round().max(1.0) as u32;
        points.extend((0..count).map(|i| a.lerp(b, i as f32 / count as f32)));
    }
    points.extend(path.last().copied().map(Vec2::from));
    points
}

pub(super) struct Ground {
    paths: HashSet<IVec2>,
    spurs: Vec<[(f32, f32); 2]>,
    aprons: Vec<(Vec2, f32)>,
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
        }
    }

    pub(super) fn on_path(&self, at: Vec2) -> bool {
        self.paths.contains(&cell(at))
    }

    /// Whether `at` lies on a swept yard or apron.
    pub(super) fn apron_at(&self, at: Vec2) -> bool {
        self.apron(cell(at))
    }

    fn apron(&self, cell: IVec2) -> bool {
        let at = middle(cell);
        // The beach is the terrain's own.
        past_coast(at.x, at.y) < -0.45
            && (((at.x + 0.3) / 2.7).powi(2) + ((at.y + 0.9) / 1.5).powi(2) < 1.0
                || in_camp(at)
                || self
                    .aprons
                    .iter()
                    .any(|(site, size)| at.distance(*site) < *size))
    }

    /// Whether the town laid stones or litter on or beside the hex.
    pub(super) fn stony(&self, cell: IVec2) -> bool {
        std::iter::once(Vec2::ZERO)
            .chain(hex::SIDES)
            .map(|side| painted_middle(cell) + side * hex::WIDTH)
            .any(|at| self.on_path(at) || self.apron_at(at))
    }

    /// One tile for each bare hex, with a soft rim on the sides that meet grass.
    pub(super) fn tiles(&self) -> Mesh {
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
        let circumradius = hex::WIDTH / 3f32.sqrt();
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
                for side in hex::SIDES {
                    let along = side.perp() * circumradius / 2.0;
                    let edge = centre + side * hex::WIDTH / 2.0;
                    // Corner, middle, corner.
                    let points = [edge - along, edge, edge + along].map(ragged);
                    let inner = points.map(|at| vertex(at, 0.007, 1.0, tone));
                    indices.extend([hub, inner[1], inner[0], hub, inner[2], inner[1]]);
                    if self.apron(cell(centre + side * hex::WIDTH)) {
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
                let at = centre + Vec2::from_angle(turn) * out * hex::WIDTH;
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
    FARM_ORIGIN + hex::center(cell)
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
        let lift = 0.03 + f32::from(rank(tile)) * 0.0002;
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
        // A strip out from the middle line on both sides, rounded off at both ends.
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
            for end in [points[0], points[points.len() - 1]] {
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
        band(edge, edge + RIM, [0.022, 0.015], [kerbed, None]);
    }
    pieces(painted, &shapes, &mut vertex, &mut indices);
    land_mesh(positions, colors, indices)
}

/// Part of a brushed surface: the middle of a hex, or one of its corners.
struct Shape {
    tile: Tile,
    points: Vec<Vec2>,
    /// What lies across each side, from the point of the same number to the next.
    beyond: Vec<Option<Tile>>,
}

/// The brushed surfaces cut into convex parts, filed by the hex each is in.
fn shapes(painted: &Painted) -> BTreeMap<(i32, i32), Vec<Shape>> {
    let near: BTreeSet<(i32, i32)> = painted
        .tiles()
        .flat_map(|(cell, _)| {
            std::iter::once(cell).chain((0..6).map(move |side| hex::beside(cell, side)))
        })
        .map(|cell| (cell.x, cell.y))
        .collect();
    near.into_iter()
        .map(|key| {
            let cell = IVec2::from(key);
            let centre = painted_middle(cell);
            let middle = |side: usize| centre + hex::SIDES[side % 6] * hex::WIDTH / 2.0;
            let own = painted.on(cell);
            let corners: [_; 6] = std::array::from_fn(|i| painted.corner(cell, i));
            let mut shapes = Vec::new();
            if let Some(tile) = own {
                shapes.push(Shape {
                    tile,
                    points: (0..6).map(middle).collect(),
                    beyond: corners.to_vec(),
                });
            }
            for (i, &here) in corners.iter().enumerate() {
                let Some(tile) = here else {
                    continue;
                };
                // The same corner as the hexes on its two sides see it.
                let next = painted.corner(hex::beside(cell, i), (i + 2) % 6);
                let last = painted.corner(hex::beside(cell, i + 1), (i + 4) % 6);
                let along = hex::SIDES[i].perp() * hex::WIDTH / (2.0 * 3f32.sqrt());
                shapes.push(Shape {
                    tile,
                    points: vec![middle(i), middle(i) + along, middle(i + 1)],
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
        let lift = 0.03 + f32::from(rank(tile)) * 0.0002;
        if let Some(color) = kerbed {
            // Over the stones of whatever lies beside it.
            strip(0.0, width, [0.049; 2], [Some(color); 2]);
        }
        let low = if other.is_some() {
            lift - 0.0001
        } else {
            0.016
        };
        let near = kerbed.or(Some(base(tile, ends[0], 0.0)));
        strip(width, width + RIM, [lift, low], [near, None]);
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
        _ => None,
    };
    let areas = painted
        .tiles()
        .map(|(cell, tile)| (tile, painted_middle(cell), hex::WIDTH))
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
        for row in low.y..=high.y {
            let stagger = row.rem_euclid(2) as f32 * 0.5;
            for column in low.x - 1..=high.x {
                if laid.contains(&(rank(tile), column, row)) {
                    continue;
                }
                let grid = Vec2::new(column as f32 + stagger, row as f32) * size;
                let random = |salt: f32| mottle(grid.x * 17.0 + salt, grid.y * 13.0);
                let at = grid + (Vec2::new(random(1.3), random(7.9)) - 0.5) * stray * 2.0;
                laid.insert((rank(tile), column, row));
                let road = painted.road_at(at).map(|index| painted.roads()[index]);
                if road.is_some_and(|road| road.tile != tile) {
                    continue;
                }
                // The piece's outline, its height and its colour.
                let (mut piece, lift, color) = if matches!(tile, Tile::Brick | Tile::Planks) {
                    let rgb = if tile == Tile::Brick {
                        [0.36, 0.11, 0.06]
                    } else {
                        [0.25, 0.13, 0.055]
                    };
                    let tone = 0.82 + random(0.0) * 0.36;
                    let half = size / 2.0 - 0.008;
                    let corners = [
                        Vec2::new(-half.x, -half.y),
                        Vec2::new(half.x, -half.y),
                        Vec2::new(half.x, half.y),
                        Vec2::new(-half.x, half.y),
                    ]
                    .map(|corner| at + corner);
                    let color = [rgb[0] * tone, rgb[1] * tone, rgb[2] * tone, 1.0];
                    (corners.to_vec(), 0.043, color)
                } else {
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
                    (ring.to_vec(), 0.044, color)
                };
                let mut lay = |points: &[Vec2]| {
                    let corners: Vec<u32> =
                        points.iter().map(|&at| vertex(at, lift, color)).collect();
                    for i in 1..corners.len().saturating_sub(1) {
                        indices.extend([corners[0], corners[i + 1], corners[i]]);
                    }
                };
                if let Some(road) = road {
                    // A road's sides trim its pieces to a clean line.
                    for point in &mut piece {
                        let middle = road.nearest(*point);
                        *point = middle + (*point - middle).clamp_length_max(road::HALF);
                    }
                    lay(&piece);
                    continue;
                }
                // A brushed surface cuts them at its outline.
                let cell = hex::cell_at(at - FARM_ORIGIN);
                for near in std::iter::once(cell).chain((0..6).map(|side| hex::beside(cell, side)))
                {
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
    fn paths_run_hex_to_touching_hex() {
        for path in paths::fixed() {
            for pair in crossed(path).windows(2) {
                let gap = middle(pair[0]).distance(middle(pair[1]));
                assert!((gap - hex::WIDTH).abs() < 0.01, "{pair:?}");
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
