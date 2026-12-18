//! Building on the grounds, one piece at a time on a square grid: floors in the squares,
//! walls along their edges, windows and doors set into walls, and roofs over floors. Every
//! piece has its own material and can be raised to the next one. Going in takes the roof and
//! the near walls away, and a door swings open as the farmer reaches it.

use std::collections::HashSet;

use bevy::{ecs::system::SystemParam, prelude::*};
use serde::{Deserialize, Serialize};

use super::{
    Farm, PLOT_ORIGIN, assembly,
    clearing::Materials,
    grid,
    home::{Home, Layout},
    pointer, solid,
    tables::Table,
    yard,
};
use crate::world::relief;

/// The side of one square of floor.
pub(super) const CELL: f32 = 0.92;
/// The models in `assets/farm/house` are made to these; see `scripts/model-house.py`.
const WALL: f32 = 2.125;
const THICK: f32 = 0.12;
/// Where a door leaf hangs, either side of the middle of its wall.
const HINGE: f32 = 0.29;
/// The most squares a roof spans across its ridge, and along it.
const ACROSS: i32 = 6;
const ALONG: i32 = 10;
/// The most floors, walls and roofs on the farm.
const MOST: [usize; 3] = [400, 600, 60];

/// A choice of how a piece is made, listed once: its key names the models in
/// `assets/farm/house` and its picture in the build bar. The first is what building starts
/// with, and upgrading a piece takes it one along the list. A new one is a line here and, for
/// all but a roof shape, an entry in `scripts/model-house.py`.
macro_rules! styles {
    ($(#[$doc:meta])* $style:ident, $picture:literal, $($one:ident $key:literal $name:literal,)+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub(crate) enum $style {
            $($one,)+
        }

        impl $style {
            pub(super) const ALL: &[Self] = &[$(Self::$one),+];

            pub(super) fn name(self) -> &'static str {
                match self {
                    $(Self::$one => $name,)+
                }
            }

            pub(super) fn picture(self) -> &'static str {
                match self {
                    $(Self::$one => concat!($picture, $key),)+
                }
            }

            // A roof shape picks no model of its own.
            #[allow(dead_code)]
            fn key(self) -> &'static str {
                match self {
                    $(Self::$one => $key,)+
                }
            }

            #[allow(dead_code)]
            fn rank(self) -> usize {
                Self::ALL.iter().position(|other| *other == self).unwrap_or_default()
            }
        }

        impl Default for $style {
            fn default() -> Self {
                Self::ALL[0]
            }
        }
    };
}

styles! {
    /// What a floor is laid in.
    Floors, "house-floor-",
    Plank "plank" "Plank floor",
    Walnut "walnut" "Walnut floor",
    Flagstone "flagstone" "Flagstone floor",
    Brick "brick" "Brick floor",
    Tile "tile" "Tiled floor",
}

styles! {
    /// What a wall is made of. Glass comes last: it is a choice, not an upgrade.
    Walls, "house-walls-",
    Timber "timber" "Timber wall",
    Log "log" "Log wall",
    Painted "painted" "Painted board wall",
    Plaster "plaster" "Plaster wall",
    HalfTimber "halftimber" "Half-timbered wall",
    Brick "brick" "Brick wall",
    Stone "stone" "Stone wall",
    Sandstone "sandstone" "Sandstone wall",
    Bluestone "bluestone" "Bluestone wall",
    Glass "glass" "Glass wall",
}

styles! {
    /// What a roof is covered in. Glass comes last, as with walls.
    Roofing, "house-roof-",
    Thatch "thatch" "Thatch roof",
    Clay "clay" "Clay tile roof",
    Red "red" "Red roof",
    Green "green" "Green roof",
    Slate "slate" "Slate roof",
    Glass "glass" "Glass roof",
}

styles! {
    /// The shape of a roof.
    RoofShape, "house-shape-",
    Gable "gable" "Gable roof shape",
    Hip "hip" "Hip roof shape",
    Flat "flat" "Flat roof shape",
}

styles! {
    /// How a window is framed.
    Windows, "house-window-",
    Cottage "cottage" "Shuttered window",
    Arched "arched" "Arched window",
    Round "round" "Round window",
    Wide "wide" "Wide window",
}

styles! {
    /// The kind of door.
    Doors, "house-door-",
    Plank "plank" "Porch door",
    Glazed "glazed" "Glazed door",
    Arched "arched" "Arched door",
    Double "double" "Double door",
}

/// Wood, stone and fiber.
type Cost = [u32; 3];

/// A cost as the build bar words it.
fn cost_words(cost: Cost) -> String {
    let parts: Vec<String> = cost
        .into_iter()
        .zip(["wood", "stone", "fiber"])
        .filter(|(amount, _)| *amount > 0)
        .map(|(amount, name)| format!("{amount} {name}"))
        .collect();
    parts.join(", ")
}

impl Floors {
    fn cost(self) -> Cost {
        match self {
            Self::Plank => [1, 0, 0],
            Self::Walnut => [2, 0, 0],
            Self::Flagstone => [0, 2, 0],
            Self::Brick => [0, 3, 0],
            Self::Tile => [0, 4, 0],
        }
    }
}

impl Walls {
    fn cost(self) -> Cost {
        match self {
            Self::Timber => [2, 0, 0],
            Self::Log => [3, 0, 0],
            Self::Painted => [3, 0, 1],
            Self::Plaster => [2, 1, 1],
            Self::HalfTimber => [3, 1, 1],
            Self::Brick => [0, 4, 0],
            Self::Stone => [0, 5, 0],
            Self::Sandstone => [0, 6, 0],
            Self::Bluestone => [0, 7, 0],
            Self::Glass => [1, 3, 0],
        }
    }
}

impl Roofing {
    /// For each square covered.
    fn cost(self) -> Cost {
        match self {
            Self::Thatch => [0, 0, 1],
            Self::Clay => [0, 1, 0],
            Self::Red => [1, 1, 0],
            Self::Green => [1, 2, 0],
            Self::Slate => [0, 3, 0],
            Self::Glass => [1, 2, 0],
        }
    }
}

impl Fitting {
    /// On top of the wall it is set in.
    fn cost(self) -> Cost {
        match self {
            Self::None => [0, 0, 0],
            Self::Window(_) => [1, 0, 0],
            Self::Door(_) => [2, 0, 0],
        }
    }
}

/// What was last used of each, for the pieces that take their cue from another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Look {
    pub(super) walls: Walls,
    pub(super) roof: Roofing,
    pub(super) shape: RoofShape,
}

/// A piece as taken in hand from the build bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Floor(Floors),
    Walls(Walls),
    Window(Windows),
    Door(Doors),
    Roof(Roofing),
    Shape(RoofShape),
}

impl Style {
    /// Every one, in the order the build bar offers them.
    pub(super) fn all() -> impl Iterator<Item = Self> {
        let floors = Floors::ALL.iter().copied().map(Self::Floor);
        let walls = Walls::ALL.iter().copied().map(Self::Walls);
        let windows = Windows::ALL.iter().copied().map(Self::Window);
        let doors = Doors::ALL.iter().copied().map(Self::Door);
        let roofs = Roofing::ALL.iter().copied().map(Self::Roof);
        let shapes = RoofShape::ALL.iter().copied().map(Self::Shape);
        floors
            .chain(walls)
            .chain(windows)
            .chain(doors)
            .chain(roofs)
            .chain(shapes)
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Floor(floor) => floor.name(),
            Self::Walls(walls) => walls.name(),
            Self::Window(window) => window.name(),
            Self::Door(door) => door.name(),
            Self::Roof(roof) => roof.name(),
            Self::Shape(shape) => shape.name(),
        }
    }

    pub(super) fn picture(self) -> &'static str {
        match self {
            Self::Floor(floor) => floor.picture(),
            Self::Walls(walls) => walls.picture(),
            Self::Window(window) => window.picture(),
            Self::Door(door) => door.picture(),
            Self::Roof(roof) => roof.picture(),
            Self::Shape(shape) => shape.picture(),
        }
    }

    pub(super) fn remember(self, look: &mut Look) {
        match self {
            Self::Walls(walls) => look.walls = walls,
            Self::Roof(roof) => look.roof = roof,
            Self::Shape(shape) => look.shape = shape,
            Self::Floor(_) | Self::Window(_) | Self::Door(_) => {}
        }
    }

    /// What a piece in this material takes, as the build bar words it. A shape takes nothing
    /// of its own.
    pub(super) fn price(self) -> String {
        let (cost, each) = match self {
            Self::Floor(floor) => (floor.cost(), ""),
            Self::Walls(walls) => (walls.cost(), ""),
            Self::Window(window) => (Fitting::Window(window).cost(), ""),
            Self::Door(door) => (Fitting::Door(door).cost(), ""),
            Self::Roof(roof) => (roof.cost(), " a square"),
            Self::Shape(_) => return String::new(),
        };
        format!("{}{each}", cost_words(cost))
    }

    /// Whether it is put up by marking out a rectangle.
    pub(super) fn roofing(self) -> bool {
        matches!(self, Self::Roof(_) | Self::Shape(_))
    }
}

/// One side of a square of the grid: the corner it starts from, and whether it runs south
/// from there rather than east.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Edge {
    node: IVec2,
    upright: bool,
}

impl Edge {
    /// The edge nearest a point of the ground.
    pub(super) fn near(at: Vec2) -> Self {
        let grid = at / CELL;
        let off = (grid - grid.round()).abs();
        let upright = off.x < off.y;
        let node = if upright {
            Vec2::new(grid.x.round(), grid.y.floor())
        } else {
            Vec2::new(grid.x.floor(), grid.y.round())
        };
        Self {
            node: node.as_ivec2(),
            upright,
        }
    }

    fn way(self) -> Vec2 {
        if self.upright { Vec2::Y } else { Vec2::X }
    }

    pub(super) fn middle(self) -> Vec2 {
        self.node.as_vec2() * CELL + self.way() * (CELL / 2.0)
    }

    /// Half the ground it stands on.
    pub(super) fn half(self) -> Vec2 {
        self.way() * (CELL / 2.0) + self.way().perp().abs() * (THICK / 2.0)
    }

    /// The square to its north or west, which it screens from the camera.
    fn screens(self) -> IVec2 {
        self.node - self.way().perp().abs().as_ivec2()
    }
}

/// The square under a point of the ground.
pub(super) fn square(at: Vec2) -> IVec2 {
    (at / CELL).floor().as_ivec2()
}

/// The middle of a square.
pub(super) fn centre(square: IVec2) -> Vec2 {
    (square.as_vec2() + 0.5) * CELL
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Floor {
    at: IVec2,
    of: Floors,
}

/// What is set into a wall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Fitting {
    #[default]
    None,
    Window(Windows),
    Door(Doors),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Wall {
    edge: Edge,
    of: Walls,
    #[serde(default)]
    fitting: Fitting,
}

impl Wall {
    fn door(self) -> bool {
        matches!(self.fitting, Fitting::Door(_))
    }
}

/// A roof over a rectangle of squares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Roof {
    /// The north-west square.
    at: IVec2,
    size: IVec2,
    of: Roofing,
    shape: RoofShape,
}

impl Roof {
    fn holds(self, square: IVec2) -> bool {
        let at = square - self.at;
        at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all()
    }

    fn overlaps(self, other: Self) -> bool {
        self.at.cmplt(other.at + other.size).all() && other.at.cmplt(self.at + self.size).all()
    }
}

/// The squares from one corner to the other, both included.
fn between(from: IVec2, to: IVec2) -> impl Iterator<Item = IVec2> {
    let (low, high) = (from.min(to), from.max(to));
    (low.y..=high.y).flat_map(move |y| (low.x..=high.x).map(move |x| IVec2::new(x, y)))
}

/// Everything built on the farm.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Houses {
    floors: Vec<Floor>,
    walls: Vec<Wall>,
    roofs: Vec<Roof>,
    glasshouses: Vec<Glasshouse>,
}

/// How far outside a slab `at` is; below zero once inside.
fn gap(at: Vec2, half: Vec2) -> f32 {
    let out = at.abs() - half;
    out.max(Vec2::ZERO).length() + out.max_element().min(0.0)
}

impl Houses {
    /// Whether `at` is on any floor or wall, or within `by` of one.
    pub(crate) fn covers(&self, at: Vec2, by: f32) -> bool {
        self.floors.iter().any(|floor| {
            (at - centre(floor.at))
                .abs()
                .cmple(Vec2::splat(CELL / 2.0 + by))
                .all()
        }) || self
            .walls
            .iter()
            .any(|wall| gap(at - wall.edge.middle(), wall.edge.half()) <= by)
    }

    /// The ground each floor and wall takes, corner to corner.
    pub(crate) fn bounds(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        let floors = self
            .floors
            .iter()
            .map(|floor| (centre(floor.at), Vec2::splat(CELL / 2.0)));
        let walls = self
            .walls
            .iter()
            .map(|wall| (wall.edge.middle(), wall.edge.half()));
        floors
            .chain(walls)
            .map(|(middle, half)| (middle - half - 0.2, middle + half + 0.2))
    }

    /// Everything that went into what stands here. Taking a piece down gives its share back.
    pub(super) fn cost(&self) -> Cost {
        let floors = self.floors.iter().map(|floor| floor.of.cost());
        let walls = self
            .walls
            .iter()
            .flat_map(|wall| [wall.of.cost(), wall.fitting.cost()]);
        let roofs = self.roofs.iter().map(|roof| {
            let squares = roof.size.element_product().unsigned_abs();
            roof.of.cost().map(|each| each * squares)
        });
        floors.chain(walls).chain(roofs).fold([0; 3], |sum, cost| {
            std::array::from_fn(|i| sum[i] + cost[i])
        })
    }

    pub(super) fn is_empty(&self) -> bool {
        self.floors.is_empty() && self.walls.is_empty() && self.roofs.is_empty()
    }

    pub(super) fn floor(&self, square: IVec2) -> Option<Floors> {
        self.floors
            .iter()
            .find(|floor| floor.at == square)
            .map(|floor| floor.of)
    }

    pub(super) fn walled(&self, edge: Edge) -> bool {
        self.walls.iter().any(|wall| wall.edge == edge)
    }

    pub(super) fn roofed(&self, square: IVec2) -> bool {
        self.roofs.iter().any(|roof| roof.holds(square))
    }

    /// The largest rectangle of floor round `square` that no roof covers yet.
    fn fitted(&self, square: IVec2) -> Option<(IVec2, IVec2)> {
        let bare = |at: IVec2| self.floor(at).is_some() && !self.roofed(at);
        if !bare(square) {
            return None;
        }
        let mut best = (square, IVec2::ONE);
        for left in 0..ALONG {
            for top in 0..ALONG {
                let from = square - IVec2::new(left, top);
                if !between(from, square).all(bare) {
                    continue;
                }
                for width in left + 1..=ALONG {
                    for depth in top + 1..=ALONG {
                        let size = IVec2::new(width, depth);
                        let fits = size.min_element() <= ACROSS
                            && between(from, from + size - 1).all(bare);
                        if fits && size.element_product() > best.1.element_product() {
                            best = (from, size);
                        }
                    }
                }
            }
        }
        Some(best)
    }

    /// Sets down the piece in hand. A floor or wall goes on `square` or `edge`; a roof spans
    /// from `from` to `square`, or, pressed without dragging, fits the floor or remakes the
    /// roof there. False when nothing changed.
    pub(super) fn place(
        &mut self,
        style: Style,
        square: IVec2,
        edge: Edge,
        from: IVec2,
        look: Look,
    ) -> bool {
        let before = self.clone();
        match style {
            Style::Floor(of) => {
                let room = self.floors.len() < MOST[0];
                match self.floors.iter_mut().find(|floor| floor.at == square) {
                    Some(floor) => floor.of = of,
                    None if room => self.floors.push(Floor { at: square, of }),
                    None => {}
                }
            }
            Style::Walls(of) => self.stand(edge, of, |wall| wall.of = of),
            Style::Window(window) => self.stand(edge, look.walls, |wall| {
                wall.fitting = Fitting::Window(window);
            }),
            Style::Door(door) => self.stand(edge, look.walls, |wall| {
                wall.fitting = Fitting::Door(door);
            }),
            Style::Roof(_) | Style::Shape(_) => {
                let standing = self.roofs.iter_mut().find(|roof| roof.holds(square));
                if from == square
                    && let Some(roof) = standing
                {
                    match style {
                        Style::Roof(of) => roof.of = of,
                        Style::Shape(shape) => roof.shape = shape,
                        _ => {}
                    }
                } else {
                    let span = if from == square {
                        self.fitted(square)
                    } else {
                        Some((from.min(square), (from - square).abs() + 1))
                    };
                    if let Some((at, size)) = span {
                        let roof = Roof {
                            at,
                            size,
                            of: look.roof,
                            shape: look.shape,
                        };
                        let fits = size.min_element() <= ACROSS
                            && size.max_element() <= ALONG
                            && between(at, at + size - 1).all(|at| self.floor(at).is_some())
                            && !self.roofs.iter().any(|other| roof.overlaps(*other));
                        if fits && self.roofs.len() < MOST[2] {
                            self.roofs.push(roof);
                        }
                    }
                }
            }
        }
        self.keep_whole();
        *self != before
    }

    /// Changes the wall on `edge`, standing one of `of` first where there is none.
    fn stand(&mut self, edge: Edge, of: Walls, change: impl Fn(&mut Wall)) {
        if !self.walled(edge) {
            if self.walls.len() >= MOST[1] {
                return;
            }
            self.walls.push(Wall {
                edge,
                of,
                fitting: Fitting::None,
            });
        }
        if let Some(wall) = self.walls.iter_mut().find(|wall| wall.edge == edge) {
            change(wall);
        }
    }

    /// The piece a line into the world, and the ground it ends on, points at: a roof when
    /// those are showing, else a wall, else a floor.
    pub(super) fn aimed(&self, ray: Option<Ray3d>, at: Option<Vec2>, roofs: bool) -> Option<Target> {
        if let Some(ray) = ray {
            // Taken where it crosses the eaves, so the walls below stay reachable.
            let roof = roofs.then(|| self.roofs.iter()).into_iter().flatten().find(|roof| {
                let low = roof.at.as_vec2() * CELL;
                let eaves = relief::footing(low) + WALL + 0.25;
                let reach = (eaves - ray.origin.y) / ray.direction.y;
                let hit = ray.get_point(reach);
                reach > 0.0 && roof.holds(square(Vec2::new(hit.x, hit.z)))
            });
            if let Some(roof) = roof {
                return Some(Target::Roof(roof.at));
            }
        }
        ray.and_then(|ray| self.under(ray))
            .map(Target::Wall)
            .or_else(|| {
                let at = at?;
                let edge = Edge::near(at);
                let close = gap(at - edge.middle(), edge.half()) < 0.15;
                if close && self.walled(edge) {
                    Some(Target::Wall(edge))
                } else {
                    self.floor(square(at)).map(|_| Target::Floor(square(at)))
                }
            })
    }

    /// The standing wall a line into the world meets first.
    pub(super) fn under(&self, ray: Ray3d) -> Option<Edge> {
        self.walls
            .iter()
            .filter_map(|wall| {
                let near = pointer::entry(ray, wall.edge.middle(), wall.edge.half(), WALL)?;
                Some((near, wall.edge))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, edge)| edge)
    }

    pub(super) fn remove(&mut self, target: Target) {
        match target {
            Target::Floor(at) => self.floors.retain(|floor| floor.at != at),
            Target::Wall(edge) => self.walls.retain(|wall| wall.edge != edge),
            Target::Roof(at) => self.roofs.retain(|roof| roof.at != at),
        }
        self.keep_whole();
    }

    /// Raises a piece to the next material. False at the best there is.
    pub(super) fn upgrade(&mut self, target: Target) -> bool {
        fn next<T: Copy + PartialEq>(of: &mut T, all: &[T], glass: Option<T>) -> bool {
            let at = all.iter().position(|other| other == of).unwrap_or_default();
            let after = all.get(at + 1).copied().filter(|after| Some(*after) != glass);
            after.is_some_and(|after| {
                *of = after;
                true
            })
        }
        match target {
            Target::Floor(at) => self
                .floors
                .iter_mut()
                .find(|floor| floor.at == at)
                .is_some_and(|floor| next(&mut floor.of, Floors::ALL, None)),
            Target::Wall(edge) => self
                .walls
                .iter_mut()
                .find(|wall| wall.edge == edge)
                .is_some_and(|wall| next(&mut wall.of, Walls::ALL, Some(Walls::Glass))),
            Target::Roof(at) => self
                .roofs
                .iter_mut()
                .find(|roof| roof.at == at)
                .is_some_and(|roof| next(&mut roof.of, Roofing::ALL, Some(Roofing::Glass))),
        }
    }

    /// Whether something `girth` round at `at` would stand in a wall or a doorway.
    pub(super) fn in_wall(&self, at: Vec2, girth: f32) -> bool {
        self.walls.iter().any(|wall| {
            if wall.door() && !self.sealed_edge(wall.edge) {
                at.distance(wall.edge.middle()) < girth + 0.2
            } else {
                gap(at - wall.edge.middle(), wall.edge.half()) < girth
            }
        })
    }

    /// The walls as slabs, middle then half size, leaving doorways open.
    fn slabs(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.walls
            .iter()
            .filter(|wall| !wall.door() || self.sealed_edge(wall.edge))
            .map(|wall| (wall.edge.middle(), wall.edge.half()))
    }

    /// Whether a walker at `at` is in a wall.
    pub(super) fn walls_cover(&self, at: Vec2) -> bool {
        self.slabs()
            .any(|(middle, half)| gap(at - middle, half) < solid::BODY)
    }

    /// Whether a step goes further into a wall. Stepping back out is always allowed.
    pub(super) fn stops(&self, from: Vec2, to: Vec2) -> bool {
        self.slabs().any(|(middle, half)| {
            let near = gap(to - middle, half);
            near < solid::BODY && near < gap(from - middle, half)
        })
    }

    /// The floor joined to the square under `at`: the building someone there is inside.
    fn around(&self, at: Vec2) -> HashSet<IVec2> {
        let floors: HashSet<IVec2> = self.floors.iter().map(|floor| floor.at).collect();
        let mut found = HashSet::new();
        let mut next = vec![square(at)];
        while let Some(at) = next.pop() {
            if floors.contains(&at) && found.insert(at) {
                next.extend([IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|by| at + by));
            }
        }
        found
    }
}

/// A piece as pointed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Floor(IVec2),
    Wall(Edge),
    /// The roof by its north-west square.
    Roof(IVec2),
}

/// A greenhouse standing on the farm. It is built of the same pieces as any building, but
/// its door is entered into a room of its own, where its nursery tables and decorations are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Glasshouse {
    kind: u8,
    /// The square its middle is on, and whether a quarter turn swapped its sides.
    at: IVec2,
    turn: u8,
    #[serde(with = "super::home::loose")]
    pub(super) home: Home,
    pub(super) sown: Vec<Table>,
}

/// How near its door the farmer has to stand to go in.
const AT_GLASS_DOOR: f32 = 1.9;

impl Glasshouse {
    fn greenhouse(&self) -> Greenhouse {
        GREENHOUSES[usize::from(self.kind).min(GREENHOUSES.len() - 1)]
    }

    fn footprint(&self) -> IVec2 {
        self.greenhouse().footprint(self.turn)
    }

    /// The north-west square of its floor.
    pub(super) fn corner(&self) -> IVec2 {
        self.at - self.footprint() / 2
    }

    /// The wall with the door in it, in the middle of the south side.
    fn door(&self) -> Edge {
        let size = self.footprint();
        Edge {
            node: self.at - size / 2 + IVec2::new(size.x / 2, size.y),
            upright: false,
        }
    }

    #[cfg(test)]
    pub(super) fn door_at(&self) -> Vec2 {
        self.door().middle()
    }

    /// The room it opens onto, the `index`th of the farm's greenhouses.
    pub(super) fn layout(&self, index: usize) -> Layout {
        Layout::greenhouse(index, self.footprint(), self.greenhouse().tables)
    }

    /// Its door and every floor are still standing.
    fn whole(&self, houses: &Houses) -> bool {
        let size = self.footprint();
        let corner = self.at - size / 2;
        houses.walls.iter().any(|wall| wall.edge == self.door() && wall.door())
            && between(corner, corner + size - 1).all(|at| houses.floor(at).is_some())
    }
}

/// A glass building ready to set down: a plank floor, glass walls with a glazed door in the
/// south middle, and a glass roof. Bigger ones have room for more nursery tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Greenhouse {
    name: &'static str,
    key: &'static str,
    /// Squares across and deep, before it is turned.
    size: IVec2,
    /// Nursery tables its room has space for.
    tables: usize,
}

pub(super) const GREENHOUSES: [Greenhouse; 4] = [
    Greenhouse {
        name: "Cold frame 4×4",
        key: "greenhouse-4x4",
        size: IVec2::new(4, 4),
        tables: 1,
    },
    Greenhouse {
        name: "Lean-to 8×4",
        key: "greenhouse-8x4",
        size: IVec2::new(8, 4),
        tables: 2,
    },
    Greenhouse {
        name: "Garden house 8×6",
        key: "greenhouse-8x6",
        size: IVec2::new(8, 6),
        tables: 3,
    },
    Greenhouse {
        name: "Conservatory 10×6",
        key: "greenhouse-10x6",
        size: IVec2::new(10, 6),
        tables: 4,
    },
];

/// Seedlings one nursery table holds.
pub(super) const TABLE_SLOTS: usize = 6;

impl Greenhouse {
    /// Squares across and deep once turned: a quarter turn swaps them.
    pub(super) fn footprint(self, turn: u8) -> IVec2 {
        if turn % 2 == 1 {
            self.size.yx()
        } else {
            self.size
        }
    }

    pub(super) fn picture(self) -> &'static str {
        self.key
    }

    /// How many nursery tables it has room for.
    pub(super) fn tables(self) -> usize {
        self.tables
    }

    /// What it is called in the build bar, with its price and what it holds.
    pub(super) fn label(self) -> String {
        let cost = self.raise(IVec2::ZERO, 0).cost();
        let tables = self.tables();
        format!(
            "{} · {tables} {} · {} · {}",
            self.name,
            if tables == 1 { "table" } else { "tables" },
            format_args!("{} seedlings", tables * TABLE_SLOTS),
            cost_words(cost)
        )
    }

    pub(super) fn name(self) -> &'static str {
        self.name
    }

    /// The whole building with its middle on `square`.
    pub(super) fn raise(self, square: IVec2, turn: u8) -> Houses {
        let size = self.footprint(turn);
        let corner = square - size / 2;
        let mut houses = Houses::default();
        for at in between(corner, corner + size - 1) {
            houses.floors.push(Floor {
                at,
                of: Floors::Plank,
            });
        }
        let wall = |node: IVec2, upright: bool, fitting| Wall {
            edge: Edge { node, upright },
            of: Walls::Glass,
            fitting,
        };
        for x in 0..size.x {
            let door = if x == size.x / 2 {
                Fitting::Door(Doors::Glazed)
            } else {
                Fitting::None
            };
            houses
                .walls
                .push(wall(corner + IVec2::new(x, 0), false, Fitting::None));
            houses
                .walls
                .push(wall(corner + IVec2::new(x, size.y), false, door));
        }
        for y in 0..size.y {
            houses
                .walls
                .push(wall(corner + IVec2::new(0, y), true, Fitting::None));
            houses
                .walls
                .push(wall(corner + IVec2::new(size.x, y), true, Fitting::None));
        }
        houses.roofs.push(Roof {
            at: corner,
            size,
            of: Roofing::Glass,
            shape: RoofShape::Gable,
        });
        houses.glasshouses.push(Glasshouse {
            kind: GREENHOUSES
                .iter()
                .position(|other| *other == self)
                .unwrap_or_default() as u8,
            at: square,
            turn: turn % 2,
            home: Home::default(),
            sown: Vec::new(),
        });
        houses
    }
}

impl Houses {
    /// Adds a greenhouse where nothing stands yet. False when it cannot go there.
    pub(super) fn add_greenhouse(
        &mut self,
        greenhouse: Greenhouse,
        square: IVec2,
        turn: u8,
    ) -> bool {
        let built = greenhouse.raise(square, turn);
        let free = built
            .floors
            .iter()
            .all(|floor| self.floor(floor.at).is_none())
            && built.walls.iter().all(|wall| !self.walled(wall.edge))
            && built
                .roofs
                .iter()
                .all(|new| !self.roofs.iter().any(|old| new.overlaps(*old)));
        let room = self.floors.len() + built.floors.len() <= MOST[0]
            && self.walls.len() + built.walls.len() <= MOST[1]
            && self.roofs.len() + built.roofs.len() <= MOST[2];
        if !(free && room) {
            return false;
        }
        self.floors.extend(built.floors);
        self.walls.extend(built.walls);
        self.roofs.extend(built.roofs);
        self.glasshouses.extend(built.glasshouses);
        true
    }

    pub(super) fn glasshouse(&self, index: usize) -> Option<&Glasshouse> {
        self.glasshouses.get(index)
    }

    pub(super) fn glasshouse_mut(&mut self, index: usize) -> Option<&mut Glasshouse> {
        self.glasshouses.get_mut(index)
    }

    /// Keeps a loaded farm within what its rooms can draw.
    pub(super) fn clamped(mut self) -> Self {
        self.glasshouses = self.glasshouses.into_iter().map(Glasshouse::clamped).collect();
        self
    }

    pub(super) fn glasshouses(&self) -> &[Glasshouse] {
        &self.glasshouses
    }

    /// The greenhouse whose door `at` is close enough to open.
    pub(super) fn glass_door_near(&self, at: Vec2) -> Option<usize> {
        self.glasshouses
            .iter()
            .enumerate()
            .map(|(index, glasshouse)| (index, glasshouse.door().middle().distance(at)))
            .filter(|(_, away)| *away < AT_GLASS_DOOR)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Whether `edge` is a greenhouse's door, which is entered by its button and not walked
    /// through.
    fn sealed_edge(&self, edge: Edge) -> bool {
        self.glasshouses.iter().any(|glasshouse| glasshouse.door() == edge)
    }

    /// Whether the door at `at` is a greenhouse's.
    pub(super) fn sealed(&self, at: Vec2) -> bool {
        self.glasshouses
            .iter()
            .any(|glasshouse| glasshouse.door().middle().distance(at) < 0.1)
    }

    /// Drops the room of a greenhouse that has lost its door or floor.
    pub(super) fn keep_whole(&mut self) {
        let whole: Vec<bool> = self.glasshouses.iter().map(|g| g.whole(self)).collect();
        let mut whole = whole.into_iter();
        self.glasshouses.retain(|_| whole.next().unwrap_or(false));
    }

    /// Gives each greenhouse that stands here the same as one in `from`, so a change to the
    /// buildings brought back by undo leaves what is inside as it is.
    pub(super) fn carry_rooms(&mut self, from: &Self) {
        for glasshouse in &mut self.glasshouses {
            if let Some(old) = from.glasshouses.iter().find(|old| {
                (old.kind, old.at, old.turn) == (glasshouse.kind, glasshouse.at, glasshouse.turn)
            }) {
                glasshouse.home = old.home;
                glasshouse.sown.clone_from(&old.sown);
            }
        }
    }

    /// What a greenhouse in hand shows: its walls and roof, without the floor.
    pub(super) fn outline(&self) -> Vec<Section> {
        Self {
            floors: Vec::new(),
            ..self.clone()
        }
        .sections()
    }
}

impl Farm {
    /// Whether a greenhouse can go with its middle on `square`, and be paid for.
    pub(super) fn greenhouse_fits(
        &self,
        greenhouse: Greenhouse,
        square: IVec2,
        turn: u8,
        farmer: Vec2,
    ) -> bool {
        let built = greenhouse.raise(square, turn);
        let size = greenhouse.footprint(turn);
        let low = (square - size / 2).as_vec2() * CELL - 0.4;
        let high = (square - size / 2 + size).as_vec2() * CELL + 0.4;
        let trapped = farmer.cmpge(low).all() && farmer.cmple(high).all();
        let mut after = self.houses.clone();
        !trapped
            && after.add_greenhouse(greenhouse, square, turn)
            && self.afford(&after).is_ok()
            && built
                .floors
                .iter()
                .all(|floor| self.clear_ground(centre(floor.at), Vec2::splat(CELL / 2.0)))
            && built
                .walls
                .iter()
                .all(|wall| self.clear_ground(wall.edge.middle(), wall.edge.half()))
    }
}

impl Farm {
    pub(crate) fn houses(&self) -> &Houses {
        &self.houses
    }

    /// The stock left after rebuilding what stands into `after`, or what is missing.
    pub(super) fn afford(&self, after: &Houses) -> Result<Materials, &'static str> {
        let (now, then) = (self.houses.cost(), after.cost());
        let had = self.materials;
        let left = |stock: u32, i: usize| stock.saturating_add(now[i]).checked_sub(then[i]);
        Ok(Materials {
            wood: left(had.wood, 0).ok_or("Not enough wood.")?,
            stone: left(had.stone, 1).ok_or("Not enough stone.")?,
            fiber: left(had.fiber, 2).ok_or("Not enough fiber.")?,
        })
    }

    /// Rebuilds into `after`, spending or returning the difference. False when short.
    pub(super) fn rebuild(&mut self, after: Houses) -> bool {
        match self.afford(&after) {
            Ok(left) => {
                self.materials = left;
                self.houses = after;
                true
            }
            Err(short) => {
                self.message = short;
                false
            }
        }
    }

    /// Whether furnishing `piece` leaves every wall and doorway free.
    pub(super) fn clear_of_walls(&self, piece: yard::Piece) -> bool {
        piece
            .cells()
            .all(|cell| !self.houses.in_wall(PLOT_ORIGIN + grid::center(cell), 0.3))
    }
}

fn path(name: impl std::fmt::Display) -> String {
    format!("farm/house/{name}.glb#Scene0")
}

/// The turn about the upright that points a model's front along `out`.
fn turned(out: Vec2) -> f32 {
    out.x.atan2(out.y)
}

/// When a section comes away to see indoors.
#[derive(Clone, Debug, PartialEq)]
enum Cut {
    Never,
    /// Lowered to a stub once inside all the floor it screens from the camera.
    Low(Vec<IVec2>),
    /// A roof, by its corner and size; a glass one stays on to look through.
    Roof(IVec2, IVec2, bool),
}

/// One separately built part of a building: where it stands and what it is made of. A change
/// rebuilds only the parts that no longer match.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Section {
    at: Vec2,
    turn: f32,
    model: String,
    /// What is set on it: a window, a door frame or a roof's end.
    trim: Option<String>,
    /// Door leaves, each with the side it hangs from.
    leaves: Vec<(String, f32)>,
    stub: Option<String>,
    cut: Cut,
}

impl Section {
    fn new(at: Vec2, turn: f32, model: String, cut: Cut) -> Self {
        Self {
            at,
            turn,
            model,
            trim: None,
            leaves: Vec::new(),
            stub: None,
            cut,
        }
    }

    /// Every model it is made of.
    #[cfg(test)]
    fn models(&self) -> impl Iterator<Item = &String> {
        [Some(&self.model), self.trim.as_ref(), self.stub.as_ref()]
            .into_iter()
            .flatten()
            .chain(self.leaves.iter().map(|(model, _)| model))
    }
}

impl Houses {
    pub(super) fn sections(&self) -> Vec<Section> {
        let mut sections: Vec<Section> = self
            .floors
            .iter()
            .map(|floor| {
                let model = path(format_args!("floor-{}", floor.of.key()));
                Section::new(centre(floor.at), 0.0, model, Cut::Never)
            })
            .collect();
        let floored: HashSet<IVec2> = self.floors.iter().map(|floor| floor.at).collect();

        // Glass can be seen through, so it stays standing.
        let screens = |wall: &Wall| {
            let square = wall.edge.screens();
            (wall.of != Walls::Glass && floored.contains(&square)).then_some(square)
        };
        let mut posts: Vec<(IVec2, Walls, Vec<Option<IVec2>>)> = Vec::new();
        for wall in &self.walls {
            let walls = wall.of.key();
            let cut = screens(wall).map_or(Cut::Never, |square| Cut::Low(vec![square]));
            let out = wall.edge.way().perp().abs();
            let base = if wall.door() { "doorbase" } else { "wall" };
            let mut section = Section::new(
                wall.edge.middle(),
                turned(out),
                path(format_args!("{walls}-{base}")),
                cut.clone(),
            );
            section.stub = (cut != Cut::Never).then(|| path(format_args!("{walls}-stub")));
            match wall.fitting {
                // A glass wall is all window already, and a frame would only hide the room.
                Fitting::Window(window) if wall.of != Walls::Glass => {
                    section.trim = Some(path(format_args!("window-{}", window.key())));
                }
                Fitting::Door(door) => {
                    let key = door.key();
                    section.trim = Some(path(format_args!("door-{key}")));
                    section.leaves = vec![(path(format_args!("leaf-{key}")), -1.0)];
                    if door == Doors::Double {
                        section.leaves.push((path(format_args!("leaf-{key}-r")), 1.0));
                    }
                }
                Fitting::Window(_) | Fitting::None => {}
            }
            sections.push(section);
            for node in [wall.edge.node, wall.edge.node + wall.edge.way().as_ivec2()] {
                match posts.iter_mut().find(|post| post.0 == node) {
                    Some(post) => {
                        post.1 = if wall.of.rank() > post.1.rank() {
                            wall.of
                        } else {
                            post.1
                        };
                        post.2.push(screens(wall));
                    }
                    None => posts.push((node, wall.of, vec![screens(wall)])),
                }
            }
        }
        for (node, of, beside) in posts {
            // A post stays up while any wall it holds does.
            let screened: Option<Vec<IVec2>> = beside.into_iter().collect();
            let cut = screened.map_or(Cut::Never, Cut::Low);
            let model = path(format_args!("{}-post", of.key()));
            let mut section = Section::new(node.as_vec2() * CELL, 0.0, model, cut);
            section.stub = (section.cut != Cut::Never).then(|| path("stub-post"));
            sections.push(section);
        }
        for roof in &self.roofs {
            self.roof_sections(*roof, &mut sections);
        }
        sections
    }

    fn roof_sections(&self, roof: Roof, sections: &mut Vec<Section>) {
        let Roof { at, size, of, shape } = roof;
        let colour = of.key();
        let cut = Cut::Roof(at, size, of == Roofing::Glass);
        let part = |at, turn, name: String| Section::new(at, turn, path(name), cut.clone());
        let half = size.as_vec2() * CELL / 2.0;
        let middle = at.as_vec2() * CELL + half;
        // The ridge runs the longer way. A roof model's runs along z.
        let wide = size.x >= size.y;
        let (along, long, across) = if wide {
            (Vec2::X, size.x, size.y)
        } else {
            (Vec2::Y, size.y, size.x)
        };
        let lie = turned(along);
        let strip = |sections: &mut Vec<Section>, from: i32, to: i32| {
            for index in from..to {
                let shift = (index as f32 + 0.5 - long as f32 / 2.0) * CELL;
                let name = format!("{colour}-roof-{across}");
                sections.push(part(middle + along * shift, lie, name));
            }
        };
        match shape {
            RoofShape::Gable => {
                strip(sections, 0, long);
                for way in [-1.0, 1.0] {
                    let end = middle + along * (way * long as f32 * CELL / 2.0);
                    // The gable is of the wall it stands on.
                    let below = Edge::near(end);
                    let walls = self
                        .walls
                        .iter()
                        .find(|wall| wall.edge == below)
                        .or_else(|| {
                            self.walls
                                .iter()
                                .find(|wall| gap(wall.edge.middle() - end, half) < CELL)
                        })
                        .map_or(Walls::default(), |wall| wall.of);
                    let name = format!("{}-gable-{across}", walls.key());
                    let mut section = part(end, turned(along * way), name);
                    section.trim = Some(path(format_args!("{colour}-end-{across}")));
                    sections.push(section);
                }
            }
            RoofShape::Hip => {
                // Each end closes over half the shorter side.
                let inner = across as f32 / 2.0;
                for index in 0..long - across {
                    let shift = (inner + index as f32 + 0.5 - long as f32 / 2.0) * CELL;
                    let name = format!("{colour}-roof-{across}");
                    sections.push(part(middle + along * shift, lie, name));
                }
                for way in [-1.0, 1.0] {
                    let end = middle + along * (way * long as f32 * CELL / 2.0);
                    let name = format!("{colour}-hip-{across}");
                    sections.push(part(end, turned(along * way), name));
                }
            }
            RoofShape::Flat => {
                for square in between(at, at + size - 1) {
                    sections.push(part(centre(square), 0.0, format!("{colour}-flat")));
                    for (by, out) in [
                        (IVec2::Y, Vec2::Y),
                        (IVec2::X, Vec2::X),
                        (IVec2::NEG_Y, Vec2::NEG_Y),
                        (IVec2::NEG_X, Vec2::NEG_X),
                    ] {
                        if !roof.holds(square + by) {
                            let edge = centre(square) + out * (CELL / 2.0);
                            let name = format!("{colour}-parapet");
                            sections.push(part(edge, turned(out), name));
                        }
                    }
                }
            }
        }
    }

    /// What one piece on its own looks like, to show before it is set down.
    pub(super) fn preview(
        &self,
        style: Style,
        square: IVec2,
        edge: Edge,
        from: IVec2,
        look: Look,
    ) -> Vec<Section> {
        let mut after = self.clone();
        after.place(style, square, edge, from, look);
        let only = Self {
            floors: after
                .floors
                .iter()
                .copied()
                .filter(|floor| matches!(style, Style::Floor(_)) && floor.at == square)
                .collect(),
            walls: after
                .walls
                .iter()
                .copied()
                .filter(|wall| {
                    matches!(style, Style::Walls(_) | Style::Window(_) | Style::Door(_))
                        && wall.edge == edge
                })
                .collect(),
            roofs: after
                .roofs
                .iter()
                .copied()
                .filter(|roof| style.roofing() && roof.holds(square))
                .collect(),
            glasshouses: Vec::new(),
        };
        only.sections()
    }

    /// A piece as it stands, or as `after` has it: what upgrading would give.
    pub(super) fn only(&self, target: Target) -> Vec<Section> {
        let only = Self {
            floors: self
                .floors
                .iter()
                .copied()
                .filter(|floor| target == Target::Floor(floor.at))
                .collect(),
            walls: self
                .walls
                .iter()
                .copied()
                .filter(|wall| target == Target::Wall(wall.edge))
                .collect(),
            roofs: self
                .roofs
                .iter()
                .copied()
                .filter(|roof| target == Target::Roof(roof.at))
                .collect(),
            glasshouses: Vec::new(),
        };
        only.sections()
    }
}

/// A model of a section, whole or the stub left when it is cut away.
#[derive(Component)]
pub(crate) struct Part {
    cut: Cut,
    stub: bool,
}

#[derive(Component)]
pub(crate) struct Standing(Section);

/// A door leaf, and how far round it has swung.
#[derive(Component)]
pub(crate) struct Leaf {
    at: Vec2,
    /// The front of its wall.
    out: Vec2,
    /// The side it hangs from: left or right of the doorway.
    side: f32,
    swing: f32,
}

#[derive(Default)]
pub(crate) struct Kit {
    /// The buildings as last raised.
    built: Option<Houses>,
    /// The copy of the piece in hand, and what it shows.
    ghost: Option<(Vec<Section>, Entity)>,
}

/// Raises a section, returning its root.
fn raise(commands: &mut Commands, assets: &AssetServer, section: &Section) -> Entity {
    let ground = relief::footing(section.at);
    let root = commands
        .spawn((
            Transform::from_xyz(section.at.x, ground, section.at.y)
                .with_rotation(Quat::from_rotation_y(section.turn)),
            Visibility::Inherited,
        ))
        .id();
    let models = [
        (Some(&section.model), false),
        (section.trim.as_ref(), false),
        (section.stub.as_ref(), true),
    ];
    for (model, stub) in models {
        let Some(model) = model else {
            continue;
        };
        let cut = section.cut.clone();
        let entity = crate::visual::scene(
            commands,
            assets,
            model.clone(),
            Transform::IDENTITY,
            Some(root),
        );
        commands.entity(entity).insert((
            Part { cut, stub },
            if stub {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            },
        ));
    }
    for (model, side) in &section.leaves {
        let leaf = crate::visual::scene(
            commands,
            assets,
            model.clone(),
            Transform::from_xyz(side * HINGE, 0.0, 0.0),
            Some(root),
        );
        commands.entity(leaf).insert((
            Part {
                cut: section.cut.clone(),
                stub: false,
            },
            Leaf {
                at: section.at,
                out: Vec2::new(section.turn.sin(), section.turn.cos()),
                side: *side,
                swing: 0.0,
            },
        ));
    }
    root
}

#[derive(SystemParam)]
pub(crate) struct Scene<'w, 's> {
    commands: Commands<'w, 's>,
    assets: Res<'w, AssetServer>,
    time: Res<'w, Time>,
    players: Query<'w, 's, &'static Transform, With<crate::character::Player>>,
    standing: Query<'w, 's, (Entity, &'static Standing)>,
    parts: Query<'w, 's, (&'static Part, &'static mut Visibility)>,
    leaves: Query<'w, 's, (&'static mut Leaf, &'static mut Transform), Without<crate::character::Player>>,
}

pub(crate) fn show(farm: Res<Farm>, mut scene: Scene, mut kit: Local<Kit>) {
    let Scene {
        commands,
        assets,
        time,
        players,
        standing,
        parts,
        leaves,
    } = &mut scene;
    if kit.built.as_ref() != Some(&farm.houses) {
        // Buildings already standing when the farm loads do not build themselves again.
        let loaded = kit.built.is_some();
        let wanted = farm.houses.sections();
        let mut kept = vec![false; wanted.len()];
        for (entity, Standing(section)) in standing.iter() {
            match wanted.iter().position(|other| other == section) {
                Some(index) if !kept[index] => kept[index] = true,
                _ => commands.entity(entity).despawn(),
            }
        }
        for (section, _) in wanted.into_iter().zip(kept).filter(|(_, kept)| !kept) {
            let root = raise(commands, assets, &section);
            commands.entity(root).insert(Standing(section));
            if loaded {
                commands.entity(root).insert(assembly::Assembling::whole(0));
            }
        }
        kit.built = Some(farm.houses.clone());
    }

    // The roof and the near walls come away while the farmer is inside; with a floor, wall
    // or fitting in hand every roof does, to show the floor plan.
    let editing = farm.shaping_house();
    let farmer = players
        .single()
        .ok()
        .map(|player| super::horizontal(player.translation));
    let inside = farmer.map_or_else(HashSet::new, |at| farm.houses.around(at));
    for (part, mut visibility) in parts.iter_mut() {
        let lowered = match &part.cut {
            Cut::Low(squares) => squares.iter().all(|square| inside.contains(square)),
            _ => false,
        };
        let gone = match part.cut {
            Cut::Roof(at, size, glass) => {
                editing || !glass && between(at, at + size - 1).any(|at| inside.contains(&at))
            }
            _ => false,
        };
        visibility.set_if_neq(if gone || part.stub != lowered {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    // A door opens away from whoever walks up to it, and shuts behind them.
    for (mut leaf, mut transform) in leaves.iter_mut() {
        let near = farmer
            .filter(|at| at.distance(leaf.at) < 0.9)
            .filter(|_| !farm.houses.sealed(leaf.at));
        let target = near.map_or(0.0, |at| {
            // Kept to the way it first swung while they pass through.
            if leaf.swing.abs() > 0.4 {
                return leaf.swing.signum() * 1.75;
            }
            let way = if (at - leaf.at).dot(leaf.out) < 0.0 { -1.0 } else { 1.0 };
            -leaf.side * way * 1.75
        });
        if (leaf.swing - target).abs() < 0.001 {
            continue;
        }
        leaf.swing += (target - leaf.swing) * (time.delta_secs() * 9.0).min(1.0);
        transform.rotation = Quat::from_rotation_y(leaf.swing);
    }

    // The piece in hand shows a copy of itself where it would go.
    let plan = farm.house_plan();
    if let Some((old, entity)) = &kit.ghost
        && plan.as_ref().is_none_or(|plan| plan.0 != *old)
    {
        commands.entity(*entity).despawn();
        kit.ghost = None;
    }
    let Some((sections, fits)) = plan else {
        return;
    };
    match &kit.ghost {
        Some((_, entity)) => {
            commands.entity(*entity).insert_if_neq(assembly::Tint(fits));
        }
        None => {
            let ghost = commands
                .spawn((
                    Transform::IDENTITY,
                    Visibility::Inherited,
                    assembly::Tint(fits),
                ))
                .id();
            for section in &sections {
                // A touch proud of whatever it would replace, so it shows over it.
                let place = Transform::from_xyz(section.at.x, relief::footing(section.at) + 0.01, section.at.y)
                    .with_rotation(Quat::from_rotation_y(section.turn))
                    .with_scale(Vec3::new(1.02, 1.02, 1.1));
                let root = commands
                    .spawn((place, Visibility::Inherited, ChildOf(ghost)))
                    .id();
                let still = [Some(&section.model), section.trim.as_ref()];
                let hung = section.leaves.iter().map(|(model, side)| (model, side * HINGE));
                for (model, x) in still.into_iter().flatten().map(|model| (model, 0.0)).chain(hung) {
                    crate::visual::scene(
                        commands,
                        assets,
                        model.clone(),
                        Transform::from_xyz(x, 0.0, 0.0),
                        Some(root),
                    );
                }
            }
            kit.ghost = Some((sections, ghost));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floored(wide: i32, deep: i32) -> Houses {
        let mut houses = Houses::default();
        for at in between(IVec2::ZERO, IVec2::new(wide - 1, deep - 1)) {
            let edge = Edge::near(Vec2::ZERO);
            assert!(houses.place(Style::Floor(Floors::Plank), at, edge, at, Look::default()));
        }
        houses
    }

    fn set(houses: &mut Houses, style: Style, square: IVec2, edge: Edge) -> bool {
        houses.place(style, square, edge, square, Look::default())
    }

    /// Every piece in every material, under every roof at every size, asks only for models
    /// that are there.
    #[test]
    fn every_piece_has_all_its_models() {
        let mut missing = std::collections::BTreeSet::new();
        let edge = Edge::near(Vec2::new(0.5, 3.0) * CELL);
        for style in Style::all() {
            for shape in RoofShape::ALL {
                for size in [(1, 1), (2, 3), (8, 3), (3, 6), (4, 4), (10, 5), (6, 6)] {
                    let mut houses = floored(size.0, size.1);
                    let look = Look {
                        shape: *shape,
                        ..Look::default()
                    };
                    let far = IVec2::new(size.0 - 1, size.1 - 1);
                    let roof = Style::Shape(*shape);
                    houses.place(roof, far, edge, IVec2::ZERO, look);
                    houses.place(style, IVec2::ZERO, edge, IVec2::ZERO, look);
                    for section in houses.sections() {
                        for model in section.models() {
                            let file = format!("assets/{}", model.trim_end_matches("#Scene0"));
                            if !std::path::Path::new(&file).is_file() {
                                missing.insert(file);
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(missing, Default::default());
    }

    #[test]
    fn walls_stop_a_walker_but_a_door_lets_them_through() {
        let mut houses = floored(3, 3);
        let edge = Edge::near(Vec2::new(1.5, 3.0) * CELL);
        assert!(set(&mut houses, Style::Walls(Walls::Log), IVec2::ZERO, edge));
        let at = edge.middle();
        assert!(houses.walls_cover(at));
        assert!(houses.stops(at + Vec2::Y * 0.3, at));
        assert!(!houses.stops(at, at + Vec2::Y * 0.3));
        assert!(set(&mut houses, Style::Door(Doors::Plank), IVec2::ZERO, edge));
        assert!(!houses.walls_cover(at));
        // The wall keeps what it is made of when a door goes in, and the door when it changes.
        assert!(set(&mut houses, Style::Walls(Walls::Brick), IVec2::ZERO, edge));
        assert!(houses.walls[0].door());
    }

    #[test]
    fn a_press_fits_the_roof_to_the_floor_and_a_drag_marks_it_out() {
        let edge = Edge::near(Vec2::ZERO);
        let mut houses = floored(5, 3);
        let roof = Style::Roof(Roofing::Slate);
        assert!(set(&mut houses, roof, IVec2::new(2, 1), edge));
        assert_eq!((houses.roofs[0].at, houses.roofs[0].size), (IVec2::ZERO, IVec2::new(5, 3)));
        // A second press on it only remakes it.
        let shape = Style::Shape(RoofShape::Flat);
        assert!(set(&mut houses, shape, IVec2::ZERO, edge));
        assert_eq!((houses.roofs.len(), houses.roofs[0].shape), (1, RoofShape::Flat));
        houses.remove(Target::Roof(IVec2::ZERO));
        let dragged = IVec2::new(1, 1);
        assert!(houses.place(roof, dragged, edge, IVec2::ZERO, Look::default()));
        assert_eq!(houses.roofs[0].size, IVec2::splat(2));
        // No roof over another, or over bare grass.
        assert!(!houses.place(roof, IVec2::new(2, 2), edge, dragged, Look::default()));
        assert!(!houses.place(roof, IVec2::new(9, 9), edge, IVec2::new(8, 8), Look::default()));
    }

    #[test]
    fn pieces_take_materials_and_give_them_back() {
        let mut farm = Farm::default();
        farm.materials.wood = 3;
        let two = floored(2, 1);
        assert!(farm.rebuild(two.clone()));
        assert_eq!(farm.materials.wood, 1);
        assert!(!farm.rebuild(floored(4, 1)));
        assert_eq!((farm.message, &farm.houses), ("Not enough wood.", &two));
        assert!(farm.rebuild(Houses::default()));
        assert_eq!(farm.materials.wood, 3);
    }

    #[test]
    fn upgrading_goes_up_a_material_and_stops_short_of_glass() {
        let mut houses = floored(1, 1);
        let at = IVec2::ZERO;
        for _ in 1..Floors::ALL.len() {
            assert!(houses.upgrade(Target::Floor(at)));
        }
        assert!(!houses.upgrade(Target::Floor(at)));
        let edge = Edge::near(Vec2::new(0.5, 0.0) * CELL);
        set(&mut houses, Style::Walls(Walls::Timber), at, edge);
        while houses.upgrade(Target::Wall(edge)) {}
        assert_eq!(houses.walls[0].of, Walls::Bluestone);
        let saved = serde_json::to_string(&houses).unwrap();
        assert_eq!(serde_json::from_str::<Houses>(&saved).unwrap(), houses);
    }
}
