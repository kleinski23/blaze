//! The native counterpart of the page's menus: one card of tabs, pictures and buttons that send
//! the same commands the page does.
use super::*;
use crate::farm::{Leisure, builder, catalogue, cooking, home, shop, skills, yard};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use std::{cmp::Ordering, sync::LazyLock};

/// How long, in seconds, a message stays up.
const MESSAGE: f32 = 6.0;
/// Pictures shown at once.
const TILES: usize = 12;
const KINDS: [(&str, &str); 14] = [
    ("Farm", "false"),
    ("House", "house"),
    ("Garden", "true"),
    ("Fences", "fences"),
    ("Themes", "themes"),
    ("Machines", "machines"),
    ("Solar", "solar"),
    ("Halls", "halls"),
    ("Town", "town"),
    ("Camp", "camp"),
    ("Lights", "lights"),
    ("Ground", "ground"),
    ("Land", "land"),
    ("Water", "water"),
];
const KIT: [&str; 4] = ["Tools", "Bike", "Rest", "Settings"];

/// Cells of the painted key sheet.
const CLOSE: usize = 0;
const DONE: usize = 2;
const BIN: usize = 3;
const LEFT: usize = 6;
const RIGHT: usize = 7;
const UP: usize = 8;
const DOWN: usize = 9;
const TURN: usize = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
    #[default]
    Place,
    Build,
    Decor,
    Arrange,
    Kit,
    Display,
    Kitchen,
    DayEnd,
}

#[derive(Clone, Copy)]
pub(super) enum Order {
    Farm(Command),
    Stats,
    Town,
}

#[derive(Clone, PartialEq)]
enum Face {
    /// A painted key, and whether it is mirrored.
    Key(usize, bool),
    Word,
}

#[derive(Clone, PartialEq)]
struct Act {
    face: Face,
    name: String,
    open: bool,
    lit: bool,
}

#[derive(Clone, PartialEq)]
struct Tile {
    name: String,
    detail: String,
    image: String,
    open: bool,
    lit: bool,
}

/// Everything the card shows; the card is only built again when this changes.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Look {
    kind: Kind,
    nursery: Option<crate::farm::nursery::Nursery>,
    title: String,
    note: String,
    /// The note tells of a fish that got away.
    lost: bool,
    /// How far up the place card sits.
    lift: f32,
    tabs: Vec<&'static str>,
    tab: usize,
    tiles: Vec<Tile>,
    page: usize,
    pages: usize,
    acts: Vec<Act>,
    solar: Option<Solar>,
}

/// How the farm's solar power stands, beside the build bar.
#[derive(Clone, PartialEq)]
struct Solar {
    setup: String,
    /// The pieces of a kit in order, which is next, and whether it is there to choose.
    steps: Vec<(&'static str, Ordering, bool)>,
    /// Where the steps are among the orders.
    first: usize,
    summary: String,
    warning: String,
    circuits: Vec<Circuit>,
}

#[derive(Clone, PartialEq)]
struct Circuit {
    name: String,
    state: String,
    percent: u32,
    values: String,
    hint: String,
}

#[derive(Default)]
pub(super) struct Panel {
    pub(super) look: Look,
    /// What each picture, then each button, does.
    orders: Vec<Order>,
    /// The tab left open in the build bar, the decorating bar and the kit.
    tabs: [usize; 3],
    page: usize,
    remainder: f32,
    /// The last thing the farm said, and when.
    said: (&'static str, f32),
}

struct Piece {
    name: String,
    image: String,
    price: u32,
    tab: usize,
    command: Command,
    /// Its place in the catalogue, to tell what is in hand.
    index: usize,
}

static BUILDS: LazyLock<Vec<Piece>> = LazyLock::new(|| {
    builder::catalogue()
        .into_iter()
        .filter_map(|(id, name, picture, price, kind)| {
            let index = id.strip_prefix("build-")?.parse().ok()?;
            Some(Piece {
                name,
                image: picture_path(picture),
                price,
                tab: KINDS.iter().position(|(_, key)| *key == kind)?,
                command: Command::Choose(builder::Choice::at(index)?),
                index,
            })
        })
        .collect()
});

/// The page's farmhouse catalogue: finishes, then furniture, then what also stands outdoors.
static ROOMS: LazyLock<Vec<Piece>> = LazyLock::new(|| {
    let finishes = catalogue::FINISHES
        .iter()
        .enumerate()
        .flat_map(|(surface, styles)| {
            styles
                .iter()
                .enumerate()
                .map(move |(style, (model, name))| Piece {
                    name: (*name).into(),
                    image: picture_path(&format!("home-{model}")),
                    price: 0,
                    tab: surface,
                    command: Command::Finish(surface, style),
                    index: style,
                })
        });
    let furniture = (0..).map_while(home::Item::at).map(|item| Piece {
        name: item.entry().name.into(),
        image: picture_path(&format!("home-{}", item.entry().key)),
        price: 0,
        tab: usize::from(item.entry().tab),
        command: Command::Pick(item),
        index: item.index(),
    });
    let outdoor = (0..).map_while(yard::Item::at).map(|item| Piece {
        name: item.entry().name.into(),
        image: picture_path(item.entry().key),
        price: 0,
        tab: usize::from(item.entry().tab + yard::TAB),
        command: Command::PickYard(item),
        index: item.index(),
    });
    finishes.chain(furniture).chain(outdoor).collect()
});

fn picture_path(name: &str) -> String {
    format!("farm/ui/build/{name}.webp")
}

/// The built-in font has only plain characters.
pub(super) fn plain(text: &str) -> String {
    text.replace(['’', '‘'], "'")
        .replace(" · ", " / ")
        .replace('·', "/")
        .replace('→', ">")
        .replace('×', "x")
        .replace(['—', '–'], "-")
}

fn kind(hud_view: View, farm: &Farm) -> Kind {
    if farm.day_ending {
        Kind::DayEnd
    } else if farm.designing() {
        Kind::Display
    } else if hud_view == View::Kit {
        Kind::Kit
    } else if farm.building.is_some() {
        Kind::Build
    } else if farm.is_indoors() && farm.decorating() {
        Kind::Decor
    } else if !farm.is_indoors() && farm.arranging_yard() {
        Kind::Arrange
    } else if farm.kitchen {
        Kind::Kitchen
    } else {
        Kind::Place
    }
}

impl Panel {
    fn slot(kind: Kind) -> Option<usize> {
        [Kind::Build, Kind::Decor, Kind::Kit]
            .iter()
            .position(|k| *k == kind)
    }

    pub(super) fn takes_the_belt(&self) -> bool {
        self.look.kind != Kind::Place
    }

    pub(super) fn turn(&mut self, step: isize) {
        self.page = self
            .page
            .saturating_add_signed(step)
            .min(self.look.pages.saturating_sub(1));
    }

    pub(super) fn wheel(&mut self, scroll: &mut AccumulatedMouseScroll) {
        self.remainder -= match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 48.,
        };
        scroll.delta.y = 0.;
        self.turn(self.remainder.trunc() as isize);
        self.remainder = self.remainder.fract();
    }

    pub(super) fn choose_tab(&mut self, tab: usize) {
        if let Some(slot) = Self::slot(self.look.kind) {
            self.tabs[slot] = tab;
            self.page = 0;
        }
    }

    pub(super) fn order(&self, index: usize) -> Option<Order> {
        let tiles = &self.look.tiles;
        let open = match index.checked_sub(tiles.len()) {
            Some(act) => self.look.acts.get(act)?.open,
            None => tiles[index].open,
        };
        self.orders.get(index).copied().filter(|_| open)
    }

    /// The button, picture or tab of this name, for the scripted test run.
    pub(super) fn named(&self, name: &str) -> Option<Hit> {
        let same = |other: &str| other.eq_ignore_ascii_case(name);
        let tiles = self.look.tiles.iter().map(|tile| &tile.name);
        tiles
            .chain(self.look.acts.iter().map(|act| &act.name))
            .position(|other| same(other))
            .map(Hit::Do)
            .or_else(|| {
                self.look
                    .tabs
                    .iter()
                    .position(|tab| same(tab))
                    .map(Hit::Tab)
            })
    }

    fn key(&mut self, cell: usize, mirrored: bool, name: &str, command: Command) {
        self.act(
            Face::Key(cell, mirrored),
            name,
            Order::Farm(command),
            true,
            false,
        );
    }

    fn word(&mut self, name: &str, command: Command, open: bool, lit: bool) {
        self.act(Face::Word, name, Order::Farm(command), open, lit);
    }

    fn act(&mut self, face: Face, name: &str, order: Order, open: bool, lit: bool) {
        let name = plain(name);
        self.look.acts.push(Act {
            face,
            name,
            open,
            lit,
        });
        self.orders.push(order);
    }

    fn pieces<'a>(
        &mut self,
        pieces: impl Iterator<Item = &'a Piece>,
        coins: u32,
        lit: impl Fn(&Piece) -> bool,
    ) {
        let pieces: Vec<_> = pieces.collect();
        self.look.pages = pieces.len().div_ceil(TILES);
        self.page = self.page.min(self.look.pages.saturating_sub(1));
        self.look.page = self.page;
        for piece in pieces.into_iter().skip(self.page * TILES).take(TILES) {
            self.look.tiles.push(Tile {
                name: plain(&piece.name),
                detail: if piece.price > 0 {
                    piece.price.to_string()
                } else {
                    String::new()
                },
                image: piece.image.clone(),
                open: coins >= piece.price,
                lit: lit(piece),
            });
            self.orders.push(Order::Farm(piece.command));
        }
    }

    /// Works out what the card shows now.
    pub(super) fn refresh(
        &mut self,
        view: View,
        farm: &Farm,
        at: Vec2,
        (bike, stats): (bool, bool),
        now: f32,
    ) {
        let kind = kind(view, farm);
        if self.look.kind != kind {
            self.page = 0;
        }
        self.orders.clear();
        if self.said.0 != farm.message {
            self.said = (farm.message, now);
        }
        let fresh = kind != Kind::Place || now - self.said.1 < MESSAGE;
        let lost = fresh
            && farm
                .lost
                .is_some_and(|lost| lost.snapped && now - lost.at < 1.5);
        self.look = Look {
            kind,
            // The rest of what the farm says is in the corner log.
            note: if lost || kind != Kind::Place {
                plain(farm.message)
            } else {
                String::new()
            },
            lost,
            lift: sea::lift(farm),
            ..default()
        };
        let tab = Self::slot(kind).map_or(0, |slot| self.tabs[slot]);
        self.look.tab = tab;
        match kind {
            Kind::Build => self.build(farm, tab),
            Kind::Decor => self.decor(farm, tab),
            Kind::Arrange => self.arrange(farm),
            Kind::Kit => self.kit(farm, tab, bike, stats),
            Kind::Display => {
                let (title, acts) = farm.design_card();
                self.look.title = plain(&title);
                for (cell, name, action) in [
                    (UP, "Previous part", shop::Action::Category(-1)),
                    (DOWN, "Next part", shop::Action::Category(1)),
                    (LEFT, "Previous design", shop::Action::Item(-1)),
                    (RIGHT, "Next design", shop::Action::Item(1)),
                ] {
                    self.key(cell, false, name, Command::Design(action));
                }
                for (name, action, open) in acts {
                    self.word(&name, Command::Design(action), open, false);
                }
                self.key(CLOSE, false, "Back", Command::Design(shop::Action::Toggle));
            }
            Kind::Kitchen => self.kitchen(farm),
            Kind::DayEnd => {
                let report = farm.day_report();
                let (waiting, done): (Vec<_>, Vec<_>) =
                    report.lines().partition(|line| line.starts_with('>'));
                let mut done = done.into_iter();
                self.look.title = format!("Day {}", done.next().unwrap_or_default());
                // The day's counts, then what waits tomorrow.
                let lines: Vec<_> = [done.collect(), waiting]
                    .into_iter()
                    .map(|part| part.join("  /  ").replace('|', " ").replace('>', ""))
                    .filter(|line| !line.is_empty())
                    .collect();
                self.look.note = plain(&lines.join("\n"));
                self.word("Enter  Go to bed", Command::Rest, true, false);
                self.word("Esc  Stay up", Command::StayUp, true, false);
            }
            Kind::Place if view == View::Yard && !farm.shopping => {
                if !farm.sailing
                    && !farm.is_diving()
                    && !farm.is_indoors()
                    && crate::farm::near_nursery(&farm.sites, at)
                {
                    self.look.nursery = Some(farm.nursery);
                }
                let (title, acts) = scenery::prompts(farm, at);
                // On the water the sea HUD says where this is.
                if !farm.is_sailing() && !farm.is_diving() {
                    self.look.title = plain(&title);
                }
                for (name, command, open) in acts {
                    let tending = self.look.nursery.is_some() && matches!(command, Command::Forage);
                    self.word(
                        &name,
                        command,
                        open && (!tending || scenery::can_tend_nursery(farm)),
                        tending,
                    );
                }
            }
            Kind::Place => {}
        }
    }

    fn build(&mut self, farm: &Farm, tab: usize) {
        use builder::Choice;
        let Some(build) = farm.building else { return };
        self.look.tabs = KINDS.iter().map(|(name, _)| *name).collect();
        self.look.title = plain(&build.choice.label());
        let held = build.choice.index();
        let pieces = BUILDS.iter().filter(|piece| piece.tab == tab);
        self.pieces(pieces, farm.market.coins, |piece| held == Some(piece.index));
        let select = build.choice == Choice::Select;
        self.word("Select", Command::Choose(Choice::Select), true, select);
        if KINDS[tab].1 == "ground" {
            self.word("Road", Command::Road, true, build.road.is_some());
        }
        if KINDS[tab].1 == "water" {
            let (name, open) = farm.tower_offer();
            self.word(&name, Command::UpgradeTower, open, false);
        }
        self.act(Face::Word, "Town editor", Order::Town, true, false);
        self.word("Copy", Command::Copy, true, false);
        self.word("Undo", Command::Undo, !farm.past.is_empty(), false);
        if KINDS[tab].1 == "house" {
            self.key(UP, false, "Floor up", Command::Storey(1));
            self.key(DOWN, false, "Floor down", Command::Storey(-1));
        }
        self.key(TURN, true, "Turn left", Command::RotateBack);
        self.key(TURN, false, "Turn right", Command::Rotate);
        self.key(BIN, false, "Remove", Command::Choose(Choice::Clear));
        self.key(DONE, false, "Done", Command::Build);
        let lamp = || {
            BUILDS
                .iter()
                .find(|piece| piece.index == held.unwrap_or(usize::MAX))
        };
        if KINDS[tab].1 == "solar"
            || lamp().is_some_and(|piece| piece.image == picture_path("solar-path-light"))
        {
            self.solar(farm);
        }
    }

    fn solar(&mut self, farm: &Farm) {
        let report = farm.solar_report();
        let first = self.orders.len();
        let steps = [
            ("1  Panel", "array-1", 1),
            ("2  Controller", "solar-controller", 2),
            ("3  Battery", "bank-1", 3),
            ("Use a torch", "torch-post", 0),
        ]
        .into_iter()
        .map(|(name, picture, step)| {
            let image = picture_path(picture);
            let piece = BUILDS.iter().find(|piece| piece.image == image);
            let choose = Command::Choose(builder::Choice::Select);
            self.orders
                .push(Order::Farm(piece.map_or(choose, |piece| piece.command)));
            let now = if step == 0 {
                Ordering::Less
            } else {
                u8::cmp(&step, &report.stage).reverse()
            };
            (name, now, piece.is_some())
        })
        .collect();
        let mut warning = vec![];
        match report.unconnected_banks {
            0 => {}
            1 => warning.push("1 battery bank needs a controller beside it.".into()),
            n => warning.push(format!("{n} battery banks need a controller beside them.")),
        }
        match report.unconnected_panels {
            0 => {}
            1 => warning.push("1 panel is not in a complete kit yet.".into()),
            n => warning.push(format!("{n} panels are not in a complete kit yet.")),
        }
        let circuits = report.circuits.iter().enumerate().map(|(i, circuit)| {
            let lasts = circuit.runtime_minutes.map_or(String::new(), |minutes| {
                let hours = minutes as f32 / 60.;
                format!(" About {hours:.1} farm hours at this load.")
            });
            Circuit {
                name: format!("Circuit {}", i + 1),
                state: plain(circuit.state),
                percent: circuit.percent.min(100),
                values: format!(
                    "{}% / {} of {} Wh / {} W solar / {} W load",
                    circuit.percent,
                    circuit.stored_wh,
                    circuit.capacity_wh,
                    circuit.solar_w,
                    circuit.load_w
                ),
                hint: plain(&format!("{}{lasts}", circuit.hint)),
            }
        });
        self.look.solar = Some(Solar {
            setup: plain(farm.solar_status()),
            steps,
            first,
            summary: if report.stage > 3 {
                plain(&farm.solar_readout())
            } else {
                String::new()
            },
            warning: warning.join(" "),
            circuits: circuits.take(2).collect(),
        });
    }

    fn decor(&mut self, farm: &Farm, tab: usize) {
        self.look.tabs = catalogue::TABS
            .iter()
            .chain(yard::TABS.iter())
            .copied()
            .collect();
        let (held, carried) = (farm.holding(), farm.carrying_yard());
        self.look.title = held
            .map(|item| item.entry().name)
            .or_else(|| carried.map(|item| item.entry().name))
            .map_or_else(|| "Decorate".into(), plain);
        let pieces = ROOMS.iter().filter(|piece| piece.tab == tab);
        self.pieces(pieces, farm.market.coins, |piece| match piece.command {
            Command::Finish(surface, style) => usize::from(farm.finish[surface]) == style,
            Command::Pick(item) => held == Some(item),
            Command::PickYard(item) => carried == Some(item),
            _ => false,
        });
        if held.is_some() || carried.is_some() {
            self.key(TURN, false, "Turn", Command::Rotate);
            if farm.aimed() {
                self.word("Place", Command::SetDown, true, false);
            }
            self.key(BIN, false, "Put away", Command::Remove);
        }
        self.key(DONE, false, "Done", Command::Decorate);
    }

    fn arrange(&mut self, farm: &Farm) {
        let site = farm.site_held.map(|(site, _)| site.name());
        let held = site.or_else(|| farm.carrying_yard().map(|item| item.entry().name));
        self.look.title = plain(held.unwrap_or("Click a decoration or building to move it"));
        if held.is_some() {
            if farm.yard_aimed() {
                self.word("Place", Command::SetDown, true, false);
            }
            self.word("Put back", Command::PutAway, true, false);
            if site.is_none() {
                self.key(TURN, true, "Turn left", Command::RotateBack);
                self.key(TURN, false, "Turn right", Command::Rotate);
                self.key(BIN, false, "Remove", Command::Remove);
            }
        }
        self.key(DONE, false, "Done", Command::Decorate);
    }

    fn kitchen(&mut self, farm: &Farm) {
        // Over the fire a click anywhere tends the food, so there is nothing to press here.
        if let Some(cook) = farm.cooking {
            self.look.title = plain(cook.prompt());
            return;
        }
        self.look.title = "Camp kitchen".into();
        for (i, species) in crate::farm::species::SPECIES.iter().enumerate() {
            let count = farm.fish_held(i);
            if count > 0 {
                let name = format!("{} x {count}", species.name);
                let pick = Command::Cook(cooking::Order::Pick(i));
                self.word(&name, pick, true, farm.pantry == i);
            }
        }
        let fish = farm.fish_held(farm.pantry) > 0;
        for (name, method, open) in [
            ("E  Grill", cooking::Method::Grill, fish),
            ("Q  Soup", cooking::Method::Soup, fish && farm.can > 0),
        ] {
            self.word(
                name,
                Command::Cook(cooking::Order::Start(method)),
                open,
                false,
            );
        }
        self.key(CLOSE, false, "Close", Command::Cook(cooking::Order::Close));
    }

    fn kit(&mut self, farm: &Farm, tab: usize, bike: bool, stats: bool) {
        self.look.tabs = KIT.to_vec();
        self.look.title = KIT[tab].into();
        match tab {
            0 => {
                for kind in skills::Kind::ALL {
                    let tier = farm.gear.tier(kind);
                    let offer = farm.offer(kind);
                    // The sheet runs wood, copper, steel, iron along each tool's row.
                    let (row, first) = match kind {
                        skills::Kind::Hoe => (3, 1),
                        skills::Kind::Can => (3, 5),
                        skills::Kind::Basket => (4, 5),
                        skills::Kind::Rod => (6, 5),
                    };
                    let (metal, tool) = (skills::TIERS[tier], kind.key());
                    self.look.tiles.push(Tile {
                        name: plain(&format!(
                            "{metal} {tool} · {} · {}",
                            offer.change, offer.price
                        )),
                        detail: plain(&offer.price),
                        image: format!("farm/items/tools/r{row:02}-c{:02}.png", first + tier),
                        open: offer.open,
                        lit: false,
                    });
                    self.orders.push(Order::Farm(Command::Upgrade(kind)));
                }
            }
            1 => {
                self.word(
                    if bike { "Park" } else { "Ride" },
                    Command::Bike,
                    true,
                    false,
                );
                for (_, name, change, open) in farm.bikes.parts_on(farm.market.coins) {
                    self.word(&name, Command::Customize(change), open, false);
                }
            }
            2 => {
                for (name, command) in [
                    ("Sit", Command::Sit),
                    ("Music", Command::Chill(Leisure::Music)),
                    ("Relax", Command::Chill(Leisure::Relax)),
                    ("Joint", Command::Chill(Leisure::Joint)),
                    ("Bong", Command::Chill(Leisure::Bong)),
                    ("Gravity bong", Command::Chill(Leisure::Gravity)),
                    ("Climb", Command::Climb),
                ] {
                    self.word(name, command, true, false);
                }
            }
            _ => self.act(
                Face::Word,
                "F3  Performance monitor",
                Order::Stats,
                true,
                stats,
            ),
        }
    }
}

impl Solar {
    fn draw(&self, cmd: &mut Commands, root: Entity, assets: &AssetServer) {
        const WIDE: f32 = 410.;
        let page = Node {
            position_type: PositionType::Absolute,
            left: px(14.),
            top: px(122.),
            width: px(WIDE),
            flex_direction: FlexDirection::Column,
            row_gap: px(9.),
            padding: UiRect::axes(px(24.), px(22.)),
            ..default()
        };
        let paper = ImageNode {
            image: assets.load("farm/ui/paper/page.webp"),
            visual_box: VisualBox::BorderBox,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(90.),
                max_corner_scale: 0.4,
                ..default()
            }),
            ..default()
        };
        let page = (ChildOf(root), page, paper, Hit::Panel);
        let page = cmd.spawn((page, RelativeCursorPosition::default())).id();
        let write = |cmd: &mut Commands, on: Entity, text: &str, size: f32, color: Color| {
            if !text.is_empty() {
                cmd.spawn((
                    ChildOf(on),
                    Text::new(text),
                    TextFont::from_font_size(size),
                    TextColor(color),
                ));
            }
        };
        write(cmd, page, &self.setup, 17., RED);
        let mut line = row(8.);
        line.justify_content = JustifyContent::FlexStart;
        let line = cmd.spawn((ChildOf(page), line)).id();
        for (i, (name, now, open)) in self.steps.iter().enumerate() {
            let torch = i + 1 == self.steps.len();
            let mut node = sized(if torch { 362. } else { 115. }, 44.);
            node.border = UiRect::all(px(1.5));
            node.border_radius = BorderRadius::all(px(6.));
            let next = *now == Ordering::Equal;
            let ink = match now {
                _ if torch => RED,
                Ordering::Equal => PAPER,
                Ordering::Greater => GREEN,
                Ordering::Less => INK,
            };
            let edge = if torch || next {
                Color::NONE
            } else {
                INK.with_alpha(0.35)
            };
            let back = match next {
                true => GREEN,
                false if torch => Color::NONE,
                false => PAPER,
            };
            let id = cmd
                .spawn((
                    ChildOf(line),
                    node,
                    BackgroundColor(back),
                    BorderColor::all(edge),
                    RelativeCursorPosition::default(),
                    if *open {
                        Hit::Do(self.first + i)
                    } else {
                        Hit::Panel
                    },
                ))
                .id();
            write(
                cmd,
                id,
                name,
                15.,
                ink.with_alpha(if *open { 1. } else { 0.45 }),
            );
        }
        write(cmd, page, &self.summary, 14., INK);
        write(cmd, page, &self.warning, 14., RED);
        for circuit in &self.circuits {
            let card = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4.),
                padding: UiRect::all(px(9.)),
                border_radius: BorderRadius::all(px(4.)),
                ..default()
            };
            let back = BackgroundColor(Color::srgba(0.5, 0.31, 0.1, 0.09));
            let card = cmd.spawn((ChildOf(page), card, back)).id();
            let head = Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            };
            let head = cmd.spawn((ChildOf(card), head)).id();
            write(cmd, head, &circuit.name, 15., INK);
            write(cmd, head, &circuit.state, 15., RED);
            let track = Node {
                height: px(9.),
                ..default()
            };
            let back = BackgroundColor(INK.with_alpha(0.2));
            let track = cmd.spawn((ChildOf(card), track, back)).id();
            let fill = Node {
                width: percent(circuit.percent),
                ..default()
            };
            cmd.spawn((ChildOf(track), fill, BackgroundColor(GREEN)));
            write(cmd, card, &circuit.values, 13., INK);
            write(cmd, card, &circuit.hint, 13., INK);
        }
    }
}

/// The card's one line of text, which names whatever the mouse is over.
#[derive(Component)]
pub(super) struct Ribbon;

pub(super) fn name(
    hud: Res<Hud>,
    hits: Query<(&Hit, &RelativeCursorPosition)>,
    mut ribbon: Query<&mut Text, With<Ribbon>>,
) {
    let look = &hud.panel.look;
    let over = hits
        .iter()
        .filter(|(_, at)| at.cursor_over)
        .find_map(|(hit, _)| match hit {
            Hit::Do(index) => match index.checked_sub(look.tiles.len()) {
                Some(act) => look.acts.get(act).map(|act| &act.name),
                None => look.tiles.get(*index).map(|tile| &tile.name),
            },
            _ => None,
        });
    for mut text in &mut ribbon {
        let next = over.unwrap_or(&look.title);
        if text.0 != *next {
            text.0.clone_from(next);
        }
    }
}

fn row(gap: f32) -> Node {
    Node {
        column_gap: px(gap),
        row_gap: px(gap),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_wrap: FlexWrap::Wrap,
        ..default()
    }
}

fn sized(w: f32, h: f32) -> Node {
    Node {
        width: px(w),
        height: px(h),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_shrink: 0.,
        border_radius: BorderRadius::all(px(6.)),
        ..default()
    }
}

fn words(cmd: &mut Commands, parent: Entity, text: &str, size: f32, color: Color) -> Entity {
    let font = TextFont::from_font_size(size);
    cmd.spawn((ChildOf(parent), Text::new(text), font, TextColor(color)))
        .id()
}

/// The linen-backed page of the painted windows, whose corners keep their shape at any size.
fn linen(assets: &AssetServer) -> ImageNode {
    ImageNode {
        image: assets.load("farm/ui/field-notes/windows.png"),
        visual_box: VisualBox::BorderBox,
        rect: Some(Rect::new(31., 464.5, 863., 852.)),
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect {
                min_inset: Vec2::new(140., 44.),
                max_inset: Vec2::new(44., 180.),
            },
            max_corner_scale: 0.5,
            ..default()
        }),
        ..default()
    }
}

fn faded(color: Color, open: bool) -> Color {
    if open { color } else { color.with_alpha(0.45) }
}

fn word_button(cmd: &mut Commands, parent: Entity, hit: Hit, text: &str, open: bool, lit: bool) {
    let mut node = sized(0., 44.);
    node.width = auto();
    node.padding = UiRect::horizontal(px(12.));
    node.border = UiRect::all(px(1.5));
    let id = button(cmd, parent, node, hit);
    let (back, ink) = if lit { (GREEN, PAPER) } else { (PAPER, INK) };
    cmd.entity(id).insert((
        BackgroundColor(faded(back, open)),
        BorderColor::all(faded(INK, open).with_alpha(0.35)),
    ));
    words(cmd, id, text, 16., faded(ink, open));
}

impl Look {
    fn empty(&self) -> bool {
        self.title.is_empty() && self.acts.is_empty() && self.tiles.is_empty()
    }

    pub(super) fn draw(
        &self,
        cmd: &mut Commands,
        root: Entity,
        room: Vec2,
        assets: &AssetServer,
        art: &Art,
        full: bool,
    ) {
        // The card and what the farm says sit at the foot of the screen, centred.
        let mut foot = Node {
            position_type: PositionType::Absolute,
            left: px(0.),
            bottom: px(if self.kind == Kind::Place {
                if self.nursery.is_some() {
                    94.
                } else {
                    self.lift
                }
            } else {
                14.
            }),
            width: px(room.x),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(8.),
            ..default()
        };
        if full {
            foot.bottom = px(room.y - 150.);
        }
        let foot = cmd.spawn((ChildOf(root), foot)).id();
        if !self.note.is_empty() {
            let mut node = row(0.);
            node.padding = UiRect::axes(px(14.), px(7.));
            node.max_width = px(900.);
            node.border_radius = BorderRadius::all(px(8.));
            let note = cmd
                .spawn((
                    ChildOf(foot),
                    node,
                    BackgroundColor(if self.lost { RED } else { DARK }),
                ))
                .id();
            words(cmd, note, &self.note, 16., PAPER);
        }
        if let Some(solar) = self.solar.as_ref().filter(|_| !full) {
            solar.draw(cmd, root, assets);
        }
        if full || self.empty() {
            return;
        }
        if let Some(nursery) = self.nursery {
            self.draw_nursery(cmd, foot, room, assets, nursery);
            return;
        }
        let tiled = !self.tiles.is_empty() || !self.tabs.is_empty();
        let mut card = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8.),
            padding: UiRect::all(px(10.)),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(12.)),
            max_width: px(1050.),
            ..default()
        };
        if tiled {
            card.border = default();
            // Clear of the linen, and of the leaf taped in its corner.
            card.padding = UiRect::new(px(76.), px(28.), px(20.), px(24.));
            card.min_width = px(if self.pages > 1 { 1050. } else { 480. });
        }
        let ink = if tiled { INK } else { PAPER };
        let looks = (
            BorderColor::all(EDGE),
            BackgroundColor(if tiled { Color::NONE } else { DARK }),
        );
        // With nothing to press the card lets clicks through to the farm.
        let card = if self.acts.is_empty() && !tiled {
            cmd.spawn((ChildOf(foot), card, looks)).id()
        } else {
            let id = button(cmd, foot, card, Hit::Panel);
            cmd.entity(id).insert(looks);
            id
        };
        if tiled {
            cmd.entity(card).insert(linen(assets));
        }
        let mut head = row(6.);
        head.justify_content = JustifyContent::SpaceBetween;
        let head = cmd.spawn((ChildOf(card), head)).id();
        if !self.title.is_empty() {
            let title = words(
                cmd,
                head,
                &self.title,
                if tiled { 23. } else { 18. },
                if tiled { RED } else { ink },
            );
            cmd.entity(title).insert(Node {
                margin: UiRect::horizontal(px(8.)),
                ..default()
            });
            if tiled || self.kind != Kind::Place {
                cmd.entity(title).insert(Ribbon);
            }
        }
        let acts = cmd.spawn((ChildOf(head), row(6.))).id();
        for (i, act) in self.acts.iter().enumerate() {
            let hit = Hit::Do(self.tiles.len() + i);
            match act.face {
                Face::Key(cell, mirrored) => {
                    let id = button(cmd, acts, sized(44., 44.), hit);
                    let mut image = sprite(&art.keys, cell, 311.5, 4);
                    image.flip_x = mirrored;
                    cmd.entity(id).insert(image);
                }
                Face::Word => word_button(cmd, acts, hit, &act.name, act.open, act.lit),
            }
        }
        if !self.tabs.is_empty() {
            let mut node = row(2.);
            node.justify_content = JustifyContent::FlexStart;
            let tabs = cmd.spawn((ChildOf(card), node)).id();
            for (i, tab) in self.tabs.iter().enumerate() {
                let mut node = sized(0., 36.);
                node.width = auto();
                node.padding = UiRect::horizontal(px(8.));
                let id = button(cmd, tabs, node, Hit::Tab(i));
                let lit = i == self.tab;
                if lit {
                    cmd.entity(id).insert(BackgroundColor(GREEN));
                }
                words(cmd, id, &plain(tab), 16., if lit { PAPER } else { ink });
            }
        }
        if self.tiles.is_empty() {
            return;
        }
        let shelf = cmd.spawn((ChildOf(card), row(5.))).id();
        let turner = |cmd: &mut Commands, cell: usize, step: isize, open: bool| {
            if self.pages < 2 {
                return;
            }
            let id = button(cmd, shelf, sized(44., 44.), Hit::Turn(step));
            let mut image = sprite(&art.keys, cell, 311.5, 4);
            image.color = faded(Color::WHITE, open);
            cmd.entity(id).insert(image);
        };
        turner(cmd, LEFT, -1, self.page > 0);
        for (i, tile) in self.tiles.iter().enumerate() {
            let mut node = sized(64., 76.);
            node.flex_direction = FlexDirection::Column;
            node.border = UiRect::all(px(3.));
            let id = button(cmd, shelf, node, Hit::Do(i));
            cmd.entity(id).insert((
                BackgroundColor(faded(PAPER, tile.open)),
                BorderColor::all(if tile.lit { RED } else { INK.with_alpha(0.2) }),
            ));
            let mut image = ImageNode::new(assets.load(tile.image.clone()));
            image.color = faded(Color::WHITE, tile.open);
            cmd.spawn((ChildOf(id), sized(50., 50.), image));
            if !tile.detail.is_empty() {
                words(cmd, id, &tile.detail, 13., INK);
            }
        }
        turner(cmd, RIGHT, 1, self.page + 1 < self.pages);
    }

    fn draw_nursery(
        &self,
        cmd: &mut Commands,
        foot: Entity,
        room: Vec2,
        assets: &AssetServer,
        nursery: crate::farm::nursery::Nursery,
    ) {
        let card = button(
            cmd,
            foot,
            Node {
                width: px(640.),
                max_width: px(room.x - 24.),
                padding: UiRect::new(px(32.), px(32.), px(100.), px(30.)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12.),
                ..default()
            },
            Hit::Panel,
        );
        cmd.entity(card).insert(paper_frame(assets, "nursery"));
        words(
            cmd,
            card,
            &format!(
                "Nursery · {}/{} trays",
                nursery.sown_count(),
                nursery.trays()
            ),
            23.,
            RED,
        );
        let trays = cmd.spawn((ChildOf(card), row(10.))).id();
        for crop in std::iter::once(nursery.sown)
            .chain(nursery.extra)
            .take(nursery.trays())
        {
            let tray = cmd
                .spawn((
                    ChildOf(trays),
                    Node {
                        width: px(112.),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4.),
                        ..default()
                    },
                ))
                .id();
            let image = crop.map_or_else(
                || "farm/ui/paper/tile.webp".to_owned(),
                |crop| {
                    let (row, col) = crop.seed_art();
                    item_path(&format!("k{row}{col}"))
                },
            );
            cmd.spawn((
                ChildOf(tray),
                sized(58., 58.),
                ImageNode::new(assets.load(image)),
            ));
            words(cmd, tray, crop.map_or("Empty", Crop::name), 14., INK);
            if crop.is_some() {
                words(
                    cmd,
                    tray,
                    if nursery.ready {
                        "Ready · 3 seeds"
                    } else {
                        "Tomorrow"
                    },
                    14.,
                    GREEN,
                );
            }
        }
        for primary in [true, false] {
            let actions = cmd.spawn((ChildOf(card), row(6.))).id();
            for (i, act) in self
                .acts
                .iter()
                .enumerate()
                .filter(|(_, act)| act.lit == primary)
            {
                word_button(cmd, actions, Hit::Do(i), &act.name, act.open, act.lit);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nursery_card_tracks_trays_and_keeps_one_tending_action() {
        let mut farm = Farm::default();
        let at = farm.sites.at(crate::farm::Site::Nursery) + Vec2::Y * 1.6;
        let mut panel = Panel::default();
        farm.market.seeds.fill(0);
        panel.refresh(View::Yard, &farm, at, (false, false), 0.);
        assert_eq!(panel.look.nursery, Some(farm.nursery));
        let primary: Vec<_> = panel
            .look
            .acts
            .iter()
            .enumerate()
            .filter(|(_, act)| act.lit)
            .collect();
        assert_eq!(primary.len(), 1);
        assert!(panel.order(primary[0].0).is_none());
        farm.market.seeds[farm.seed as usize] = 1;
        panel.refresh(View::Yard, &farm, at, (false, false), 0.);
        let index = panel.look.acts.iter().position(|act| act.lit).unwrap();
        assert!(matches!(
            panel.order(index),
            Some(Order::Farm(Command::Forage))
        ));
        farm.tend_nursery();
        panel.refresh(View::Yard, &farm, at, (false, false), 0.);
        assert_eq!(panel.look.nursery.unwrap().sown_count(), 1);
        assert!(!panel.look.acts.iter().find(|act| act.lit).unwrap().open);
        farm.nursery.next_day();
        panel.refresh(View::Yard, &farm, at, (false, false), 0.);
        assert!(panel.look.acts.iter().find(|act| act.lit).unwrap().open);
        panel.refresh(View::Yard, &farm, at + Vec2::splat(20.), (false, false), 0.);
        assert!(panel.look.nursery.is_none());
    }

    #[test]
    fn every_picture_exists_and_every_tab_has_something() {
        for (pieces, tabs) in [(&BUILDS, KINDS.len()), (&ROOMS, catalogue::TABS.len() + 1)] {
            for piece in pieces.iter() {
                let path = std::path::Path::new("assets").join(&piece.image);
                assert!(path.exists(), "{} has no {}", piece.name, piece.image);
            }
            for tab in 0..tabs {
                assert!(pieces.iter().any(|piece| piece.tab == tab), "tab {tab}");
            }
        }
    }

    #[test]
    fn pictures_and_buttons_send_their_own_command() {
        let mut farm = Farm::default();
        farm.choose(builder::Choice::Select);
        let mut panel = Panel::default();
        panel.refresh(View::Yard, &farm, Vec2::ZERO, (false, false), 0.0);
        assert_eq!(
            panel.orders.len(),
            panel.look.tiles.len() + panel.look.acts.len()
        );
        let Some(Hit::Do(done)) = panel.named("done") else {
            panic!("no Done button");
        };
        assert!(matches!(
            panel.order(done),
            Some(Order::Farm(Command::Build))
        ));
        let Some(Hit::Do(undo)) = panel.named("undo") else {
            panic!("no Undo button");
        };
        assert!(panel.order(undo).is_none(), "nothing to undo yet");
    }

    #[test]
    fn a_longer_tab_turns_pages_and_a_new_tab_starts_at_the_first() {
        let mut farm = Farm::default();
        farm.choose(builder::Choice::Select);
        let mut panel = Panel::default();
        let garden = KINDS
            .iter()
            .position(|(name, _)| *name == "Garden")
            .unwrap();
        panel.refresh(View::Yard, &farm, Vec2::ZERO, (false, false), 0.0);
        panel.choose_tab(garden);
        panel.refresh(View::Yard, &farm, Vec2::ZERO, (false, false), 0.0);
        assert!(panel.look.pages > 1);
        panel.turn(100);
        panel.refresh(View::Yard, &farm, Vec2::ZERO, (false, false), 0.0);
        assert_eq!(panel.look.page, panel.look.pages - 1);
        assert!(!panel.look.tiles.is_empty());
        panel.choose_tab(0);
        panel.refresh(View::Yard, &farm, Vec2::ZERO, (false, false), 0.0);
        assert_eq!(panel.look.page, 0);
    }
}
