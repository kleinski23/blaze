//! The ground tiles painted from build mode: one surface to a cell, over whatever grew there.

use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, bed_at, grid, pond, raised, road::Road, turf_line,
};
use crate::world::relief;

/// As many hexes as one save keeps.
const MOST: usize = 4000;
/// As many roads as one save keeps.
const ROADS: usize = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Tile {
    Dirt,
    Stone,
    Gravel,
    /// Turf, which also clears away the lanes the town started with.
    Grass,
    Meadow,
    Clover,
    LongGrass,
    Sand,
    Cobble,
    Brick,
    Planks,
    /// Diamond quarry tiles inside a black and cream border.
    Terracotta,
    Victorian,
    /// Brick laid along the way, between granite setts.
    EdgedBrick,
    Herringbone,
    Marble,
    LogRounds,
    SteppingStones,
    Sleepers,
    Decking,
    CrazyPaving,
    Slate,
}

impl Tile {
    /// In the order of the build bar: the ground, then paths from humblest to grandest.
    pub(crate) const ALL: [Self; 22] = [
        Self::Dirt,
        Self::Gravel,
        Self::Sand,
        Self::Grass,
        Self::Meadow,
        Self::Clover,
        Self::LongGrass,
        Self::LogRounds,
        Self::Planks,
        Self::Sleepers,
        Self::Decking,
        Self::SteppingStones,
        Self::Stone,
        Self::CrazyPaving,
        Self::Cobble,
        Self::Brick,
        Self::Herringbone,
        Self::EdgedBrick,
        Self::Slate,
        Self::Terracotta,
        Self::Victorian,
        Self::Marble,
    ];

    /// Whether grass still grows on it.
    pub(crate) fn is_turf(self) -> bool {
        matches!(
            self,
            Self::Grass | Self::Meadow | Self::Clover | Self::LongGrass
        )
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Dirt => "Dirt path",
            Self::Stone => "Stone paving",
            Self::Gravel => "Gravel",
            Self::Grass => "Grass",
            Self::Meadow => "Wildflowers",
            Self::Clover => "Clover",
            Self::LongGrass => "Long grass",
            Self::Sand => "Sand",
            Self::Cobble => "Cobblestone",
            Self::Brick => "Brick",
            Self::Planks => "Boardwalk",
            Self::Terracotta => "Terracotta, diamond border",
            Self::Victorian => "Victorian chequer",
            Self::EdgedBrick => "Sett-edged brick",
            Self::Herringbone => "Herringbone brick",
            Self::Marble => "Marble",
            Self::LogRounds => "Log rounds",
            Self::SteppingStones => "Stepping stones",
            Self::Sleepers => "Sleeper path",
            Self::Decking => "Framed decking",
            Self::CrazyPaving => "Crazy paving",
            Self::Slate => "Slate with stone edge",
        }
    }

    pub(super) fn picture(self) -> &'static str {
        match self {
            Self::Dirt => "ground-dirt",
            Self::Stone => "ground-stone",
            Self::Gravel => "ground-gravel",
            Self::Grass => "ground-grass",
            Self::Meadow => "ground-meadow",
            Self::Clover => "ground-clover",
            Self::LongGrass => "ground-long-grass",
            Self::Sand => "ground-sand",
            Self::Cobble => "ground-cobble",
            Self::Brick => "ground-brick",
            Self::Planks => "ground-planks",
            Self::Terracotta => "ground-terracotta",
            Self::Victorian => "ground-victorian",
            Self::EdgedBrick => "ground-edged-brick",
            Self::Herringbone => "ground-herringbone",
            Self::Marble => "ground-marble",
            Self::LogRounds => "ground-log-rounds",
            Self::SteppingStones => "ground-stepping-stones",
            Self::Sleepers => "ground-sleepers",
            Self::Decking => "ground-decking",
            Self::CrazyPaving => "ground-crazy-paving",
            Self::Slate => "ground-slate",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub(crate) struct Painted {
    tiles: BTreeMap<(i16, i16), Tile>,
    /// Oldest first, so a later road lies over an earlier one.
    roads: Vec<Road>,
}

/// Saves from before roads are the bare list of hexes, and still are while there are none.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Stored {
    Tiles(Vec<(i16, i16, Tile)>),
    Both {
        tiles: Vec<(i16, i16, Tile)>,
        roads: Vec<Road>,
    },
}

impl From<Stored> for Painted {
    fn from(stored: Stored) -> Self {
        let (list, mut roads) = match stored {
            Stored::Tiles(tiles) => (tiles, Vec::new()),
            Stored::Both { tiles, roads } => (tiles, roads),
        };
        roads.truncate(ROADS);
        Self {
            tiles: list
                .into_iter()
                .take(MOST)
                .map(|(x, y, tile)| ((x, y), tile))
                .collect(),
            roads,
        }
    }
}

impl From<Painted> for Stored {
    fn from(painted: Painted) -> Self {
        let tiles = painted
            .tiles
            .into_iter()
            .map(|((x, y), tile)| (x, y, tile))
            .collect();
        if painted.roads.is_empty() {
            Self::Tiles(tiles)
        } else {
            Self::Both {
                tiles,
                roads: painted.roads,
            }
        }
    }
}

fn key(cell: IVec2) -> (i16, i16) {
    (cell.x as i16, cell.y as i16)
}

impl Painted {
    pub(crate) fn with_roads(roads: Vec<Road>) -> Self {
        Self {
            tiles: BTreeMap::new(),
            roads,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.tiles.is_empty() && self.roads.is_empty()
    }

    pub(crate) fn roads(&self) -> &[Road] {
        &self.roads
    }

    pub(crate) fn on(&self, cell: IVec2) -> Option<Tile> {
        self.tiles.get(&key(cell)).copied()
    }

    /// The tile under the ground point `at`.
    pub(crate) fn at(&self, at: Vec2) -> Option<Tile> {
        if self.is_empty() {
            return None;
        }
        self.road_at(at)
            .map(|index| self.roads[index].tile)
            .or_else(|| self.surface(at))
    }

    /// The brushed surface at `at`. Each corner of a cell is cut on the slant, and goes to
    /// whatever lies along both its sides, so a stair of cells reads as a diagonal.
    pub(crate) fn surface(&self, at: Vec2) -> Option<Tile> {
        let at = at - PLOT_ORIGIN;
        let cell = grid::cell_at(at);
        let from = (at - grid::center(cell)) / grid::SIZE;
        let corner = (0..4)
            .find(|&corner| from.dot(grid::SIDES[corner] + grid::SIDES[(corner + 1) % 4]) > 0.75);
        corner.map_or_else(|| self.on(cell), |corner| self.corner(cell, corner))
    }

    /// What lies in the corner of `cell` between side `corner` and the next one.
    pub(crate) fn corner(&self, cell: IVec2, corner: usize) -> Option<Tile> {
        let [a, b] = [corner, corner + 1].map(|side| self.on(grid::beside(cell, side)));
        if a == b { a } else { self.on(cell) }
    }

    pub(crate) fn tiles(&self) -> impl Iterator<Item = (IVec2, Tile)> + '_ {
        self.tiles
            .iter()
            .map(|(&(x, y), &tile)| (IVec2::new(x.into(), y.into()), tile))
    }

    /// The hexes that differ between the two.
    pub(crate) fn changes<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = IVec2> + 'a {
        let differs = |from: &'a Self, to: &'a Self| {
            from.tiles()
                .filter(move |&(cell, tile)| to.on(cell) != Some(tile))
                .map(|(cell, _)| cell)
        };
        let roads = |from: &'a Self, to: &'a Self| {
            from.roads
                .iter()
                .filter(move |road| !to.roads.contains(road))
                .flat_map(|road| road.cells())
        };
        differs(self, other)
            .chain(differs(other, self))
            .chain(roads(self, other))
            .chain(roads(other, self))
    }

    fn set(&mut self, cell: IVec2, tile: Tile) -> bool {
        let room = self.tiles.len() < MOST || self.tiles.contains_key(&key(cell));
        if room {
            self.tiles.insert(key(cell), tile);
        }
        room
    }

    pub(super) fn clear(&mut self, cell: IVec2) {
        self.tiles.remove(&key(cell));
    }

    pub(super) fn add_road(&mut self, road: Road) -> bool {
        let room = self.roads.len() < ROADS;
        if room {
            self.roads.push(road);
        }
        room
    }

    /// The topmost road over `at`.
    pub(crate) fn road_at(&self, at: Vec2) -> Option<usize> {
        (0..self.roads.len()).rposition(|index| self.road_covers(index, at))
    }

    /// Whether road `index` meets another at `end`. It is rounded there, to fill the turn
    /// at any angle, and cut off flat where it does not.
    pub(crate) fn joined(&self, index: usize, end: usize) -> bool {
        let road = self.roads[index];
        let at = super::road::point([road.from, road.to][end]);
        self.roads
            .iter()
            .enumerate()
            .any(|(other, way)| other != index && way.nearest(at).distance(at) < super::road::HALF)
    }

    /// The flat end of road `index` that `at` lies beyond, and how far.
    pub(crate) fn past_end(&self, index: usize, at: Vec2) -> Option<(usize, f32)> {
        self.roads[index]
            .past(at)
            .filter(|&(end, _)| !self.joined(index, end))
    }

    pub(crate) fn road_covers(&self, index: usize, at: Vec2) -> bool {
        self.roads[index].reaches(at) && self.past_end(index, at).is_none()
    }

    pub(super) fn remove_road(&mut self, index: usize) {
        self.roads.remove(index);
    }
}

impl Farm {
    /// Whether the hex can take a ground tile: dry, level land with no bed in use on it.
    pub(super) fn paintable(&self, cell: IVec2) -> bool {
        self.surface_fits(cell, false)
    }

    fn surface_fits(&self, cell: IVec2, road: bool) -> bool {
        let worked = bed_at(cell)
            .filter(|&bed| self.has_bed(bed))
            .is_some_and(|bed| {
                let plot = &self.plots[bed];
                raised(bed)
                    || plot.tilled
                    || plot.crop.is_some()
                    || plot.fixture.is_some()
                    || plot.cover.is_some()
                    || plot.irrigator
            });
        let at = PLOT_ORIGIN + grid::center(cell);
        at.x >= LAND_MIN.x + 0.5
            && (at.x <= turf_line(at.y) - 0.45
                || self.sculpt.level(cell).is_some_and(|level| level >= 0))
            && at.y >= LAND_MIN.z + 0.5
            && at.y <= LAND_MAX.z - 0.5
            && !worked
            && !pond::water(at)
            && (!relief::uneven(at) || road && self.sculpt.flat_bank(cell))
    }

    pub(crate) fn paint_tile(&mut self, cell: IVec2, tile: Tile) {
        if !self.paintable(cell) {
            self.message = "Ground tiles go on level land with no bed in use.";
        } else if self.paint.on(cell) != Some(tile) {
            if self.paint.set(cell, tile) {
                self.message = "";
            } else {
                self.message = "No more ground tiles can be laid.";
            }
        }
    }

    /// Cross dug water only between dry ends.
    pub(super) fn road_fits(&self, road: Road) -> bool {
        [road.along(0.0), road.along(1.0)]
            .into_iter()
            .all(|at| !self.sculpt.dug(at))
            && road.cells().all(|cell| self.surface_fits(cell, true))
    }

    pub(crate) fn painted(&self) -> &Painted {
        &self.paint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roads_end_flat_alone_and_round_off_where_they_meet() {
        use crate::farm::road;
        let run = |from: (f32, f32), to: (f32, f32), sweep| Road {
            tile: Tile::Brick,
            from: road::stored(from.into()),
            to: road::stored(to.into()),
            sweep,
        };
        let mut painted = Painted::default();
        painted.add_road(run((0.0, 0.0), (4.0, 0.0), 0));
        let corner = Vec2::new(4.3, -0.3);
        assert_eq!(painted.road_at(Vec2::new(4.05, 0.0)), None);
        assert_eq!(painted.road_at(corner), None);
        painted.add_road(run((4.0, 0.0), (4.0, 4.0), 0));
        assert!(painted.road_at(corner).is_some(), "the outside of the turn");
        assert_eq!(painted.road_at(Vec2::new(-0.05, 0.0)), None);
        for sweep in [90, -90, 180] {
            let mut bent = Painted::default();
            let road = run((0.0, 0.0), (4.0, 0.0), sweep);
            bent.add_road(road);
            for (end, out) in [road.along(0.0), road.along(1.0)]
                .into_iter()
                .zip(road.outward())
            {
                assert!(bent.road_at(end - out * 0.05).is_some(), "{sweep}");
                assert_eq!(bent.road_at(end + out * 0.05), None, "{sweep}");
            }
        }
    }

    #[test]
    fn road_crosses_dug_water_but_cannot_end_in_it() {
        use crate::farm::road;
        let mut farm = Farm::default();
        let cell = IVec2::new(6, -6);
        let at = PLOT_ORIGIN + grid::center(cell);
        let path = Road {
            tile: Tile::Brick,
            from: road::stored(at - Vec2::X * 2.0),
            to: road::stored(at + Vec2::X * 2.0),
            sweep: 0,
        };
        farm.sculpt.set(cell, Some(crate::world::sculpt::WATER));
        assert!(farm.road_fits(path));
        assert!(!farm.road_fits(Road {
            to: road::stored(at),
            ..path
        }));
    }

    #[test]
    fn painted_ground_survives_a_save() {
        let mut painted = Painted::default();
        assert!(painted.set(IVec2::new(-12, 7), Tile::Stone));
        assert!(painted.set(IVec2::new(3, -4), Tile::Grass));
        let text = serde_json::to_string(&painted).unwrap();
        assert!(serde_json::from_str::<Painted>(&text).unwrap() == painted);
        let mut other = painted.clone();
        other.clear(IVec2::new(3, -4));
        assert_eq!(
            painted.changes(&other).collect::<Vec<_>>(),
            [IVec2::new(3, -4)]
        );
    }

    #[test]
    fn a_brushed_row_has_straight_sides() {
        let mut painted = Painted::default();
        for column in 0..6 {
            assert!(painted.set(IVec2::new(column, 0), Tile::Brick));
        }
        let side = grid::ROW / 2.0;
        for step in 0..40 {
            let along = PLOT_ORIGIN + Vec2::new(grid::WIDTH * (1.0 + step as f32 * 0.1), 0.0);
            for way in [-1.0, 1.0] {
                let inside = along + Vec2::Y * way * (side - 0.01);
                let outside = along + Vec2::Y * way * (side + 0.01);
                assert_eq!(painted.at(inside), Some(Tile::Brick), "{step}");
                assert_eq!(painted.at(outside), None, "{step}");
            }
        }
    }
}
