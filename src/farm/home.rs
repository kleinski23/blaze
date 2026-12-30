//! The farmhouse workshop.

use std::{collections::HashMap, sync::LazyLock};

use bevy::{prelude::*, window::PrimaryWindow};
use serde::{Deserialize, Deserializer, Serialize};

use super::{
    Command, Farm,
    catalogue::{CATALOG, DOORWAYS, Entry, FINISHES, Layer},
    gather::Chosen,
    house_at, lamps,
    pit::{self, Pit},
    pointer, yard,
};
use crate::{character::Player, visual, world::YardCamera};

/// The room is built this far west of the farm, where nothing else can be seen.
const ORIGIN: Vec2 = Vec2::new(-300.0, 0.0);
/// How wide one floor tile is, matching `scripts/model-interior.py`.
pub(super) const TILE: f32 = 1.0;
/// Floor tiles across and back.
pub(super) const COLUMNS: i32 = 14;
pub(super) const ROWS: i32 = 10;
/// Most pieces a room holds.
const ROOM_FOR: usize = 200;
/// Height of the standing walls, matching the model script.
const WALL: f32 = 2.1;
/// How near a wall between rooms, or a drop, the farmer comes.
const GIRTH: f32 = 0.24;
/// How near the door, indoors or out, the farmer has to be to pass through it.
const AT_DOOR: f32 = 2.3;
/// The same for the big greenhouse, whose corner is close to other things to do.
const AT_GREENHOUSE: f32 = 1.6;

/// Half the width, the height and half the depth of each model, from
/// `scripts/measure-furniture.py`.
static SIZES: LazyLock<HashMap<&str, [f32; 3]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("furniture-sizes.json")).expect("the sizes are valid")
});

/// An entry of the catalogue, saved by its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub(super) struct Item(u16);

impl Item {
    pub(super) fn at(index: usize) -> Option<Self> {
        (index < CATALOG.len()).then_some(Self(index as u16))
    }

    pub(super) fn index(self) -> usize {
        usize::from(self.0)
    }

    pub(super) fn entry(self) -> &'static Entry {
        &CATALOG[self.index()]
    }

    pub(super) fn named(key: &str) -> Option<Self> {
        CATALOG
            .iter()
            .position(|entry| entry.key == key)
            .and_then(Self::at)
    }

    pub(super) fn path(self) -> String {
        format!("farm/{}.glb#Scene0", self.entry().model)
    }

    /// Whether the farmer can sit or lie on it.
    fn is_seat(self) -> bool {
        crate::visual::Seat::of_model(&format!("farm/{}.glb", self.entry().model)).is_some()
    }

    /// Whether it is a nursery table, which only a greenhouse has room for.
    pub(super) fn is_nursery_table(self) -> bool {
        self.entry().key == "nursery-table"
    }

    pub(super) fn is_breeding_table(self) -> bool {
        self.entry().key == "breeding-table"
    }

    /// How many tiles across and back its footprint is, once turned.
    fn span(self, turn: u8) -> IVec2 {
        let entry = self.entry();
        if turn.is_multiple_of(2) {
            IVec2::new(i32::from(entry.w), i32::from(entry.d))
        } else {
            IVec2::new(i32::from(entry.d), i32::from(entry.w))
        }
    }
}

impl From<Item> for &'static str {
    fn from(item: Item) -> Self {
        item.entry().key
    }
}

impl TryFrom<String> for Item {
    type Error = &'static str;

    fn try_from(key: String) -> Result<Self, Self::Error> {
        Self::named(&key).ok_or("unknown piece of furniture")
    }
}

/// A piece standing in the room: the top-left tile of its footprint, and which quarter
/// turn it has taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Piece {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) caption: Option<super::signs::Caption>,
    pub(super) item: Item,
    x: i32,
    z: i32,
    turn: u8,
}

/// Where a room stands and what shape it has: the farmhouse workshop, or one of the
/// greenhouses, each built far to the west of the farm on its own plot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Layout {
    pub(super) origin: Vec2,
    pub(super) columns: i32,
    pub(super) rows: i32,
    /// A greenhouse: glass walls, and a nursery to tend.
    pub(super) glass: bool,
    /// How many nursery tables the room has space for.
    pub(super) tables: usize,
}

/// The farmhouse workshop.
pub(super) const FARM: Layout = Layout {
    origin: ORIGIN,
    columns: COLUMNS,
    rows: ROWS,
    glass: false,
    tables: 0,
};

/// The big greenhouse beside the farmhouse, where strains are bred.
const BREEDING: Layout = Layout {
    origin: Vec2::new(-320.0, 0.0),
    columns: 10,
    rows: 6,
    glass: true,
    tables: 0,
};

/// The big greenhouse as it is first found.
pub(super) fn breeding_room() -> Home {
    let mut home = Home::default();
    for (key, x, z, turn) in [
        ("breeding-table", 4, 1, 0),
        ("vine-trellis", 0, 0, 0),
        ("seed-shelf", 1, 0, 0),
        ("vine-trellis", 3, 0, 0),
        ("vine-trellis", 6, 0, 0),
        ("potting-bench", 7, 0, 0),
        ("vine-trellis", 9, 0, 0),
        ("floor-planter", 0, 2, 1),
        ("floor-planter", 0, 3, 1),
        ("glazed-urn", 0, 5, 0),
        ("herb-cauldron", 9, 2, 0),
        ("floor-planter", 9, 4, 1),
        ("bulb-lamp", 9, 5, 0),
    ] {
        if let Some(item) = Item::named(key) {
            home.add(BREEDING, Piece::new(item, IVec2::new(x, z), turn));
        }
    }
    home
}

/// The farmhouse as a new farmer finds it.
pub(super) fn first_home() -> Home {
    let mut home = Home::default();
    for (key, x, z, turn) in FIRST_HOME {
        if let Some(item) = Item::named(key) {
            home.add(FARM, Piece::new(item, IVec2::new(x, z), turn));
        }
    }
    home
}

/// Its furniture: key, tile and quarter turn. The far walls have windows at x 1, 5, 9 and 13
/// and at z 1, 4 and 7.
#[rustfmt::skip]
const FIRST_HOME: [(&str, i32, i32, u8); 70] = [
    // Asleep in the corner.
    ("single-bed", 0, 0, 0), ("side-table", 1, 0, 0), ("mushroom-lamp", 1, 0, 0), ("runner", 0, 2, 0),
    ("grandfather-clock", 2, 0, 0),
    // Records, then the television and the couch across from it.
    ("hifi", 3, 0, 0), ("record-crate", 3, 1, 0), ("tower-speaker", 5, 0, 0),
    ("console-tv", 6, 0, 0), ("sunset-rug", 5, 1, 0), ("game-console", 6, 1, 0),
    ("leather-couch", 6, 3, 2), ("arc-lamp", 5, 3, 0), ("bean-bag", 8, 2, 3), ("aquarium", 8, 0, 0),
    ("guitar-stand", 4, 3, 0),
    // Two seats by the fire, and the games beyond it.
    ("brick-chimney", 10, 0, 0), ("arcade", 12, 0, 0), ("jukebox", 13, 0, 0),
    ("shag-rug", 10, 2, 0), ("leather-armchair", 10, 3, 1), ("ottoman", 11, 3, 0), ("book-stack", 11, 3, 0),
    ("papasan", 12, 3, 3),
    // The kitchen along the west wall, its sink under a window.
    ("retro-fridge", 0, 3, 1), ("drawer-counter", 0, 4, 1), ("toaster", 0, 4, 1), ("enamel-stove", 0, 5, 1),
    ("drawer-counter", 0, 6, 1), ("stand-mixer", 0, 6, 1), ("farm-sink", 0, 7, 1), ("plate-hutch", 0, 8, 1),
    ("range-hood", 0, 5, 3), ("glass-cupboard", 0, 6, 3),
    // Supper, with a lamp that leans over it.
    ("kilim-rug", 3, 6, 0), ("dinette-table", 3, 6, 0), ("percolator", 3, 6, 0), ("fruit-bowl", 4, 6, 0),
    ("dinette-chair", 3, 5, 0), ("dinette-chair", 4, 5, 0), ("dinette-chair", 3, 7, 2),
    ("dinette-chair", 4, 7, 2), ("arc-lamp", 2, 6, 0), ("plant", 2, 9, 0), ("fern", 3, 9, 0),
    // Shelves that part it from the study.
    ("cube-shelf", 8, 5, 1), ("low-bookcase", 8, 7, 1), ("globe-lamp", 8, 7, 0), ("typewriter", 8, 8, 1),
    ("computer-desk", 9, 5, 1), ("chair", 10, 5, 3), ("peacock-chair", 9, 7, 1), ("round-rug", 10, 7, 0),
    ("side-table", 9, 8, 0), ("lava-lamp", 9, 8, 0), ("floor-globe", 12, 5, 0), ("lamp", 13, 5, 0),
    ("pampas-grass", 13, 8, 0), ("monstera", 13, 9, 0),
    // Along the walls.
    ("vine-lights", 0, 0, 0), ("record-wall", 3, 0, 0), ("vine-lights", 4, 0, 0),
    ("sun-clock", 6, 0, 0), ("ivy-garland", 7, 0, 0), ("pothos-shelf", 8, 0, 0),
    ("ivy-garland", 12, 0, 0), ("ivy-garland", 0, 0, 3), ("poster-solstice", 0, 2, 3),
    ("vine-lights", 0, 3, 3), ("ivy-garland", 0, 9, 3),
];

/// The heading of a piece turned `turn` quarters, as a model turns about the up axis.
fn facing(turn: u8) -> Quat {
    Quat::from_rotation_y(f32::from(turn) * std::f32::consts::FRAC_PI_2)
}

/// Which tall wall a hanging goes on: the north one, or the west one.
const NORTH: u8 = 0;
const WEST: u8 = 3;

impl Layout {
    /// The room of the `index`th greenhouse, as many tiles across and back as it is squares.
    pub(super) fn greenhouse(index: usize, size: IVec2, tables: usize) -> Self {
        Self {
            tables,
            origin: Vec2::new(-340.0 - 20.0 * index as f32, 0.0),
            columns: size.x,
            rows: size.y,
            glass: true,
        }
    }

    /// The doorway is two tiles in the middle of the south wall.
    fn door(self) -> IVec2 {
        IVec2::new(self.columns / 2 - 1, self.rows - 1)
    }

    fn doorway(self, cell: IVec2) -> bool {
        let door = self.door();
        cell == door || cell == door + IVec2::X
    }

    /// The middle of the room, for the camera and its light.
    pub(super) fn centre(self) -> Vec2 {
        self.origin + Vec2::new(self.columns as f32, self.rows as f32) * TILE / 2.0
    }

    /// Wider than the floor; its walls do the real holding.
    pub(super) fn bounds(self) -> (Vec3, Vec3) {
        (
            Vec3::new(self.origin.x - 0.7, 0.0, self.origin.y - 0.7),
            Vec3::new(
                self.origin.x + self.columns as f32 + 0.7,
                0.0,
                self.origin.y + self.rows as f32 + 0.7,
            ),
        )
    }

    /// Where a farmer stands who has just come in: inside the door.
    pub(super) fn entry(self) -> Vec2 {
        self.middle(self.door()) + Vec2::X * (TILE / 2.0)
    }

    pub(super) fn middle(self, cell: IVec2) -> Vec2 {
        self.origin + Vec2::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5) * TILE
    }

    pub(super) fn cell_of(self, at: Vec2) -> IVec2 {
        let local = (at - self.origin) / TILE;
        IVec2::new(local.x.floor() as i32, local.y.floor() as i32)
    }

    pub(super) fn floor(self, cell: IVec2) -> bool {
        (0..self.columns).contains(&cell.x) && (0..self.rows).contains(&cell.y)
    }

    /// Every tall wall segment: its cell along the wall, and its side.
    /// Walked in the same order as `scripts/model-interior.py`.
    fn panels(self) -> impl Iterator<Item = (IVec2, u8)> {
        (0..self.columns)
            .map(|x| (IVec2::new(x, 0), NORTH))
            .chain((0..self.rows).map(|z| (IVec2::new(0, z), WEST)))
    }

    /// Whether the model script puts a window in this segment. Panels without one take a
    /// hanging; a greenhouse's glass takes them all.
    fn window(self, cell: IVec2, side: u8) -> bool {
        if self.glass {
            return false;
        }
        match side {
            NORTH => cell.x.rem_euclid(4) == 1,
            WEST => cell.y.rem_euclid(3) == 1,
            _ => false,
        }
    }

    fn hanging_spot(self, cell: IVec2, side: u8) -> bool {
        self.panels().any(|(panel, panel_side)| {
            panel == cell && panel_side == side && !self.window(cell, side)
        })
    }

    /// The middle of the face of a wall segment, and the way into the room from it.
    fn wall_face(self, cell: IVec2, side: u8) -> (Vec2, Vec2) {
        match side {
            WEST => (
                Vec2::new(self.origin.x + 0.05, self.middle(cell).y),
                Vec2::new(1.0, 0.0),
            ),
            _ => (
                Vec2::new(self.middle(cell).x, self.origin.y + 0.05),
                Vec2::new(0.0, 1.0),
            ),
        }
    }

    /// The floor tile `ray` comes down on.
    fn floor_cell(self, ray: Ray3d) -> Option<IVec2> {
        let far = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
        Some(self.cell_of(horizontal(ray.get_point(far)))).filter(|cell| self.floor(*cell))
    }

    /// The tall wall segment `ray` strikes, nearest first.
    fn wall_under(self, ray: Ray3d) -> Option<(IVec2, u8)> {
        self.panels()
            .filter_map(|(cell, side)| {
                let (centre, inward) = self.wall_face(cell, side);
                let (inward, centre) = (
                    Vec3::new(inward.x, 0.0, inward.y),
                    Vec3::new(centre.x, 0.0, centre.y),
                );
                let far = ray.intersect_plane(centre, InfinitePlane3d::new(inward))?;
                let hit = ray.get_point(far) - centre;
                let along = if side == WEST { hit.z } else { hit.x };
                (ray.direction.dot(inward) < 0.0
                    && (0.0..=WALL).contains(&hit.y)
                    && along.abs() <= TILE / 2.0)
                    .then_some((far, cell, side))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, cell, side)| (cell, side))
    }

    /// The nearest tall wall to a floor tile, for a tap on the floor beside one.
    fn wall_near(self, cell: IVec2) -> Option<(IVec2, u8)> {
        let north = (
            IVec2::new(cell.x.clamp(0, self.columns - 1), 0),
            NORTH,
            cell.y,
        );
        let west = (IVec2::new(0, cell.y.clamp(0, self.rows - 1)), WEST, cell.x);
        let (best, distance) = if north.2 <= west.2 {
            (north, north.2)
        } else {
            (west, west.2)
        };
        (distance <= 3).then_some((best.0, best.1))
    }
}

impl Piece {
    pub(super) fn new(item: Item, cell: IVec2, turn: u8) -> Self {
        Self {
            caption: None,
            item,
            x: cell.x,
            z: cell.y,
            turn,
        }
    }

    pub(super) fn cell(self) -> IVec2 {
        IVec2::new(self.x, self.z)
    }

    fn layer(self) -> Layer {
        self.item.entry().layer
    }

    pub(super) fn span(self) -> IVec2 {
        self.item.span(self.turn)
    }

    /// The quarter turn it has taken.
    pub(super) fn quarter(self) -> u8 {
        self.turn
    }

    /// For a divider: the two tiles it stands between.
    fn beside(self) -> [IVec2; 2] {
        let back = if self.turn == 0 { IVec2::Y } else { IVec2::X };
        [self.cell(), self.cell() - back]
    }

    /// The middle of its footprint.
    pub(super) fn centre(self, room: Layout) -> Vec2 {
        let span = self.span();
        room.origin
            + Vec2::new(
                self.x as f32 + span.x as f32 / 2.0,
                self.z as f32 + span.y as f32 / 2.0,
            ) * TILE
    }

    /// The tiles it covers.
    pub(super) fn cells(self) -> impl Iterator<Item = IVec2> {
        let span = self.span();
        let (x, z) = (self.x, self.z);
        (0..span.y)
            .flat_map(move |row| (0..span.x).map(move |column| IVec2::new(x + column, z + row)))
    }

    /// Whether it stands in the farmer's way.
    fn solid(self) -> bool {
        matches!(self.layer(), Layer::Stand)
    }

    /// Whether a small thing can stand on it.
    fn surface(self) -> Option<(f32, f32)> {
        self.item.entry().surface
    }
}

/// What stands in the room, as saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(into = "Vec<Piece>")]
pub(super) struct Home([Option<Piece>; ROOM_FOR]);

impl Default for Home {
    fn default() -> Self {
        Self([None; ROOM_FOR])
    }
}

/// The layout older saves used: a hex cell and six turns.
#[derive(Deserialize)]
struct LegacyPiece {
    #[allow(dead_code)]
    item: String,
    #[allow(dead_code)]
    q: i32,
    #[allow(dead_code)]
    r: i32,
    #[allow(dead_code)]
    turn: u8,
}

#[derive(Deserialize)]
#[serde(untagged)]
#[allow(dead_code)]
enum Saved {
    Square(Vec<Piece>),
    Hex(Vec<LegacyPiece>),
}

impl<'de> Deserialize<'de> for Home {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // The old room was a different grid, so an old layout starts over empty rather
        // than losing the rest of the farm. Every other saved system is unaffected.
        match Saved::deserialize(deserializer)? {
            Saved::Square(pieces) => Self::try_from(pieces).map_err(serde::de::Error::custom),
            Saved::Hex(_) => Ok(Self::default()),
        }
    }
}

impl From<Home> for Vec<Piece> {
    fn from(home: Home) -> Self {
        home.pieces().collect()
    }
}

/// How a greenhouse keeps its room in a save.
pub(super) mod loose {
    use super::{Deserialize, Deserializer, Home, Piece};
    use serde::{Serialize, Serializer};

    pub(in crate::farm) fn serialize<S: Serializer>(
        home: &Home,
        out: S,
    ) -> Result<S::Ok, S::Error> {
        home.pieces().collect::<Vec<_>>().serialize(out)
    }

    pub(in crate::farm) fn deserialize<'de, D: Deserializer<'de>>(
        from: D,
    ) -> Result<Home, D::Error> {
        Ok(Home::loose(Vec::<Piece>::deserialize(from)?))
    }
}

impl TryFrom<Vec<Piece>> for Home {
    type Error = &'static str;

    fn try_from(pieces: Vec<Piece>) -> Result<Self, Self::Error> {
        let mut home = Self::default();
        for piece in pieces {
            if !home.add(FARM, piece) {
                return Err("a piece of furniture does not fit the room");
            }
        }
        Ok(home)
    }
}

impl Home {
    /// A room's pieces as saved, with no check against the shape of the room: a greenhouse's
    /// room is as big as the greenhouse, which only it knows.
    pub(super) fn loose(pieces: Vec<Piece>) -> Self {
        let mut home = Self::default();
        for (slot, piece) in home.0.iter_mut().zip(pieces) {
            *slot = Some(piece);
        }
        home
    }

    pub(super) fn rename(&mut self, piece: Piece, caption: Option<super::signs::Caption>) {
        if let Some(found) = self.0.iter_mut().flatten().find(|p| **p == piece) {
            found.caption = caption;
        }
    }

    pub(super) fn pieces(&self) -> impl Iterator<Item = Piece> + '_ {
        self.0.iter().flatten().copied()
    }

    fn on(&self, cell: IVec2, layer: Layer) -> Option<Piece> {
        self.pieces()
            .find(|piece| piece.layer() == layer && piece.cells().any(|c| c == cell))
    }

    fn hung(&self, cell: IVec2, side: u8) -> Option<Piece> {
        self.pieces().find(|piece| {
            piece.layer() == Layer::Wall && piece.cell() == cell && piece.turn == side
        })
    }

    /// The topmost piece of `cell`.
    fn at(&self, cell: IVec2) -> Option<Piece> {
        [Layer::Top, Layer::Stand, Layer::Rug, Layer::Wall]
            .into_iter()
            .find_map(|layer| self.on(cell, layer))
    }

    fn blocked(&self, cell: IVec2) -> bool {
        self.pieces()
            .any(|piece| piece.solid() && piece.cells().any(|c| c == cell))
            || self.pits().any(|pit| pit.bench(cell))
    }

    /// The sunken floors.
    pub(super) fn pits(&self) -> impl Iterator<Item = Pit> + '_ {
        self.pieces().filter_map(Pit::of)
    }

    /// How far below the rest of the floor `cell` is.
    fn sunk(&self, cell: IVec2) -> f32 {
        let deep = self.pits().any(|pit| pit.holds(cell));
        if deep { pit::DEPTH } else { 0.0 }
    }

    /// The height of the floor under `at`: less than nothing in a sunken one.
    pub(super) fn floor_height(&self, room: Layout, at: Vec2) -> f32 {
        let cell = room.cell_of(at);
        self.pits()
            .find(|pit| pit.holds(cell))
            .map_or(0.0, |pit| pit.height((at - room.origin) / TILE))
    }

    /// The floor tile `ray` comes down on, sunken or not.
    fn floor_cell(&self, room: Layout, ray: Ray3d) -> Option<IVec2> {
        let low = |pit: Pit| {
            let far =
                ray.intersect_plane(Vec3::NEG_Y * pit::DEPTH, InfinitePlane3d::new(Vec3::Y))?;
            Some(room.cell_of(horizontal(ray.get_point(far)))).filter(|cell| pit.holds(*cell))
        };
        self.pits().find_map(low).or_else(|| room.floor_cell(ray))
    }

    fn divider(&self, tiles: [IVec2; 2]) -> Option<Piece> {
        let [a, b] = tiles;
        self.pieces().find(|piece| {
            piece.layer() == Layer::Divider && [[a, b], [b, a]].contains(&piece.beside())
        })
    }

    /// Whether a wall or a drop is in the way from one tile to the next.
    fn barred(&self, from: IVec2, to: IVec2) -> bool {
        self.divider([from, to])
            .is_some_and(|piece| !DOORWAYS.contains(&piece.item.entry().key))
            || self.pits().any(|pit| pit.bars(from, to))
    }

    /// Whether a step from one spot to another goes through a wall or over a drop, or closer to
    /// one than the farmer is wide.
    fn walled(&self, room: Layout, from: Vec2, to: Vec2) -> bool {
        let (start, end) = (room.cell_of(from), room.cell_of(to));
        let across = [IVec2::new(end.x, start.y), IVec2::new(start.x, end.y)];
        if across.into_iter().any(|turn| {
            (turn != start && self.barred(start, turn)) || (turn != end && self.barred(turn, end))
        }) {
            return true;
        }
        let middle = room.middle(end);
        [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .into_iter()
            .any(|way| {
                let gap = |at: Vec2| TILE / 2.0 - (at - middle).dot(way.as_vec2());
                gap(to) < GIRTH && gap(to) < gap(from) && self.barred(end, end + way)
            })
    }

    /// Whether a piece agrees with the walls between rooms and the sunken floors: on one side of
    /// each, and clear of the ways through. It says the same whichever of them came first, since
    /// a saved room is put back in the order it was filled.
    fn settles(&self, room: Layout, piece: Piece) -> bool {
        let layer = piece.layer();
        // A wall goes along the rim of a sunken floor, but not across it or its steps.
        let along = |pit: Pit, wall: Piece| {
            let [a, b] = wall.beside();
            let open = DOORWAYS.contains(&wall.item.entry().key);
            !(pit.holds(a) && pit.holds(b))
                && (open || pit.bars(a, b) || !(pit.holds(a) || pit.holds(b)))
        };
        let parted = |wall: Piece, piece: Piece| {
            let [a, b] = wall.beside();
            piece.cells().any(|c| c == a) && piece.cells().any(|c| c == b)
        };
        match layer {
            Layer::Wall => true,
            Layer::Divider => {
                let [near, far] = piece.beside();
                piece.turn < 2
                    && room.floor(near)
                    && room.floor(far)
                    && self.divider([near, far]).is_none()
                    && self.pits().all(|pit| along(pit, piece))
                    && !self
                        .pieces()
                        .any(|other| other.solid() && parted(piece, other))
            }
            Layer::Pit => {
                let Some(pit) = Pit::of(piece) else {
                    return false;
                };
                // Clear of the low walls, which it would show under, with floor before its steps.
                let end = piece.cell() + piece.span();
                !room.glass
                    && end.x < room.columns
                    && end.y < room.rows
                    && pit.before_steps().all(|cell| room.floor(cell))
                    && self.pits().all(|other| !pit.overlaps(other))
                    && self.pieces().all(|other| match other.layer() {
                        Layer::Wall | Layer::Pit => true,
                        Layer::Divider => along(pit, other),
                        Layer::Rug | Layer::Stand | Layer::Top => pit.allows(other.cells()),
                    })
            }
            Layer::Rug | Layer::Stand | Layer::Top => {
                self.pits().all(|pit| pit.allows(piece.cells()))
                    && !(piece.solid()
                        && self
                            .pieces()
                            .any(|other| other.layer() == Layer::Divider && parted(other, piece)))
            }
        }
    }

    pub(super) fn fits(&self, room: Layout, piece: Piece) -> bool {
        let layer = piece.layer();
        if piece.turn >= 4 || !self.0.iter().any(Option::is_none) {
            return false;
        }
        if piece.item.is_nursery_table()
            && self
                .pieces()
                .filter(|other| other.item.is_nursery_table())
                .count()
                >= room.tables
        {
            return false;
        }
        let cells: Vec<IVec2> = piece.cells().collect();
        if layer == Layer::Wall {
            return cells.iter().all(|cell| {
                room.hanging_spot(*cell, piece.turn) && self.hung(*cell, piece.turn).is_none()
            });
        }
        if !self.settles(room, piece) {
            return false;
        }
        layer == Layer::Divider
            || cells.iter().all(|cell| {
                room.floor(*cell)
                    && (layer == Layer::Rug || !room.doorway(*cell))
                    && self.on(*cell, layer).is_none()
                    && match layer {
                        // Small things go on furniture only where it has a flat top.
                        Layer::Top => self
                            .on(*cell, Layer::Stand)
                            .is_none_or(|under| under.surface().is_some()),
                        _ => true,
                    }
            })
    }

    pub(super) fn add(&mut self, room: Layout, piece: Piece) -> bool {
        let fits = self.fits(room, piece);
        if fits && let Some(slot) = self.0.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(piece);
        }
        fits
    }

    fn remove(&mut self, piece: Piece) {
        if let Some(slot) = self.0.iter_mut().find(|slot| **slot == Some(piece)) {
            *slot = None;
        }
    }

    /// Where the model of `piece` goes, given what else is in the room.
    pub(super) fn placed(&self, room: Layout, piece: Piece) -> Transform {
        let entry = piece.item.entry();
        let transform = if entry.layer == Layer::Wall {
            let (spot, inward) = room.wall_face(piece.cell(), piece.turn);
            let inward = Vec2::new(inward.x, inward.y);
            let at = spot + inward * 0.02;
            let turn = if piece.turn == WEST {
                std::f32::consts::FRAC_PI_2
            } else {
                0.0
            };
            Transform::from_xyz(at.x, entry.lift, at.y).with_rotation(Quat::from_rotation_y(turn))
        } else if entry.layer == Layer::Divider {
            let [near, far] = piece.beside().map(|cell| room.middle(cell));
            let at = near.midpoint(far);
            Transform::from_xyz(at.x, 0.0, at.y).with_rotation(facing(piece.turn))
        } else {
            let mut spot = Vec3::new(piece.centre(room).x, 0.0, piece.centre(room).y);
            if entry.layer == Layer::Rug {
                // A hair up, so it never fights the floor.
                spot.y = 0.002;
            }
            if entry.layer == Layer::Top
                && let Some(under) = self.on(piece.cell(), Layer::Stand)
                && let Some((height, back)) = under.surface()
            {
                // Alone it takes the middle; in company, each keeps to its own tile.
                let shared = under
                    .cells()
                    .any(|cell| cell != piece.cell() && self.on(cell, Layer::Top).is_some());
                let centre = if shared {
                    piece.centre(room)
                } else {
                    under.centre(room)
                };
                spot = Vec3::new(centre.x, 0.0, centre.y)
                    + facing(under.turn) * Vec3::Z * back
                    + Vec3::Y * height;
            }
            if entry.layer != Layer::Pit {
                spot.y -= self.sunk(piece.cell());
            }
            Transform::from_translation(spot).with_rotation(facing(piece.turn))
        };
        transform.with_scale(Vec3::splat(entry.scale))
    }

    /// The hex of furniture whose top `ray` strikes, among those `wanted`.
    fn top_under(&self, room: Layout, ray: Ray3d, wanted: impl Fn(IVec2) -> bool) -> Option<IVec2> {
        self.pieces()
            .filter_map(|piece| Some((piece, piece.surface()?)))
            .find_map(|(piece, (height, back))| {
                let height = height - self.sunk(piece.cell());
                let far = ray.intersect_plane(Vec3::Y * height, InfinitePlane3d::new(Vec3::Y))?;
                let hit = horizontal(ray.get_point(far));
                let offset = facing(piece.turn) * Vec3::Z * back;
                let centre = piece.centre(room) + Vec2::new(offset.x, offset.z);
                let local = facing(piece.turn).inverse()
                    * Vec3::new(hit.x - centre.x, 0.0, hit.y - centre.y);
                let span = piece.span();
                (local.x.abs() <= span.x as f32 / 2.0 && local.z.abs() <= span.y as f32 / 2.0)
                    .then(|| piece.cells().find(|cell| wanted(*cell)))
                    .flatten()
            })
    }

    /// Where `item` would go for a pointer along `ray`: a cell and, on a wall, its side.
    fn aim(&self, room: Layout, ray: Ray3d, item: Item) -> Option<(IVec2, u8)> {
        match item.entry().layer {
            // Pointing at the wall itself, or at the floor beside it.
            Layer::Wall => room
                .wall_under(ray)
                .or_else(|| room.wall_near(room.floor_cell(ray)?)),
            // The line between tiles nearest the pointer, so it need never be turned.
            Layer::Divider => {
                let far = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
                let at = (horizontal(ray.get_point(far)) - room.origin) / TILE;
                let cell = at.floor().as_ivec2();
                let line = at
                    .round()
                    .as_ivec2()
                    .clamp(IVec2::ONE, IVec2::new(room.columns - 1, room.rows - 1));
                let off = (at - line.as_vec2()).abs();
                room.floor(cell).then(|| {
                    if off.y < off.x {
                        (IVec2::new(cell.x, line.y), 0)
                    } else {
                        (IVec2::new(line.x, cell.y), 1)
                    }
                })
            }
            Layer::Top => self
                .top_under(room, ray, |_| true)
                .or_else(|| self.floor_cell(room, ray))
                .map(|cell| (cell, 0)),
            _ => self.floor_cell(room, ray).map(|cell| {
                let clear = IVec2::splat(i32::from(item.entry().layer == Layer::Pit));
                let span = item.span(0) + clear;
                (
                    IVec2::new(
                        cell.x.clamp(0, room.columns - span.x),
                        cell.y.clamp(0, room.rows - span.y),
                    ),
                    0,
                )
            }),
        }
    }

    /// The nearest piece on the floor or a table that `ray` strikes, among those `wanted`.
    pub(super) fn struck(
        &self,
        room: Layout,
        ray: Ray3d,
        wanted: impl Fn(Piece) -> bool,
    ) -> Option<Piece> {
        self.pieces()
            .filter(|piece| !matches!(piece.layer(), Layer::Wall | Layer::Pit) && wanted(*piece))
            .filter_map(|piece| {
                let [x, height, z] = *SIZES.get(piece.item.entry().model)?;
                let at = self.placed(room, piece);
                let half = if piece.turn.is_multiple_of(2) {
                    Vec2::new(x, z)
                } else {
                    Vec2::new(z, x)
                };
                // As if whatever it stands on were the ground.
                let ray = Ray3d::new(ray.origin - Vec3::Y * at.translation.y, ray.direction);
                let (half, height) = (half * at.scale.x, height * at.scale.x);
                let far = pointer::entry(ray, horizontal(at.translation), half, height)?;
                Some((far, piece))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, piece)| piece)
    }

    /// The piece a pointer along `ray` is on.
    fn under(&self, room: Layout, ray: Ray3d) -> Option<Piece> {
        self.struck(room, ray, |_| true)
            .or_else(|| {
                let (cell, side) = room.wall_under(ray)?;
                self.hung(cell, side)
            })
            .or_else(|| {
                let cell = self.floor_cell(room, ray)?;
                self.at(cell).or_else(|| self.on(cell, Layer::Pit))
            })
    }
}

/// A piece in the player's hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held {
    item: Item,
    turn: u8,
    /// Where it was picked up, to put it back on cancel.
    from: Option<Piece>,
    /// Where a finger last tapped, waiting to be confirmed.
    aim: Option<(IVec2, u8)>,
}

impl Held {
    fn piece(self, (cell, side): (IVec2, u8)) -> Piece {
        let hung = matches!(self.item.entry().layer, Layer::Wall | Layer::Divider);
        Piece {
            caption: self.from.and_then(|piece| piece.caption),
            ..Piece::new(self.item, cell, if hung { side } else { self.turn })
        }
    }
}

/// Which room the farmer is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Room {
    #[default]
    Farmhouse,
    /// The big greenhouse beside it.
    Breeding,
    /// The `n`th greenhouse of [`Houses`](super::house::Houses).
    Greenhouse(usize),
}

/// The session's own part of being indoors; none of it is saved.
#[derive(Clone, Copy, Default)]
pub(super) struct Indoors {
    /// Where the farmer stood outside.
    anchor: Option<Transform>,
    pub(super) room: Room,
    /// Whether the catalogue is open.
    pub(super) workshop: bool,
    held: Option<Held>,
}

impl Farm {
    /// The shape of the room the farmer is in, or the farmhouse's when outdoors.
    pub(super) fn layout(&self) -> Layout {
        match self.indoors.room {
            Room::Farmhouse => FARM,
            Room::Breeding => BREEDING,
            Room::Greenhouse(index) => self
                .houses
                .glasshouse(index)
                .map_or(FARM, |glasshouse| glasshouse.layout(index)),
        }
    }

    /// Which greenhouse the farmer is in; the farmhouse counts as none.
    fn indoors_room_index(&self) -> usize {
        match self.indoors.room {
            Room::Greenhouse(index) => index,
            Room::Farmhouse | Room::Breeding => 0,
        }
    }

    /// What stands in the room the farmer is in.
    pub(super) fn room_home(&self) -> &Home {
        match self.indoors.room {
            Room::Farmhouse => &self.home,
            Room::Breeding => &self.breeding_room,
            Room::Greenhouse(index) => self
                .houses
                .glasshouse(index)
                .map_or(&self.home, |glasshouse| &glasshouse.home),
        }
    }

    pub(super) fn room_home_mut(&mut self) -> &mut Home {
        match self.indoors.room {
            Room::Breeding => &mut self.breeding_room,
            Room::Greenhouse(index) if self.houses.glasshouse(index).is_some() => {
                &mut self
                    .houses
                    .glasshouse_mut(index)
                    .expect("checked just above")
                    .home
            }
            _ => &mut self.home,
        }
    }

    /// The height of the room's floor under `at`.
    pub(crate) fn indoor_floor(&self, at: Vec2) -> Option<f32> {
        self.indoors
            .anchor
            .map(|anchor| anchor.translation.y + self.room_home().floor_height(self.layout(), at))
    }

    pub(crate) fn is_indoors(&self) -> bool {
        self.indoors.anchor.is_some()
    }

    pub(crate) fn decorating(&self) -> bool {
        self.indoors.workshop
    }

    /// The item in hand while decorating, for the catalogue to show.
    pub(super) fn holding(&self) -> Option<Item> {
        self.indoors.held.map(|held| held.item)
    }

    /// The middle of the room, for the camera.
    pub(crate) fn room(&self) -> Option<Vec2> {
        self.is_indoors().then(|| self.layout().centre())
    }

    /// Changes whenever the page has something new to show indoors.
    pub(super) fn decor_key(&self, position: Vec2) -> String {
        format!(
            "{} {:?} {} {:?}",
            self.at_door(position),
            self.holding(),
            self.aimed(),
            self.finish
        )
    }

    /// Where the farmer is as far as the map is concerned.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn outside(&self, position: Vec3) -> Vec3 {
        self.indoors
            .anchor
            .map_or(position, |anchor| anchor.translation)
    }

    /// Whether the door beside the farmer can be used.
    pub(super) fn at_door(&self, position: Vec2) -> bool {
        if self.is_indoors() {
            position.distance(self.layout().entry()) < AT_DOOR
        } else {
            !self.sailing
                && (position.distance(house_at()) < AT_DOOR
                    || self.at_greenhouse_door(position)
                    || self.houses.glass_door_near(position).is_some())
        }
    }

    fn at_greenhouse_door(&self, position: Vec2) -> bool {
        position.distance(self.sites.door(super::Site::Greenhouse)) < AT_GREENHOUSE
    }

    /// Whether the farmer stands outside at the farmhouse door.
    pub(super) fn at_home_door(&self, position: Vec2) -> bool {
        !self.is_indoors() && !self.sailing && position.distance(house_at()) < AT_DOOR
    }

    /// The home as it should be saved: a piece being moved still counts where it was.
    pub(super) fn kept_home(&self) -> Home {
        let mut home = self.home;
        if let Some(piece) = self.indoors.held.and_then(|held| held.from)
            && self.indoors.room == Room::Farmhouse
        {
            home.add(FARM, piece);
        }
        home
    }

    /// The big greenhouse's furniture as it should be saved.
    pub(super) fn kept_breeding_room(&self) -> Home {
        let mut home = self.breeding_room;
        if let Some(piece) = self.indoors.held.and_then(|held| held.from)
            && self.indoors.room == Room::Breeding
        {
            home.add(BREEDING, piece);
        }
        home
    }

    /// The buildings as they should be saved: a greenhouse piece being moved counts where it was.
    pub(super) fn kept_houses(&self) -> super::house::Houses {
        let mut houses = self.houses.clone();
        if let (Room::Greenhouse(index), Some(piece)) = (
            self.indoors.room,
            self.indoors.held.and_then(|held| held.from),
        ) && let Some(glasshouse) = houses.glasshouse_mut(index)
        {
            glasshouse.home.add(self.layout(), piece);
        }
        houses
    }

    /// Goes in or out through the door, returning whether the farmer moved.
    pub(super) fn pass_door(&mut self, farmer: &mut Transform) -> bool {
        let here = horizontal(farmer.translation);
        if !self.at_door(here) {
            self.message = "Walk to a door.";
            return false;
        }
        self.halt();
        self.message = "";
        self.leisure = None;
        if let Some(anchor) = self.indoors.anchor {
            self.stop_decorating();
            self.indoors = default();
            *farmer = anchor;
        } else {
            // The workshop is indoors: put away anything being arranged outside.
            self.cancel_yard();
            self.yard_mode = false;
            // The farmhouse door wins where the two are close.
            self.indoors.room = match self.houses.glass_door_near(here) {
                Some(index) if here.distance(house_at()) >= AT_DOOR => Room::Greenhouse(index),
                _ if here.distance(house_at()) >= AT_DOOR && self.at_greenhouse_door(here) => {
                    Room::Breeding
                }
                _ => Room::Farmhouse,
            };
            self.indoors.anchor = Some(*farmer);
            let room = self.layout();
            let door = room.entry();
            *farmer = Transform::from_xyz(door.x, farmer.translation.y, door.y)
                .looking_to(Vec3::NEG_Z, Vec3::Y);
            self.message = if room.tables == 0 {
                ""
            } else if self.has_table() {
                "F at a table to sow. L to decorate."
            } else {
                "Decorate to put in a nursery table."
            };
        }
        true
    }

    /// Opens or closes the catalogue indoors.
    fn toggle_workshop(&mut self) {
        if self.indoors.workshop {
            self.stop_decorating();
            self.message = "";
        } else {
            self.halt();
            self.cancel_yard();
            self.indoors.workshop = true;
            self.message = "";
        }
    }

    fn stop_decorating(&mut self) {
        self.cancel();
        self.indoors.workshop = false;
    }

    /// Lets go of what is in hand, setting a moved piece back where it was.
    pub(super) fn cancel(&mut self) {
        if let Some(piece) = self.indoors.held.take().and_then(|held| held.from) {
            let room = self.layout();
            self.room_home_mut().add(room, piece);
        }
    }

    fn pick(&mut self, item: Item) {
        if !self.decorating() {
            return;
        }
        self.cancel_yard();
        self.cancel();
        self.indoors.held = Some(Held {
            item,
            turn: 0,
            from: None,
            aim: None,
        });
        self.message = "";
    }

    /// Takes the next or the previous thing in the catalogue, for keys.
    fn step(&mut self, by: isize) {
        let count = CATALOG.len() as isize;
        let from = self
            .holding()
            .map_or(if by > 0 { -1 } else { 0 }, |item| item.index() as isize);
        if let Some(item) = Item::at((from + by).rem_euclid(count) as usize) {
            self.pick(item);
        }
    }

    /// Steps through the outdoor pieces while the catalogue is open.
    fn step_yard(&mut self, by: isize) {
        if !self.decorating() {
            return;
        }
        let count = yard::CATALOG.len() as isize;
        let from = self
            .carrying_yard()
            .map_or(if by > 0 { -1 } else { 0 }, |item| item.index() as isize);
        if let Some(item) = yard::Item::at((from + by).rem_euclid(count) as usize) {
            self.carry_yard(item);
        }
    }

    fn rotate(&mut self) {
        if let Some(held) = &mut self.indoors.held {
            held.turn = (held.turn + 1) % 4;
        }
    }

    fn put_away(&mut self) {
        self.indoors.held = None;
    }

    /// Whether what is in hand could go down at `aim` with the farmer at `farmer`.
    fn can_set(&self, aim: (IVec2, u8), farmer: Vec2) -> Option<bool> {
        let piece = self.indoors.held?.piece(aim);
        let room = self.layout();
        let stands = piece.solid() || piece.layer() == Layer::Pit;
        let underfoot = stands && piece.cells().any(|c| c == room.cell_of(farmer));
        Some(!underfoot && self.room_home().fits(room, piece))
    }

    fn set_down(&mut self, aim: (IVec2, u8), farmer: Vec2) {
        let Some(held) = self.indoors.held else {
            return;
        };
        if self.can_set(aim, farmer) == Some(true) {
            let room = self.layout();
            self.room_home_mut().add(room, held.piece(aim));
            // A wall is many lengths, so the next is already in hand.
            let more = held.item.entry().layer == Layer::Divider && held.from.is_none();
            self.indoors.held = more.then_some(Held { aim: None, ..held });
            self.message = "";
        } else {
            self.message = "It does not fit there.";
        }
    }

    fn pick_up(&mut self, piece: Piece, tapped: bool) {
        self.room_home_mut().remove(piece);
        let hung = matches!(piece.layer(), Layer::Wall | Layer::Divider);
        self.indoors.held = Some(Held {
            item: piece.item,
            turn: if hung { 0 } else { piece.turn },
            from: Some(piece),
            aim: tapped.then_some((piece.cell(), piece.turn)),
        });
        self.message = "";
    }

    /// A pointer pressed while decorating. A finger only aims; the mouse, which has
    /// already shown where it would go, sets down at once.
    fn point_at(&mut self, ray: Ray3d, tapped: bool, farmer: Vec2) {
        if let Some(held) = self.indoors.held {
            let Some(aim) = self.room_home().aim(self.layout(), ray, held.item) else {
                return;
            };
            if tapped {
                self.indoors.held = Some(Held {
                    aim: Some(aim),
                    ..held
                });
            } else {
                self.set_down(aim, farmer);
            }
        } else if let Some(piece) = self.room_home().under(self.layout(), ray) {
            self.pick_up(piece, tapped);
        }
    }

    /// Whether a tapped spot is waiting for the Place button.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn aimed(&self) -> bool {
        self.indoors.held.is_some_and(|held| held.aim.is_some())
    }

    /// The piece to rim: the one the pointer would take, go to or sit on, or else the table in
    /// reach.
    fn chosen_piece(&self, ray: Option<Ray3d>, farmer: Vec2) -> Option<Piece> {
        if !self.is_indoors() || self.indoors.held.is_some() {
            return None;
        }
        ray.and_then(|ray| {
            if self.decorating() {
                self.room_home().under(self.layout(), ray)
            } else {
                self.table_under(ray).or_else(|| {
                    self.room_home()
                        .struck(self.layout(), ray, |piece| piece.item.is_seat())
                })
            }
        })
        .or_else(|| self.table_near(farmer))
    }

    fn walkable_floor(&self, cell: IVec2) -> bool {
        let room = self.layout();
        room.floor(cell) && !self.room_home().blocked(cell)
    }

    /// Keeps the farmer on the floor and out of the furniture, sliding along either.
    pub(super) fn keep_indoors(&self, from: Vec3, to: Vec3) -> Vec3 {
        let start = horizontal(from);
        let step = horizontal(to - from);
        let mut slides = [Vec2::X, Vec2::Y].map(|along| along * step.dot(along));
        slides.sort_by(|a, b| b.length_squared().total_cmp(&a.length_squared()));
        std::iter::once(to)
            .chain(slides.map(|slide| Vec3::new(from.x + slide.x, to.y, from.z + slide.y)))
            .find(|at| {
                let at = horizontal(*at);
                let room = self.layout();
                self.walkable_floor(room.cell_of(at)) && !self.room_home().walled(room, start, at)
            })
            .unwrap_or(from)
    }

    /// The way across the floor to the tile under `to`.
    pub(super) fn floor_path(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        self.floor_route(from, self.layout().cell_of(to))
    }

    /// Tile by tile across the floor to `to`, the next waypoint last.
    fn floor_route(&self, from: Vec2, to: IVec2) -> Option<Vec<Vec2>> {
        let room = self.layout();
        let start = room.cell_of(from);
        if !self.walkable_floor(to) {
            return None;
        }
        let end = room.middle(to);
        // A clear straight run along a row or column needs no waypoints.
        if start != to && ((from.x - end.x).abs() < 0.001 || (from.y - end.y).abs() < 0.001) {
            let steps = (from.distance(end) / 0.2).ceil().max(1.0) as u32;
            let along = |step: u32| room.cell_of(from.lerp(end, step as f32 / steps as f32));
            if (0..=steps).all(|step| {
                let (last, cell) = (along(step.saturating_sub(1)), along(step));
                self.walkable_floor(cell) && (last == cell || !self.room_home().barred(last, cell))
            }) {
                return Some(vec![end]);
            }
        }
        let mut came = vec![(start, start)];
        let mut next = 0;
        while next < came.len() {
            let (cell, _) = came[next];
            next += 1;
            for beside in [
                cell + IVec2::X,
                cell - IVec2::X,
                cell + IVec2::Y,
                cell - IVec2::Y,
            ] {
                if self.walkable_floor(beside)
                    && !self.room_home().barred(cell, beside)
                    && came.iter().all(|(seen, _)| *seen != beside)
                {
                    came.push((beside, cell));
                }
            }
        }
        let mut path = Vec::new();
        let mut cell = to;
        while cell != start {
            path.push(room.middle(cell));
            cell = came.iter().find(|(seen, _)| *seen == cell)?.1;
        }
        Some(path)
    }

    /// Everything that can be done indoors. `pointed` is a press on the room this frame,
    /// and whether a finger made it.
    pub(super) fn indoor_input(
        &mut self,
        command: Option<Command>,
        pointed: Option<(Ray3d, bool)>,
        farmer: &mut Transform,
        player: &mut Player,
    ) {
        let at = horizontal(farmer.translation);
        match command {
            Some(Command::Forage) => {
                if self.table_near(at).is_some() {
                    self.tend_table(at);
                } else if self.pass_door(farmer) {
                    player.stop();
                }
            }
            Some(Command::Decorate | Command::Work) => self.toggle_workshop(),
            Some(Command::PickYard(item)) if self.decorating() => self.carry_yard(item),
            Some(Command::Rotate) => self.rotate(),
            Some(Command::PutAway) if self.indoors.held.is_some() => self.put_away(),
            Some(Command::PutAway) if self.carrying_yard().is_some() => self.cancel_yard(),
            Some(Command::Remove) if self.indoors.held.is_some() => self.put_away(),
            Some(Command::Remove) if self.carrying_yard().is_some() => self.remove_yard(),
            Some(Command::Cancel) if self.indoors.held.is_some() => self.cancel(),
            Some(Command::Cancel) if self.carrying_yard().is_some() => self.cancel_yard(),
            Some(Command::Cancel) => self.stop_decorating(),
            Some(Command::Pick(item)) if self.decorating() => self.pick(item),
            Some(Command::Step(by)) if self.decorating() => self.step(by),
            Some(Command::StepYard(by)) if self.decorating() => self.step_yard(by),
            Some(Command::SetDown) => {
                if let Some(aim) = self.indoors.held.and_then(|held| held.aim) {
                    self.set_down(aim, at);
                }
            }
            Some(Command::Finish(surface, style)) if self.decorating() => {
                if style < FINISHES[surface].len() {
                    self.finish[surface] = style as u8;
                }
            }
            Some(Command::NextFinish(surface)) if self.decorating() => {
                self.finish[surface] = (self.finish[surface] + 1) % FINISHES[surface].len() as u8;
            }
            _ => (),
        }
        let Some((ray, tapped)) = pointed.filter(|_| self.is_indoors()) else {
            return;
        };
        if self.decorating() {
            if self.carrying_yard().is_none() {
                self.point_at(ray, tapped, at);
            }
            return;
        }
        if let Some(piece) = self.table_under(ray) {
            self.go_to_table(piece, at);
            return;
        }
        if let Some(cell) = self.room_home().floor_cell(self.layout(), ray)
            && let Some(path) = self.floor_route(at, cell)
        {
            self.path = path;
            self.errand = None;
            self.message = "";
        }
    }
}

fn horizontal(position: Vec3) -> Vec2 {
    Vec2::new(position.x, position.z)
}

#[cfg(target_arch = "wasm32")]
impl Farm {
    /// Hands the page the catalogue once, then keeps it told what is chosen.
    pub(super) fn decor_web(&self, doc: &web_sys::Document) {
        let Some(panel) = doc.get_element_by_id("farm-decor") else {
            return;
        };
        if !panel.has_attribute("data-catalogue") {
            let mut list = Vec::new();
            for (surface, styles) in ["floor", "walls"].into_iter().zip(FINISHES) {
                let tab = u8::from(surface == "walls");
                for (style, (model, name)) in styles.iter().enumerate() {
                    list.push((
                        format!("{surface}-{style}"),
                        *name,
                        tab,
                        format!("home-{model}"),
                    ));
                }
            }
            for (index, entry) in CATALOG.iter().enumerate() {
                list.push((
                    format!("pick-{index}"),
                    entry.name,
                    entry.tab,
                    format!("home-{}", entry.key),
                ));
            }
            for (index, entry) in yard::CATALOG.iter().enumerate() {
                list.push((
                    format!("yard-{index}"),
                    entry.name,
                    entry.tab + yard::TAB,
                    entry.key.to_owned(),
                ));
            }
            let names: Vec<&str> = super::catalogue::TABS
                .iter()
                .chain(yard::TABS.iter())
                .copied()
                .collect();
            if let Ok(json) = serde_json::to_string(&(names, list)) {
                let _ = panel.set_attribute("data-catalogue", &json);
            }
        }
        // How well lit the farmhouse is, for the farmer to grumble about in `banter.js`.
        let lamps = (self.is_indoors() && self.indoors.room == Room::Farmhouse)
            .then(|| lamps::count(&self.home).to_string());
        if panel.get_attribute("data-lamps") != lamps {
            let _ = match &lamps {
                Some(lamps) => panel.set_attribute("data-lamps", lamps),
                None => panel.remove_attribute("data-lamps"),
            };
        }
        let held = self
            .holding()
            .map_or(String::new(), |item| format!(" pick-{}", item.index()));
        let yard = self
            .carrying_yard()
            .map_or(String::new(), |item| format!(" yard-{}", item.index()));
        let chosen = format!(
            "floor-{} walls-{}{held}{yard}",
            self.finish[0], self.finish[1]
        );
        if panel.get_attribute("data-chosen").as_deref() != Some(&chosen) {
            let _ = panel.set_attribute("data-chosen", &chosen);
        }
        if let Ok(Some(place)) = panel.query_selector("[data-action=set-down]") {
            let _ = if self.aimed() {
                place.remove_attribute("hidden")
            } else {
                place.set_attribute("hidden", "")
            };
        }
    }
}

/// A furniture model standing in the room.
#[derive(Component)]
pub(crate) struct Furnishing(Piece);

impl Furnishing {
    pub(super) fn key(&self) -> &'static str {
        self.0.item.entry().key
    }
}

/// The walls and lights of the greenhouse room the farmer is in.
#[derive(Component)]
pub(crate) struct GlassRoom;

/// The room's floor or walls in the chosen finish.
#[derive(Component)]
pub(crate) struct Surfacing;

/// The see-where-it-goes copy of what is in hand (`None`), or one of the tiles under
/// it: whether it shows when the piece fits, and which of them it marks.
#[derive(Component, Clone, Copy)]
pub(crate) struct Ghost(Option<(bool, u8)>);

#[derive(Default)]
pub(crate) struct Shown {
    room: bool,
    /// The greenhouse room standing, and the plot it is on.
    glass: Option<(Layout, usize)>,
    finish: Option<[u8; 2]>,
    home: Option<(Room, Home)>,
    held: Option<(Item, u8)>,
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn furnish(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    players: Query<&Transform, (With<Player>, Without<Ghost>)>,
    furniture: Query<Entity, With<Furnishing>>,
    surfaces: Query<Entity, With<Surfacing>>,
    glass_rooms: Query<Entity, With<GlassRoom>>,
    lamps: Query<Entity, With<lamps::LampOf>>,
    embers: Option<Res<crate::world::Embers>>,
    mut ghosts: Query<(Entity, &Ghost, &mut Transform, &mut Visibility)>,
    mut shown: Local<Shown>,
) {
    let model = |commands: &mut Commands, path: String, at: Transform| {
        visual::scene(commands, &assets, path, at, None)
    };
    let room = Transform::from_xyz(ORIGIN.x, 0.0, ORIGIN.y);
    let (active, layout) = (farm.indoors.room, farm.layout());
    let glass = layout.glass.then_some((layout, farm.indoors_room_index()));
    if shown.glass != glass {
        shown.glass = glass;
        for entity in &glass_rooms {
            commands.entity(entity).despawn();
        }
        if let Some((layout, _)) = glass {
            let (columns, rows) = (layout.columns, layout.rows);
            let at = Transform::from_xyz(layout.origin.x, 0.0, layout.origin.y);
            let entity = model(
                &mut commands,
                format!("farm/home/greenhouse-{columns}x{rows}.glb#Scene0"),
                at,
            );
            commands.entity(entity).insert(GlassRoom);
            let centre = layout.centre();
            commands.spawn((
                GlassRoom,
                lamps::RoomLight::steady(90_000.0, 90_000.0),
                PointLight {
                    color: Color::srgb(1.0, 0.86, 0.6),
                    intensity: 90_000.0,
                    range: 14.0,
                    ..default()
                },
                Transform::from_xyz(centre.x, 3.0, centre.y),
            ));
        }
    }
    if !shown.room {
        shown.room = true;
        let shell = model(&mut commands, "farm/home/room.glb#Scene0".into(), room);
        commands.entity(shell).insert(pit::Boards);
        let centre = FARM.centre();
        lamps::window_lights(
            &mut commands,
            FARM.panels()
                .filter(|(cell, side)| FARM.window(*cell, *side))
                .map(|(cell, side)| FARM.wall_face(cell, side)),
        );
        commands.spawn((
            // Faint, and fainter in the evening, so that the lamps are what you see by.
            lamps::RoomLight::steady(26_000.0, 7_000.0),
            PointLight {
                color: Color::srgb(1.0, 0.8, 0.55),
                intensity: 26_000.0,
                range: 13.0,
                ..default()
            },
            Transform::from_xyz(centre.x, 3.2, centre.y),
        ));
    }
    if shown.finish != Some(farm.finish) {
        shown.finish = Some(farm.finish);
        for entity in &surfaces {
            commands.entity(entity).despawn();
        }
        for (styles, style) in FINISHES.iter().zip(farm.finish) {
            let (name, _) = styles[usize::from(style).min(styles.len() - 1)];
            let entity = model(&mut commands, format!("farm/home/{name}.glb#Scene0"), room);
            commands.entity(entity).insert((Surfacing, pit::Boards));
        }
    }
    if shown.home != Some((active, *farm.room_home())) {
        // Walking into another room puts its furniture up at once, not piece by piece.
        let before: Option<Vec<_>> = shown
            .home
            .filter(|(was, _)| *was == active)
            .map(|(_, home)| home.pieces().collect());
        shown.home = Some((active, *farm.room_home()));
        for entity in furniture.iter().chain(&lamps) {
            commands.entity(entity).despawn();
        }
        lamps::light(
            &mut commands,
            &mut meshes,
            embers.as_deref(),
            farm.room_home(),
            layout,
        );
        for piece in farm.room_home().pieces() {
            let entity = model(
                &mut commands,
                piece.item.path(),
                farm.room_home().placed(layout, piece),
            );
            commands.entity(entity).insert(Furnishing(piece));
            let sunken = Pit::of(piece);
            for seat in sunken.map(Pit::seats).unwrap_or_default() {
                commands.spawn((pit::SEAT, seat, ChildOf(entity)));
            }
            if sunken.is_none()
                && before
                    .as_ref()
                    .is_some_and(|before| !before.contains(&piece))
            {
                let layer = piece.item.entry().layer;
                let (span, hung) = (piece.span(), matches!(layer, Layer::Wall | Layer::Divider));
                let under = (0..span.x * span.y)
                    .filter(|_| !hung)
                    .map(|step| {
                        let at = layout.origin
                            + Vec2::new(
                                piece.x as f32 + (step % span.x) as f32 + 0.5,
                                piece.z as f32 + (step / span.x) as f32 + 0.5,
                            ) * TILE;
                        Vec3::new(at.x, 0.035, at.y)
                    })
                    .collect();
                commands.entity(entity).insert((
                    super::assembly::Assembling::new(0, under, true),
                    Visibility::Hidden,
                ));
            }
            super::signs::attach(
                &mut commands,
                entity,
                piece.item.entry().model,
                super::signs::Owner::Room(piece),
            );
        }
    }
    let held = farm.indoors.held;
    if shown.held != held.map(|held| (held.item, held.turn)) {
        shown.held = held.map(|held| (held.item, held.turn));
        for (entity, ..) in &ghosts {
            commands.entity(entity).despawn();
        }
        let Some(held) = held else {
            return;
        };
        let entity = model(&mut commands, held.item.path(), Transform::IDENTITY);
        commands
            .entity(entity)
            .insert((Ghost(None), Chosen, Visibility::Hidden))
            // A piece still in hand is not yet something to sit on.
            .remove::<crate::visual::Seat>();
        if let Some(light) = lamps::preview(held.item.entry().key) {
            commands.spawn((light, ChildOf(entity)));
        }
        let mut tile =
            |meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, ok: bool| {
                let color = if ok {
                    Color::srgba(0.36, 0.9, 0.86, 0.45)
                } else {
                    Color::srgba(0.86, 0.36, 0.26, 0.5)
                };
                let material = materials.add(StandardMaterial {
                    base_color: color,
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                });
                let mesh = meshes.add(Cuboid::new(TILE * 0.94, 0.004, TILE * 0.94));
                // A tile under each one it will cover, green where it fits and red where not.
                let count = held.item.span(held.turn).x * held.item.span(held.turn).y;
                for step in 0..count as u8 {
                    commands.spawn((
                        Ghost(Some((ok, step))),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                    ));
                }
            };
        match held.item.entry().layer {
            Layer::Wall | Layer::Divider => (),
            // Where it fits, the floor opens to show it.
            Layer::Pit => tile(&mut meshes, &mut materials, false),
            Layer::Rug | Layer::Stand | Layer::Top => {
                tile(&mut meshes, &mut materials, true);
                tile(&mut meshes, &mut materials, false);
            }
        }
        return;
    }
    let Some(held) = held else {
        return;
    };
    let aim = held.aim.or_else(|| {
        let (camera, at) = cameras.single().ok()?;
        let ray = pointer::ray(windows.single().ok()?, camera, at, None)?;
        farm.room_home().aim(layout, ray, held.item)
    });
    let fits = aim
        .zip(players.single().ok())
        .and_then(|(aim, farmer)| farm.can_set(aim, horizontal(farmer.translation)));
    for (_, ghost, mut transform, mut visibility) in &mut ghosts {
        let Some(aim) = aim.filter(|_| ghost.0.is_none_or(|(ok, _)| fits == Some(ok))) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let piece = held.piece(aim);
        transform.set_if_neq(match ghost.0 {
            None => farm.room_home().placed(layout, piece),
            Some((_, step)) => {
                let span = piece.span();
                let column = i32::from(step) % span.x;
                let row = i32::from(step) / span.x;
                let at = layout.origin
                    + Vec2::new(
                        piece.x as f32 + column as f32 + 0.5,
                        piece.z as f32 + row as f32 + 0.5,
                    ) * TILE;
                let sunk = farm.room_home().sunk(layout.cell_of(at));
                Transform::from_translation(Vec3::new(at.x, 0.03 - sunk, at.y))
            }
        });
        visibility.set_if_neq(Visibility::Inherited);
    }
    for (entity, ghost, ..) in &ghosts {
        if ghost.0.is_none() {
            commands
                .entity(entity)
                .insert_if_neq(super::assembly::Tint(fits != Some(false)))
                .insert_if_neq(pit::Sinking(
                    aim.filter(|_| fits == Some(true))
                        .and_then(|aim| Pit::of(held.piece(aim))),
                ));
        }
    }
}

/// Marks the piece indoors or out that is pointed at or in reach, to be rimmed.
#[allow(clippy::type_complexity)]
pub(crate) fn choose(
    mut commands: Commands,
    farm: Res<Farm>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    players: Query<&Transform, With<Player>>,
    furniture: Query<(Entity, &Furnishing, Has<Chosen>)>,
    props: Query<(Entity, &yard::YardProp, Has<Chosen>)>,
) {
    let ray = windows
        .single()
        .ok()
        .zip(cameras.single().ok())
        .and_then(|(window, (camera, at))| pointer::ray(window, camera, at, None));
    let inside = players
        .single()
        .ok()
        .and_then(|farmer| farm.chosen_piece(ray, horizontal(farmer.translation)));
    let outside = farm.building.and_then(|build| build.target);
    let marks = furniture
        .iter()
        .map(|(entity, piece, marked)| (entity, inside == Some(piece.0), marked))
        .chain(
            props
                .iter()
                .map(|(entity, prop, marked)| (entity, outside == Some(prop.0), marked)),
        );
    for (entity, wanted, marked) in marks {
        if wanted && !marked {
            commands.entity(entity).insert(Chosen);
        } else if marked && !wanted {
            commands.entity(entity).remove::<Chosen>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOOR: IVec2 = IVec2::new(COLUMNS / 2 - 1, ROWS - 1);
    const CENTRE: IVec2 = IVec2::new(COLUMNS / 2 - 1, ROWS / 2 - 1);

    fn middle(cell: IVec2) -> Vec2 {
        FARM.middle(cell)
    }

    fn cell_of(at: Vec2) -> IVec2 {
        FARM.cell_of(at)
    }

    fn panels() -> impl Iterator<Item = (IVec2, u8)> {
        FARM.panels()
    }

    fn window(cell: IVec2, side: u8) -> bool {
        FARM.window(cell, side)
    }

    fn wall_face(cell: IVec2, side: u8) -> (Vec2, Vec2) {
        FARM.wall_face(cell, side)
    }

    fn inside() -> (Farm, Transform) {
        let mut farm = Farm::default();
        let mut farmer = Transform::from_xyz(house_at().x, 0.0, house_at().y);
        assert!(farm.pass_door(&mut farmer));
        (farm, farmer)
    }

    fn item(key: &str) -> Item {
        Item::named(key).unwrap()
    }

    /// A pointer coming down on `at` from where the camera looks.
    fn from_camera(at: Vec3) -> Ray3d {
        let back = Vec3::new(3.8, 5.4, 6.8);
        Ray3d::new(at + back, Dir3::new(-back).unwrap())
    }

    fn down_on(cell: IVec2) -> Ray3d {
        let at = middle(cell);
        from_camera(Vec3::new(at.x, 0.0, at.y))
    }

    fn top_of(farm: &Farm, cell: IVec2) -> Option<&'static str> {
        farm.home.at(cell).map(|piece| piece.item.entry().key)
    }

    #[test]
    fn the_piece_pointed_at_or_the_table_in_reach_is_rimmed() {
        let mut farm = Farm::default();
        let door = farm.sites.door(super::super::Site::Greenhouse);
        let mut farmer = Transform::from_xyz(door.x, 0.0, door.y);
        assert!(farm.pass_door(&mut farmer));
        let find = |farm: &Farm, key: &str| {
            let mut pieces = farm.breeding_room.pieces();
            pieces.find(|piece| piece.item == item(key)).unwrap()
        };
        let (table, urn) = (find(&farm, "breeding-table"), find(&farm, "glazed-urn"));
        let near = table.centre(BREEDING) + Vec2::new(0.0, 1.1);
        let at = urn.centre(BREEDING);
        let over = Some(from_camera(Vec3::new(at.x, 0.0, at.y)));
        assert_eq!(farm.chosen_piece(None, near), Some(table));
        assert_eq!(farm.chosen_piece(over, BREEDING.entry()), None);
        farm.toggle_workshop();
        assert_eq!(farm.chosen_piece(over, near), Some(urn));
        farm.pick_up(urn, false);
        assert_eq!(farm.chosen_piece(over, near), None, "the one in hand is");
        farm.cancel();
        // Anywhere up its height, not only at its feet.
        let top = table.centre(BREEDING);
        let over = Some(from_camera(Vec3::new(top.x, 1.2, top.y - 0.2)));
        assert_eq!(farm.chosen_piece(over, BREEDING.entry()), Some(table));
    }

    #[test]
    fn everything_in_the_catalogue_has_a_model_and_its_own_key() {
        let check_icon = |key: &str| {
            let path = format!("assets/farm/ui/build/{key}.webp");
            assert!(std::path::Path::new(&path).is_file(), "{path}");
        };
        for entry in yard::CATALOG {
            check_icon(entry.key);
        }
        for entry in CATALOG {
            let sized = SIZES.contains_key(entry.model);
            assert!(
                sized,
                "run scripts/measure-furniture.py for {}",
                entry.model
            );
        }
        for index in 0..CATALOG.len() {
            let item = Item::at(index).unwrap();
            assert_eq!(Item::named(item.entry().key), Some(item));
            check_icon(&format!("home-{}", item.entry().key));
            let path = item.path();
            assert!(
                std::path::Path::new("assets")
                    .join(path.trim_end_matches("#Scene0"))
                    .is_file(),
                "{path}"
            );
            assert!(matches!(item.entry().w, 1..=6));
            assert!(matches!(item.entry().d, 1..=6));
        }
        for (name, _) in FINISHES.iter().flatten() {
            check_icon(&format!("home-{name}"));
            assert!(std::path::Path::new(&format!("assets/farm/home/{name}.glb")).is_file());
        }
    }

    #[test]
    fn everything_made_to_sit_or_lie_on_is_a_seat() {
        let made_to = ["bed", "bench", "chair", "couch", "seat", "sofa", "stool"];
        for item in (0..CATALOG.len()).filter_map(Item::at) {
            let key = item.entry().key;
            if made_to.iter().any(|end| key.ends_with(end)) && key != "potting-bench" {
                assert!(item.is_seat(), "{key}");
            }
        }
    }

    #[test]
    fn the_door_leads_in_and_back_to_where_the_farmer_stood() {
        let (mut farm, mut farmer) = inside();
        assert!(farm.is_indoors());
        assert_eq!(cell_of(horizontal(farmer.translation)), DOOR + IVec2::X);
        assert_eq!(
            farm.outside(farmer.translation),
            Vec3::new(house_at().x, 0.0, house_at().y)
        );
        assert!(farm.pass_door(&mut farmer));
        assert!(!farm.is_indoors());
        assert_eq!(horizontal(farmer.translation), house_at());
    }

    #[test]
    fn a_new_room_is_empty_and_survives_saving() {
        let home = Home::default();
        assert_eq!(home.pieces().count(), 0);
        let saved = serde_json::to_string(&home).unwrap();
        assert_eq!(serde_json::from_str::<Home>(&saved).unwrap(), home);
    }

    #[test]
    fn every_piece_of_the_first_home_fits_and_can_be_walked_round() {
        let (mut farm, farmer) = inside();
        farm.home = first_home();
        for (key, x, z, _) in FIRST_HOME {
            let there = |piece: &Piece| (piece.item.entry().key, piece.x, piece.z) == (key, x, z);
            assert!(farm.home.pieces().any(|p| there(&p)), "{key} at {x},{z}");
        }
        // No tile of open floor is shut in.
        let at = horizontal(farmer.translation);
        for x in 0..COLUMNS {
            for z in 0..ROWS {
                let cell = IVec2::new(x, z);
                let open = farm.walkable_floor(cell);
                assert!(!open || farm.floor_route(at, cell).is_some(), "{cell}");
            }
        }
    }

    #[test]
    fn a_wall_goes_on_the_line_pointed_at_and_only_its_doorway_lets_through() {
        let (mut farm, farmer) = inside();
        farm.toggle_workshop();
        let from = horizontal(farmer.translation);
        // Right across the room, one length after another without picking it up again.
        farm.pick(item("plaster-wall"));
        for x in (0..COLUMNS).filter(|x| *x != 3) {
            let line = middle(IVec2::new(x, 4)) + Vec2::Y * 0.4;
            farm.point_at(from_camera(Vec3::new(line.x, 0.0, line.y)), false, from);
        }
        assert_eq!(farm.home.pieces().count(), COLUMNS as usize - 1);
        assert_eq!(farm.holding(), Some(item("plaster-wall")));
        let wall = farm
            .home
            .divider([IVec2::new(6, 4), IVec2::new(6, 5)])
            .unwrap();
        let at = farm.home.placed(FARM, wall).translation;
        assert_eq!(
            (at.x, at.z),
            (middle(IVec2::new(6, 4)).x, middle(IVec2::new(6, 4)).y + 0.5)
        );
        // Through the gap, then through a doorway in it, then not at all.
        let far = IVec2::new(9, 1);
        let gap = Piece::new(item("doorway"), IVec2::new(3, 5), 0);
        let through = middle(IVec2::new(3, 4));
        for _ in 0..2 {
            assert!(farm.floor_route(from, far).unwrap().contains(&through));
            farm.home.add(FARM, gap);
        }
        farm.home.remove(gap);
        assert!(
            farm.home
                .add(FARM, Piece::new(item("brick-wall"), IVec2::new(3, 5), 0))
        );
        assert_eq!(farm.floor_route(from, far), None);
        // On foot, the farmer stops short of it.
        let mut at = Vec3::new(middle(far).x, 0.0, middle(IVec2::new(9, 6)).y);
        for _ in 0..200 {
            at = farm.keep_indoors(at, at + Vec3::NEG_Z * 0.05);
        }
        let gap = at.z - (FARM.origin.y + 5.0);
        assert!((GIRTH - 0.05..GIRTH + 0.06).contains(&gap), "{gap}");
        // Nothing stands through a wall, and no wall goes through a table.
        let table = Piece::new(item("table"), IVec2::new(7, 4), 1);
        assert!(!farm.home.fits(FARM, table));
        assert!(
            farm.home
                .fits(FARM, Piece::new(item("table"), IVec2::new(7, 4), 0))
        );
        let mut other = Home::default();
        assert!(other.add(FARM, table) && !other.fits(FARM, wall_at(7, 5)));
    }

    fn wall_at(x: i32, z: i32) -> Piece {
        Piece::new(item("plaster-wall"), IVec2::new(x, z), 0)
    }

    #[test]
    fn the_farmer_walks_down_into_a_sunken_lounge_and_sits_in_it() {
        let (mut farm, farmer) = inside();
        let from = horizontal(farmer.translation);
        let lounge = Piece::new(item("sunken-lounge"), IVec2::new(4, 2), 0);
        assert!(farm.home.add(FARM, lounge));
        // In by the steps, and never over the rim.
        let floor = IVec2::new(5, 4);
        let path = farm.floor_route(from, floor).unwrap();
        assert!(path.contains(&middle(IVec2::new(6, 5))), "{path:?}");
        let low = farm.indoor_floor(middle(floor)).unwrap();
        assert_eq!(low - farm.indoor_floor(from).unwrap(), -pit::DEPTH);
        assert!(
            farm.floor_route(from, IVec2::new(4, 4)).is_none(),
            "a bench is there"
        );
        // Every seat has open floor before it to walk up to, and is the one under its cushion.
        let seats: Vec<Transform> = Pit::of(lounge)
            .unwrap()
            .seats()
            .into_iter()
            .map(|seat| farm.home.placed(FARM, lounge) * seat)
            .collect();
        for at in &seats {
            let cushion = from_camera(at.translation + Vec3::Y * pit::SEAT.height);
            let all = seats.iter().map(|seat| (*seat, &pit::SEAT));
            let Some((_, pointer::Pick::Bench { at: hit, .. })) = pointer::bench(cushion, all)
            else {
                panic!("nothing under {at:?}")
            };
            assert!(
                hit.distance(horizontal(at.translation)) < 0.01,
                "{hit} for {at:?}"
            );
            let before = horizontal(at.translation + at.rotation * Vec3::Z * 0.65);
            assert!(
                farm.floor_route(from, cell_of(before)).is_some(),
                "{before}"
            );
        }
        // Things stand on its floor, and not across its edge or on its steps and benches.
        let set =
            |home: &Home, key, x, z| home.fits(FARM, Piece::new(item(key), IVec2::new(x, z), 0));
        assert!(set(&farm.home, "side-table", 6, 3) && !set(&farm.home, "side-table", 6, 5));
        assert!(!set(&farm.home, "side-table", 4, 3) && !set(&farm.home, "table", 8, 6 - 1));
        let table = Piece::new(item("side-table"), IVec2::new(6, 3), 0);
        assert!(farm.home.add(FARM, table));
        assert_eq!(farm.home.placed(FARM, table).translation.y, -pit::DEPTH);
        assert_eq!(
            farm.home.under(FARM, sunken(IVec2::new(7, 4))),
            Some(lounge)
        );
        // A rail goes round the rim, but not over the steps.
        assert!(farm.home.fits(FARM, wall_at(5, 6)) && !farm.home.fits(FARM, wall_at(6, 6)));
        assert!(farm.home.add(FARM, wall_at(5, 6)));
        // It is all there again after saving, in whatever order it was put down.
        let mut pieces: Vec<Piece> = farm.home.into();
        pieces.reverse();
        assert_eq!(Home::try_from(pieces).unwrap().pieces().count(), 3);
        // It does not go where furniture would hang over its edge, or under the door.
        let mut other = Home::default();
        assert!(other.add(FARM, Piece::new(item("table"), IVec2::new(8, 4), 0)));
        assert!(!other.fits(FARM, lounge));
        let bare = |x, z, turn| {
            Home::default().fits(
                FARM,
                Piece::new(item("sunken-floor"), IVec2::new(x, z), turn),
            )
        };
        assert!(
            !bare(5, 7, 0) && !bare(9, 7, 0) && !bare(10, 3, 0),
            "against a low wall"
        );
        assert!(!bare(5, 0, 2) && bare(5, 0, 0), "no way onto its steps");
    }

    fn sunken(cell: IVec2) -> Ray3d {
        let at = middle(cell);
        from_camera(Vec3::new(at.x, -pit::DEPTH, at.y))
    }

    #[test]
    fn things_on_one_table_do_not_stand_in_each_other() {
        let mut home = Home::default();
        let on = |key, x| Piece::new(item(key), IVec2::new(x, 4), 0);
        home.add(FARM, on("oak-table", 4));
        let (cup, balls) = (on("trophy-cup", 4), on("game-balls", 6));
        home.add(FARM, cup);
        let middle = home.placed(FARM, on("oak-table", 4)).translation;
        assert_eq!(home.placed(FARM, cup).translation.x, middle.x);
        home.add(FARM, balls);
        let [a, b] = [cup, balls].map(|piece| home.placed(FARM, piece).translation);
        assert!((a.distance(b) - 2.0).abs() < 0.001 && a.y > 0.7, "{a} {b}");
    }

    #[test]
    fn an_old_hex_room_starts_over_without_losing_the_save() {
        let old = r#"[{"item":"bed","q":0,"r":0,"turn":0},{"item":"chair","q":1,"r":0,"turn":0}]"#;
        assert_eq!(serde_json::from_str::<Home>(old).unwrap(), Home::default());
    }

    #[test]
    fn sign_caption_moves_with_the_piece() {
        let item = item("sidewalk-sign");
        let mut original = Piece::new(item, IVec2::ZERO, 0);
        original.caption = Some("Orchard".to_string().try_into().unwrap());
        let held = Held {
            item,
            turn: 1,
            from: Some(original),
            aim: None,
        };
        let moved = held.piece((IVec2::ONE, 1));
        assert_eq!(moved.caption, original.caption);
        assert_eq!(Piece::new(item, IVec2::ZERO, 0).caption, None);
    }

    #[test]
    fn a_piece_is_moved_and_put_back_on_cancel() {
        let (mut farm, farmer) = inside();
        let at = horizontal(farmer.translation);
        let bed = IVec2::new(0, 0);
        farm.home
            .add(FARM, Piece::new(item("lamp"), IVec2::new(2, 2), 0));
        farm.indoors.workshop = true;
        farm.point_at(down_on(IVec2::new(2, 2)), false, at);
        assert_eq!(top_of(&farm, IVec2::new(2, 2)), None);
        assert_eq!(farm.kept_home().pieces().count(), 1);
        farm.cancel();
        assert_eq!(top_of(&farm, IVec2::new(2, 2)), Some("lamp"));
        farm.point_at(down_on(IVec2::new(2, 2)), false, at);
        farm.point_at(down_on(IVec2::new(3, 3)), false, at);
        assert_eq!(top_of(&farm, IVec2::new(3, 3)), Some("lamp"));
        assert_eq!(top_of(&farm, bed), None);
    }

    #[test]
    fn square_furniture_covers_whole_tiles_and_turns() {
        let mut home = Home::default();
        let bed = Piece::new(item("bed"), IVec2::new(4, 3), 0);
        assert_eq!(bed.span(), IVec2::new(2, 2));
        assert_eq!(bed.cells().count(), 4);
        assert!(home.add(FARM, bed));
        let table = Piece::new(item("table"), IVec2::new(4, 6), 1);
        assert_eq!(table.span(), IVec2::new(1, 2));
        assert!(home.add(FARM, table));
        // A tile the turned table no longer covers can take a chair.
        assert!(home.add(FARM, Piece::new(item("chair"), IVec2::new(5, 6), 0)));
        assert!(!home.add(FARM, Piece::new(item("chair"), IVec2::new(5, 6), 0)));
        assert!(!home.add(FARM, Piece::new(item("bed"), IVec2::new(4, 3), 0)));
    }

    #[test]
    fn small_things_stand_on_a_table_and_nothing_else() {
        let (mut farm, farmer) = inside();
        let at = horizontal(farmer.translation);
        farm.indoors.workshop = true;
        let table = IVec2::new(2, 2);
        farm.home.add(FARM, Piece::new(item("table"), table, 0));
        farm.pick(item("lantern"));
        let top = middle(table);
        farm.point_at(from_camera(Vec3::new(top.x, 0.76, top.y)), false, at);
        let lantern = farm.home.on(table, Layer::Top).unwrap();
        assert!(farm.home.placed(FARM, lantern).translation.y > 0.7);
        farm.pick(item("fern"));
        farm.set_down((IVec2::new(6, 6), 0), at);
        assert_eq!(top_of(&farm, IVec2::new(6, 6)), Some("fern"));
        let saved = serde_json::to_string(&farm.kept_home()).unwrap();
        assert!(serde_json::from_str::<Home>(&saved).is_ok());
    }

    #[test]
    fn pictures_hang_on_tall_walls_but_not_over_windows() {
        let (mut farm, farmer) = inside();
        let at = horizontal(farmer.translation);
        farm.indoors.workshop = true;
        let (cell, side) = panels().find(|(cell, side)| !window(*cell, *side)).unwrap();
        let (glazed, window_side) = panels().find(|(cell, side)| window(*cell, *side)).unwrap();
        farm.pick(item("poster-bloom"));
        farm.set_down((glazed, window_side), at);
        assert!(farm.holding().is_some());
        // Point at the middle of the panel itself.
        let (wall, _) = wall_face(cell, side);
        farm.point_at(from_camera(Vec3::new(wall.x, 1.2, wall.y)), false, at);
        assert!(farm.holding().is_none());
        assert_eq!(farm.home.hung(cell, side).map(|p| p.cell()), Some(cell));
        // The west wall turns its pieces to face into the room.
        let (west, west_side) = panels()
            .find(|(cell, side)| *side == WEST && !window(*cell, *side))
            .unwrap();
        farm.pick(item("poster-tide"));
        let (wall, _) = wall_face(west, west_side);
        farm.point_at(from_camera(Vec3::new(wall.x, 1.2, wall.y)), false, at);
        let hung = farm.home.hung(west, west_side).unwrap();
        let rotation = farm.home.placed(FARM, hung).rotation;
        assert!((rotation * Vec3::Z).x > 0.9);
    }

    #[test]
    fn a_finger_aims_first_and_places_on_the_button() {
        let (mut farm, farmer) = inside();
        let at = horizontal(farmer.translation);
        farm.indoors.workshop = true;
        let spot = IVec2::new(1, 7);
        farm.pick(item("stool"));
        farm.point_at(down_on(spot), true, at);
        assert!(farm.aimed());
        assert_eq!(top_of(&farm, spot), None);
        farm.set_down((spot, 0), at);
        assert_eq!(top_of(&farm, spot), Some("stool"));
    }

    #[test]
    fn stepping_to_the_outdoor_pieces_keeps_the_workshop_open() {
        let (mut farm, _) = inside();
        farm.indoors.workshop = true;
        farm.step_yard(1);
        let first = farm.carrying_yard().unwrap();
        assert!(farm.decorating());
        farm.step_yard(1);
        assert_ne!(farm.carrying_yard(), Some(first));
        // Choosing a room piece lets the outdoor one go.
        farm.pick(item("chair"));
        assert!(farm.carrying_yard().is_none());
        assert!(farm.decorating());
    }

    #[test]
    fn build_from_the_door_and_furnish_the_centre_but_keep_the_exit_clear() {
        let (mut farm, _) = inside();
        farm.toggle_workshop();
        assert!(farm.decorating());
        let away = middle(IVec2::new(1, 8));
        farm.pick(item("plant"));
        farm.set_down((CENTRE, 0), away);
        assert_eq!(top_of(&farm, CENTRE), Some("plant"));
        farm.pick(item("plant"));
        farm.set_down((DOOR, 0), away);
        assert_eq!(top_of(&farm, DOOR), None);
        farm.pick(item("rug"));
        farm.set_down((DOOR - IVec2::Y, 0), away);
        assert_eq!(top_of(&farm, DOOR), Some("rug"));
    }

    #[test]
    fn straight_aisle_needs_both_sides_of_the_seam_clear() {
        let (mut farm, _) = inside();
        let column = DOOR.x - 2;
        let from = middle(IVec2::new(column, DOOR.y));
        let to = IVec2::new(column, 0);
        assert_eq!(farm.floor_route(from, to), Some(vec![middle(to)]));
        farm.home
            .add(FARM, Piece::new(item("chair"), IVec2::new(column, 4), 0));
        let detour = farm.floor_route(from, to).unwrap();
        assert!(detour.len() > 1);
        assert!(
            detour
                .iter()
                .all(|point| farm.walkable_floor(cell_of(*point)))
        );
    }

    #[test]
    fn walking_goes_round_the_furniture() {
        let (mut farm, farmer) = inside();
        assert!(farm.walkable_floor(CENTRE));
        assert!(farm.home.add(FARM, Piece::new(item("plant"), CENTRE, 0)));
        let at = horizontal(farmer.translation);
        let path = farm.floor_route(at, IVec2::new(DOOR.x, 0)).unwrap();
        assert!(path.iter().all(|step| farm.walkable_floor(cell_of(*step))));
        assert_eq!(cell_of(path[0]), IVec2::new(DOOR.x, 0));
        assert!(farm.floor_route(at, CENTRE).is_none());
        let wall = Vec3::new(ORIGIN.x - 0.8, 0.0, ORIGIN.y);
        let beside = Vec3::new(ORIGIN.x + 0.2, 0.0, ORIGIN.y + 0.5);
        assert_ne!(farm.keep_indoors(beside, wall), wall);
    }

    #[test]
    fn the_big_greenhouse_can_be_entered_and_its_table_worked_at() {
        let mut farm = Farm::default();
        let door = farm.sites.door(super::super::Site::Greenhouse);
        assert!(farm.at_door(door));
        assert_eq!(farm.breeding_room.pieces().count(), 13, "every piece fits");
        let mut farmer = Transform::from_xyz(door.x, 0.0, door.y);
        assert!(farm.pass_door(&mut farmer));
        assert_eq!(farm.indoors.room, Room::Breeding);
        let table = farm
            .breeding_room
            .pieces()
            .find(|piece| piece.item.is_breeding_table())
            .unwrap();
        let front = table.centre(BREEDING) + Vec2::new(0.0, 1.1);
        farm.tend_table(front);
        assert!(farm.bench);
        farm.bench = false;
        assert!(farm.pass_door(&mut farmer));
        assert!(!farm.is_indoors());
    }
}
