//! Native Field Notes. Farm commands still run in interact, including interrupted swings.
use super::{Command, Crop, Farm, Player, Session, TOOL_KEYS, Tool, YardCamera, scenery};
use crate::{startup, world::Daylight};
use bevy::{prelude::*, ui::RelativeCursorPosition};

mod banter;
mod belt;
mod bench;
mod chart;
mod chill;
mod counter;
mod preferences;
pub(crate) use preferences::Adjusting;
mod quests;
use crate::desktop_settings::{SCALES, Settings};
mod inventory;
mod journal;
use inventory::{Bag, Category};
mod map;
mod panel;
mod sea;
mod store;
mod store_dyes;
mod voice;

const INK: Color = Color::srgb(0.25, 0.14, 0.08);
const RED: Color = Color::srgb(0.58, 0.15, 0.08);
const PAPER: Color = Color::srgb(1., 0.91, 0.74);
const DARK: Color = Color::srgba(0.13, 0.085, 0.05, 0.96);
const EDGE: Color = Color::srgb(0.85, 0.68, 0.42);
const GREEN: Color = Color::srgb(0.23, 0.32, 0.15);
const THEMES: [&str; 8] = [
    "Forest", "Harvest", "Hemp", "Coast", "Orchard", "Alpine", "Moon", "Sun",
];
const RANKS: [&str; 8] = [
    "Starter",
    "Common",
    "Uncommon",
    "Rare",
    "Epic",
    "Legendary",
    "Mythic",
    "Heirloom",
];
const PAGE: usize = 24;

fn paper_frame(assets: &AssetServer, name: &str) -> ImageNode {
    ImageNode {
        image: assets.load(format!("farm/ui/generated/market/{name}.webp")),
        visual_box: VisualBox::BorderBox,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect {
                min_inset: Vec2::new(384., 280.),
                max_inset: Vec2::new(384., 100.),
            },
            max_corner_scale: 0.4,
            ..default()
        }),
        ..default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Yard,
    Bag,
    Badges,
    Map,
    Settings,
    Guide,
    /// Tools, bike, rest and settings.
    Kit,
    /// The farmer's own leaves of the book.
    Journal(journal::Page),
    /// Ember Market.
    Store,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Hit {
    Settings,
    Guide,
    Adjust(usize, i8),
    Counter(counter::Choice),
    Bench(super::lab::Action),
    Helm(sea::Hand),
    Pack,
    Map,
    PlacePin,
    Portrait,
    Close,
    Pick(usize),
    Category(Category),
    Expand,
    Scroll,
    Use,
    Tool(usize),
    /// An empty slot of the item bar, or the one to put something else in.
    Slot(usize),
    Assign(Option<usize>),
    Row(belt::Turn),
    /// A leaf of the book, or the backpack.
    Leaf(Option<journal::Page>),
    Shelf(usize, Option<usize>),
    Upgrade(super::skills::Kind),
    Store,
    /// One of the store's buttons.
    Market(usize),
    Kit,
    Build,
    /// The panel's nth picture or button.
    Do(usize),
    Tab(usize),
    Turn(isize),
    Panel,
}

struct Entry {
    sale: counter::Sale,
    strain: Option<usize>,
    category: Category,
    name: String,
    count: u32,
    image: String,
    cell: Option<usize>,
    action: Option<Command>,
}

impl Entry {
    fn picture(&self, assets: &AssetServer) -> ImageNode {
        let image = assets.load(self.image.clone());
        match self.cell {
            Some(index) => ImageNode {
                image,
                rect: goods_rect(index),
                ..default()
            },
            None => ImageNode::new(image),
        }
    }
}

// The painted goods sheet drifts below the nominal grid towards the last row.
fn goods_rect(index: usize) -> Option<Rect> {
    let (x, y, side) = match index {
        21 => (137., 284., 120.),
        30 => (6., 407., 124.),
        31 => (135., 406., 124.),
        41 => (128., 539., 113.),
        65 => (641., 816., 122.),
        66 => (765., 816., 122.),
        91 => (129., 1150., 104.),
        92 => (257., 1150., 104.),
        93 => (385., 1150., 104.),
        _ => return None,
    };
    let start = Vec2::new(x, y);
    Some(Rect::from_corners(start, start + Vec2::splat(side)))
}

fn contents(farm: &Farm) -> Vec<Entry> {
    let mut items: Vec<_> = [
        ("Watering can", "t35", Tool::Water),
        ("Hoe", "t31", Tool::Hoe),
        ("Basket", "t45", Tool::Harvest),
    ]
    .into_iter()
    .map(|(name, id, tool)| Entry {
        category: Category::Tools,
        sale: counter::Sale::None,
        strain: None,
        name: name.into(),
        image: item_path(id),
        cell: None,
        count: 1,
        action: Some(Command::Tool(Tool::index(tool))),
    })
    .collect();
    for (sheet, x, y, count, name) in scenery::contents(farm) {
        let kind = y * 3 + x;
        let (image, action) = match sheet {
            "seeds" => (
                item_path(&format!("k{}{}", y + 1, x + 1)),
                Crop::ALL
                    .into_iter()
                    .find(|crop| crop.seed_art() == (y + 1, x + 1))
                    .map(|crop| Command::Tool(Tool::index(Tool::Seed(crop)))),
            ),
            "joints" => (item_path("f12"), Some(Command::Light(kind))),
            "buds" => (item_path("f53"), Some(Command::Roll(kind))),
            "pouches" => (item_path("f53"), None),
            "jars" => (item_path("f52"), None),
            "fish" => (item_path(&format!("o5{}", x % 4 + 1)), None),
            "meals" => (item_path("f24"), Some(Command::Eat(x * 2 + y))),
            _ => ("farm/ui/farm-icons.png".to_owned(), None),
        };
        items.push(Entry {
            strain: matches!(sheet, "joints" | "buds" | "pouches" | "jars").then_some(kind),
            sale: match sheet {
                "pouches" | "jars" => counter::Sale::Both,
                "joints" => counter::Sale::Products,
                "buds" | "fish" | "meals" => counter::Sale::Basket,
                "icons" if y == 3 || y == 4 => counter::Sale::Basket,
                _ => counter::Sale::None,
            },
            category: match sheet {
                "seeds" => Category::Seeds,
                "fish" => Category::Fish,
                "icons" if y == 9 || y == 6 || y == 2 => Category::Materials,
                _ => Category::Harvest,
            },
            name,
            count,
            image,
            cell: (sheet == "icons").then_some(y * 10 + x),
            action,
        });
    }
    items
}

fn item_path(code: &str) -> String {
    let dir = match &code[..1] {
        "k" => "kush-rarity",
        "f" => "finished-products",
        "c" => "cultivation",
        "o" => "coastal",
        _ => "tools",
    };
    format!("farm/items/{dir}/r0{}-c0{}.png", &code[1..2], &code[2..])
}

#[derive(Resource)]
pub(crate) struct Hud {
    pub(crate) captured: bool,
    pub(super) action: Option<Command>,
    view: View,
    focus: usize,
    equipped: Option<usize>,
    items: Vec<Entry>,
    bag: Bag,
    belt: belt::Belt,
    shelf: journal::Shelf,
    chill: Option<chill::Wheel>,
    market: store::Market,
    counter: counter::Counter,
    panel: panel::Panel,
    /// A press that began on the HUD, which the farm must not see until it is let go.
    held: bool,
    /// Where round its rim the boat's wheel is held.
    grip: Option<f32>,
    /// At the helm the boat sails on while the HUD is pressed.
    afloat: bool,
    poke: Option<Hit>,
    /// The Town editor was asked for.
    pub(super) town: bool,
}

impl Hud {
    /// Whether the farmer stands still for what is open or pressed.
    pub(crate) fn halts(&self) -> bool {
        self.captured && !self.afloat
    }

    /// Presses a button by name, for the scripted test run.
    pub(crate) fn poke(&mut self, name: &str) -> bool {
        if let Some(wheel) = &mut self.chill {
            return wheel.choose(name);
        }
        if self.counter.open() {
            self.poke = self.counter.named(name).map(Hit::Counter);
            return self.poke.is_some();
        }
        if self.view == View::Store {
            self.poke = self.market.named(name);
            return self.poke.is_some();
        }
        self.poke = match name {
            "store" => Some(Hit::Store),
            "build" => Some(Hit::Build),
            "kit" => Some(Hit::Kit),
            "map" => Some(Hit::Map),
            _ => preferences::named(name)
                .or_else(|| belt::named(name))
                .or_else(|| journal::named(name))
                .or_else(|| self.panel.named(name))
                .or_else(|| bench::named(name).map(Hit::Bench))
                .or_else(|| sea::named(name)),
        };
        self.poke.is_some()
    }

    fn open(&mut self, view: View, farm: &Farm) {
        self.view = view;
        self.focus = if view == View::Badges {
            self.equipped.unwrap_or_default()
        } else {
            0
        };
        if view == View::Bag {
            self.bag = Bag::default();
            self.filter(farm, Category::All);
        }
    }
    fn step(&mut self, delta: isize) {
        let len = match self.view {
            View::Badges => 64,
            View::Bag => self.items.len(),
            _ => return,
        };
        if len > 0 {
            self.focus = (self.focus as isize + delta).rem_euclid(len as isize) as usize;
            if self.view == View::Bag {
                self.bag.reveal(self.focus);
            }
        }
    }
    fn activate(&mut self) {
        match self.view {
            View::Badges => {
                self.equipped = (self.equipped != Some(self.focus)).then_some(self.focus);
            }
            View::Bag => {
                self.action = self.items.get(self.focus).and_then(|i| i.action);
                if self.action.is_some() {
                    self.view = View::Yard
                }
            }
            _ => {}
        }
    }
}

/// Where the scripted test run can be sent by name.
pub(crate) fn landmark(name: &str) -> Option<Vec2> {
    Some(match name {
        "farmhouse" => super::house_at(),
        "shop" => super::stand_at(),
        "greenhouse" => super::Sites::default().at(super::Site::Greenhouse) + Vec2::X * 2.4,
        "breeding" => super::Sites::default().door(super::Site::Greenhouse),
        "dock" => super::dock_at(),
        "captain" => crate::character::villagers::captain(),
        "coop" => super::coop::gate(),
        "nursery" => super::Sites::default().at(super::Site::Nursery) + Vec2::Y * 1.6,
        _ => return None,
    })
}

pub(crate) fn install(app: &mut App) {
    // The shop signs' lettering, in place of the engine's own, for every word on the screen.
    app.world_mut()
        .resource_mut::<Assets<Font>>()
        .insert(
            AssetId::default(),
            Font::from_bytes(super::signs::LETTERS.to_vec()),
        )
        .expect("the default font can be replaced");
    let flag = |name: &str| std::env::args().any(|v| v == name);
    let bench = flag("--dev") && flag("--bench");
    let preview = bench.then(|| counter::preview(flag)).flatten();
    if bench
        && preview.is_none()
        && !flag("--hud")
        && !flag("--bag")
        && !flag("--badges")
        && !flag("--map")
    {
        return;
    }
    let view = if bench && flag("--map") {
        View::Map
    } else if bench && flag("--badges") {
        View::Badges
    } else if bench && flag("--bag") {
        View::Bag
    } else {
        View::Yard
    };
    app.init_resource::<map::Waypoint>()
        .insert_resource(Hud {
            captured: false,
            action: None,
            view,
            focus: 0,
            equipped: Some(0),
            items: vec![],
            bag: Bag::default(),
            belt: belt::Belt::load(),
            shelf: default(),
            chill: None,
            market: default(),
            counter: counter::Counter::new(preview),
            panel: default(),
            held: false,
            grip: None,
            afloat: false,
            poke: None,
            town: false,
        })
        .add_systems(
            Update,
            (
                input
                    .before(crate::world::follow_player)
                    .before(crate::character::move_player)
                    .before(super::interact)
                    .after(super::signs::edit),
                draw.after(super::interact),
                map::track.after(draw),
                chart::paint,
                sea::draw.after(draw),
                voice::draw.after(draw),
                (chill::draw, store::work, store::draw).chain().after(input),
                journal::scroll
                    .after(input)
                    .before(crate::world::follow_player),
                inventory::animate.after(draw),
                panel::name.after(draw),
                bench::animate.after(draw),
            )
                .in_set(startup::YardSystems)
                .run_if(startup::playing),
        )
        .add_systems(
            // After the card, or the key that shuts the settings would do something there too.
            PostUpdate,
            preferences::on_the_pitch
                .before(crate::resolution::apply)
                .run_if(in_state(Session::Pitch).and_then(startup::playing)),
        )
        .add_systems(OnExit(Session::Yard), |mut hud: ResMut<Hud>| {
            hud.view = View::Yard;
            hud.counter = default();
            hud.captured = false
        });
}

#[allow(clippy::too_many_arguments)]
fn input(
    mut hud: ResMut<Hud>,
    mut farm: ResMut<Farm>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    hits: Query<(&Hit, &RelativeCursorPosition)>,
    places: Query<(&belt::Place, &RelativeCursorPosition)>,
    mut players: Query<(&mut Player, &Transform)>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    editor: Res<super::signs::Editor>,
    mut waypoint: ResMut<map::Waypoint>,
    wheel: Option<ResMut<bevy::input::mouse::AccumulatedMouseScroll>>,
    mut stats: Option<ResMut<crate::perf::Shown>>,
    mut prefs: Option<ResMut<Settings>>,
) {
    let old = hud.view;
    hud.captured = false;
    hud.action = None;
    let poke = hud.poke.take();
    let chill = hud.chill.take();
    let pointer = mouse.just_pressed(MouseButton::Left) || poke.is_some();
    let hit = poke.or_else(|| {
        hits.iter()
            .filter(|(_, p)| p.cursor_over)
            .map(|(h, _)| *h)
            .min_by_key(|h| *h == Hit::Panel)
    });
    hud.held = mouse.pressed(MouseButton::Left) && (hud.held || pointer && hit.is_some());
    let editing = !super::signs::playing(editor);
    hud.afloat = old == View::Yard && farm.is_sailing() && !farm.is_diving();
    if !mouse.pressed(MouseButton::Left) || !hud.afloat {
        hud.grip = None;
    }
    let rim = hits
        .iter()
        .find(|(hit, _)| **hit == Hit::Helm(sea::Hand::Wheel))
        .and_then(|(_, at)| at.normalized)
        .map(sea::bearing);
    if pointer && hit == Some(Hit::Helm(sea::Hand::Wheel)) {
        hud.grip = rim;
    }
    if let Ok((mut player, _)) = players.single_mut() {
        let grip = hud
            .grip
            .zip(rim)
            .map_or(0., |(from, to)| sea::rudder(from, to));
        if player.helm.grip != grip {
            player.helm.grip = grip;
        }
    }
    if farm.bench {
        // The keys are the farm's own; only the pointer is read here.
        hud.counter = default();
        hud.view = View::Yard;
        if let (true, Some(Hit::Bench(action))) = (pointer, hit) {
            hud.action = Some(Command::Lab(action));
        }
        hud.captured = pointer || hud.held;
        return;
    }
    if farm.day_ending || farm.designing() || editing {
        hud.counter = default();
        hud.view = View::Yard;
        if !editing && pointer && hit.is_some() {
            if let Some(Hit::Do(index)) = hit
                && let Some(panel::Order::Farm(command)) = hud.panel.order(index)
            {
                hud.action = Some(command);
            }
            hud.captured = true;
        }
        return;
    }
    if matches!(old, View::Settings | View::Guide)
        && let Some(prefs) = prefs.as_deref_mut()
    {
        preferences::input(
            &mut hud,
            prefs,
            stats.as_deref_mut(),
            &keys,
            if pointer { hit } else { None },
        );
        return;
    }
    if old == View::Store {
        let shut = keys.just_pressed(KeyCode::Escape)
            || pads.iter().any(|pad| pad.just_pressed(GamepadButton::East));
        match hit.filter(|_| pointer) {
            _ if shut => hud.view = View::Yard,
            Some(Hit::Close) => hud.view = View::Yard,
            Some(Hit::Market(index)) => hud.market.press(index),
            _ => (),
        }
        hud.captured = true;
        return;
    }
    if old == View::Bag && hud.bag.total == 0 {
        hud.open(old, &farm);
    }
    if old == View::Bag {
        hud.navigate(&farm, &keys, &mouse, &hits, wheel);
    } else if let Some(mut wheel) = wheel
        && wheel.delta.y != 0.
        && !matches!(old, View::Journal(_))
        && matches!(
            hit,
            Some(Hit::Do(_) | Hit::Tab(_) | Hit::Turn(_) | Hit::Panel)
        )
    {
        hud.panel.wheel(&mut wheel);
    }
    let picking = hud.belt.editing();
    if picking && pointer && hit.is_none() {
        hud.belt.leave();
    }
    // The right button puts something else in a slot.
    let slot = places
        .iter()
        .find(|(_, at)| at.cursor_over)
        .filter(|_| old == View::Yard && mouse.just_pressed(MouseButton::Right))
        .map(|(place, _)| Hit::Slot(place.0));
    if let Ok(window) = windows.single() {
        let at = window.cursor_position();
        if let Some(mut wheel) = chill {
            if mouse.pressed(MouseButton::Right) {
                wheel.aim(at);
                hud.chill = Some(wheel);
            } else if let Some(command) = wheel.command() {
                hud.action = Some(command);
                hud.captured = true;
                return;
            }
        } else if old == View::Yard
            && mouse.just_pressed(MouseButton::Right)
            && hit.is_none()
            && slot.is_none()
            && !hud.panel.takes_the_belt()
            && !(farm.is_sailing() || farm.is_diving() || farm.is_indoors())
        {
            let sitting = players.single().is_ok_and(|(player, _)| player.sitting());
            hud.chill = Some(chill::Wheel::open(at, window.size(), sitting));
        }
    }
    let pad = |button| pads.iter().any(|g| g.just_pressed(button));
    if let Ok((mut player, transform)) = players.single_mut() {
        let location = super::horizontal(transform.translation);
        let clicked = if pointer { hit } else { None };
        if hud.counter_input(&mut farm, location, &keys, clicked) {
            player.stop();
            return;
        }
    }
    let pressed = if keys.just_pressed(KeyCode::F10) {
        Some(Hit::Settings)
    } else if old == View::Bag && keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) {
        Some(Hit::Expand)
    } else if keys.just_pressed(KeyCode::Tab) {
        Some(Hit::Map)
    } else if keys.just_pressed(KeyCode::KeyI) || pad(GamepadButton::North) {
        Some(Hit::Pack)
    } else if (old != View::Yard || picking)
        && (keys.just_pressed(KeyCode::Escape) || pad(GamepadButton::East))
    {
        Some(Hit::Close)
    } else if slot.is_some() {
        slot
    } else if pointer {
        hit
    } else if old != View::Yard && (keys.just_pressed(KeyCode::Enter) || pad(GamepadButton::South))
    {
        Some(Hit::Use)
    } else {
        None
    };
    match pressed {
        Some(Hit::Settings) => hud.open(View::Settings, &farm),
        Some(Hit::Tab(3)) if old == View::Kit => hud.open(View::Settings, &farm),
        Some(Hit::Pack) => hud.open(
            if old == View::Bag {
                View::Yard
            } else {
                View::Bag
            },
            &farm,
        ),
        Some(Hit::Map) => hud.open(
            if old == View::Map {
                View::Yard
            } else {
                View::Map
            },
            &farm,
        ),
        Some(Hit::PlacePin) => {
            if let Some(at) = hits
                .iter()
                .find_map(|(h, p)| (*h == Hit::PlacePin).then_some(p.normalized).flatten())
            {
                waypoint.toggle(at);
            }
        }
        Some(Hit::Store) => {
            hud.market.open();
            hud.open(View::Store, &farm);
        }
        Some(Hit::Portrait) => hud.open(View::Badges, &farm),
        Some(Hit::Close) => hud.view = View::Yard,
        Some(Hit::Helm(hand)) => hud.action = hand.order(),
        Some(Hit::Slot(slot)) => hud.belt.edit(slot),
        Some(Hit::Assign(tool)) => hud.belt.assign(tool),
        Some(Hit::Leaf(None)) => hud.open(View::Bag, &farm),
        Some(Hit::Leaf(Some(page))) => hud.open(View::Journal(page), &farm),
        Some(Hit::Shelf(show, rarity)) => hud.shelf = journal::Shelf { show, rarity },
        Some(Hit::Upgrade(kind)) => hud.action = Some(Command::Upgrade(kind)),
        Some(Hit::Row(turn)) => hud.belt.turn(turn),
        Some(Hit::Tool(index)) => hud.action = Some(Command::Tool(index)),
        Some(Hit::Pick(i)) => hud.focus = i,
        Some(Hit::Use) => hud.activate(),
        Some(Hit::Category(tab)) => hud.switch(&farm, tab),
        Some(Hit::Expand) => hud.expand(&mut farm),
        Some(Hit::Kit) => hud.open(
            if old == View::Kit {
                View::Yard
            } else {
                View::Kit
            },
            &farm,
        ),
        Some(Hit::Build) => {
            hud.view = View::Yard;
            hud.action = Some(if farm.is_indoors() {
                Command::Decorate
            } else {
                Command::BuildDecor
            });
        }
        Some(Hit::Tab(tab)) => hud.panel.choose_tab(tab),
        Some(Hit::Turn(step)) => hud.panel.turn(step),
        Some(Hit::Do(index)) => match hud.panel.order(index) {
            Some(panel::Order::Farm(command)) => {
                hud.action = Some(command);
                // Changing the bike or a tool leaves the menu open to change more.
                if !matches!(command, Command::Customize(_) | Command::Upgrade(_)) {
                    hud.view = View::Yard;
                }
            }
            Some(panel::Order::Town) => hud.town = true,
            Some(panel::Order::Stats) => {
                if let Some(stats) = &mut stats {
                    stats.0 = !stats.0;
                }
            }
            None => {}
        },
        _ => {}
    }
    if hud.view != View::Yard {
        let cols = if hud.view == View::Bag { 6 } else { 8 };
        if keys.just_pressed(KeyCode::ArrowLeft) || pad(GamepadButton::DPadLeft) {
            hud.step(-1)
        }
        if keys.just_pressed(KeyCode::ArrowRight) || pad(GamepadButton::DPadRight) {
            hud.step(1)
        }
        if keys.just_pressed(KeyCode::ArrowDown) || pad(GamepadButton::DPadDown) {
            hud.step(cols)
        }
        if keys.just_pressed(KeyCode::ArrowUp) || pad(GamepadButton::DPadUp) {
            hud.step(-cols)
        }
        if old == View::Yard {
            farm.interrupt_job();
            if let Ok((mut p, _)) = players.single_mut() {
                p.stop()
            }
        }
    }
    if hud.view != View::Yard || matches!(pressed, Some(Hit::Close)) {
        hud.belt.leave();
    }
    hud.captured = old != View::Yard
        || picking
        || hud.view != View::Yard
        || hud.action.is_some()
        || hud.held
        || (hit.is_some() && (pointer || mouse.just_pressed(MouseButton::Right)));
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}
fn sprite(image: &Handle<Image>, cell: usize, side: f32, cols: usize) -> ImageNode {
    let at = Vec2::new((cell % cols) as f32, (cell / cols) as f32) * side;
    ImageNode {
        image: image.clone(),
        rect: Some(Rect::from_corners(at, at + Vec2::splat(side))),
        ..default()
    }
}
fn label(
    cmd: &mut Commands,
    parent: Entity,
    node: Node,
    value: impl Into<String>,
    size: f32,
    color: Color,
) -> Entity {
    cmd.spawn((
        ChildOf(parent),
        node,
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(color),
        TextLayout::justify(Justify::Center),
    ))
    .id()
}
fn button(cmd: &mut Commands, parent: Entity, node: Node, hit: Hit) -> Entity {
    cmd.spawn((
        ChildOf(parent),
        node,
        hit,
        RelativeCursorPosition::default(),
    ))
    .id()
}
#[derive(Component)]
struct Overlay;
#[derive(Component)]
enum Gauge {
    Stamina,
    Experience,
}
impl Gauge {
    fn width(&self, farm: &Farm, energy: u32) -> Val {
        percent(match self {
            Self::Stamina => energy as f32,
            Self::Experience => level_share(farm),
        })
    }
}
/// How far to the next level, as a percentage.
fn level_share(farm: &Farm) -> f32 {
    farm.next_level_xp()
        .map_or(100., |next| 100. * farm.xp as f32 / next as f32)
}
#[derive(Component)]
enum Stat {
    Day,
    Clock,
    Level,
    Coins,
    Stamina,
    Xp,
}
#[derive(PartialEq)]
struct Layout {
    notes: Option<journal::Notes>,
    belt: belt::Look,
    settings: (Settings, bool),
    panel: panel::Look,
    quests: Vec<quests::Quest>,
    indoors: bool,
    counter: counter::Counter,
    bench: Option<bench::Bench>,
    inventory: (Category, usize, usize),
    view: View,
    focus: usize,
    frame: Option<usize>,
    tool: usize,
    width: u32,
    height: u32,
}
#[derive(Default)]
struct Cache {
    layout: Option<Layout>,
    stats: Option<[u32; 6]>,
    /// Kept so a menu opens with its window already loaded.
    art: Option<(Art, [Handle<Image>; 2])>,
}

struct Art {
    frames: Handle<Image>,
    profile: Handle<Image>,
    face: Handle<Image>,
    icons: Handle<Image>,
    hud: Handle<Image>,
    book: Handle<Image>,
    keys: Handle<Image>,
}
impl Art {
    fn new(assets: &AssetServer) -> Self {
        let file = |n| assets.load(format!("farm/ui/field-notes/{n}.png"));
        Self {
            frames: file("badge-frames-8x8"),
            profile: file("profile"),
            face: file("farmer"),
            icons: file("tools"),
            hud: file("hud"),
            book: file("journal"),
            keys: file("keys"),
        }
    }
    fn portrait(&self, cmd: &mut Commands, parent: Entity, size: f32, frame: Option<usize>) {
        cmd.spawn((
            ChildOf(parent),
            rect(size * 0.165, size * 0.165, size * 0.67, size * 0.67),
            BackgroundColor(Color::srgb(0.86, 0.68, 0.36)),
            ImageNode::new(self.face.clone()),
        ));
        if let Some(i) = frame {
            cmd.spawn((
                ChildOf(parent),
                rect(0., 0., size, size),
                sprite(&self.frames, i, 320., 8),
            ));
        }
    }
}
impl Stat {
    fn value(&self, s: [u32; 6]) -> String {
        let [day, minute, level, coins, energy, xp] = s;
        match self {
            Self::Day => format!("Day {day}"),
            Self::Clock => {
                let (hour, half) = (minute / 60 % 24, minute % 60);
                let noon = if hour < 12 { "AM" } else { "PM" };
                format!("{}:{half:02} {noon}", (hour + 11) % 12 + 1)
            }
            Self::Level => format!("Lv. {level}"),
            Self::Coins => thousands(coins),
            Self::Stamina => format!("{energy}%"),
            Self::Xp => format!("{xp}%"),
        }
    }
}

fn thousands(count: u32) -> String {
    let digits = count.to_string();
    let mut text = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn field_notes_scale(size: Vec2) -> f32 {
    let fit = (size.x / 1280.).min(size.y / 720.);
    // Keep the book inside small windows and preserve readable type near 720p.
    (fit * 0.75).max(0.84).min(fit)
}

/// The scale everything is drawn at, and the space there is at that scale.
fn canvas(size: Vec2, prefs: &Settings) -> (f32, Vec2) {
    let scale = (field_notes_scale(size) * f32::from(SCALES[prefs.scale]) / 100.)
        .min(size.x / 1140.)
        .min(size.y / 560.);
    (scale, size / scale)
}

/// A layer over the whole window to draw on at that scale.
fn spread(cmd: &mut Commands, camera: Entity, size: Vec2, scale: f32, room: Vec2) -> Entity {
    let pos = (size - room) / 2.;
    cmd.spawn((
        DespawnOnExit(Session::Yard),
        UiTargetCamera(camera),
        rect(pos.x, pos.y, room.x, room.y),
        UiTransform::from_scale(Vec2::splat(scale)),
    ))
    .id()
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut cmd: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    mut hud: ResMut<Hud>,
    time: Res<Time>,
    stats_shown: Option<Res<crate::perf::Shown>>,
    prefs: Res<Settings>,
    day: Res<Daylight>,
    players: Query<(&Player, &Transform)>,
    camera: Query<Entity, With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    roots: Query<Entity, With<Overlay>>,
    mut labels: Query<(&Stat, &mut Text)>,
    mut gauges: Query<(&Gauge, &mut Node)>,
    mut cache: Local<Cache>,
) {
    let (Ok((player, at)), Ok(camera), Ok(window)) =
        (players.single(), camera.single(), windows.single())
    else {
        return;
    };
    let size = window.resolution.size();
    if size.min_element() <= 0.0 {
        return;
    }
    let at = super::horizontal(at.translation);
    let (view, shown) = (hud.view, stats_shown.is_some_and(|shown| shown.0));
    hud.bypass_change_detection().panel.refresh(
        view,
        &farm,
        at,
        (player.bike.is_some(), shown),
        time.elapsed_secs(),
    );
    let belt = hud.bypass_change_detection().belt.refresh(&farm);
    let hud = &*hud;
    let quests = quests::of(&farm);
    let notes = match hud.view {
        View::Journal(page) => {
            let stamina = (player.stamina() * 100.).round() as u32;
            Some(journal::Notes::of(page, hud.shelf, &farm, stamina))
        }
        _ => None,
    };
    let layout = Layout {
        notes,
        belt,
        settings: (*prefs, shown),
        panel: hud.panel.look.clone(),
        quests: quests.clone(),
        indoors: farm.is_indoors(),
        counter: hud.counter,
        bench: bench::Bench::of(&farm),
        inventory: (hud.bag.tab, hud.bag.row, hud.bag.capacity),
        view: hud.view,
        focus: hud.focus,
        frame: hud.equipped,
        tool: farm.tool,
        width: size.x as u32,
        height: size.y as u32,
    };
    let stats = [
        farm.day,
        day.minute,
        u32::from(farm.level()),
        farm.market.coins,
        (player.stamina() * 100.).round() as u32,
        level_share(&farm) as u32,
    ];
    if !roots.is_empty() && cache.layout.as_ref() == Some(&layout) {
        if cache.stats != Some(stats) {
            for (gauge, mut node) in &mut gauges {
                let width = gauge.width(&farm, stats[4]);
                if node.width != width {
                    node.width = width;
                }
            }
            for (kind, mut text) in &mut labels {
                let next = kind.value(stats);
                if next != text.0 {
                    text.0 = next
                }
            }
            cache.stats = Some(stats);
        }
        return;
    }
    let last = cache.layout.replace(layout);
    cache.stats = Some(stats);
    for e in &roots {
        cmd.entity(e).despawn();
    }
    let (scale, room) = canvas(size, &prefs);
    let root = spread(&mut cmd, camera, size, scale, room);
    cmd.entity(root).insert(Overlay);
    if let Some(table) = cache.layout.as_ref().and_then(|now| now.bench.as_ref()) {
        let last = last.as_ref().and_then(|last| last.bench.as_ref());
        table.draw(&mut cmd, root, room, &assets, last);
        return;
    }
    let Cache {
        art, layout: drawn, ..
    } = &mut *cache;
    let (art, _) = art.get_or_insert_with(|| {
        (
            Art::new(&assets),
            [
                assets.load("farm/ui/field-notes/windows.png"),
                assets.load(chart::LAND),
            ],
        )
    });
    if hud.counter.open() {
        hud.counter.draw(&mut cmd, root, room, &assets, art, &farm);
        return;
    }
    if hud.view == View::Store {
        return;
    }
    if matches!(hud.view, View::Settings | View::Guide) {
        preferences::book(&mut cmd, root, room, hud, art, (*prefs, shown), false);
        return;
    }
    hud.panel.look.draw(
        &mut cmd,
        root,
        room,
        &assets,
        art,
        matches!(
            hud.view,
            View::Bag | View::Badges | View::Map | View::Journal(_)
        ),
    );
    if hud.view == View::Yard && !hud.panel.takes_the_belt() {
        hud.counter.prompt(&mut cmd, root, room);
    }
    if matches!(hud.view, View::Yard | View::Map) && !farm.is_indoors() {
        map::spawn(&mut cmd, root, room, &assets, art, hud.view == View::Map);
        if hud.view == View::Map {
            return;
        }
    }
    if hud.view == View::Yard {
        let top = if farm.is_indoors() {
            16.
        } else {
            map::FOOT + 8.
        };
        quests::draw(&mut cmd, root, top, &assets, &quests);
    }
    let panel = cmd
        .spawn((
            ChildOf(root),
            Node {
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::px(12., 12., 12., 12.),
                ..rect(155., 23., 392., 80.)
            },
            BorderColor::all(INK.with_alpha(0.2)),
            ImageNode {
                image: assets.load("farm/ui/paper/page.webp"),
                visual_box: VisualBox::BorderBox,
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(90.),
                    max_corner_scale: 0.25,
                    ..default()
                }),
                ..default()
            },
        ))
        .id();
    for (gauge, y, color) in [
        (Gauge::Stamina, 29., Color::srgb(0.65, 0.81, 0.33)),
        (Gauge::Experience, 62., Color::srgb(0.42, 0.73, 0.87)),
    ] {
        let track = cmd
            .spawn((ChildOf(panel), rect(88., y, 150., 6.), BackgroundColor(INK)))
            .id();
        cmd.spawn((
            ChildOf(track),
            Node {
                width: gauge.width(&farm, stats[4]),
                height: percent(100),
                ..default()
            },
            gauge,
            BackgroundColor(color),
        ));
    }
    cmd.spawn((
        ChildOf(root),
        rect(10., 6., 110., 110.),
        sprite(&art.profile, 0, 887., 2),
    ));
    let portrait = button(&mut cmd, root, rect(120., 7., 112., 112.), Hit::Portrait);
    let canvas_badge = matches!(hud.equipped, None | Some(0));
    if canvas_badge {
        cmd.spawn((
            ChildOf(portrait),
            rect(0., 0., 112., 112.),
            ImageNode::new(assets.load("farm/ui/generated/market/player-badge.webp")),
        ));
    } else {
        art.portrait(&mut cmd, portrait, 112., hud.equipped);
        cmd.spawn((
            ChildOf(portrait),
            rect(30., 88., 52., 19.),
            BackgroundColor(PAPER),
        ));
    }
    cmd.spawn((
        ChildOf(panel),
        rect(252., 14., 1.5, 49.),
        BackgroundColor(EDGE.with_alpha(0.5)),
    ));
    cmd.spawn((
        ChildOf(panel),
        rect(262., 21., 34., 34.),
        sprite(&art.icons, 14, 313.5, 4),
    ));
    for (y, name) in [(7., "Stamina"), (40., "XP")] {
        let id = label(&mut cmd, panel, rect(88., y, 90., 22.), name, 16., INK);
        cmd.entity(id).insert(TextLayout::justify(Justify::Left));
    }
    for (parent, node, kind, font, color) in [
        (root, rect(17., 36., 96., 28.), Stat::Day, 23., RED),
        (root, rect(17., 71., 96., 21.), Stat::Clock, 16., INK),
        (
            portrait,
            rect(30., if canvas_badge { 81. } else { 89. }, 52., 18.),
            Stat::Level,
            14.,
            INK,
        ),
        (panel, rect(298., 26., 86., 26.), Stat::Coins, 19., INK),
        (panel, rect(168., 7., 70., 22.), Stat::Stamina, 16., INK),
        (panel, rect(168., 40., 70., 22.), Stat::Xp, 16., INK),
    ] {
        let id = label(&mut cmd, parent, node, kind.value(stats), font, color);
        let side = match kind {
            Stat::Stamina | Stat::Xp => Justify::Right,
            Stat::Coins => Justify::Left,
            _ => Justify::Center,
        };
        cmd.entity(id).insert((kind, TextLayout::justify(side)));
    }
    if matches!(hud.view, View::Bag | View::Badges | View::Journal(_)) {
        let page = button(
            &mut cmd,
            root,
            rect(room.x / 2. - 555., room.y / 2. - 212., 1110., 454.),
            Hit::Panel,
        );
        let book = match hud.view {
            View::Journal(_) => assets.load("farm/ui/paper/book-plain.webp"),
            _ => art.book.clone(),
        };
        cmd.entity(page).insert(ImageNode::new(book));
        match hud.view {
            View::Badges => badges(&mut cmd, art, page, hud, &farm),
            View::Bag => {
                bag(&mut cmd, page, hud, &assets);
                inventory::turn(&mut cmd, page, hud, art);
            }
            _ => {
                if let Some(notes) = drawn.as_ref().and_then(|drawn| drawn.notes.as_ref()) {
                    journal::draw(&mut cmd, page, notes, hud.equipped, art, &assets);
                }
            }
        }
        journal::tabs(&mut cmd, page, hud.view, art, &assets);
        let close = button(&mut cmd, page, rect(1045., 5., 48., 48.), Hit::Close);
        cmd.entity(close).insert(sprite(&art.keys, 0, 312., 4));
        return;
    }
    if hud.panel.takes_the_belt() {
        return;
    }
    if let Some(layout) = drawn {
        layout
            .belt
            .draw(&mut cmd, root, room, &assets, art, farm.tool);
    }
    let id = button(
        &mut cmd,
        root,
        rect(room.x - 298., room.y - 80., 70., 70.),
        Hit::Store,
    );
    cmd.entity(id).insert(sprite(&art.hud, 4, 313.5, 4));
    let ember = ImageNode::new(assets.load("farm/store/ember.webp"));
    cmd.spawn((ChildOf(id), rect(14., 14., 42., 42.), ember));
    // The gear, the logs and the backpack from the painted tools sheet.
    for (slot, hit, icon) in [
        (2., Hit::Settings, 9),
        (1., Hit::Build, 10),
        (0., Hit::Pack, 7),
    ] {
        let id = button(
            &mut cmd,
            root,
            rect(room.x - 88. - slot * 70., room.y - 80., 70., 70.),
            hit,
        );
        cmd.entity(id).insert(sprite(&art.hud, 4, 313.5, 4));
        cmd.spawn((
            ChildOf(id),
            rect(12., 12., 46., 46.),
            sprite(&art.icons, icon, 313.5, 4),
        ));
    }
}

fn use_button(cmd: &mut Commands, page: Entity, caption: &str) {
    let mut node = rect(727., 300., 200., 46.);
    node.border_radius = BorderRadius::all(px(6.));
    let use_it = button(cmd, page, node, Hit::Use);
    cmd.entity(use_it).insert(BackgroundColor(GREEN));
    label(cmd, use_it, rect(0., 11., 200., 26.), caption, 19., PAPER);
}
fn badges(cmd: &mut Commands, art: &Art, page: Entity, hud: &Hud, farm: &Farm) {
    for i in 0..64 {
        let id = button(
            cmd,
            page,
            rect(
                90. + (i % 8) as f32 * 48.,
                32. + (i / 8) as f32 * 48.,
                47.,
                47.,
            ),
            Hit::Pick(i),
        );
        if i == hud.focus {
            cmd.entity(id).insert(BackgroundColor(RED));
        }
        cmd.spawn((
            ChildOf(id),
            rect(0., 0., 47., 47.),
            sprite(&art.frames, i, 320., 8),
        ));
    }
    label(
        cmd,
        page,
        rect(596., 51., 450., 34.),
        format!("{} / {}", THEMES[hud.focus % 8], RANKS[hud.focus / 8]),
        26.,
        RED,
    );
    let preview = cmd.spawn((ChildOf(page), rect(735., 81., 180., 180.))).id();
    art.portrait(cmd, preview, 180., Some(hud.focus));
    label(
        cmd,
        page,
        rect(598., 257., 450., 27.),
        format!(
            "{}  /  {} fish landed",
            farm.level_progress(),
            farm.landed_fish()
        ),
        17.,
        INK,
    );
    use_button(
        cmd,
        page,
        if hud.equipped == Some(hud.focus) {
            "Unequip"
        } else {
            "Equip"
        },
    );
}

fn bag(cmd: &mut Commands, page: Entity, hud: &Hud, assets: &AssetServer) {
    label(
        cmd,
        page,
        rect(89., 43., 407., 42.),
        "Field Notes",
        32.,
        RED,
    );
    let start = hud.bag.row * 6;
    for i in 0..PAGE {
        let node = rect(
            78. + (i % 6) as f32 * 71.,
            92. + (i / 6) as f32 * 64.,
            64.,
            59.,
        );
        let Some(item) = hud.items.get(start + i) else {
            cmd.spawn((
                ChildOf(page),
                node,
                BackgroundColor(Color::srgba(0.5, 0.3, 0.1, 0.09)),
            ));
            continue;
        };
        let id = button(cmd, page, node, Hit::Pick(start + i));
        inventory::highlight(cmd, id, start + i == hud.focus);
        cmd.spawn((ChildOf(id), rect(2., 2., 60., 55.), BackgroundColor(PAPER)));
        cmd.spawn((ChildOf(id), rect(8., 4., 48., 48.), item.picture(assets)));
        if item.count > 1 {
            let tag = cmd
                .spawn((
                    ChildOf(id),
                    rect(25., 39., 37., 18.),
                    BackgroundColor(PAPER),
                ))
                .id();
            label(
                cmd,
                tag,
                rect(0., 0., 37., 18.),
                item.count.to_string(),
                13.,
                INK,
            );
        }
    }
    inventory::controls(cmd, page, hud);
    if hud.items.is_empty() {
        label(
            cmd,
            page,
            rect(602., 183., 430., 36.),
            format!("No {} yet", hud.bag.tab.title().to_lowercase()),
            20.,
            INK,
        );
    }
    if let Some(item) = hud.items.get(hud.focus) {
        label(cmd, page, rect(593., 104., 450., 40.), &item.name, 23., RED);
        cmd.spawn((
            ChildOf(page),
            rect(768., 141., 116., 116.),
            item.picture(assets),
        ));
        label(
            cmd,
            page,
            rect(625., 261., 395., 27.),
            format!("In backpack  × {}", item.count),
            18.,
            INK,
        );
        if let (Some(Command::Light(strain)), View::Bag) = (item.action, hud.view) {
            let perk = super::high::Perk::of(Crop::ALL[strain]).key();
            cmd.spawn((
                ChildOf(page),
                rect(678., 303., 40., 40.),
                ImageNode::new(assets.load(format!("farm/ui/journal/{perk}.webp"))),
            ));
        }
        if let Some(action) = item.action {
            use_button(
                cmd,
                page,
                match action {
                    Command::Eat(_) => "Eat",
                    Command::Light(_) => "Smoke",
                    Command::Roll(_) => "Roll",
                    _ => "Equip",
                },
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_notes_scale_preserves_the_book_and_compacts_desktop_dialogs() {
        for (w, h) in [
            (960., 540.),
            (1080., 720.),
            (1280., 720.),
            (1600., 900.),
            (1920., 1080.),
            (3440., 1440.),
        ] {
            let scale = field_notes_scale(Vec2::new(w, h));
            assert!(1110. * scale <= w && 720. * scale <= h);
            if h >= 900. {
                assert!(544. * scale <= w * 0.32);
            } else if h >= 720. {
                assert!(scale >= 0.84);
            }
        }
    }

    fn sample() -> Hud {
        Hud {
            captured: false,
            action: None,
            view: View::Yard,
            focus: 0,
            equipped: Some(0),
            items: Vec::new(),
            bag: Bag::default(),
            belt: default(),
            shelf: default(),
            chill: None,
            market: default(),
            counter: counter::Counter::default(),
            panel: default(),
            held: false,
            grip: None,
            afloat: false,
            poke: None,
            town: false,
        }
    }

    #[test]
    fn greenhouse_buttons_use_farm_prices_and_require_sale_confirmation() {
        use crate::farm::{Burst, interact};
        let mut app = App::new();
        let at = landmark("greenhouse").unwrap();
        let mut farm = Farm::default();
        farm.harvest[0] = 2;
        farm.joints[0] = 3;
        let price = Crop::ALL[0].strain().seed_price;
        let before = farm.market.coins;
        let value = farm.basket_value();
        let seeds = farm.market.seeds[0];
        app.insert_resource(sample())
            .insert_resource(farm)
            .init_resource::<map::Waypoint>()
            .init_resource::<super::super::signs::Editor>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time>()
            .init_resource::<Burst>()
            .add_systems(Update, (input, interact).chain());
        app.world_mut()
            .spawn((Player::default(), Transform::from_xyz(at.x, 0., at.y)));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyM);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.update();
        let press = |app: &mut App, name: &str| {
            assert!(app.world_mut().resource_mut::<Hud>().poke(name), "{name}");
            app.update();
        };
        press(&mut app, "Buy");
        let farm = app.world().resource::<Farm>();
        assert_eq!(
            (farm.market.coins, farm.market.seeds[0]),
            (before - price, seeds + 1)
        );
        press(&mut app, "Sell basket");
        assert_eq!(app.world().resource::<Farm>().harvest[0], 2);
        press(&mut app, "Back");
        assert_eq!(app.world().resource::<Farm>().harvest[0], 2);
        press(&mut app, "Sell basket");
        press(&mut app, "Sell all listed items");
        let farm = app.world().resource::<Farm>();
        assert_eq!(farm.harvest[0], 0);
        assert_eq!(farm.joints[0], 3);
        assert_eq!(
            u64::from(farm.market.coins),
            u64::from(before - price) + value
        );
    }

    #[test]
    fn frame_selection_wraps_and_unequips_without_changing_farm_tools() {
        let mut hud = sample();
        hud.open(View::Badges, &Farm::default());
        hud.step(-1);
        assert_eq!(hud.focus, 63);
        hud.activate();
        assert_eq!(hud.equipped, Some(63));
        hud.activate();
        assert_eq!(hud.equipped, None);
        assert!(hud.action.is_none());
        hud.step(1);
        assert_eq!(hud.focus, 0);
    }

    #[test]
    fn inventory_keeps_stacks_beyond_first_page_and_selects_the_correct_seed() {
        let mut farm = Farm::default();
        farm.market.seeds.fill(7);
        farm.harvest.fill(2);
        farm.joints.fill(1);
        let mut hud = sample();
        hud.open(View::Bag, &farm);
        assert!(hud.items.len() > PAGE);
        hud.step(PAGE as isize);
        assert_eq!(hud.focus, PAGE);
        let last = Tool::index(Tool::Seed(Crop::RubyThistle));
        assert!(
            hud.items
                .iter()
                .any(|item| matches!(item.action, Some(Command::Tool(i)) if i == last))
        );
        hud.focus = 3;
        assert_eq!(hud.items[3].count, 7);
        hud.activate();
        assert!(matches!(hud.action, Some(Command::Tool(1))));
        assert_eq!(hud.view, View::Yard);
        assert_eq!(farm.market.seeds[0], 7);
    }

    #[test]
    fn expanding_and_filtering_keeps_the_real_stacks_and_actions() {
        let mut farm = Farm::default();
        farm.market.seeds.fill(4);
        let mut hud = sample();
        hud.open(View::Bag, &farm);
        let total = hud.items.len();
        assert_eq!(hud.bag.capacity, 24);
        hud.expand(&mut farm);
        hud.open(View::Bag, &farm);
        assert_eq!(hud.bag.capacity, 30);
        hud.switch(&farm, Category::Fish);
        assert!(hud.items.is_empty());
        hud.activate();
        assert!(hud.action.is_none());
        hud.switch(&farm, Category::Seeds);
        assert_eq!(hud.items.len(), farm.market.seeds.len());
        assert_eq!(hud.bag.total, total);
        hud.activate();
        assert!(matches!(hud.action, Some(Command::Tool(1))));
    }

    #[test]
    fn goods_stay_inside_the_painted_sheet() {
        for index in [21, 30, 31, 41, 65, 66, 91, 92, 93] {
            let rect = goods_rect(index).unwrap();
            assert_eq!(rect.width(), rect.height());
            assert!(rect.max.max_element() <= 1254.);
            if index >= 90 {
                assert!(rect.min.y >= 1148.);
            }
        }
    }

    #[test]
    fn backpack_owns_wheel_scroll_and_brackets_switch_tabs() {
        use bevy::input::mouse::AccumulatedMouseScroll;
        let mut app = App::new();
        let farm = Farm {
            extra_bag_rows: 2,
            ..default()
        };
        let mut hud = sample();
        hud.open(View::Bag, &farm);
        app.insert_resource(hud)
            .insert_resource(farm)
            .init_resource::<map::Waypoint>()
            .init_resource::<super::super::signs::Editor>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(AccumulatedMouseScroll {
                delta: Vec2::new(0., -1.),
                ..default()
            })
            .add_systems(Update, input);
        app.update();
        assert_eq!(app.world().resource::<Hud>().bag.row, 1);
        assert_eq!(app.world().resource::<AccumulatedMouseScroll>().delta.y, 0.);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::BracketRight);
        app.update();
        let hud = app.world().resource::<Hud>();
        assert_eq!(hud.bag.tab, Category::Tools);
        assert_eq!(hud.bag.row, 0);
        assert_eq!(hud.items.len(), 3);
    }

    #[test]
    fn bag_consumes_keyboard_and_mouse_until_the_close_frame_finishes() {
        let mut app = App::new();
        app.insert_resource(sample())
            .init_resource::<map::Waypoint>()
            .init_resource::<Farm>()
            .init_resource::<super::super::signs::Editor>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, input);
        for view in [View::Map, View::Yard] {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::Tab);
            app.update();
            let hud = app.world().resource::<Hud>();
            assert_eq!(hud.view, view);
            assert!(hud.captured && hud.action.is_none());
        }
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::KeyI);
        app.update();
        assert_eq!(app.world().resource::<Hud>().view, View::Bag);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Hud>().captured);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        let hud = app.world().resource::<Hud>();
        assert_eq!(hud.view, View::Yard);
        assert!(hud.captured && hud.action.is_none());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.update();
        assert!(!app.world().resource::<Hud>().captured);
    }

    #[test]
    fn a_press_on_the_menu_is_kept_from_the_farm_until_it_is_let_go() {
        let mut app = App::new();
        app.insert_resource(sample())
            .init_resource::<map::Waypoint>()
            .init_resource::<Farm>()
            .init_resource::<super::super::signs::Editor>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, input);
        let over = RelativeCursorPosition {
            cursor_over: true,
            normalized: None,
        };
        let card = app.world_mut().spawn((Hit::Panel, over)).id();
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Hud>().captured);
        // Still held as the pointer leaves the card for the field.
        app.world_mut().despawn(card);
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        app.update();
        assert!(app.world().resource::<Hud>().captured);
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<Hud>().captured);
    }
}
