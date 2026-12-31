//! Build mode. A piece stays in hand, its ghost follows the pointer, and letting go of a
//! press puts it down. Dragging a fence lays a straight run of it.

use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};

use super::house;
use super::pipes;
use super::plots;
use super::sites::Site;
use super::{
    BASE_BEDS, Command, FIELD_BEDS, Farm, Kit, PLOT_ORIGIN, Tile, bed_at, bed_top, build, grid,
    horizontal, plot_cell, plot_center, pointer, raised, relocate,
    road::{self, Road},
    terraform::Shape,
    yard,
};
use super::{LEGACY_BEDS, Plot, boons};
use crate::world::town;
use std::sync::LazyLock;

/// What is in hand while building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Kit(Kit),
    /// The next upgrade of the field plot pressed.
    Upgrade,
    Decor(yard::Item),
    Tile(Tile),
    Shape(Shape),
    /// A length of water pipe, laid under the ground.
    Pipe,
    /// A floor, wall, window, door or roof in one material.
    Style(house::Style),
    /// Raises the building piece pressed to its next material.
    Raise,
    /// A whole greenhouse, by its place in [`house::GREENHOUSES`].
    Greenhouse(u8),
    Foundation,
    /// The trash, held while working on the pipes.
    PipeLift,
    /// Takes down whatever is pressed.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Clear,
    /// The arrow: takes hold of any decoration or building to move, turn or put it away.
    Select,
}

/// How far a roof's eaves reach past its walls.
const EAVES: f32 = 0.55;

impl Choice {
    /// The `index`th piece of the build bar: the structures, the decorations, then the
    /// ground tiles.
    pub(super) fn at(index: usize) -> Option<Self> {
        match Kit::ALL.get(index) {
            Some(kit) => Some(Self::Kit(*kit)),
            None => {
                let Some(index) = (index - Kit::ALL.len()).checked_sub(1) else {
                    return Some(Self::Upgrade);
                };
                yard::Item::at(index).map(Self::Decor).or_else(|| {
                    let tile = index.checked_sub(yard::CATALOG.len())?;
                    Tile::ALL.get(tile).copied().map(Self::Tile).or_else(|| {
                        let shape = tile.checked_sub(Tile::ALL.len())?;
                        Shape::ALL.get(shape).copied().map(Self::Shape).or_else(|| {
                            match shape.checked_sub(Shape::ALL.len())? {
                                0 => Some(Self::Pipe),
                                after => house::Style::all()
                                    .nth(after - 1)
                                    .map(Self::Style)
                                    .or_else(|| {
                                        let raise = house::Style::all().count() + 1;
                                        if after == raise {
                                            return Some(Self::Raise);
                                        }
                                        let size = after.checked_sub(raise + 1)?;
                                        if size == house::GREENHOUSES.len() {
                                            return Some(Self::Foundation);
                                        }
                                        (size < house::GREENHOUSES.len())
                                            .then_some(Self::Greenhouse(size as u8))
                                    }),
                            }
                        })
                    })
                })
            }
        }
    }

    pub(super) fn index(self) -> Option<usize> {
        match self {
            Self::Kit(kit) => Kit::ALL.iter().position(|other| *other == kit),
            Self::Upgrade => Some(Kit::ALL.len()),
            Self::Decor(item) => Some(Kit::ALL.len() + 1 + item.index()),
            Self::Tile(tile) => {
                let after = Kit::ALL.len() + 1 + yard::CATALOG.len();
                Tile::ALL
                    .iter()
                    .position(|other| *other == tile)
                    .map(|at| after + at)
            }
            Self::Shape(shape) => {
                let after = Kit::ALL.len() + 1 + yard::CATALOG.len() + Tile::ALL.len();
                Shape::ALL
                    .iter()
                    .position(|other| *other == shape)
                    .map(|at| after + at)
            }
            Self::Pipe => {
                Some(Kit::ALL.len() + 1 + yard::CATALOG.len() + Tile::ALL.len() + Shape::ALL.len())
            }
            Self::Style(style) => {
                let after = Self::Pipe.index()? + 1;
                house::Style::all()
                    .position(|other| other == style)
                    .map(|at| after + at)
            }
            Self::Raise => Some(Self::Pipe.index()? + 1 + house::Style::all().count()),
            Self::Foundation => Some(Self::Raise.index()? + 1 + house::GREENHOUSES.len()),
            Self::Greenhouse(size) => Some(Self::Raise.index()? + 1 + usize::from(size)),
            Self::PipeLift | Self::Clear | Self::Select => None,
        }
    }

    pub(super) fn pipes(self) -> bool {
        matches!(self, Self::Pipe | Self::PipeLift)
    }

    pub(super) fn label(self) -> String {
        match self {
            Self::Kit(kit) => kit.label(),
            Self::Upgrade => "Plot upgrade".to_owned(),
            Self::Decor(item) => item.entry().name.to_owned(),
            Self::Tile(tile) => tile.name().to_owned(),
            Self::Shape(shape) => shape.name().to_owned(),
            Self::Pipe => "Water pipe".to_owned(),
            Self::Style(style) => style.name().to_owned(),
            Self::Raise => "Upgrade".to_owned(),
            Self::Foundation => "Foundation".to_owned(),
            Self::Greenhouse(size) => house::GREENHOUSES[usize::from(size)].name().to_owned(),
            Self::PipeLift => "Remove pipe".to_owned(),
            Self::Clear => "Remove".to_owned(),
            Self::Select => "Select".to_owned(),
        }
    }

    /// The piece's picture in `assets/farm/ui/build`.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn picture(self) -> &'static str {
        match self {
            Self::Kit(Kit::Fence) => "cedar-fence",
            Self::Kit(Kit::Lantern) => "solar-lantern",
            Self::Kit(Kit::Battery) => "solar-battery",
            Self::Kit(Kit::Led) => "led-light",
            Self::Kit(Kit::Greenhouse) => "greenhouse",
            Self::Upgrade => "plot-upgrade",
            Self::Decor(item) => item.entry().key,
            Self::Tile(tile) => tile.picture(),
            Self::Shape(shape) => shape.picture(),
            Self::Pipe => "water-pipe",
            Self::Style(style) => style.picture(),
            Self::Raise => "house-upgrade",
            Self::Foundation => "tool-house",
            Self::Greenhouse(size) => house::GREENHOUSES[usize::from(size)].picture(),
            Self::PipeLift | Self::Clear | Self::Select => "",
        }
    }

    fn joins(self) -> bool {
        match self {
            Self::Kit(kit) => kit == Kit::Fence,
            Self::Decor(item) => item.joins(),
            Self::Tile(_) | Self::Shape(_) | Self::Pipe => false,
            Self::Style(_)
            | Self::Raise
            | Self::Upgrade
            | Self::Greenhouse(_)
            | Self::Foundation => false,
            Self::PipeLift | Self::Clear | Self::Select => false,
        }
    }
}

/// A road being drawn: a first press sets `from`, a second ends it, a third lays it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Draft {
    from: Option<IVec2>,
    /// The end, or where the next press would start before there is a `from`.
    to: Option<IVec2>,
    /// Whether the end is set and the pointer now bends the road.
    ended: bool,
    sweep: i16,
    /// Fine tuning from the wheel and turn buttons, on top of the pointer's bend.
    nudge: i16,
}

impl Draft {
    fn road(self, tile: Tile) -> Option<Road> {
        let to = self.to?;
        Some(Road {
            tile,
            from: self.from.unwrap_or(to),
            to,
            sweep: (self.sweep + self.nudge).clamp(-180, 180),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Build {
    pub(super) choice: Choice,
    pub(super) turn: u8,
    /// Set while ground is laid as roads rather than brushed on.
    pub(super) road: Option<Draft>,
    /// The hex a press began on.
    pub(super) anchor: Option<IVec2>,
    /// The level a land stroke brings every hex it crosses to.
    level: Option<i8>,
    /// The hex under the pointer.
    pub(super) hover: Option<IVec2>,
    /// Where the pipe being stretched out from starts.
    pub(super) from: Option<IVec2>,
    /// With the arrow in hand: the decoration, or the building, under the pointer.
    pub(super) target: Option<yard::Piece>,
    site: Option<Site>,
    /// The town thing under the pointer, an index into [`PLACES`].
    town: Option<usize>,
    /// The farm building in hand, an index into [`PLACES`].
    carry: Option<usize>,
    /// With the arrow in hand: the planter bed pointed at, or clicked and so held.
    planter: Option<usize>,
    held: bool,
    /// With a building piece in hand: the square and edge under the pointer, and the square
    /// a press began on.
    square: Option<IVec2>,
    corner: Option<IVec2>,
    edge: Option<house::Edge>,
    /// With the upgrade in hand: the piece under the pointer.
    aim: Option<house::Target>,
}

impl Build {
    fn new(choice: Choice) -> Self {
        Self {
            choice,
            turn: 0,
            road: None,
            anchor: None,
            level: None,
            hover: None,
            from: None,
            target: None,
            site: None,
            town: None,
            carry: None,
            planter: None,
            held: false,
            square: None,
            corner: None,
            edge: None,
            aim: None,
        }
    }

    /// The hexes letting go now would build on.
    fn plan(self) -> Vec<IVec2> {
        let house = matches!(
            self.choice,
            Choice::Style(_) | Choice::Raise | Choice::Greenhouse(_) | Choice::Foundation
        );
        if self.road.is_some() || house {
            return Vec::new();
        }
        if let Some(index) = self.carry {
            return self
                .hover
                .map_or_else(Vec::new, |cell| relocate::footprint(&PLACES[index], cell));
        }
        if self.choice == Choice::Select {
            if let Some(bed) = self.planter {
                return vec![plot_cell(bed)];
            }
            return match (self.target, self.hover) {
                (Some(piece), _) => piece.cells().collect(),
                (None, Some(cell)) if self.site.is_some() || self.town.is_some() => vec![cell],
                _ => Vec::new(),
            };
        }
        match (self.hover, self.anchor) {
            (Some(to), Some(from)) if self.choice.joins() => grid::line(from, to),
            (Some(to), _) => vec![to],
            (None, _) => Vec::new(),
        }
    }
}

static PLACES: LazyLock<Vec<town::Place>> = LazyLock::new(town::places);

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn place(index: usize) -> Option<&'static town::Place> {
    PLACES.get(index)
}

/// How many changes the undo button can walk back.
const UNDOS: usize = 32;

/// The nearest town thing along the pointer's line.
fn town_under(ray: Ray3d) -> Option<(f32, usize)> {
    PLACES
        .iter()
        .enumerate()
        .filter_map(|(index, place)| {
            let near = pointer::entry(ray, place.at, place.half, place.height)?;
            Some((near, index))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Where a ray comes down on the ground.
fn ground_point(ray: Ray3d) -> Option<Vec2> {
    use crate::world::sculpt;
    let flat = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
    // Walk down the line from above the highest ground to where it first goes under.
    let top = f32::from(sculpt::HIGHEST) * sculpt::STEP;
    let from = (flat - top / -ray.direction.y).max(0.0);
    let far = (0..)
        .map(|step| from + step as f32 * 0.08)
        .take_while(|far| *far < flat)
        .find(|far| {
            let at = ray.get_point(*far);
            at.y <= sculpt::blend(horizontal(at), 0.0)
        })
        .unwrap_or(flat);
    Some(horizontal(ray.get_point(far)))
}

impl Farm {
    pub(super) fn toggle_build(&mut self) {
        self.halt();
        self.building = match self.building {
            Some(_) => None,
            None => Some(Build::new(Choice::Kit(Kit::Fence))),
        };
        self.message = "";
    }

    /// Opens the build bar on the outdoor catalogue, the way the page's Build button does.
    /// Pressing it again, or the bar's Done button, finishes building.
    pub(super) fn toggle_build_decor(&mut self) {
        if self
            .building
            .is_some_and(|build| build.choice != Choice::Clear)
        {
            self.building = None;
            self.message = "";
            return;
        }
        self.choose(Choice::Select);
    }

    /// Back to the arrow once a piece or building taken hold of has been dealt with.
    pub(super) fn resume_select(&mut self) {
        if std::mem::take(&mut self.reselect) {
            self.yard_mode = false;
            self.building = Some(Build::new(Choice::Select));
            self.message = "";
        }
    }

    /// Keeps the grounds as they are, so the next change can be undone.
    pub(super) fn remember(&mut self) {
        if self.past.len() == UNDOS {
            self.past.remove(0);
        }
        self.past.push((
            self.kept_yard(),
            self.sites,
            self.paint.clone(),
            self.sculpt.clone(),
            self.pipes.run.clone(),
            None,
            self.tiers,
            self.houses.clone(),
        ));
    }

    /// Walks back the last placing, moving or removing of a decoration or building.
    pub(super) fn undo(&mut self) {
        let Some((yard, sites, paint, sculpt, run, bed, tiers, houses)) = self.past.pop() else {
            self.message = "Nothing to undo.";
            return;
        };
        // Undo trades coins back the same way, so removing and undoing pays for itself.
        let standing = self.kept_yard().value() + self.tiers.value();
        let before = yard.value() + tiers.value();
        let Some(coins) = self
            .market
            .coins
            .saturating_add(standing)
            .checked_sub(before)
        else {
            self.past
                .push((yard, sites, paint, sculpt, run, bed, tiers, houses));
            self.message = "Sell produce to earn more coins.";
            return;
        };
        // The same goes for what the walls and floors were made of.
        let materials = match self.afford(&houses) {
            Ok(materials) => materials,
            Err(short) => {
                self.past
                    .push((yard, sites, paint, sculpt, run, bed, tiers, houses));
                self.message = short;
                return;
            }
        };
        self.market.coins = coins;
        self.materials = materials;
        self.yard_held = None;
        self.site_held = None;
        self.yard = yard;
        self.sites = sites;
        self.paint = paint;
        self.sculpt = sculpt;
        self.pipes.run = run;
        // What is inside a greenhouse stays as it is, whatever the walls go back to.
        let mut houses = houses;
        houses.carry_rooms(&self.houses);
        self.houses = houses;
        self.tiers = tiers;
        if let Some((bed, plot)) = bed {
            self.plots[bed] = plot;
            if raised(bed) {
                self.planters_gone &= !(1 << (bed - FIELD_BEDS));
            }
        }
        self.message = "";
        self.resume_select();
    }

    /// What the page shows for the town thing under the arrow.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn hovered_place(&self) -> Option<&'static town::Place> {
        PLACES.get(self.building?.town?)
    }

    /// The arrow's frame: hover what is under the pointer, press to take hold of it, and
    /// right-click to put a decoration away.
    fn select_input(
        &mut self,
        mut build: Build,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        if let Some(index) = build.carry {
            self.carry_input(build, index, keys, command, pointer, farmer);
            return;
        }
        if keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel)) {
            self.toggle_build();
            return;
        }
        build.hover = pointer.cell.or(build.hover);
        // A planter clicked stays held, wherever the pointer goes, until it is let go.
        if build.held
            && let Some(bed) = build.planter
        {
            let again = pointer.pressed
                && pointer
                    .ray
                    .and_then(|ray| self.planter_under(ray))
                    .is_some_and(|(_, at)| at == bed);
            if again
                || pointer.remove
                || keys.any_just_pressed([KeyCode::Delete, KeyCode::Backspace])
            {
                self.remove_planter(bed);
            } else if !pointer.pressed {
                return;
            } else {
                self.message = "";
            }
            build.planter = None;
            build.held = false;
            self.building = Some(build);
            return;
        }
        let planter = pointer.ray.and_then(|ray| self.planter_under(ray));
        // Whatever stands nearest wins, so a roof is not looked through to a tree behind it.
        let decor = pointer.ray.and_then(|ray| self.yard.under_at(ray));
        let site = pointer.ray.and_then(|ray| self.site_under_at(ray));
        let town = pointer.ray.and_then(town_under);
        let nearest = [
            decor.map(|a| a.0),
            site.map(|a| a.0),
            town.map(|a| a.0),
            planter.map(|a| a.0),
        ]
        .into_iter()
        .flatten()
        .fold(f32::INFINITY, f32::min);
        build.target = decor.filter(|a| a.0 == nearest).map(|a| a.1);
        build.site = site
            .filter(|a| a.0 == nearest && build.target.is_none())
            .map(|a| a.1);
        build.town = town
            .filter(|a| a.0 == nearest && build.target.is_none() && build.site.is_none())
            .map(|a| a.1);
        build.planter = planter.filter(|a| a.0 == nearest).map(|a| a.1);
        if let Some(bed) = build.planter {
            build.target = None;
            build.site = None;
            build.town = None;
            if pointer.remove {
                self.remove_planter(bed);
                build.planter = None;
            } else if pointer.pressed {
                build.held = true;
                self.message = "Planter bed selected. Click it again or press Delete to remove it.";
            }
        }
        if keys.just_pressed(KeyCode::KeyC) || matches!(command, Some(Command::Copy)) {
            if let Some(piece) = build.target {
                self.choose(Choice::Decor(piece.item));
                if let Some(held) = &mut self.building {
                    held.turn = piece.turn();
                }
                return;
            }
            self.message = "Point at a decoration to copy it.";
        }
        // A farm building is picked up here; the rest of the town opens in the Town editor.
        if pointer.pressed
            && let Some(index) = build.town
            && PLACES[index].key.is_some()
        {
            build.carry = Some(index);
            self.message = "Click where it should go. The game reloads to build it there.";
        } else if pointer.pressed
            && let Some(index) = build.town
        {
            let turn = self.town_pick.map_or(0, |(_, turn)| turn.wrapping_add(1));
            self.town_pick = Some((index, turn));
        }
        if pointer.pressed && (build.target.is_some() || build.site.is_some()) {
            self.reselect = true;
            self.building = None;
            self.yard_mode = true;
            if let Some(piece) = build.target {
                self.yard_pick_up(piece, pointer.finger);
            } else if let Some(site) = build.site {
                self.pick_up_site(site, pointer.finger);
            }
            return;
        }
        if pointer.remove
            && let Some(piece) = build.target
        {
            self.remember();
            self.scrap(piece);
            self.message = "Removed.";
            build.target = None;
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// A farm building in hand: its ground follows the pointer until a press sets it down.
    fn carry_input(
        &mut self,
        mut build: Build,
        index: usize,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        build.hover = pointer.cell.or(build.hover);
        if keys.just_pressed(KeyCode::Escape)
            || pointer.remove
            || matches!(command, Some(Command::Cancel))
        {
            build.carry = None;
            self.message = "";
        } else if pointer.pressed
            && let Some(cell) = build.hover
        {
            if self.can_stand(&PLACES, index, cell, farmer) {
                build.carry = None;
                self.moving = Some((index, relocate::landing(&PLACES[index], cell)));
                self.message = "Moving it…";
            } else {
                self.message = "It does not fit there.";
            }
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// The temporary Remove button: holds the take-down tool in hand until pressed again.
    /// Coming from another piece, it only swaps the tool in hand.
    pub(super) fn toggle_remove_mode(&mut self) {
        self.halt();
        if self
            .building
            .is_some_and(|build| build.choice == Choice::Clear)
        {
            self.building = None;
            self.message = "";
            return;
        }
        let turn = self.building.map_or(0, |build| build.turn);
        self.building = Some(Build {
            turn,
            ..Build::new(Choice::Clear)
        });
        self.message = "Click a decoration to remove it. Right-click removes as well.";
    }

    /// Swaps between brushing ground on and drawing it as roads.
    pub(super) fn toggle_road(&mut self) {
        let Some(build) = self.building else {
            return;
        };
        let choice = match build.choice {
            Choice::Tile(_) => build.choice,
            _ => Choice::Tile(Tile::Cobble),
        };
        let road = build.road.is_none().then(Draft::default);
        self.choose(choice);
        if let Some(build) = &mut self.building {
            build.road = road;
        }
        self.message = if road.is_some() {
            "Click where the road starts."
        } else {
            ""
        };
    }

    pub(super) fn choose(&mut self, choice: Choice) {
        self.halt();
        // Over the pipes the trash lifts pipe, and pressed again goes back to laying it.
        let choice = match (self.building.map(|build| build.choice), choice) {
            (Some(Choice::Pipe), Choice::Clear) => Choice::PipeLift,
            (Some(Choice::PipeLift), Choice::Clear) => Choice::Pipe,
            _ => choice,
        };
        let turn = self.building.map_or(0, |build| build.turn);
        // A change of surface keeps the road being drawn.
        let road = self
            .building
            .and_then(|build| build.road)
            .filter(|_| matches!(choice, Choice::Tile(_)));
        if let Choice::Style(style) = choice {
            style.remember(&mut self.house_style);
        }
        self.building = Some(Build {
            turn,
            road,
            ..Build::new(choice)
        });
        self.message = if choice == Choice::Pipe && self.pipes.connected().is_empty() {
            "Start the pipe on the gold ground by the water tower."
        } else {
            ""
        };
    }

    /// Which of `cells` can take what is in hand, with the farmer at `farmer`. A run stops
    /// where the coins do.
    fn fitting(&self, build: Build, cells: &[IVec2], farmer: Vec2) -> Vec<bool> {
        if let Some((index, at)) = build.carry.zip(build.hover) {
            return vec![self.can_stand(&PLACES, index, at, farmer); cells.len()];
        }
        let mut coins = self.market.coins;
        cells
            .iter()
            .map(|&cell| match build.choice {
                Choice::Kit(kit) => {
                    let clear = bed_at(cell).is_some_and(|bed| {
                        self.has_bed(bed)
                            && !raised(bed)
                            && self.plots[bed].vacant()
                            && farmer.distance(plot_center(bed)) >= 0.54
                    });
                    match coins.checked_sub(kit.price()).filter(|_| clear) {
                        Some(left) => {
                            coins = left;
                            true
                        }
                        None => false,
                    }
                }
                Choice::Decor(item) => {
                    let piece = yard::Piece::new(item, cell, build.turn);
                    let fits = self.yard.can_place(piece, &self.sites, farmer)
                        && self.clear_of_walls(piece);
                    match coins.checked_sub(self.yard.cost(piece)).filter(|_| fits) {
                        Some(left) => {
                            coins = left;
                            true
                        }
                        None => false,
                    }
                }
                Choice::Upgrade => self
                    .plot_offer(cell)
                    .is_ok_and(|(.., price)| coins >= price),
                Choice::Clear => self.built_on(cell),
                Choice::Tile(_) => self.paintable(cell),
                Choice::Shape(Shape::Boulder) => self.boulderable(cell, farmer),
                Choice::Shape(_) => self.shapeable(cell, farmer),
                Choice::Pipe => self.pipes.takes(cell) || self.pipes.has(cell),
                Choice::PipeLift => self.pipes.has(cell),
                Choice::Select => true,
                Choice::Style(_) | Choice::Raise | Choice::Greenhouse(_) | Choice::Foundation => {
                    false
                }
            })
            .collect()
    }

    /// The planter bed a pointer along `ray` is on, and how far along it.
    fn planter_under(&self, ray: Ray3d) -> Option<(f32, usize)> {
        (FIELD_BEDS..BASE_BEDS)
            .filter(|&bed| self.has_bed(bed))
            .filter_map(|bed| {
                let near = pointer::entry(ray, plot_center(bed), Vec2::splat(0.42), bed_top(bed))?;
                Some((near, bed))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Takes a planter bed down with whatever grows in it. Undo brings both back.
    fn remove_planter(&mut self, bed: usize) {
        self.remember();
        if let Some(entry) = self.past.last_mut() {
            entry.5 = Some((bed, self.plots[bed]));
        }
        self.plots[bed] = Plot::default();
        self.planters_gone |= 1 << (bed - FIELD_BEDS);
        self.message = "Planter bed removed. Undo brings it back.";
    }

    fn built_on(&self, cell: IVec2) -> bool {
        bed_at(cell).is_some_and(|bed| raised(bed) && self.has_bed(bed))
            || bed_at(cell).is_some_and(|bed| self.plots[bed].fixture.is_some())
            || self.yard.on(cell).is_some()
            || self.paint.on(cell).is_some()
            || self.road_on(cell).is_some()
            || self.sculpt.level(cell).is_some()
            || self.sculpt.rock(cell)
            || self.piece_on(cell).is_some()
            || bed_at(cell).is_some_and(|bed| self.dug(bed))
    }

    /// Whether `bed` shows soil or a crop that build mode can turn back to grass.
    fn dug(&self, bed: usize) -> bool {
        let plot = self.plots[bed];
        self.has_bed(bed)
            && !raised(bed)
            && plot.obstacle.is_none()
            && plot.fixture.is_none()
            && !plot.irrigator
            && plot.cover.is_none()
            && (plot.tilled || (bed < LEGACY_BEDS && !plot.bare))
    }

    /// Turns a bed back to grass. A drag passes over crops, so that only a click pulls one.
    fn level_bed(&mut self, bed: usize, dragged: bool) {
        if dragged && self.plots[bed].crop.is_some() {
            return;
        }
        let before = self.plots[bed];
        self.remember();
        if let Some(entry) = self.past.last_mut() {
            entry.5 = Some((bed, before));
        }
        self.plots[bed] = Plot {
            bare: true,
            ..Plot::default()
        };
        self.message = "Bed removed. Undo brings it back.";
    }

    fn road_on(&self, cell: IVec2) -> Option<usize> {
        self.paint.road_at(PLOT_ORIGIN + grid::center(cell))
    }

    pub(super) fn take_down(&mut self, cell: IVec2, dragged: bool) {
        if let Some(bed) = bed_at(cell)
            && let Some(kit) = self.plots[bed].fixture
        {
            self.target = bed;
            self.lift_fixture(kit);
        } else if let Some(bed) = bed_at(cell).filter(|&bed| raised(bed) && self.has_bed(bed)) {
            self.remove_planter(bed);
        } else if let Some(piece) = self.yard.on(cell) {
            self.remember();
            self.scrap(piece);
            self.message = "Removed.";
        } else if let Some(found) = self.piece_on(cell) {
            self.remember();
            let mut after = self.houses.clone();
            after.remove(found);
            self.rebuild(after);
            self.message = "Removed.";
        } else if let Some(road) = self.road_on(cell) {
            self.remember();
            self.paint.remove_road(road);
            self.message = "Removed.";
        } else if self.paint.on(cell).is_some() {
            self.remember();
            self.paint.clear(cell);
            self.message = "Removed.";
        } else if self.sculpt.rock(cell) {
            self.remember();
            self.sculpt.set_rock(cell, false);
            self.message = "Removed.";
        } else if self.sculpt.level(cell).is_some() {
            self.remember();
            self.sculpt.set(cell, None);
            self.message = "Removed.";
        } else if let Some(bed) = bed_at(cell).filter(|bed| self.dug(*bed)) {
            self.level_bed(bed, dragged);
        }
    }

    /// Whether what is in hand would replace a lower tier under the pointer.
    fn upgrading(&self, build: Build) -> bool {
        let Choice::Decor(item) = build.choice else {
            return false;
        };
        build.hover.is_some_and(|cell| {
            let piece = yard::Piece::new(item, cell, build.turn);
            self.yard.upgraded(piece).is_some()
        })
    }

    /// Builds what is in hand on every hex of the plan that can take it.
    fn put_down(&mut self, farmer: Vec2) {
        let Some(build) = self.building else {
            return;
        };
        let plan = build.plan();
        let dragged = plan.len() > 1;
        for cell in plan {
            match build.choice {
                Choice::Kit(kit) => {
                    if let Some(bed) = bed_at(cell).filter(|bed| self.has_bed(*bed)) {
                        self.build(bed, kit, farmer);
                    } else {
                        self.message = "Structures go on the field.";
                    }
                }
                Choice::Decor(item) => {
                    let mut piece = yard::Piece::new(item, cell, build.turn);
                    if self.yard.can_place(piece, &self.sites, farmer) && self.clear_of_walls(piece)
                    {
                        let Some(coins) = self.market.coins.checked_sub(self.yard.cost(piece))
                        else {
                            self.message = "Sell produce to earn more coins.";
                            continue;
                        };
                        self.market.coins = coins;
                        self.remember();
                        if let Some(old) = self.yard.upgraded(piece) {
                            piece.power_id = old.power_id;
                            self.yard.remove(old);
                        }
                        self.yard.add(piece);
                        self.message = if item.tier_tab() == Some("solar") {
                            self.solar_status()
                        } else {
                            boons::of(item.entry().key).map_or("", |(.., note)| note)
                        };
                    } else {
                        self.message = "It does not fit there.";
                    }
                }
                Choice::Upgrade => self.upgrade_plot(cell),
                Choice::Clear => self.take_down(cell, dragged),
                Choice::Tile(tile) => self.paint_tile(cell, tile),
                Choice::Shape(shape) => {
                    let level = self.stroke_level(shape, cell);
                    self.shape_stroke(shape, cell, level, farmer);
                }
                Choice::Pipe => self.lay_pipe(cell),
                Choice::PipeLift => {
                    self.lift_pipe(cell);
                }
                Choice::Select
                | Choice::Style(_)
                | Choice::Raise
                | Choice::Greenhouse(_)
                | Choice::Foundation => (),
            }
        }
    }

    /// The keys, wheel, pointer and fingers of build mode, for one frame.
    pub(super) fn build_input(
        &mut self,
        command: Option<Command>,
        keys: &ButtonInput<KeyCode>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        let Some(mut build) = self.building else {
            return;
        };
        let held = |a, b| keys.pressed(a) || keys.pressed(b);
        let ctrl = held(KeyCode::ControlLeft, KeyCode::ControlRight)
            || held(KeyCode::SuperLeft, KeyCode::SuperRight);
        if matches!(command, Some(Command::UpgradeTower)) {
            self.upgrade_tower();
            return;
        }
        if matches!(command, Some(Command::Undo)) || (ctrl && keys.just_pressed(KeyCode::KeyZ)) {
            self.undo();
            return;
        }
        let step = match command {
            Some(Command::Step(by)) => by,
            _ if keys.just_pressed(KeyCode::BracketLeft) => -1,
            _ if keys.just_pressed(KeyCode::BracketRight) => 1,
            _ => 0,
        };
        if step != 0 {
            let count =
                (Kit::ALL.len() + 1 + yard::CATALOG.len() + Tile::ALL.len() + Shape::ALL.len() + 1)
                    as isize
                    + 1
                    + house::Style::all().count() as isize
                    + house::GREENHOUSES.len() as isize
                    + 1;
            let from = build.choice.index().unwrap_or_default() as isize;
            if let Some(choice) = Choice::at((from + step).rem_euclid(count) as usize) {
                self.choose(choice);
            }
            return;
        }
        if build.choice == Choice::Select {
            self.select_input(build, keys, command, pointer, farmer);
            return;
        }
        let back = held(KeyCode::ShiftLeft, KeyCode::ShiftRight);
        let turn = if matches!(command, Some(Command::RotateBack))
            || (back && keys.just_pressed(KeyCode::KeyR))
        {
            -1
        } else if matches!(command, Some(Command::Rotate)) || keys.just_pressed(KeyCode::KeyR) {
            1
        } else {
            pointer.wheel
        };
        build.turn = (i32::from(build.turn) + turn).rem_euclid(4) as u8;
        build.hover = pointer.cell.or(build.hover);
        if let (Choice::Tile(tile), Some(draft)) = (build.choice, build.road) {
            let free = held(KeyCode::ShiftLeft, KeyCode::ShiftRight);
            let cancel =
                keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel));
            let press = pointer.pressed
                || keys.just_pressed(KeyCode::KeyE)
                || keys.just_pressed(KeyCode::Enter);
            if cancel || pointer.remove {
                self.road_back(build, draft, cancel, pointer);
            } else {
                self.road_step(build, draft, tile, turn, free, press, pointer.at);
            }
            return;
        }
        if matches!(
            build.choice,
            Choice::Style(_) | Choice::Raise | Choice::Foundation
        ) {
            self.piece_input(build, keys, command, pointer, farmer);
            return;
        }
        if matches!(build.choice, Choice::Greenhouse(_)) {
            self.greenhouse_input(build, keys, command, pointer, farmer);
            return;
        }
        if build.choice == Choice::Pipe {
            self.pipe_input(build, keys, command, pointer);
            return;
        }
        if matches!(
            build.choice,
            Choice::Tile(_) | Choice::Shape(_) | Choice::PipeLift
        ) {
            self.brush_input(build, keys, command, pointer, farmer);
            return;
        }
        if build.choice == Choice::Clear
            && (pointer.pressed || pointer.remove)
            && let Some((_, bed)) = pointer.ray.and_then(|ray| self.planter_under(ray))
        {
            self.remove_planter(bed);
            return;
        }
        // A click on a tree or decoration, anywhere up its height, takes hold of it.
        // Fences are left alone, so a run can be dragged on from one.
        if (pointer.pressed || pointer.remove)
            && build.anchor.is_none()
            && let Some(piece) = pointer.ray.and_then(|ray| self.yard.under(ray))
            && !piece.joins()
            // A higher tier in hand is set over the lower one rather than taking hold of it.
            && !(pointer.pressed && self.upgrading(build))
        {
            if pointer.remove || build.choice == Choice::Clear {
                self.remember();
                self.scrap(piece);
                self.message = "Removed.";
            } else {
                self.building = None;
                self.yard_mode = true;
                self.yard_pick_up(piece, pointer.finger);
            }
            return;
        }
        if pointer.pressed {
            build.anchor = pointer.cell;
        }
        let cancel = keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel));
        if cancel || pointer.remove {
            // Either one first lets go of a run being dragged out.
            if build.anchor.take().is_some() {
                self.building = Some(build);
            } else if cancel {
                self.toggle_build();
            } else if let Some(cell) = build.hover {
                self.building = Some(build);
                self.take_down(cell, false);
            }
            return;
        }
        let by_key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
        if by_key {
            build.hover = build
                .hover
                .or(Some(grid::cell_at(plot_center(self.target) - PLOT_ORIGIN)));
        }
        let place = by_key || (pointer.released && build.anchor.is_some());
        // Written only on a change, so a still pointer leaves the farm untouched.
        if self.building != Some(build) {
            self.building = Some(build);
        }
        if place {
            self.put_down(farmer);
            build.anchor = None;
            self.building = Some(build);
        }
    }
}

impl Farm {
    /// Escape or a right-click takes back one press. With nothing drawn, a right-click
    /// removes what is under it and Escape finishes building.
    fn road_back(&mut self, mut build: Build, mut draft: Draft, cancel: bool, pointer: Pointer) {
        if draft.ended {
            draft = Draft {
                from: draft.from,
                to: draft.to,
                ..default()
            };
            self.message = "Click where it ends.";
        } else if draft.from.is_some() {
            draft = Draft::default();
            self.message = "Click where the road starts.";
        } else if cancel {
            self.toggle_build();
            return;
        } else if let Some(index) = pointer.at.and_then(|at| self.paint.road_at(at)) {
            self.remember();
            self.paint.remove_road(index);
            self.message = "Removed.";
        } else if let Some(cell) = build.hover
            && self.paint.on(cell).is_some()
        {
            self.take_down(cell, false);
        }
        build.road = Some(draft);
        self.building = Some(build);
    }

    /// The pointer moves the end or the bend of the road, and a press settles it.
    // Each argument is one input of the frame.
    #[allow(clippy::too_many_arguments)]
    fn road_step(
        &mut self,
        mut build: Build,
        mut draft: Draft,
        tile: Tile,
        turn: i32,
        free: bool,
        press: bool,
        at: Option<Vec2>,
    ) {
        if draft.ended {
            draft.nudge = (draft.nudge + 5 * turn as i16).clamp(-180, 180);
        }
        if let Some(at) = at {
            let from = draft.from.map(road::point);
            if let Some((from, to)) = from.zip(draft.to.filter(|_| draft.ended)) {
                draft.sweep = road::bend(from, road::point(to), at, free);
            } else {
                let roads = self.paint.roads();
                draft.to = Some(road::stored(match from {
                    Some(from) => road::end(from, at, roads, free),
                    None => road::start(at, roads, free),
                }));
            }
        }
        if press && let Some(to) = draft.to {
            if draft.from.is_none() {
                draft.from = Some(to);
                self.message = "Click where it ends.";
            } else if !draft.ended {
                if draft.from != Some(to) {
                    draft.ended = true;
                    self.message = "Move to bend it, then click to lay it.";
                }
            } else if let Some(road) = draft.road(tile) {
                if !self.road_fits(road) {
                    self.message = "Choose dry ends and keep the road clear of slopes and beds.";
                } else {
                    self.remember();
                    if self.paint.add_road(road) {
                        // The next one carries on from this end.
                        draft = Draft {
                            from: Some(to),
                            to: Some(to),
                            ..default()
                        };
                        self.message = "Click to carry on, or right-click to stop.";
                    } else {
                        self.past.pop();
                        self.message = "No more roads can be laid.";
                    }
                }
            }
        }
        build.road = Some(draft);
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// A ground or land brush in hand works on every hex a press is dragged over,
    /// and one undo takes back the whole stroke.
    /// Pipe is stretched: click where it starts, move, and click again to lay the run, which
    /// then carries on from there. A drag lays one run.
    fn pipe_input(
        &mut self,
        mut build: Build,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
    ) {
        let cancel = keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel));
        if cancel || pointer.remove {
            // Either one first lets go of the run being stretched.
            if build.from.take().or(build.anchor.take()).is_some() {
                build.anchor = None;
                self.message = "";
            } else if cancel {
                self.toggle_build();
                return;
            } else if let Some(cell) = build.hover.filter(|cell| self.pipes.has(*cell)) {
                self.remember();
                self.lift_pipe(cell);
            }
            self.building = Some(build);
            return;
        }
        let by_key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
        if pointer.pressed || by_key {
            build.anchor = build.hover;
        }
        if (pointer.released || by_key)
            && let Some((pressed, at)) = build.anchor.take().zip(build.hover)
        {
            match build.from {
                // The same hex again ends the run.
                Some(from) if from == at => {
                    build.from = None;
                    self.message = "";
                }
                Some(from) => {
                    self.lay_run(from, at);
                    build.from = Some(at);
                }
                None if pressed == at => {
                    if self.pipes.takes(at) || self.pipes.has(at) {
                        self.lay_run(at, at);
                        build.from = Some(at);
                        self.message = "Click where the pipe goes. Right-click to stop.";
                    }
                }
                None => self.lay_run(pressed, at),
            }
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// A floor or wall is painted along as the pointer is drawn; a window or door takes a
    /// press; a roof is marked out from one square to another; the upgrade raises what it is
    /// pressed on. A right-click takes down the piece under the pointer. A stroke undoes as one.
    fn piece_input(
        &mut self,
        mut build: Build,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        if keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel)) {
            if build.corner.take().is_none() {
                self.toggle_build();
                return;
            }
            self.building = Some(build);
            return;
        }
        if build.choice == Choice::Foundation {
            build.square = pointer.at.map(house::square).or(build.square);
            let key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
            if pointer.pressed || key {
                build.corner = build.square;
            }
            if (pointer.released || key)
                && let Some((from, to)) = build.corner.take().zip(build.square)
            {
                match self
                    .foundation(from, to, farmer)
                    .and_then(|plan| plan.after)
                {
                    Ok(after) if after != self.houses => {
                        self.remember();
                        self.rebuild(after);
                        self.message = "";
                    }
                    Ok(_) => self.message = "",
                    Err(reason) => self.message = reason,
                }
            }
            self.building = Some(build);
            return;
        }
        let style = match build.choice {
            Choice::Style(style) => Some(style),
            _ => None,
        };
        let shift = if let Some(Command::Storey(by)) = command {
            i16::from(by)
        } else if keys.any_just_pressed([KeyCode::PageUp, KeyCode::Equal, KeyCode::NumpadAdd]) {
            1
        } else if keys.any_just_pressed([
            KeyCode::PageDown,
            KeyCode::Minus,
            KeyCode::NumpadSubtract,
        ]) {
            -1
        } else {
            0
        };
        if shift != 0 {
            let level =
                (i16::from(self.house_style.level) + shift).clamp(0, i16::from(house::STOREYS) - 1);
            self.house_style.level = level as u8;
            self.message = ["Ground floor", "Upper floor"][usize::from(self.house_style.level)];
        }
        let level = self.house_style.level;
        let look = house::Look {
            turn: build.turn,
            ..self.house_style
        };
        // Above the ground, the pointer is taken where it meets the plane of that storey.
        let at = match (pointer.ray, pointer.at) {
            (Some(ray), Some(ground)) if level > 0 => {
                let up = crate::world::relief::footing(ground) + house::lift(level) + 0.06;
                let reach = (up - ray.origin.y) / ray.direction.y;
                (reach > 0.0)
                    .then(|| super::horizontal(ray.get_point(reach)))
                    .or(Some(ground))
            }
            _ => pointer.at,
        };
        // A wall is picked anywhere up its face, a bare edge or square on its storey.
        let face = pointer.ray.and_then(|ray| self.houses.under(ray, level));
        build.square = at.map(house::square).or(build.square);
        build.edge = face.or(at.map(house::Edge::near)).or(build.edge);
        let roofs = style.is_none_or(house::Style::roofing);
        if pointer.ray.is_some() || pointer.at.is_some() {
            build.aim = self.houses.aimed(pointer.ray, pointer.at, roofs);
        }
        let by_key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
        if by_key {
            let here = PLOT_ORIGIN + grid::center(grid::cell_at(farmer - PLOT_ORIGIN));
            build.square = build.square.or(Some(house::square(here)));
            build.edge = build.edge.or(Some(house::Edge::near(here)));
        }
        if pointer.remove {
            if let Some(found) = build.aim.take() {
                self.remember();
                let mut after = self.houses.clone();
                after.remove(found);
                self.rebuild(after);
                self.message = "Removed.";
            }
            self.building = Some(build);
            return;
        }
        let press = pointer.pressed || by_key;
        let release = pointer.released || by_key;
        let painted = matches!(style, Some(house::Style::Floor(_) | house::Style::Walls(_)));
        let roof = style.is_some_and(house::Style::roofing);
        if press {
            build.corner = build.square;
            if !roof {
                self.remember();
            }
        }
        match style {
            None => {
                if press {
                    let mut after = self.houses.clone();
                    match build.aim {
                        Some(found) if after.upgrade(found) => {
                            if self.rebuild(after) {
                                self.message = "Upgraded.";
                            }
                        }
                        Some(_) => self.message = "That is already the best there is.",
                        None => self.message = "Press a floor, wall or roof to upgrade it.",
                    }
                }
            }
            Some(style) if roof => {
                if release && let Some((from, to)) = build.corner.zip(build.square) {
                    let edge = house::Edge::near(house::centre(to));
                    let mut after = self.houses.clone();
                    if after.place(style, to, edge, from, look) {
                        self.remember();
                        if self.rebuild(after) {
                            self.message = "";
                        } else {
                            self.past.pop();
                        }
                    } else if from != to || !self.houses.roofed(to, level) {
                        self.message = "A roof goes over a floor with none on it yet.";
                    }
                }
            }
            Some(style) => {
                if (press || painted && build.corner.is_some())
                    && let Some((square, edge)) = build.square.zip(build.edge)
                {
                    if self.piece_fits(style, square, edge, farmer) {
                        let mut after = self.houses.clone();
                        after.place(style, square, edge, square, look);
                        if after == self.houses {
                            if press && matches!(style, house::Style::Stairs(_)) {
                                self.message =
                                    "Stairs need a floor, and an upper floor where they land.";
                            }
                        } else if self.rebuild(after) {
                            self.message = "";
                        }
                    } else if press {
                        self.message = if level > 0 {
                            "Upper floors go over a floor below, walls on an upper floor."
                        } else {
                            "That needs clear, level grass."
                        };
                    }
                }
            }
        }
        if release && build.corner.take().is_some() && !roof {
            // A stroke that changed nothing leaves nothing to undo.
            if self
                .past
                .last()
                .is_some_and(|(.., houses)| *houses == self.houses)
            {
                self.past.pop();
            }
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// A greenhouse in hand: its ghost stands where the pointer is, and a press builds it.
    fn greenhouse_input(
        &mut self,
        mut build: Build,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        if keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel)) {
            self.toggle_build();
            return;
        }
        build.square = pointer.at.map(house::square).or(build.square);
        let by_key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
        if by_key {
            let here = PLOT_ORIGIN + grid::center(grid::cell_at(farmer - PLOT_ORIGIN));
            build.square = build.square.or(Some(house::square(here)));
        }
        if (pointer.pressed || by_key)
            && let (Choice::Greenhouse(size), Some(square)) = (build.choice, build.square)
        {
            let greenhouse = house::GREENHOUSES[usize::from(size)];
            let mut after = self.houses.clone();
            if self.greenhouse_fits(greenhouse, square, build.turn, farmer)
                && after.add_greenhouse(greenhouse, square, build.turn)
            {
                self.remember();
                if self.rebuild(after) {
                    self.message = "Greenhouse built. Go in by its door.";
                } else {
                    self.past.pop();
                }
            } else {
                let after = {
                    let mut over = self.houses.clone();
                    over.add_greenhouse(greenhouse, square, build.turn);
                    over
                };
                self.message = match self.afford(&after) {
                    Err(short) if after != self.houses => short,
                    _ => "A greenhouse needs a clear, level patch of grass.",
                };
            }
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }

    /// Whether a floor, wall or fitting can go there with the farmer at `farmer`. What
    /// already stands can always be remade.
    pub(super) fn piece_fits(
        &self,
        style: house::Style,
        square: IVec2,
        edge: house::Edge,
        farmer: Vec2,
    ) -> bool {
        let level = self.house_style.level;
        if level > 0 {
            return self.houses.supported(style, square, edge, self.house_style);
        }
        match style {
            house::Style::Stairs(_) => true,
            house::Style::Floor(_) => {
                self.houses.floor(square, 0).is_some()
                    || self.clear_ground(house::centre(square), Vec2::splat(house::CELL / 2.0))
            }
            house::Style::Walls(_) | house::Style::Window(_) => {
                self.houses.walled(edge, 0) || {
                    let gap = (farmer - edge.middle()).abs() - edge.half();
                    gap.max_element() >= super::solid::BODY
                        && self.clear_ground(edge.middle(), edge.half())
                }
            }
            house::Style::Door(_) => {
                self.houses.walled(edge, 0) || self.clear_ground(edge.middle(), edge.half())
            }
            house::Style::Roof(_) | house::Style::Shape(_) => true,
        }
    }

    /// Level grass with nothing on it over a box of ground and a little round it, and clear of
    /// anything fixed or wide where a roof's eaves would reach.
    pub(super) fn clear_ground(&self, middle: Vec2, half: Vec2) -> bool {
        let reach = ((half.max_element() + 0.4) / grid::ROW).ceil() as i32 + 1;
        let near = grid::cell_at(middle - PLOT_ORIGIN);
        let eaves = half + EAVES;
        let ring = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |y| Vec2::new(x as f32, y as f32)))
            .map(|way| middle + eaves * way)
            .all(|point| {
                // Wide decorations, such as an arch, are no place for eaves either.
                let wide = self
                    .yard
                    .on(grid::cell_at(point - PLOT_ORIGIN))
                    .is_some_and(|piece| piece.cells().nth(1).is_some());
                !wide && !super::solid::taken(point)
            });
        ring && yard::open_lane(middle)
            && (-reach..=reach)
                .flat_map(|x| (-reach..=reach).map(move |y| near + IVec2::new(x, y)))
                .map(|cell| (cell, PLOT_ORIGIN + grid::center(cell)))
                .filter(|(_, at)| (*at - middle).abs().cmple(half + 0.2).all())
                .all(|(cell, at)| {
                    yard::open_lane(at)
                        && self.yard.on(cell).is_none()
                        && self.road_on(cell).is_none()
                        && self.sculpt.level(cell).is_none()
                        && !self.sites.covers(at)
                })
    }

    /// The building piece on a hex, the topmost first.
    fn piece_on(&self, cell: IVec2) -> Option<house::Target> {
        let at = PLOT_ORIGIN + grid::center(cell);
        let square = house::square(at);
        let over = house::centre(square);
        let above = Ray3d::new(Vec3::new(over.x, 40.0, over.y), Dir3::NEG_Y);
        self.houses.aimed(Some(above), Some(at), true)
    }

    /// The storey being built on, while a floor, wall or fitting is in hand.
    pub(super) fn shaping_level(&self) -> Option<u8> {
        self.shaping_house().then_some(self.house_style.level)
    }

    /// Whether a floor, wall or fitting is in hand, so roofs are lifted to see in.
    pub(super) fn shaping_house(&self) -> bool {
        self.building
            .is_some_and(|build| matches!(build.choice, Choice::Style(style) if !style.roofing()))
    }

    /// What the piece in hand would build, and whether it can go there.
    pub(super) fn house_plan(&self, farmer: Vec2) -> Option<(Vec<house::Section>, bool)> {
        let build = self.building?;
        let (sections, fits) = match build.choice {
            Choice::Foundation => {
                let to = build.square?;
                if build.corner.is_none() && self.houses.roofed(to, 0) {
                    return None;
                }
                let plan = self
                    .foundation(build.corner.unwrap_or(to), to, farmer)
                    .ok()?;
                (plan.shell.outline(), plan.after.is_ok())
            }
            Choice::Style(style) => {
                let square = build.square?;
                let edge = build.edge?;
                let from = if style.roofing() {
                    build.corner.unwrap_or(square)
                } else {
                    square
                };
                let look = house::Look {
                    turn: build.turn,
                    ..self.house_style
                };
                let sections = self.houses.preview(style, square, edge, from, look);
                let mut after = self.houses.clone();
                after.place(style, square, edge, from, look);
                // The walls are checked against the farmer only on setting down.
                let fits = self.piece_fits(style, square, edge, Vec2::INFINITY);
                (sections, fits && self.afford(&after).is_ok())
            }
            Choice::Greenhouse(size) => {
                let square = build.square?;
                let greenhouse = house::GREENHOUSES[usize::from(size)];
                let built = greenhouse.raise(square, build.turn);
                let fits = self.greenhouse_fits(greenhouse, square, build.turn, Vec2::INFINITY);
                (built.outline(), fits)
            }
            Choice::Raise => {
                let found = build.aim?;
                let mut after = self.houses.clone();
                let better = after.upgrade(found) && self.afford(&after).is_ok();
                (after.only(found), better)
            }
            _ => return None,
        };
        (!sections.is_empty()).then_some((sections, fits))
    }

    /// Lays the whole run as one change to undo.
    fn lay_run(&mut self, from: IVec2, to: IVec2) {
        self.remember();
        for cell in pipes::stroke(from, to) {
            self.lay_pipe(cell);
        }
        if self
            .past
            .last()
            .is_some_and(|(.., run, _, _, _)| *run == self.pipes.run)
        {
            self.past.pop();
        }
    }

    fn brush_input(
        &mut self,
        mut build: Build,
        keys: &ButtonInput<KeyCode>,
        command: Option<Command>,
        pointer: Pointer,
        farmer: Vec2,
    ) {
        if keys.just_pressed(KeyCode::Escape) || matches!(command, Some(Command::Cancel)) {
            self.toggle_build();
            return;
        }
        if pointer.remove
            && let Some(cell) = build.hover
        {
            if build.choice.pipes() {
                if self.pipes.has(cell) {
                    self.remember();
                    self.lift_pipe(cell);
                }
            } else if self.paint.on(cell).is_some()
                || self.sculpt.level(cell).is_some()
                || self.sculpt.rock(cell)
            {
                self.take_down(cell, false);
            }
            return;
        }
        let by_key = keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::Enter);
        if pointer.pressed || by_key {
            build.anchor = build.hover;
            if let Some(cell) = build.anchor {
                self.remember();
                if let Choice::Shape(shape) = build.choice {
                    build.level = self.stroke_level(shape, cell);
                }
            }
        }
        let stroke = build.anchor.zip(build.hover);
        if let Some((from, to)) = stroke {
            // A quick drag skips hexes between frames, so the whole line is laid.
            let cells = if build.choice == Choice::PipeLift {
                pipes::stroke(from, to)
            } else {
                grid::line(from, to)
            };
            for cell in cells {
                match build.choice {
                    Choice::Tile(tile) => self.paint_tile(cell, tile),
                    Choice::Shape(shape) => self.shape_stroke(shape, cell, build.level, farmer),
                    Choice::PipeLift => {
                        self.lift_pipe(cell);
                    }
                    _ => {}
                }
            }
            build.anchor = (!pointer.released && !by_key).then_some(to);
            // A stroke that changed nothing leaves nothing to undo.
            if build.anchor.is_none()
                && self
                    .past
                    .last()
                    .is_some_and(|(_, _, paint, sculpt, run, ..)| {
                        *paint == self.paint && *sculpt == self.sculpt && *run == self.pipes.run
                    })
            {
                self.past.pop();
            }
        }
        if self.building != Some(build) {
            self.building = Some(build);
        }
    }
}

/// What the mouse or a finger did this frame.
#[derive(Clone, Copy, Default)]
pub(super) struct Pointer {
    pub(super) cell: Option<IVec2>,
    /// The point of the ground under the pointer.
    pub(super) at: Option<Vec2>,
    /// The pointer's line into the world, for picking out what stands there.
    pub(super) ray: Option<Ray3d>,
    pub(super) pressed: bool,
    pub(super) released: bool,
    pub(super) remove: bool,
    /// Whether a finger is pointing, which confirms where to set down with a button.
    pub(super) finger: bool,
    /// Sixths of a turn asked for with the wheel.
    pub(super) wheel: i32,
}

impl Pointer {
    pub(super) fn read(
        mouse: &ButtonInput<MouseButton>,
        touches: Option<&Touches>,
        wheel: Option<&AccumulatedMouseScroll>,
        window: Option<&Window>,
        camera: Option<(&Camera, &GlobalTransform)>,
    ) -> Self {
        let finger = touches.and_then(|touches| {
            touches
                .iter()
                .next()
                .or_else(|| touches.iter_just_released().next())
                .map(|touch| touch.position())
        });
        let ray = window
            .zip(camera)
            .and_then(|(window, (camera, at))| pointer::ray(window, camera, at, finger));
        let at = ray.and_then(ground_point);
        let cell = at.map(|at| grid::cell_at(at - PLOT_ORIGIN));
        let scroll = wheel.map_or(0.0, |wheel| wheel.delta.y);
        Self {
            cell,
            at,
            ray,
            pressed: mouse.just_pressed(MouseButton::Left)
                || touches.is_some_and(Touches::any_just_pressed),
            released: mouse.just_released(MouseButton::Left)
                || touches.is_some_and(Touches::any_just_released),
            remove: mouse.just_pressed(MouseButton::Right),
            finger: finger.is_some(),
            wheel: i32::from(scroll > 0.0) - i32::from(scroll < 0.0),
        }
    }
}

/// One direction's run of rail from a fence, numbered as [`grid::links`] counts them.
#[derive(Component, Clone, Copy)]
pub(crate) struct Arm(pub(super) u8);

pub(super) fn arm_shown(arms: u16, direction: u8) -> Visibility {
    if arms & 1 << direction != 0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

#[derive(Default)]
pub(crate) struct Ghosts {
    of: Option<Choice>,
    models: Vec<Entity>,
    tiles: Vec<Entity>,
    /// The highlight over the plot about to be upgraded.
    slab: Option<Entity>,
    paint: Option<(Handle<Mesh>, [Handle<StandardMaterial>; 2])>,
    /// The ghost of the road being drawn, and what it was last made from.
    road: Option<(Entity, Handle<Mesh>)>,
    drawn: Option<(Road, bool)>,
}

type Spots<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (Without<Arm>, Without<crate::character::Player>),
>;

/// Shows what letting go would build: teal copies of the pieces, on teal or red hexes.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn preview(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    players: Query<&Transform, With<crate::character::Player>>,
    mut spots: Spots,
    mut tints: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut arms: Query<(&ChildOf, &Arm, &mut Visibility)>,
    mut shown: Local<Ghosts>,
    mut gizmos: Gizmos,
) {
    let build = farm.building;
    let of = build.map(|build| build.choice);
    if of.is_some_and(|choice| match choice {
        Choice::Decor(item) => {
            item.tier_tab() == Some("solar") || item.entry().key == "solar-path-light"
        }
        Choice::Kit(Kit::Led | Kit::Battery) => true,
        _ => false,
    }) {
        for (from, to) in farm.solar_links() {
            let point = |at: Vec2| Vec3::new(at.x, crate::world::relief::footing(at) + 0.22, at.y);
            gizmos.line(point(from), point(to), Color::srgb(1.0, 0.82, 0.42));
        }
        let power = farm.solar_coverage();
        let powered = farm.solar_cells();
        for &cell in &power {
            let centre = PLOT_ORIGIN + grid::center(cell);
            for side in 0..4 {
                if power.contains(&grid::beside(cell, side)) {
                    continue;
                }
                let normal = grid::SIDES[side];
                let edge = centre + normal * grid::SIZE * 0.5;
                let tangent = normal.perp() * grid::SIZE * 0.5;
                let point =
                    |at: Vec2| Vec3::new(at.x, crate::world::relief::footing(at) + 0.12, at.y);
                gizmos.line(
                    point(edge - tangent),
                    point(edge + tangent),
                    if powered.contains(&cell) {
                        Color::srgb(0.3, 0.95, 0.82)
                    } else {
                        Color::srgb(1.0, 0.65, 0.25)
                    },
                );
            }
        }
    }
    if shown.of != of {
        shown.of = of;
        for entity in shown.models.drain(..) {
            commands.entity(entity).despawn();
        }
    }
    let plan = build.map(Build::plan).unwrap_or_default();
    let farmer = players
        .single()
        .map_or(Vec2::ZERO, |player| horizontal(player.translation));
    let fits = build.map_or_else(Vec::new, |build| farm.fitting(build, &plan, farmer));
    let (mesh, colors) = shown
        .paint
        .get_or_insert_with(|| {
            let size = grid::SIZE * 0.94;
            let mesh = meshes.add(Cuboid::new(size.x, 0.004, size.y));
            let colors = [
                // Strong enough to read on warm paths under an evening sky.
                Color::srgba(0.92, 0.08, 0.06, 0.72),
                Color::srgba(0.3, 0.95, 0.9, 0.7),
            ]
            .map(|base_color| {
                materials.add(StandardMaterial {
                    base_color,
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    depth_bias: 8.0,
                    ..default()
                })
            });
            (mesh, colors)
        })
        .clone();
    let ghost = build.and_then(|build| match (build.choice, build.road) {
        (Choice::Tile(tile), Some(draft)) => draft.road(tile),
        _ => None,
    });
    let ghost = ghost.map(|road| (road, farm.road_fits(road)));
    if shown.drawn != ghost {
        shown.drawn = ghost;
        if let Some((road, fits)) = ghost {
            let made = ribbon(road);
            let color = colors[usize::from(fits)].clone();
            if let Some((entity, handle)) = shown.road.clone() {
                // The entity holds the handle, so the mesh is there to be replaced.
                let _ = meshes.insert(handle.id(), made);
                commands
                    .entity(entity)
                    .insert((MeshMaterial3d(color), Visibility::Inherited));
            } else {
                let handle = meshes.add(made);
                let entity = commands.spawn((
                    Mesh3d(handle.clone()),
                    MeshMaterial3d(color),
                    bevy::camera::visibility::NoFrustumCulling,
                ));
                shown.road = Some((entity.id(), handle));
            }
        } else if let Some((entity, _)) = shown.road {
            commands.entity(entity).insert(Visibility::Hidden);
        }
    }
    // The pool only grows; a new model shows from the next frame.
    if let Some(build) = build {
        while shown.models.len() < plan.len() {
            let model = match build.choice {
                Choice::Kit(kit) => build::model(&mut commands, &assets, kit, true, 0),
                Choice::Decor(item) => {
                    yard::model(&mut commands, &assets, item, Transform::IDENTITY, 0)
                }
                Choice::Upgrade
                | Choice::Tile(_)
                | Choice::Shape(_)
                | Choice::Pipe
                | Choice::Style(_)
                | Choice::Raise
                | Choice::Greenhouse(_)
                | Choice::Foundation
                | Choice::PipeLift
                | Choice::Clear
                | Choice::Select => break,
            };
            commands.entity(model).insert(Visibility::Hidden);
            shown.models.push(model);
        }
    }
    let plot = build
        .filter(|build| build.choice == Choice::Upgrade)
        .and_then(|_| plan.first())
        .and_then(|&cell| bed_at(cell))
        .and_then(plots::of);
    if let Some(plot) = plot {
        let at = plots::middle(plot);
        let place = Transform::from_xyz(at.x, 0.12, at.y);
        let color = colors[usize::from(fits[0])].clone();
        if let Some(slab) = shown.slab {
            if let Ok((mut transform, mut visibility)) = spots.get_mut(slab) {
                transform.set_if_neq(place);
                visibility.set_if_neq(Visibility::Inherited);
            }
            if let Ok(mut tint) = tints.get_mut(slab)
                && tint.0 != color
            {
                tint.0 = color;
            }
        } else {
            let size = plots::HALF * 2.0;
            let slab = meshes.add(Cuboid::new(size.x, 0.004, size.y));
            let slab = commands.spawn((Mesh3d(slab), MeshMaterial3d(color), place));
            shown.slab = Some(slab.id());
        }
    } else if let Some((_, mut visibility)) = shown.slab.and_then(|slab| spots.get_mut(slab).ok()) {
        visibility.set_if_neq(Visibility::Hidden);
    }
    let mut tiles = shown.tiles.clone().into_iter();
    for (index, &cell) in plan.iter().enumerate() {
        let Some(build) = build else { break };
        let (under, stand) = match build.choice {
            Choice::Decor(item) => {
                let piece = yard::Piece::new(item, cell, build.turn);
                (piece.cells().collect(), piece.transform())
            }
            // A plot lights up as one slab, below.
            Choice::Upgrade => (Vec::new(), Transform::IDENTITY),
            _ => {
                let at = PLOT_ORIGIN + grid::center(cell);
                (vec![cell], Transform::from_xyz(at.x, 0.0, at.y))
            }
        };
        for cell in under {
            let at = PLOT_ORIGIN + grid::center(cell);
            let y = crate::world::relief::footing(at) + 0.085;
            let place = Transform::from_xyz(at.x, y, at.y);
            let color = colors[usize::from(fits[index])].clone();
            let Some(tile) = tiles.next() else {
                let tile = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(color), place));
                shown.tiles.push(tile.id());
                continue;
            };
            if let Ok((mut transform, mut visibility)) = spots.get_mut(tile) {
                transform.set_if_neq(place);
                visibility.set_if_neq(Visibility::Inherited);
            }
            if let Ok(mut tint) = tints.get_mut(tile)
                && tint.0 != color
            {
                tint.0 = color;
            }
        }
        let Some(&model) = shown.models.get(index) else {
            continue;
        };
        if let Ok((mut transform, mut visibility)) = spots.get_mut(model) {
            transform.set_if_neq(stand);
            visibility.set_if_neq(Visibility::Inherited);
        }
        commands
            .entity(model)
            .insert_if_neq(super::assembly::Tint(fits[index]));
        if build.choice.joins() {
            let reach = match build.choice {
                Choice::Kit(_) => farm.fence_arms(cell, &plan),
                Choice::Decor(item) => farm.yard.fence_arms(item, cell, build.turn, &plan),
                _ => 0,
            };
            for (parent, arm, mut visible) in &mut arms {
                if parent.parent() == model {
                    visible.set_if_neq(arm_shown(reach, arm.0));
                }
            }
        }
    }
    let spare = shown.models.iter().skip(plan.len()).copied();
    for entity in tiles.chain(spare) {
        if let Ok((_, mut visibility)) = spots.get_mut(entity) {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// The flat strip the road would cover, with round ends.
fn ribbon(road: Road) -> Mesh {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    let mut vertex = |at: Vec2| {
        let y = crate::world::relief::footing(at);
        positions.push([at.x, y.max(0.0) + 0.085, at.y]);
        positions.len() as u32 - 1
    };
    let points = road.points();
    let last = points.len() - 1;
    let whole = road.length() < 0.01;
    if !whole {
        for pair in points.windows(2) {
            let side = (pair[1] - pair[0]).normalize_or_zero().perp() * road::HALF;
            let [a, b, c, d] = [
                pair[0] + side,
                pair[0] - side,
                pair[1] + side,
                pair[1] - side,
            ]
            .map(&mut vertex);
            indices.extend([a, c, b, b, c, d]);
        }
    }
    // Half discs, so the see-through ghost is not doubled over itself.
    let ends = [
        (points[0], points[1] - points[0]),
        (points[last], points[last - 1] - points[last]),
    ];
    for (end, inward) in ends.into_iter().take(if whole { 1 } else { 2 }) {
        let (first, span) = if whole {
            (0.0, TAU)
        } else {
            (inward.to_angle() + FRAC_PI_2, PI)
        };
        let hub = vertex(end);
        let rim: Vec<u32> = (0..=16)
            .map(|step| {
                let turn = first + span * step as f32 / 16.0;
                vertex(end + Vec2::from_angle(turn) * road::HALF)
            })
            .collect();
        for pair in rim.windows(2) {
            indices.extend([hub, pair[1], pair[0]]);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

/// The build bar's pieces: command, name, picture, price in coins and which tab holds it.
pub(super) fn catalogue() -> Vec<(String, String, &'static str, u32, &'static str)> {
    (0..)
        .map_while(Choice::at)
        .enumerate()
        .filter_map(|(index, choice)| {
            let (name, price) = match choice {
                Choice::Kit(kit) => (kit.name(), kit.price()),
                Choice::Upgrade => ("Plot upgrade · 40, 120, 240 coins", 0),
                Choice::Decor(item) => (item.entry().name, item.price()),
                Choice::Tile(tile) => (tile.name(), 0),
                Choice::Shape(shape) => (shape.name(), 0),
                Choice::Pipe => ("Water pipe", 0),
                Choice::Style(style) => (style.name(), 0),
                Choice::Raise => ("Upgrade", 0),
                Choice::Foundation => ("Foundation", 0),
                Choice::Greenhouse(_) => ("", 0),
                Choice::PipeLift | Choice::Clear | Choice::Select => return None,
            };
            if matches!(choice, Choice::Decor(item) if item.retired()) {
                return None;
            }
            let tab = match choice {
                Choice::Kit(Kit::Fence) => "fences",
                Choice::Kit(Kit::Lantern | Kit::Battery | Kit::Led) => "solar",
                Choice::Decor(item) if item.of_town() => "town",
                Choice::Decor(item) if item.of_lights() && !item.themed() => "lights",
                Choice::Decor(item) if item.tier_tab() == Some("solar") => "solar",
                Choice::Decor(item) if item.of_camp() => "camp",
                Choice::Decor(item) if item.tier_tab().is_some() => {
                    item.tier_tab().unwrap_or_default()
                }
                Choice::Decor(item) if item.of_fences() => "fences",
                Choice::Decor(item) if item.themed() => "themes",
                Choice::Decor(item) if item.of_farm() => "false",
                Choice::Decor(_) => "true",
                Choice::Tile(_) => "ground",
                Choice::Shape(_) => "land",
                Choice::Pipe => "water",
                Choice::Style(_) | Choice::Raise | Choice::Greenhouse(_) | Choice::Foundation => {
                    "house"
                }
                _ => "false",
            };
            let name = match choice {
                Choice::Style(style) if !style.price().is_empty() => {
                    format!("{name} · {}", style.price())
                }
                Choice::Greenhouse(size) => house::GREENHOUSES[usize::from(size)].label(),
                _ => name.to_owned(),
            };
            Some((format!("build-{index}"), name, choice.picture(), price, tab))
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
impl Farm {
    /// Hands the page the build bar once, then keeps it told what is in hand.
    pub(super) fn build_web(&self, doc: &web_sys::Document) {
        let Some(panel) = doc.get_element_by_id("farm-builder") else {
            return;
        };
        if !panel.has_attribute("data-catalogue") {
            let list = catalogue();
            if let Ok(json) = serde_json::to_string(&list) {
                let _ = panel.set_attribute("data-catalogue", &json);
            }
        }
        if self.building.is_some() {
            if let Ok(report) = serde_json::to_string(&self.solar_report())
                && panel.get_attribute("data-solar-report").as_deref() != Some(report.as_str())
            {
                let _ = panel.set_attribute("data-solar-report", &report);
            }
            let readout = self.solar_readout();
            if panel.get_attribute("data-solar-energy").as_deref() != Some(readout.as_str()) {
                let _ = panel.set_attribute("data-solar-energy", &readout);
            }
            let status = self.solar_status();
            if panel.get_attribute("data-solar-status").as_deref() != Some(status) {
                let _ = panel.set_attribute("data-solar-status", status);
            }
        }
        let chosen = self
            .building
            .map_or(String::new(), |build| match build.choice.index() {
                Some(index) => format!("build-{index}"),
                None if build.choice == Choice::Select => "build-select".to_owned(),
                None => "build-clear".to_owned(),
            });
        if panel.get_attribute("data-chosen").as_deref() != Some(&chosen) {
            let _ = panel.set_attribute("data-chosen", &chosen);
        }
        let road = if self.building.is_some_and(|build| build.road.is_some()) {
            "true"
        } else {
            "false"
        };
        if panel.get_attribute("data-road").as_deref() != Some(road) {
            let _ = panel.set_attribute("data-road", road);
        }
        let _ = if self.building.is_some() {
            panel.remove_attribute("hidden")
        } else {
            panel.set_attribute("hidden", "")
        };
        if let Some((index, at)) = self.moving
            && let Some(key) = PLACES.get(index).and_then(|place| place.key)
        {
            let _ = town::relocate(key, at);
        }
        let place = self.hovered_place();
        let hover = place.map_or("", |place| place.name.as_str());
        // Only what cannot be moved here says it opens the editor.
        let edits = place.is_some_and(|place| place.key.is_none());
        let _ = panel.toggle_attribute_with_force("data-editor", edits);
        if panel.get_attribute("data-hover").as_deref() != Some(hover) {
            let _ = panel.set_attribute("data-hover", hover);
        }
        if let Some((index, turn)) = self.town_pick
            && let Some(place) = PLACES.get(index)
        {
            let pick = format!("{},{},{turn}", place.at.x, place.at.y);
            if panel.get_attribute("data-town").as_deref() != Some(&pick) {
                let _ = panel.set_attribute("data-town", &pick);
            }
        }
        let (tower, open) = self.tower_offer();
        if panel.get_attribute("data-tower").as_deref() != Some(&tower) {
            let _ = panel.set_attribute("data-tower", &tower);
        }
        let open = if open { "true" } else { "false" };
        if panel.get_attribute("data-tower-open").as_deref() != Some(open) {
            let _ = panel.set_attribute("data-tower-open", open);
        }
        let undo = if self.past.is_empty() {
            "false"
        } else {
            "true"
        };
        if panel.get_attribute("data-undo").as_deref() != Some(undo) {
            let _ = panel.set_attribute("data-undo", undo);
        }
        let building = self.building.is_some();
        let removing = self
            .building
            .is_some_and(|build| build.choice == Choice::Clear);
        for (id, pressed) in [
            ("farm-build-button", building && !removing),
            ("farm-remove-tool", removing),
        ] {
            if let Some(button) = doc.get_element_by_id(id) {
                let wanted = if pressed { "true" } else { "false" };
                if button.get_attribute("aria-pressed").as_deref() != Some(wanted) {
                    let _ = button.set_attribute("aria-pressed", wanted);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(farm: &mut Farm, pointer: Pointer) {
        farm.build_input(None, &ButtonInput::default(), pointer, Vec2::ZERO);
    }

    fn at(cell: IVec2) -> Pointer {
        Pointer {
            cell: Some(cell),
            ..default()
        }
    }

    #[test]
    fn the_arrow_takes_hold_of_a_decoration_and_goes_back_in_hand_after() {
        let mut farm = Farm::default();
        farm.toggle_build_decor();
        assert_eq!(farm.building.unwrap().choice, Choice::Select);
        let piece = farm
            .yard
            .pieces()
            .find(|piece| piece.item.entry().key == "town-gate")
            .unwrap();
        let at = piece.posts().next().unwrap();
        let ray = Ray3d::new(Vec3::new(at.x + 3.0, 1.0, at.y), Dir3::NEG_X);
        let pointer = Pointer {
            ray: Some(ray),
            cell: Some(piece.cells().next().unwrap()),
            ..default()
        };
        frame(&mut farm, pointer);
        assert_eq!(
            farm.building.unwrap().target,
            Some(piece),
            "hovering picks it out"
        );
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..pointer
            },
        );
        assert!(farm.building.is_none() && farm.yard_held.is_some());
        farm.cancel_yard();
        farm.resume_select();
        assert_eq!(farm.building.unwrap().choice, Choice::Select);
        assert!(!farm.yard_mode);
    }

    #[test]
    fn a_removal_can_be_undone_and_a_piece_copied() {
        let mut farm = Farm::default();
        farm.toggle_build_decor();
        let piece = farm
            .yard
            .pieces()
            .find(|piece| piece.item.entry().key == "town-gate")
            .unwrap();
        let at = piece.posts().next().unwrap();
        let pointer = Pointer {
            ray: Some(Ray3d::new(Vec3::new(at.x + 3.0, 1.0, at.y), Dir3::NEG_X)),
            ..default()
        };
        frame(
            &mut farm,
            Pointer {
                remove: true,
                ..pointer
            },
        );
        assert!(!farm.yard.pieces().any(|other| other == piece));
        farm.undo();
        assert!(farm.yard.pieces().any(|other| other == piece));
        frame(&mut farm, pointer);
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyC);
        farm.build_input(None, &keys, pointer, Vec2::ZERO);
        assert_eq!(farm.building.unwrap().choice, Choice::Decor(piece.item));
    }

    #[test]
    fn the_arrow_takes_hold_of_town_buildings_and_street_lamps() {
        let at = crate::world::town::lanterns()[0];
        let bakery = crate::world::town::buildings()
            .iter()
            .find(|b| b.model == "bakery")
            .unwrap()
            .at;
        for (spot, key) in [(Vec2::from(at), "street-lamp"), (bakery, "bakery")] {
            let mut farm = Farm::default();
            farm.toggle_build_decor();
            let pointer = Pointer {
                ray: Some(Ray3d::new(Vec3::new(spot.x, 10.0, spot.y), Dir3::NEG_Y)),
                ..default()
            };
            frame(&mut farm, pointer);
            let piece = farm.building.unwrap().target.unwrap();
            assert_eq!(piece.item.entry().key, key);
            frame(
                &mut farm,
                Pointer {
                    remove: true,
                    ..pointer
                },
            );
            assert!(!farm.yard.pieces().any(|other| other == piece));
            farm.undo();
            assert!(farm.yard.pieces().any(|other| other == piece));
        }
    }

    #[test]
    fn the_tower_stands_west_of_the_field_on_ground_it_could_be_moved_to() {
        let index = PLACES
            .iter()
            .position(|place| place.key == Some("tower"))
            .unwrap();
        let at = PLACES[index].at;
        let farm = Farm::default();
        assert!(
            at.x < PLOT_ORIGIN.x - 18.0 * grid::WIDTH,
            "west of the beds"
        );
        let cell = grid::cell_at(at - PLOT_ORIGIN);
        assert!(farm.can_stand(&PLACES, index, cell, Vec2::new(30.0, 30.0)));
    }

    #[test]
    fn a_farm_building_is_picked_up_and_set_down_here() {
        let index = PLACES
            .iter()
            .position(|place| place.key == Some("tower"))
            .unwrap();
        let at = PLACES[index].at;
        let mut farm = Farm::default();
        farm.toggle_build_decor();
        let over = Pointer {
            ray: Some(Ray3d::new(Vec3::new(at.x, 20.0, at.y), Dir3::NEG_Y)),
            cell: Some(grid::cell_at(at - PLOT_ORIGIN)),
            ..default()
        };
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..over
            },
        );
        assert_eq!(farm.building.unwrap().carry, Some(index));
        let away = Vec2::new(30.0, 30.0);
        let free = (-60..60)
            .flat_map(|y| (-60..40).map(move |x| IVec2::new(x, y)))
            .find(|cell| farm.can_stand(&PLACES, index, *cell, away))
            .unwrap();
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..super::tests::at(free)
            },
        );
        assert_eq!(farm.moving.map(|moving| moving.0), Some(index));
    }

    #[test]
    fn a_dragged_pipe_is_unbroken_and_the_trash_lifts_it() {
        let mut farm = Farm::default();
        let from = IVec2::new(-9, 14);
        let to = from + IVec2::new(3, 5);
        farm.choose(Choice::Pipe);
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..at(from)
            },
        );
        frame(&mut farm, at(to));
        frame(
            &mut farm,
            Pointer {
                released: true,
                ..at(to)
            },
        );
        let laid = farm.pipes.run.len();
        assert!(farm.pipes.has(from) && farm.pipes.has(to));
        assert!(laid > 5, "no gaps between the two ends");
        farm.choose(Choice::Clear);
        assert_eq!(farm.building.unwrap().choice, Choice::PipeLift);
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..at(from)
            },
        );
        frame(&mut farm, at(to));
        frame(
            &mut farm,
            Pointer {
                released: true,
                ..at(to)
            },
        );
        assert!(farm.pipes.run.is_empty());
        farm.undo();
        assert_eq!(farm.pipes.run.len(), laid);
    }

    #[test]
    fn pipe_stretches_from_click_to_click_until_clicked_twice() {
        let mut farm = Farm::default();
        let click = |farm: &mut Farm, cell| {
            frame(
                farm,
                Pointer {
                    pressed: true,
                    ..at(cell)
                },
            );
            frame(
                farm,
                Pointer {
                    released: true,
                    ..at(cell)
                },
            );
        };
        let [start, bend, end] = [IVec2::new(-9, 14), IVec2::new(-4, 14), IVec2::new(-4, 20)];
        farm.choose(Choice::Pipe);
        click(&mut farm, start);
        frame(&mut farm, at(bend));
        assert_eq!(
            farm.pipes.run.len(),
            1,
            "moving only shows where it would go"
        );
        click(&mut farm, bend);
        assert!(farm.pipes.has(bend));
        click(&mut farm, end);
        assert!(farm.pipes.has(end));
        let laid = farm.pipes.run.len();
        click(&mut farm, end);
        assert_eq!(farm.building.unwrap().from, None);
        click(&mut farm, IVec2::new(-9, 20));
        assert_eq!(
            farm.pipes.run.len(),
            laid + 1,
            "a fresh start, not a continuation"
        );
        farm.undo();
        farm.undo();
        assert!(!farm.pipes.has(end) && farm.pipes.has(bend));
    }

    #[test]
    fn a_dragged_ground_tile_paints_a_stroke_that_undoes_at_once() {
        let brush = (0..)
            .map_while(Choice::at)
            .find(|choice| *choice == Choice::Tile(Tile::Stone))
            .unwrap();
        let mut farm = Farm::default();
        farm.choose(brush);
        let from = (-60..60)
            .flat_map(|y| (-60..40).map(move |x| IVec2::new(x, y)))
            .find(|cell| (0..4).all(|step| farm.paintable(*cell + IVec2::X * step)))
            .unwrap();
        let to = from + IVec2::X * 3;
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..at(from)
            },
        );
        frame(&mut farm, at(to));
        frame(
            &mut farm,
            Pointer {
                released: true,
                ..at(to)
            },
        );
        assert_eq!(farm.paint.tiles().count(), 4);
        frame(
            &mut farm,
            Pointer {
                remove: true,
                ..at(to)
            },
        );
        assert_eq!(farm.paint.on(to), None);
        farm.undo();
        farm.undo();
        assert!(farm.paint.is_empty());
    }

    #[test]
    fn three_presses_lay_a_road_that_undoes_and_can_be_removed() {
        let mut farm = Farm::default();
        let open = |cell: &IVec2| {
            (-1..6).all(|x| (-2..3).all(|y| farm.paintable(*cell + IVec2::new(x, y))))
        };
        let cell = (-60..60)
            .flat_map(|y| (-60..40).map(move |x| IVec2::new(x, y)))
            .find(open)
            .unwrap();
        farm.choose(Choice::Tile(Tile::Brick));
        farm.toggle_road();
        let start = PLOT_ORIGIN + grid::center(cell);
        let press = |at: Vec2| Pointer {
            at: Some(at),
            cell: Some(grid::cell_at(at - PLOT_ORIGIN)),
            pressed: true,
            ..default()
        };
        let remove = |at: Vec2| Pointer {
            pressed: false,
            remove: true,
            ..press(at)
        };
        let far = start + Vec2::new(3.0 * grid::WIDTH, 0.0);
        frame(&mut farm, press(start));
        frame(&mut farm, press(far));
        assert!(
            farm.paint.roads().is_empty(),
            "the end is bent before it is laid"
        );
        frame(&mut farm, press(far));
        let road = farm.paint.roads()[0];
        assert_eq!((road.tile, road.sweep), (Tile::Brick, 0));
        assert_eq!(farm.paint.at((start + far) / 2.0), Some(Tile::Brick));
        // The first right-click ends the chain, the second takes the road up.
        frame(&mut farm, remove(start));
        frame(&mut farm, remove(start));
        assert!(farm.paint.roads().is_empty());
        farm.undo();
        assert_eq!(farm.paint.roads(), [road]);
        let kept = serde_json::to_string(&farm.paint).unwrap();
        let read: crate::farm::Painted = serde_json::from_str(&kept).unwrap();
        assert_eq!(read, farm.paint);
        farm.undo();
        assert_eq!(serde_json::to_string(&farm.paint).unwrap(), "[]");
    }

    #[test]
    fn the_build_bar_lists_past_the_retired_pieces() {
        let list = catalogue();
        // The building pieces are offered last, so a list cut short never reaches them.
        assert_eq!(list.last().unwrap().1, "Foundation");
        let tail = list.len() - house::GREENHOUSES.len() - 1;
        assert_eq!(list[tail - 1].1, "Upgrade");
        assert!(list[tail..].iter().all(|piece| piece.4 == "house"));
        assert!(list.iter().any(|piece| piece.4 == "water"));
        assert!(list.iter().any(|piece| piece.4 == "camp"));
    }

    #[test]
    fn every_piece_has_its_picture() {
        for choice in (0..).map_while(Choice::at) {
            let path = format!("assets/farm/ui/build/{}.webp", choice.picture());
            assert!(std::path::Path::new(&path).is_file(), "{path}");
        }
    }

    #[test]
    fn an_upper_floor_waits_for_the_floor_below() {
        let mut farm = Farm::default();
        let floor = house::Style::Floor(house::Floors::Plank);
        let square = IVec2::new(3, 3);
        let edge = house::Edge::near(house::centre(square));
        farm.house_style.level = 1;
        assert!(!farm.piece_fits(floor, square, edge, Vec2::INFINITY));
        farm.house_style.level = 0;
        farm.houses
            .place(floor, square, edge, square, farm.house_style);
        farm.house_style.level = 1;
        assert!(farm.piece_fits(floor, square, edge, Vec2::INFINITY));
    }

    #[test]
    fn a_floor_and_wall_are_painted_walled_in_and_undone_a_stroke_at_a_time() {
        let mut farm = Farm::default();
        (
            farm.materials.wood,
            farm.materials.stone,
            farm.materials.fiber,
        ) = (50, 50, 50);
        let floor = house::Style::Floor(house::Floors::Plank);
        farm.choose(Choice::Style(floor));
        let spot = (-40..40)
            .flat_map(|x| (-40..40).map(move |y| IVec2::new(x, y)))
            .find(|&at| {
                (0..3).all(|x| {
                    let square = at + IVec2::new(x, 0);
                    let edge = house::Edge::near(house::centre(square));
                    farm.piece_fits(floor, square, edge, Vec2::INFINITY)
                        && farm.walkable(house::centre(square))
                })
            })
            .expect("somewhere to build");
        let on = |x: i32| house::centre(spot + IVec2::new(x, 0));
        let pointer = |at, pressed, released| Pointer {
            at: Some(at),
            pressed,
            released,
            ..default()
        };
        frame(&mut farm, pointer(on(0), true, false));
        frame(&mut farm, pointer(on(1), false, false));
        frame(&mut farm, pointer(on(2), false, true));
        assert!((0..3).all(|x| farm.houses.floor(spot + IVec2::new(x, 0), 0).is_some()));

        farm.choose(Choice::Style(house::Style::Walls(house::Walls::Brick)));
        let north = on(1) - Vec2::Y * house::CELL / 2.0;
        frame(&mut farm, pointer(north, true, true));
        assert!(farm.houses.walled(house::Edge::near(north), 0));
        assert!(!farm.walkable(north));

        farm.choose(Choice::Style(house::Style::Roof(house::Roofing::Red)));
        frame(&mut farm, pointer(on(1), true, false));
        frame(&mut farm, pointer(on(1), false, true));
        assert!((0..3).all(|x| farm.houses.roofed(spot + IVec2::new(x, 0), 0)));

        farm.undo();
        assert!(!farm.houses.roofed(spot, 0));
        farm.undo();
        assert!(farm.walkable(north));
        farm.undo();
        assert!(farm.houses.is_empty());
    }

    /// The middle square of a spot where greenhouse `size` can go.
    fn glass_spot(farm: &Farm, size: usize) -> IVec2 {
        let greenhouse = house::GREENHOUSES[size];
        (-40..40)
            .flat_map(|x| (-40..40).map(move |y| IVec2::new(x, y)))
            .find(|&at| farm.greenhouse_fits(greenhouse, at, 0, Vec2::INFINITY))
            .expect("somewhere to build")
    }

    #[test]
    fn foundation_drag_resizes_and_undo_restores_the_original_shell() {
        let mut farm = Farm::default();
        farm.materials.wood = 900;
        farm.materials.fiber = 900;
        farm.materials.stone = 900;
        let start = glass_spot(&farm, 0) - IVec2::splat(2);
        farm.choose(Choice::Foundation);
        let drag = |farm: &mut Farm, from, to| {
            frame(
                farm,
                Pointer {
                    at: Some(house::centre(from)),
                    pressed: true,
                    ..default()
                },
            );
            frame(
                farm,
                Pointer {
                    at: Some(house::centre(to)),
                    released: true,
                    ..default()
                },
            );
        };
        let corner = start + IVec2::splat(2);
        drag(&mut farm, start, corner);
        let built = farm.houses.clone();
        assert!(built.roofed(corner, 0), "{}", farm.message);
        assert!(built.walled(house::Edge::near(start.as_vec2() * house::CELL), 0));
        let far = corner + IVec2::ONE;
        assert!(
            farm.foundation(corner, far, house::centre(far))
                .unwrap()
                .after
                .is_err()
        );
        drag(&mut farm, corner, far);
        assert!(farm.houses.roofed(far, 0), "{}", farm.message);
        assert!(farm.houses.floor(far, 0).is_some());
        drag(&mut farm, far, far + IVec2::splat(12));
        assert!(farm.houses.roofed(far, 0));
        farm.undo();
        assert_eq!(farm.houses, built);
        farm.undo();
        assert!(farm.houses.is_empty());
    }

    #[test]
    fn a_greenhouse_goes_up_whole_for_its_price_and_comes_down_in_one_undo() {
        let mut farm = Farm::default();
        (farm.materials.wood, farm.materials.stone) = (200, 300);
        farm.choose(Choice::Greenhouse(0));
        let spot = glass_spot(&farm, 0);
        frame(
            &mut farm,
            Pointer {
                at: Some(house::centre(spot)),
                pressed: true,
                ..default()
            },
        );
        let built = house::GREENHOUSES[0].raise(spot, 0);
        assert_eq!(farm.houses, built);
        assert!(farm.materials.wood < 200 && farm.materials.stone < 300);
        // The door faces south, and glass roofs stay on for looking in.
        assert!(farm.houses.roofed(spot, 0) && farm.houses.floor(spot, 0).is_some());
        farm.undo();
        assert!(farm.houses.is_empty());
        assert_eq!((farm.materials.wood, farm.materials.stone), (200, 300));
    }

    #[test]
    fn a_greenhouse_needs_its_materials_and_a_quarter_turn_swaps_its_sides() {
        let mut farm = Farm::default();
        (farm.materials.wood, farm.materials.stone) = (200, 300);
        let spot = glass_spot(&farm, 1);
        let stock = farm.materials;
        farm.materials = Default::default();
        assert!(!farm.greenhouse_fits(house::GREENHOUSES[1], spot, 0, Vec2::INFINITY));
        farm.materials = stock;
        let wide = house::GREENHOUSES[1].raise(spot, 0).sections();
        let tall = house::GREENHOUSES[1].raise(spot, 1).sections();
        assert_ne!(wide, tall);
        assert!(farm.greenhouse_fits(house::GREENHOUSES[1], spot, 0, Vec2::INFINITY));
        // Standing inside it, the walls would go up round the farmer.
        assert!(!farm.greenhouse_fits(house::GREENHOUSES[1], spot, 0, house::centre(spot)));
    }

    #[test]
    fn a_dragged_fence_runs_straight_up_and_stays_in_hand() {
        let mut farm = Farm::default();
        farm.market.coins = 20;
        let from = IVec2::new(-9, 14);
        let to = from + IVec2::new(0, 6);
        for bed in [0, 1, 2, 3, 4, 5, 6].map(|row| bed_at(from + IVec2::new(0, row)).unwrap()) {
            farm.plots[bed] = default();
        }
        let bed = |row| bed_at(from + IVec2::new(0, row)).unwrap();
        farm.toggle_build();
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                ..at(from)
            },
        );
        frame(
            &mut farm,
            Pointer {
                released: true,
                ..at(to)
            },
        );
        for row in 0..=6 {
            assert_eq!(farm.plots[bed(row)].fixture, Some(Kit::Fence), "{row}");
        }
        assert_eq!(farm.market.coins, 6);
        // North and south, and no rail leans off the line.
        assert_eq!(
            farm.fence_arms(from + IVec2::new(0, 2), &[]),
            1 << 2 | 1 << 6
        );
        assert!(farm.building.is_some());
        frame(
            &mut farm,
            Pointer {
                remove: true,
                ..at(to)
            },
        );
        assert_eq!(farm.plots[bed(6)].fixture, None);
        assert_eq!(farm.market.coins, 8);
    }

    #[test]
    fn tiered_pieces_cost_coins_that_removal_and_undo_square() {
        let pick = |key: &str| {
            yard::CATALOG
                .iter()
                .position(|entry| entry.key == key)
                .and_then(|index| Choice::at(Kit::ALL.len() + 1 + index))
                .unwrap()
        };
        let mut farm = Farm::default();
        farm.yard = yard::Yard::default();
        let cell = grid::cell_at(Vec2::new(-9.5, -11.5) - PLOT_ORIGIN);
        let press = Pointer {
            pressed: true,
            released: true,
            ..at(cell)
        };
        farm.market.coins = 10;
        farm.choose(pick("bank-1"));
        frame(&mut farm, press);
        assert!(farm.yard.on(cell).is_none(), "too dear");
        farm.market.coins = 100;
        frame(&mut farm, at(cell));
        frame(&mut farm, press);
        assert_eq!(farm.market.coins, 75);
        farm.choose(pick("bank-2"));
        frame(&mut farm, at(cell));
        frame(&mut farm, press);
        assert_eq!(farm.market.coins, 45, "an upgrade pays the difference");
        frame(
            &mut farm,
            Pointer {
                remove: true,
                ..at(cell)
            },
        );
        assert_eq!(farm.market.coins, 100);
        farm.undo();
        assert_eq!(farm.market.coins, 45);
        farm.undo();
        farm.undo();
        assert_eq!(farm.market.coins, 100);
    }

    #[test]
    fn a_decoration_places_on_release_and_turns_with_the_wheel() {
        let mut farm = Farm::default();
        let cell = grid::cell_at(Vec2::new(-9.5, -11.5) - PLOT_ORIGIN);
        let bird = yard::CATALOG
            .iter()
            .position(|entry| entry.key == "birdbath")
            .and_then(|index| Choice::at(Kit::ALL.len() + 1 + index))
            .unwrap();
        farm.choose(bird);
        frame(
            &mut farm,
            Pointer {
                wheel: -1,
                ..at(cell)
            },
        );
        assert_eq!(farm.building.unwrap().turn, 3);
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                released: true,
                ..at(cell)
            },
        );
        assert!(farm.yard.on(cell).is_some());
        assert_eq!(farm.building.unwrap().choice, bird);
        frame(
            &mut farm,
            Pointer {
                remove: true,
                ..at(cell)
            },
        );
        assert!(farm.yard.on(cell).is_none());
    }

    #[test]
    fn the_build_and_remove_tools_swap_and_put_themselves_away() {
        let mut farm = Farm::default();
        // The page's Build button opens with the arrow in hand.
        farm.toggle_build_decor();
        assert_eq!(farm.building.unwrap().choice, Choice::Select);
        // Remove swaps the tool in hand and keeps the build bar up.
        farm.toggle_remove_mode();
        assert_eq!(farm.building.unwrap().choice, Choice::Clear);
        // Build goes back to the arrow rather than ending the session.
        farm.toggle_build_decor();
        assert_eq!(farm.building.unwrap().choice, Choice::Select);
        // Pressed again, each button finishes building.
        farm.toggle_build_decor();
        assert!(farm.building.is_none());
        // Remove opens directly from walking, and closes on a second press.
        farm.toggle_remove_mode();
        assert_eq!(farm.building.unwrap().choice, Choice::Clear);
        farm.toggle_remove_mode();
        assert!(farm.building.is_none());
    }

    #[test]
    fn the_remove_tool_takes_down_a_clicked_decoration_and_stays_in_hand() {
        let mut farm = Farm::default();
        let cell = grid::cell_at(Vec2::new(-9.5, -11.5) - PLOT_ORIGIN);
        let bird = yard::CATALOG
            .iter()
            .position(|entry| entry.key == "birdbath")
            .and_then(|index| Choice::at(Kit::ALL.len() + 1 + index))
            .unwrap();
        farm.choose(bird);
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                released: true,
                ..at(cell)
            },
        );
        assert!(farm.yard.on(cell).is_some());
        // Open the temporary Remove tool from a walking state where possible.
        farm.toggle_build();
        farm.toggle_remove_mode();
        frame(
            &mut farm,
            Pointer {
                pressed: true,
                released: true,
                ..at(cell)
            },
        );
        assert!(farm.yard.on(cell).is_none());
        assert_eq!(farm.building.unwrap().choice, Choice::Clear);
    }

    #[test]
    fn clicking_a_tree_in_build_mode_takes_hold_of_it_and_right_click_removes_it() {
        // Halfway up the canopy, seen at the game's slant: the ground behind it is empty.
        let aim = |farm: &Farm| {
            let at = farm.yard.fruit_tree(0).unwrap();
            let from = Vec3::new(3.8, 4.17, 7.08);
            Ray3d::new(Vec3::new(at.x, 2.2, at.y) + from, Dir3::new(-from).unwrap())
        };
        for remove in [false, true] {
            let mut farm = Farm::default();
            let trees = farm.yard.blockers().len();
            farm.toggle_build();
            let pointer = Pointer {
                ray: Some(aim(&farm)),
                pressed: !remove,
                remove,
                ..default()
            };
            frame(&mut farm, pointer);
            assert_eq!(farm.yard.blockers().len(), trees - 1);
            assert_eq!(farm.building.is_some(), remove);
            assert_eq!(farm.arranging_yard(), !remove);
        }
    }

    #[test]
    fn a_planter_bed_can_be_taken_down_undone_and_put_back_for_nothing() {
        let mut farm = Farm {
            planters: 3,
            ..Farm::default()
        };
        let bed = FIELD_BEDS + 1;
        farm.plots[bed].tilled = true;
        let grown = farm.plots[bed];
        let coins = farm.market.coins;
        farm.remove_planter(bed);
        assert!(!farm.has_bed(bed) && farm.has_bed(bed - 1) && farm.has_bed(bed + 1));
        assert!(farm.walkable(plot_center(bed)));
        farm.undo();
        assert!(farm.has_bed(bed));
        assert_eq!(farm.plots[bed], grown);
        farm.take_down(plot_cell(bed), false);
        assert!(!farm.has_bed(bed));
        farm.buy_planter();
        assert!(farm.has_bed(bed));
        assert_eq!(farm.market.coins, coins);
    }
}
