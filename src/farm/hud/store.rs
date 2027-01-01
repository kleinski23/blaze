//! Ember Market in the desktop's book: the shop, the wardrobe, the capsules and top-ups, as
//! `assets/farm/ui/store.js` lays them out. The rules are in `farm/store.rs`.
use super::*;
use super::{
    journal::Pen,
    store_dyes::{Dyer, Wish},
};
use crate::{
    character::{farmer, villagers::hex},
    farm::store::{self, CATALOG, Drop, Item, Put, RARITIES, State},
};
use bevy::ui::ScrollPosition;
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};

const TABS: [&str; 4] = ["Shop", "Wardrobe", "Capsules", "Top up"];
const SHOP: usize = 0;
const WARDROBE: usize = 1;
const CAPSULES: usize = 2;
const TOP_UP: usize = 3;
const MOSS: Color = Color::srgb(0.42, 0.302, 0.18);
const LINE: Color = Color::srgba(0.25, 0.14, 0.06, 0.25);
const CARD: Color = Color::srgb(1., 0.953, 0.851);
/// Seconds the machine shakes, and until the capsule lies still.
const SHAKE: f32 = 1.3;
const LAND: f32 = 2.1;
/// What the painted tape measure takes from the foot of the right page.
const TAPE: f32 = 32.;

static ATLAS: LazyLock<HashMap<String, usize>> = LazyLock::new(|| {
    #[derive(serde::Deserialize)]
    struct Atlas {
        items: HashMap<String, usize>,
    }
    serde_json::from_str::<Atlas>(include_str!("../../../assets/farm/store/items-atlas.json"))
        .expect("the store's pictures are listed")
        .items
});

fn tone(rarity: &str) -> Color {
    match rarity {
        "rare" => Color::srgb(0.133, 0.392, 0.486),
        "epic" => Color::srgb(0.455, 0.282, 0.561),
        "legendary" => Color::srgb(0.651, 0.353, 0.063),
        _ => Color::srgb(0.459, 0.4, 0.29),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Dye,
    Print,
    Ink,
}

/// The colours and prints of an item while they are being changed.
#[derive(Clone)]
struct Vat {
    area: String,
    mode: Mode,
    colors: BTreeMap<String, String>,
    prints: BTreeMap<String, Put>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Act {
    #[default]
    Rest,
    /// The machine is at work.
    Pull,
    /// A capsule waits to be opened.
    Ready,
    /// What was in it lies there.
    Shown,
}

#[derive(Clone)]
enum Press {
    Tab(usize),
    Slot(String),
    Item(String),
    Buy(bool),
    Wear,
    Customize,
    Area(String),
    Mode(Mode),
    Color(String),
    Print(Option<String>),
    FirstColor,
    Save,
    Cancel,
    Design(usize),
    Upgrade,
    Open(u64),
    Unwrap,
    Done,
    WearNow,
    Odds,
    Pack(String),
}

pub(super) struct Market {
    state: State,
    tab: usize,
    slot: String,
    chosen: Option<String>,
    vat: Option<Vat>,
    /// A design being looked at before it is bought.
    trial: Option<usize>,
    drops: Vec<Drop>,
    act: Act,
    age: f32,
    odds: bool,
    notice: String,
    /// What each button does, by the name the scripted test run knows it by.
    orders: Vec<(String, Press)>,
    /// Goes up with every change, so that the page is only drawn again then.
    stamp: u32,
}

impl Default for Market {
    fn default() -> Self {
        Self {
            state: store::current(),
            tab: SHOP,
            slot: "all".into(),
            chosen: None,
            vat: None,
            trial: None,
            drops: vec![],
            act: Act::Rest,
            age: 0.,
            odds: false,
            notice: String::new(),
            orders: vec![],
            stamp: 0,
        }
    }
}

/// How light a colour looks, from 0 to 1.
fn brightness(code: &str) -> f32 {
    let color = hex(code).to_srgba();
    0.299 * color.red + 0.587 * color.green + 0.114 * color.blue
}

/// A first print starts in a colour that shows on its cloth.
fn ink_on(cloth: &str) -> String {
    let name = if brightness(cloth) > 0.5 {
        "Pine"
    } else {
        "Snow"
    };
    let dye = CATALOG.dyes.iter().find(|(dye, _)| dye == name);
    dye.unwrap_or(&CATALOG.dyes[0]).1.clone()
}

impl Market {
    pub(super) fn named(&self, name: &str) -> Option<Hit> {
        let at = self.orders.iter().position(|(order, _)| order == name);
        at.map(Hit::Market)
    }

    /// The capsules are already kept; only their unveiling is skipped.
    fn put_away(&mut self) {
        self.act = Act::Rest;
        self.drops.clear();
    }

    fn go(&mut self, tab: usize) {
        self.put_away();
        self.tab = tab;
        self.chosen = None;
        self.vat = None;
        self.trial = None;
        self.odds = false;
        self.notice.clear();
    }

    /// Makes one change, and keeps it before it is shown.
    fn commit(&mut self, next: Result<State, String>) -> bool {
        match next {
            Ok(state) => {
                store::keep(&state);
                self.state = state;
                self.notice.clear();
                true
            }
            Err(why) => {
                self.notice = why;
                false
            }
        }
    }

    fn shown(&self) -> Vec<&'static Item> {
        let of = |item: &&Item| {
            self.slot == "all"
                || item.slot == self.slot
                || item.set.as_deref() == Some(self.slot.as_str())
        };
        let mine = |item: &&Item| self.tab != WARDROBE || self.state.owns(&item.id);
        CATALOG.items.iter().filter(mine).filter(of).collect()
    }

    fn item(&self) -> Option<&'static Item> {
        let shown = self.shown();
        let chosen = self.chosen.as_deref();
        let found = shown.iter().find(|item| chosen == Some(item.id.as_str()));
        found.or(shown.first()).copied()
    }

    pub(super) fn press(&mut self, index: usize) {
        let Some((_, press)) = self.orders.get(index).cloned() else {
            return;
        };
        self.stamp += 1;
        let item = self.item();
        let id = item.map(|item| item.id.as_str()).unwrap_or_default();
        let state = self.state.clone();
        match press {
            Press::Tab(tab) => self.go(tab),
            Press::Slot(slot) => {
                self.slot = slot;
                self.chosen = None;
                self.vat = None;
                self.trial = None;
            }
            Press::Item(id) => {
                self.chosen = Some(id);
                self.vat = None;
                self.trial = None;
            }
            Press::Buy(threads) => {
                self.commit(state.buy(id, threads));
            }
            Press::Wear => {
                self.commit(state.wear(id));
            }
            Press::Design(step) => {
                let owned = item.map_or(0, |item| state.design(item).owned);
                self.trial = (step > owned).then_some(step);
                if step <= owned {
                    self.commit(state.use_design(id, step));
                }
            }
            Press::Upgrade => {
                if self.commit(state.upgrade(id)) {
                    self.trial = None;
                }
            }
            Press::Customize => {
                let Some(item) = item else { return };
                self.tab = WARDROBE;
                self.chosen = Some(item.id.clone());
                self.trial = None;
                self.vat = Some(Vat {
                    area: item.areas[0].0.clone(),
                    mode: Mode::Dye,
                    colors: state.colors(item),
                    prints: state.printed(item),
                });
            }
            Press::Cancel => self.vat = None,
            Press::Save => {
                let Some(vat) = self.vat.clone() else { return };
                if self.commit(state.finish(id, &vat.colors, &vat.prints)) {
                    self.vat = None;
                }
            }
            Press::Area(_)
            | Press::Mode(_)
            | Press::Color(_)
            | Press::Print(_)
            | Press::FirstColor => {
                if let (Some(vat), Some(item)) = (&mut self.vat, item) {
                    vat.press(press, item);
                }
            }
            Press::Open(times) => match state.pull(times, farmer::random) {
                Ok((state, drops)) => {
                    self.commit(Ok(state));
                    self.drops = drops;
                    self.act = Act::Pull;
                    self.age = 0.;
                }
                Err(why) => self.notice = why,
            },
            Press::Unwrap => self.act = Act::Shown,
            Press::Done => self.put_away(),
            Press::WearNow => {
                let id = self.drops[0].id.clone();
                self.commit(state.wear(&id));
                self.go(WARDROBE);
                self.chosen = Some(id);
            }
            Press::Odds => self.odds = !self.odds,
            Press::Pack(pack) => {
                self.commit(state.top_up(&pack));
            }
        }
    }

    /// Takes the page to its first tab. The state is read again, for it is kept on the disk.
    pub(super) fn open(&mut self) {
        *self = Self {
            stamp: self.stamp + 1,
            ..default()
        };
    }
}

impl Vat {
    /// What the shelf shows: an ink needs a print, and a print needs cloth that takes one.
    fn mode(&self, item: &Item) -> Mode {
        match self.mode {
            _ if !item.prints.contains(&self.area) => Mode::Dye,
            Mode::Ink if !self.prints.contains_key(&self.area) => Mode::Print,
            mode => mode,
        }
    }

    fn press(&mut self, press: Press, item: &Item) {
        let mode = self.mode(item);
        match press {
            Press::Area(area) => self.area = area,
            Press::Mode(mode) => self.mode = mode,
            Press::Color(code) if mode == Mode::Ink => {
                if let Some(put) = self.prints.get_mut(&self.area) {
                    put.color = code;
                }
            }
            Press::Color(code) => {
                self.colors.insert(self.area.clone(), code);
            }
            Press::FirstColor => {
                let first = item.colors[&self.area].clone();
                self.colors.insert(self.area.clone(), first);
            }
            Press::Print(None) => {
                self.prints.remove(&self.area);
            }
            Press::Print(Some(print)) => {
                let color = match self.prints.get(&self.area) {
                    Some(put) => put.color.clone(),
                    None => ink_on(&self.colors[&self.area]),
                };
                self.prints.insert(self.area.clone(), Put { print, color });
            }
            _ => (),
        }
    }
}

#[derive(Component)]
pub(super) struct Ledger;

/// A long part of the page, and what was in it: another page of it starts at the top.
#[derive(Component, Clone, PartialEq)]
pub(super) struct Long(String);

/// Parts of the machine that move.
#[derive(Component, Clone, Copy)]
pub(super) enum Moves {
    Machine,
    Capsule,
}

/// Works the machine: it shakes, and the capsule drops out and bounces.
pub(super) fn work(
    time: Res<Time<Real>>,
    mut hud: ResMut<Hud>,
    mut parts: Query<(&Moves, &mut UiTransform, &mut Visibility)>,
) {
    let market = &mut hud.bypass_change_detection().market;
    if market.act != Act::Pull {
        return;
    }
    market.age += time.delta_secs().min(0.1);
    let age = market.age;
    if age > LAND {
        market.act = Act::Ready;
        market.stamp += 1;
    }
    for (part, mut place, mut seen) in &mut parts {
        match part {
            Moves::Machine => {
                let strength = (1. - age / SHAKE).max(0.);
                place.rotation = Rot2::degrees((age * 38.).sin() * 2.2 * strength);
            }
            Moves::Capsule => {
                let fall = ((age - SHAKE) / (LAND - SHAKE)).clamp(0., 1.);
                seen.set_if_neq(if fall > 0. {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                // Two bounces, each lower than the last.
                let up = if fall < 0.4 {
                    1. - (fall / 0.4).powi(2)
                } else if fall < 0.75 {
                    let at = (fall - 0.4) / 0.35;
                    at * (1. - at) * 1.2
                } else {
                    let at = (fall - 0.75) / 0.25;
                    at * (1. - at) * 0.4
                };
                place.translation = Val2::px(0., -90. * up);
            }
        }
    }
}

/// What a button looks like.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Main,
    Plain,
    /// A plain one that is picked.
    Lit,
}

struct Page<'a, 'w, 's> {
    pen: Pen<'a, 'w, 's>,
    market: &'a Market,
    orders: Vec<(String, Press)>,
    dyer: &'a mut Dyer,
    images: &'a mut Assets<Image>,
    downs: &'a HashMap<String, f32>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut cmd: Commands,
    mut hud: ResMut<Hud>,
    prefs: Res<Settings>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    camera: Query<Entity, With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ledgers: Query<Entity, With<Ledger>>,
    longs: Query<(&Long, &ScrollPosition)>,
    mut dyer: Local<Dyer>,
    mut last: Local<Option<(u32, Vec2, f32)>>,
) {
    let (Ok(camera), Ok(window)) = (camera.single(), windows.single()) else {
        return;
    };
    let size = window.resolution.size();
    if hud.view != View::Store || size.min_element() <= 0. {
        if last.take().is_some() {
            for ledger in &ledgers {
                cmd.entity(ledger).despawn();
            }
            hud.bypass_change_detection().market.put_away();
        }
        return;
    }
    let (scale, room) = canvas(size, &prefs);
    let now = Some((hud.market.stamp, size, scale));
    if *last == now && !dyer.arrived(&images) {
        return;
    }
    *last = now;
    let downs: HashMap<_, _> = longs
        .iter()
        .map(|(long, at)| (long.0.clone(), at.y))
        .collect();
    for ledger in &ledgers {
        cmd.entity(ledger).despawn();
    }
    let root = spread(&mut cmd, camera, size, scale, room);
    let behind = (Ledger, GlobalZIndex(6), Hit::Panel);
    cmd.entity(root)
        .insert((behind, RelativeCursorPosition::default()));
    // The farm is dimmed to the edges, past the scaled layer.
    let over = rect(-room.x, -room.y, room.x * 3., room.y * 3.);
    let dim = BackgroundColor(Color::srgba(0.094, 0.063, 0.039, 0.6));
    cmd.spawn((ChildOf(root), over, dim));

    let art = Art::new(&assets);
    let mut page = Page {
        pen: Pen {
            cmd: &mut cmd,
            assets: &assets,
            art: &art,
        },
        market: &hud.market,
        orders: vec![],
        dyer: &mut dyer,
        images: &mut images,
        downs: &downs,
    };
    page.book(root, room);
    let orders = page.orders;
    hud.bypass_change_detection().market.orders = orders;
}

impl Page<'_, '_, '_> {
    fn hit(&mut self, on: Entity, node: Node, name: &str, press: Press) -> Entity {
        self.orders.push((name.into(), press));
        let hit = Hit::Market(self.orders.len() - 1);
        button(self.pen.cmd, on, node, hit)
    }

    fn image(&mut self, on: Entity, node: Node, path: &str) -> Entity {
        let image = ImageNode::new(self.pen.assets.load(path.to_owned()));
        self.pen.cmd.spawn((ChildOf(on), node, image)).id()
    }

    fn text(&mut self, on: Entity, text: &str, size: f32, color: Color) {
        self.pen.cmd.spawn((
            ChildOf(on),
            Text::new(panel::plain(text)),
            TextFont::from_font_size(size),
            TextColor(color),
            TextLayout::justify(Justify::Center),
        ));
    }

    /// An amount with its coin, in a row.
    fn money(&mut self, on: Entity, amount: u64, threads: bool, size: f32, color: Color) {
        let side = Node {
            width: px(size * 1.5),
            height: px(size * 1.5),
            ..default()
        };
        let file = if threads { "thread" } else { "ember" };
        self.image(on, side, &format!("farm/store/{file}.webp"));
        let amount = thousands(u32::try_from(amount).unwrap_or(u32::MAX));
        self.text(on, &amount, size, color);
    }

    /// A button in a row or column. Without a press it cannot be used now.
    fn action(
        &mut self,
        on: Entity,
        name: &str,
        price: Option<(u64, bool)>,
        look: Look,
        press: Option<Press>,
    ) -> Entity {
        let node = Node {
            min_height: px(44.),
            padding: UiRect::axes(px(16.), px(6.)),
            column_gap: px(7.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(6.)),
            ..default()
        };
        let share = if press.is_some() { 1. } else { 0.5 };
        let id = match press {
            Some(press) => self.hit(on, node, name, press),
            None => button(self.pen.cmd, on, node, Hit::Panel),
        };
        let (back, edge, ink) = match look {
            Look::Main => (GREEN, GREEN, PAPER),
            Look::Plain => (PAPER, LINE, INK),
            Look::Lit => (PAPER, RED, RED),
        };
        self.pen.cmd.entity(id).insert((
            BackgroundColor(back.with_alpha(share)),
            BorderColor::all(edge.with_alpha(edge.alpha() * share)),
        ));
        self.text(id, name, 16., ink.with_alpha(share));
        if let Some((amount, threads)) = price {
            self.money(id, amount, threads, 16., ink.with_alpha(share));
        }
        id
    }

    fn row(&mut self, on: Entity, node: Node) -> Entity {
        let node = Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(7.),
            row_gap: px(7.),
            align_items: AlignItems::Center,
            flex_shrink: 0.,
            ..node
        };
        self.pen.cmd.spawn((ChildOf(on), node)).id()
    }

    /// A column that the wheel moves, which stays where it was when the page is drawn again.
    fn long(&mut self, on: Entity, node: Node, key: String, across: AlignItems) -> Entity {
        let node = Node {
            flex_direction: FlexDirection::Column,
            align_items: across,
            overflow: Overflow::scroll_y(),
            ..node
        };
        let down = self.downs.get(&key).copied().unwrap_or_default();
        let moves = (
            Long(key),
            ScrollPosition(Vec2::new(0., down)),
            RelativeCursorPosition::default(),
        );
        self.pen.cmd.spawn((ChildOf(on), node, moves)).id()
    }

    fn badge(&mut self, on: Entity, rarity: &str) {
        let node = Node {
            padding: UiRect::axes(px(9.), px(3.)),
            border_radius: BorderRadius::all(px(3.)),
            ..default()
        };
        let back = BackgroundColor(tone(rarity));
        let id = self.pen.cmd.spawn((ChildOf(on), node, back)).id();
        let name = CATALOG.rarities[rarity].name.clone();
        self.text(id, &name, 13., Color::WHITE);
    }

    /// The painted picture of an item for the shelves.
    fn painted(&mut self, on: Entity, item: &Item, side: f32) {
        const CELL: f32 = 1254. / 8.;
        let node = Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.,
            ..default()
        };
        let Some(cell) = ATLAS.get(&item.id) else {
            self.image(on, node, &format!("farm/store/{}.webp", item.id));
            return;
        };
        let sheet = self.pen.assets.load("farm/store/items-atlas-v1.webp");
        self.pen
            .cmd
            .spawn((ChildOf(on), node, sprite(&sheet, *cell, CELL, 8)));
    }

    /// The farmer in an owned item, as the player dyed it or in the colours given.
    fn own(&mut self, on: Entity, item: &'static Item, side: f32, vat: Option<&Vat>, step: usize) {
        let state = &self.market.state;
        let (colors, prints) = match vat {
            Some(vat) => (vat.colors.clone(), vat.prints.clone()),
            None => (state.colors(item), state.printed(item)),
        };
        let wish = Wish {
            item,
            colors,
            prints,
            step,
        };
        let picture = self.dyer.picture(&wish, self.pen.assets, self.images);
        let node = Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.,
            ..default()
        };
        self.pen
            .cmd
            .spawn((ChildOf(on), node, ImageNode::new(picture)));
    }

    fn book(&mut self, root: Entity, room: Vec2) {
        let wide = (room.x - 24.).min(1300.);
        let unit = wide / 1536.;
        let tall = (room.y - 20.).min(1024. * unit);
        let frame = ImageNode {
            image: self
                .pen
                .assets
                .load("farm/ui/generated/market/marketplace.webp"),
            visual_box: VisualBox::BorderBox,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect {
                    min_inset: Vec2::new(600., 240.),
                    max_inset: Vec2::new(400., 220.),
                },
                max_corner_scale: unit,
                ..default()
            }),
            ..default()
        };
        let node = rect((room.x - wide) / 2., (room.y - tall) / 2., wide, tall);
        let page = self.pen.cmd.spawn((ChildOf(root), node, frame)).id();
        let side = 68. * unit;
        let top = 186. * unit;
        let inner = wide - side * 2.;
        let node = rect(side, top, 320., 36.);
        self.pen
            .words(page, node, "Ember Market", 27., RED, Justify::Left);
        let node = rect(wide - 110. * unit, 92. * unit, 44., 44.);
        let close = button(self.pen.cmd, page, node, Hit::Close);
        let shut = sprite(&self.pen.art.keys, 0, 312., 4);
        self.pen.cmd.entity(close).insert(shut);

        let busy = matches!(self.market.act, Act::Pull | Act::Ready);
        let purse = Node {
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            column_gap: px(8.),
            ..rect(wide / 2., top - 4., inner / 2., 44.)
        };
        let purse = self.pen.cmd.spawn((ChildOf(page), purse)).id();
        self.money(purse, self.market.state.embers, false, 18., INK);
        self.action(
            purse,
            "+",
            None,
            Look::Plain,
            (!busy).then_some(Press::Tab(TOP_UP)),
        );
        self.money(purse, self.market.state.threads, true, 18., INK);

        let y = top + 44.;
        let mut x = side;
        for (i, name) in TABS.iter().enumerate() {
            let on = i == self.market.tab;
            let long = 34. + name.len() as f32 * 9.;
            let node = Node {
                border: UiRect::bottom(px(3.)),
                ..rect(x, y, long, 44.)
            };
            let id = if busy {
                button(self.pen.cmd, page, node, Hit::Panel)
            } else {
                self.hit(page, node, name, Press::Tab(i))
            };
            let edge = BorderColor::all(if on { RED } else { Color::NONE });
            self.pen.cmd.entity(id).insert(edge);
            let color = if on { RED } else { MOSS };
            let color = color.with_alpha(if busy { 0.5 } else { 1. });
            label(self.pen.cmd, id, rect(0., 9., long, 26.), *name, 18., color);
            x += long + 6.;
        }
        self.pen.rule(page, side, y + 44., inner);

        let body = rect(side, y + 54., inner, tall - y - 54. - 110. * unit);
        let Val::Px(high) = body.height else { return };
        let body = self.pen.cmd.spawn((ChildOf(page), body)).id();
        match self.market.tab {
            CAPSULES => self.capsules(body, Vec2::new(inner, high)),
            TOP_UP => self.top_up(body),
            _ => self.shelf(body, Vec2::new(inner, high)),
        }
        if !self.market.notice.is_empty() {
            let node = rect(side, tall - 80. * unit, inner, 26.);
            let notice = self.market.notice.clone();
            self.pen
                .words(page, node, &notice, 16., RED, Justify::Center);
        }
    }

    fn shelf(&mut self, body: Entity, size: Vec2) {
        let wardrobe = self.market.tab == WARDROBE;
        let state = &self.market.state;
        let have = CATALOG.items.iter().filter(|item| state.owns(&item.id));
        let have = have.count();
        let half = size.x / 2. - 22.;
        if wardrobe && have == 0 {
            let node = Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(14.),
                ..rect(0., 0., half, size.y)
            };
            let empty = self.pen.cmd.spawn((ChildOf(body), node)).id();
            self.text(empty, "Your wardrobe is empty", 24., INK);
            let press = Some(Press::Tab(SHOP));
            self.action(empty, "Browse clothes", None, Look::Main, press);
            return;
        }
        let left = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8.),
            ..rect(0., 0., half, size.y)
        };
        let left = self.pen.cmd.spawn((ChildOf(body), left)).id();
        let filters = self.row(left, default());
        let sets = CATALOG.sets.iter().map(|(key, name)| (key, name));
        let slots = CATALOG.slots.iter().map(|(key, slot)| (key, &slot.name));
        let all = ("all".to_owned(), "All".to_owned());
        for (key, name) in std::iter::once((&all.0, &all.1)).chain(sets).chain(slots) {
            let node = Node {
                min_height: px(36.),
                padding: UiRect::horizontal(px(12.)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(5.)),
                ..default()
            };
            let on = self.market.slot == *key;
            let id = self.hit(filters, node, name, Press::Slot(key.clone()));
            let color = if on { RED } else { LINE };
            self.pen.cmd.entity(id).insert((
                BorderColor::all(color),
                BackgroundColor(if on { PAPER } else { Color::NONE }),
            ));
            self.text(id, name, 15., if on { RED } else { INK });
        }
        let count = format!("{have} of {} collected", CATALOG.items.len());
        self.text(filters, &count, 15., MOSS);

        let shown = self.market.shown();
        let chosen = self.market.item();
        let node = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            min_height: px(0.),
            ..default()
        };
        let key = format!("shelf {} {}", self.market.tab, self.market.slot);
        let pane = self.long(left, node, key, AlignItems::Stretch);
        let cards = self.row(pane, default());
        let wide = ((half - 16.) / 3.).floor();
        for item in &shown {
            let on = chosen.is_some_and(|chosen| chosen.id == item.id);
            let node = Node {
                width: px(wide),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(5.),
                padding: UiRect::axes(px(6.), px(9.)),
                border: UiRect::new(px(if on { 3. } else { 1. }), px(1.), px(1.), px(1.)),
                border_radius: BorderRadius::all(px(2.)),
                ..default()
            };
            let card = self.hit(cards, node, &item.name, Press::Item(item.id.clone()));
            self.pen.cmd.entity(card).insert((
                BackgroundColor(CARD),
                BorderColor::all(if on { RED } else { LINE }),
            ));
            if wardrobe {
                let step = self.market.state.design(item).on;
                self.own(card, item, 124., None, step);
            } else {
                self.painted(card, item, 124.);
            }
            self.text(card, &item.name, 15., INK);
            self.badge(card, &item.rarity);
            let node = Node {
                height: px(24.),
                column_gap: px(5.),
                align_items: AlignItems::Center,
                ..default()
            };
            let foot = self.pen.cmd.spawn((ChildOf(card), node)).id();
            if self.market.state.wears(item) {
                self.text(foot, "Wearing", 14., GREEN);
            } else if self.market.state.owns(&item.id) {
                self.text(foot, "Owned", 14., MOSS);
            } else {
                self.money(foot, CATALOG.rarities[&item.rarity].price, false, 15., INK);
            }
        }

        let node = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(8.),
            ..rect(size.x / 2. + 22., 0., half, size.y - TAPE)
        };
        let right = self.pen.cmd.spawn((ChildOf(body), node)).id();
        if let Some(item) = chosen {
            self.detail(right, item);
        } else {
            let node = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(14.),
                margin: UiRect::top(px(120.)),
                ..default()
            };
            let empty = self.pen.cmd.spawn((ChildOf(right), node)).id();
            self.text(empty, "No matching clothes", 24., INK);
            let press = Some(Press::Slot("all".into()));
            self.action(empty, "Show all", None, Look::Main, press);
        }
    }

    /// The chosen item on the right page, over the buttons for it.
    fn detail(&mut self, on: Entity, item: &'static Item) {
        let market = self.market;
        let node = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            min_height: px(0.),
            row_gap: px(7.),
            ..default()
        };
        let key = format!("item {} {}", item.id, market.vat.is_some());
        let pane = self.long(on, node, key, AlignItems::Center);
        let foot = Node {
            justify_content: JustifyContent::Center,
            ..default()
        };
        if let Some(vat) = &market.vat {
            self.vat(pane, item, vat);
            let foot = self.row(on, foot);
            self.action(foot, "Save", None, Look::Main, Some(Press::Save));
            self.action(foot, "Cancel", None, Look::Plain, Some(Press::Cancel));
            return;
        }
        let state = &market.state;
        let owned = state.owns(&item.id);
        let wardrobe = market.tab == WARDROBE;
        let got = state.design(item);
        let step = market.trial.filter(|_| wardrobe).unwrap_or(got.on);
        if let Some(slot) = CATALOG.slot(&item.slot) {
            self.text(pane, &slot.name, 15., INK);
        }
        if wardrobe {
            self.own(pane, item, 200., None, step);
        } else {
            let node = Node {
                width: px(200.),
                height: px(200.),
                flex_shrink: 0.,
                ..default()
            };
            self.image(pane, node, &format!("farm/store/{}.webp", item.id));
        }
        self.badge(pane, &item.rarity);
        self.text(pane, &item.name, 25., INK);
        self.text(pane, &item.note, 16., INK);
        if wardrobe && item.steps() > 0 {
            let line = self.row(pane, foot.clone());
            for (i, design) in CATALOG.designs.iter().take(item.steps() + 1).enumerate() {
                let price = (i > got.owned).then_some((design.threads, true));
                let look = if i == step { Look::Lit } else { Look::Plain };
                self.action(line, &design.name, price, look, Some(Press::Design(i)));
            }
        }
        let foot = self.row(on, foot);
        if !owned {
            let rarity = &CATALOG.rarities[&item.rarity];
            let buy = (state.embers >= rarity.price).then_some(Press::Buy(false));
            self.action(foot, "Buy", Some((rarity.price, false)), Look::Main, buy);
            let trade = (state.threads >= rarity.threads).then_some(Press::Buy(true));
            let price = Some((rarity.threads, true));
            self.action(foot, "Trade", price, Look::Plain, trade);
            return;
        }
        let wanted = step > got.owned;
        if wanted {
            let next = step == got.owned + 1;
            let name = if next {
                "Upgrade".into()
            } else {
                format!("Needs {} first", CATALOG.designs[step - 1].name)
            };
            let can = next && state.threads >= CATALOG.designs[step].threads;
            let press = can.then_some(Press::Upgrade);
            self.action(foot, &name, None, Look::Main, press);
        }
        let worn = state.wears(item);
        let name = if worn { "Take off" } else { "Wear" };
        let look = if worn || wanted {
            Look::Plain
        } else {
            Look::Main
        };
        self.action(foot, name, None, look, Some(Press::Wear));
        if !wanted {
            let press = Some(Press::Customize);
            self.action(foot, "Customize", None, Look::Plain, press);
        }
    }

    /// The colours and prints of an item, area by area.
    fn vat(&mut self, pane: Entity, item: &'static Item, vat: &Vat) {
        let step = self.market.state.design(item).on;
        self.own(pane, item, 170., Some(vat), step);
        self.text(pane, &item.name, 21., INK);
        let middle = Node {
            justify_content: JustifyContent::Center,
            ..default()
        };
        let areas = self.row(pane, middle.clone());
        for (area, name) in &item.areas {
            let look = if *area == vat.area {
                Look::Lit
            } else {
                Look::Plain
            };
            let press = Some(Press::Area(area.clone()));
            let id = self.action(areas, name, None, look, press);
            let dot = Node {
                width: px(17.),
                height: px(17.),
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::MAX,
                ..default()
            };
            let dot = (
                dot,
                BackgroundColor(hex(&vat.colors[area])),
                BorderColor::all(LINE),
            );
            let dot = self.pen.cmd.spawn(dot).id();
            self.pen.cmd.entity(id).insert_children(0, &[dot]);
        }
        let mode = vat.mode(item);
        let put = vat.prints.get(&vat.area);
        if item.prints.contains(&vat.area) {
            let modes = self.row(pane, middle.clone());
            for (kind, name) in [
                (Mode::Dye, "Colour"),
                (Mode::Print, "Print"),
                (Mode::Ink, "Print colour"),
            ] {
                let look = if kind == mode { Look::Lit } else { Look::Plain };
                let can = kind != Mode::Ink || put.is_some();
                self.action(modes, name, None, look, can.then_some(Press::Mode(kind)));
            }
        }
        let cloth = &vat.colors[&vat.area];
        let shelf = Node {
            max_width: px(420.),
            justify_content: JustifyContent::Center,
            ..default()
        };
        let pots = self.row(pane, shelf.clone());
        if mode == Mode::Print {
            for (print, name) in &CATALOG.prints {
                let on = put.is_some_and(|put| put.print == *print);
                let id = self.pot(pots, name, cloth, on, Press::Print(Some(print.clone())));
                let ink = put.map_or_else(|| ink_on(cloth), |put| put.color.clone());
                let wish = (print.as_str(), cloth.as_str(), ink.as_str());
                let swatch = self.dyer.swatch(wish, self.pen.assets, self.images);
                if let Some(swatch) = swatch {
                    let node = Node {
                        width: percent(100.),
                        height: percent(100.),
                        border_radius: BorderRadius::all(px(4.)),
                        ..default()
                    };
                    self.pen
                        .cmd
                        .spawn((ChildOf(id), node, ImageNode::new(swatch)));
                }
            }
            let press = put.map(|_| Press::Print(None));
            self.action(pane, "No print", None, Look::Plain, press);
            return;
        }
        let now = match put {
            Some(put) if mode == Mode::Ink => &put.color,
            _ => cloth,
        };
        for (name, code) in &CATALOG.dyes {
            self.pot(pots, name, code, now == code, Press::Color(code.clone()));
        }
        // The best clothes take any colour: a wider range of pots than the store's own.
        if CATALOG.rarities[&item.rarity].any_color {
            let more = self.row(pane, shelf);
            for code in &*RANGE {
                self.pot(more, code, code, now == code, Press::Color(code.clone()));
            }
        }
        if mode == Mode::Dye {
            let press = (item.colors[&vat.area] != *cloth).then_some(Press::FirstColor);
            self.action(pane, "First colour", None, Look::Plain, press);
        }
    }

    fn pot(&mut self, on: Entity, name: &str, code: &str, lit: bool, press: Press) -> Entity {
        let node = Node {
            width: px(40.),
            height: px(40.),
            border: UiRect::all(px(if lit { 3. } else { 1. })),
            border_radius: BorderRadius::all(px(6.)),
            ..default()
        };
        let id = self.hit(on, node, name, press);
        self.pen.cmd.entity(id).insert((
            BackgroundColor(hex(code)),
            BorderColor::all(if lit { RED } else { LINE }),
        ));
        id
    }

    fn capsules(&mut self, body: Entity, size: Vec2) {
        if self.market.act == Act::Rest {
            self.pitch(body, size);
            return;
        }
        let stops = vec![
            ColorStop::new(Color::srgb(0.09, 0.27, 0.2), percent(0)),
            ColorStop::new(Color::srgb(0.02, 0.1, 0.075), percent(100)),
        ];
        let node = Node {
            border_radius: BorderRadius::all(px(4.)),
            overflow: Overflow::clip(),
            ..rect(0., 0., size.x, size.y)
        };
        let light = RadialGradient::new(UiPosition::CENTER, default(), stops);
        let stage = BackgroundGradient(vec![Gradient::Radial(light)]);
        let stage = self.pen.cmd.spawn((ChildOf(body), node, stage)).id();
        let foot = Node {
            position_type: PositionType::Absolute,
            bottom: px(14.),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        };
        if self.market.act == Act::Shown {
            self.drops(stage, size);
            let foot = self.row(stage, foot);
            self.action(foot, "Done", None, Look::Main, Some(Press::Done));
            if let [one] = &self.market.drops[..] {
                let item = CATALOG.item(&one.id);
                if item.is_some_and(|item| !self.market.state.wears(item)) {
                    let press = Some(Press::WearNow);
                    self.action(foot, "Wear it now", None, Look::Plain, press);
                }
            }
            let press = Some(Press::Tab(WARDROBE));
            self.action(foot, "Go to wardrobe", None, Look::Plain, press);
            return;
        }
        let tall = size.y - 84.;
        let wide = tall * 0.75;
        let node = rect((size.x - wide) / 2., 10., wide, tall);
        let machine = self.image(stage, node, "farm/store/machine.webp");
        let still = UiTransform::default();
        self.pen
            .cmd
            .entity(machine)
            .insert((Moves::Machine, still, Visibility::Inherited));
        let best = RARITIES.iter().rev().find(|key| {
            let drops = &self.market.drops;
            drops.iter().any(|drop| {
                CATALOG
                    .item(&drop.id)
                    .is_some_and(|item| item.rarity == **key)
            })
        });
        let ready = self.market.act == Act::Ready;
        let node = rect(size.x / 2. - 48., tall - 92., 96., 96.);
        let best = best.copied().unwrap_or(RARITIES[0]);
        let capsule = self.image(stage, node, &format!("farm/store/capsule-{best}.webp"));
        let seen = if ready {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        self.pen
            .cmd
            .entity(capsule)
            .insert((Moves::Capsule, still, seen));
        let foot = self.row(stage, foot);
        if ready {
            let name = if self.market.drops.len() > 1 {
                "Open all ten"
            } else {
                "Open the capsule"
            };
            self.action(foot, name, None, Look::Main, Some(Press::Unwrap));
        } else {
            self.action(foot, "Skip", None, Look::Plain, Some(Press::Unwrap));
        }
    }

    fn drops(&mut self, stage: Entity, size: Vec2) {
        let drops = self.market.drops.clone();
        let one = drops.len() == 1;
        let node = Node {
            width: percent(100),
            height: px(size.y - 72.),
            justify_content: JustifyContent::Center,
            align_content: AlignContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::all(px(10.)),
            column_gap: px(14.),
            row_gap: px(12.),
            ..default()
        };
        let line = self.row(stage, node);
        let side = if one {
            (size.y - 250.).clamp(120., 260.)
        } else {
            ((size.y - 330.) / 2.).clamp(70., 110.)
        };
        let wide = if one { 320. } else { (size.x - 110.) / 5. };
        for drop in &drops {
            let Some(item) = CATALOG.item(&drop.id) else {
                continue;
            };
            let node = Node {
                width: px(wide.min(320.)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(if one { 7. } else { 3. }),
                padding: UiRect::all(px(9.)),
                border_radius: BorderRadius::all(px(4.)),
                ..default()
            };
            let halo = tone(&item.rarity).lighter(0.15);
            let halo = BoxShadow::new(halo, px(0.), px(0.), px(3.), px(16.));
            let card = (ChildOf(line), node, BackgroundColor(PAPER), halo);
            let card = self.pen.cmd.spawn(card).id();
            self.painted(card, item, side);
            self.badge(card, &item.rarity);
            self.text(card, &item.name, if one { 21. } else { 14. }, INK);
            if one {
                self.text(card, &item.note, 15., INK);
            }
            if let Some(threads) = drop.again {
                let node = Node {
                    column_gap: px(5.),
                    align_items: AlignItems::Center,
                    ..default()
                };
                let foot = self.pen.cmd.spawn((ChildOf(card), node)).id();
                self.text(foot, "Repeat", 14., MOSS);
                self.money(foot, threads, true, 14., MOSS);
            } else {
                self.text(card, "New", 14., GREEN);
            }
        }
    }

    fn pitch(&mut self, body: Entity, size: Vec2) {
        let half = size.x / 2. - 22.;
        let tall = size.y.min(half / 0.75);
        let node = rect((half - tall * 0.75) / 2., 0., tall * 0.75, tall);
        self.image(body, node, "farm/store/machine.webp");
        let node = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(9.),
            ..rect(size.x / 2. + 22., 0., half, size.y - TAPE)
        };
        let right = self.pen.cmd.spawn((ChildOf(body), node)).id();
        let head = Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        };
        let head = self.row(right, head);
        self.text(head, "Cosmetic outfits. No gameplay bonuses.", 16., INK);
        let look = if self.market.odds {
            Look::Lit
        } else {
            Look::Plain
        };
        self.action(head, "Odds", None, look, Some(Press::Odds));
        let node = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            min_height: px(0.),
            row_gap: px(9.),
            ..default()
        };
        let key = format!("pitch {}", self.market.odds);
        let pane = self.long(right, node, key, AlignItems::Stretch);
        if self.market.odds {
            self.odds(pane);
        } else {
            let prizes = self.row(pane, default());
            let best = CATALOG
                .items
                .iter()
                .filter(|item| item.rarity == "legendary");
            let wide = ((half - 21.) / 4.).floor();
            for item in best {
                let node = Node {
                    width: px(wide),
                    min_height: px(126.),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(px(5.)),
                    border: UiRect::all(px(1.)),
                    border_radius: BorderRadius::all(px(4.)),
                    ..default()
                };
                let card = (ChildOf(prizes), node, BorderColor::all(LINE));
                let card = self.pen.cmd.spawn(card).id();
                self.painted(card, item, 84.);
                self.text(card, &item.name, 13., INK);
            }
        }
        for (name, limit, since) in [
            (
                "Rare or better",
                CATALOG.pity.rare,
                self.market.state.since_rare,
            ),
            (
                "Legendary",
                CATALOG.pity.legendary,
                self.market.state.since_legendary,
            ),
        ] {
            let node = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4.),
                flex_shrink: 0.,
                ..default()
            };
            let promise = self.pen.cmd.spawn((ChildOf(right), node)).id();
            let line = Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            };
            let line = self.row(promise, line);
            self.text(line, name, 15., INK);
            let left = limit.saturating_sub(since);
            let text = if left <= 1 {
                "next capsule".into()
            } else {
                format!("within {left} capsules")
            };
            self.text(line, &text, 15., RED);
            let track = Node {
                height: px(6.),
                ..default()
            };
            self.pen.bar(promise, track, since as f32 / limit as f32);
        }
        let foot = self.row(right, default());
        let (one, ten) = (CATALOG.price(1), CATALOG.price(10));
        for (name, times, price) in [("Open 1", 1, one), ("Open 10", 10, ten)] {
            let can = self.market.state.embers >= price;
            let press = can.then_some(Press::Open(times));
            self.action(foot, name, Some((price, false)), Look::Main, press);
        }
        if one * 10 > ten {
            self.text(foot, &format!("Save {}", one * 10 - ten), 15., RED);
        }
    }

    /// The chance of every item.
    fn odds(&mut self, pane: Entity) {
        for key in RARITIES.iter().rev() {
            let odds = CATALOG.rarities[*key].odds;
            let head = self.row(pane, default());
            self.badge(head, key);
            self.text(head, &format!("{odds}%"), 15., INK);
            let items: Vec<_> = CATALOG
                .items
                .iter()
                .filter(|item| item.rarity == *key)
                .collect();
            for item in &items {
                let line = Node {
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::right(px(10.)),
                    ..default()
                };
                let line = self.row(pane, line);
                let have = self.market.state.owns(&item.id);
                self.text(line, &item.name, 14., if have { GREEN } else { INK });
                let share = format!("{:.2}%", odds / items.len() as f64);
                self.text(line, &share, 14., INK);
            }
        }
        let rules = format!(
            "These are the odds for each capsule. The guarantees come on top: at least one Rare \
             or better in every {} capsules in a row, and a Legendary at least once in every {}. \
             Repeats become Threads. Everything here can also be bought outright in the Shop.",
            CATALOG.pity.rare, CATALOG.pity.legendary
        );
        let node = Node {
            flex_shrink: 0.,
            padding: UiRect::right(px(10.)),
            ..default()
        };
        let foot = self.pen.cmd.spawn((ChildOf(pane), node)).id();
        self.pen.cmd.spawn((
            ChildOf(foot),
            Text::new(rules),
            TextFont::from_font_size(14.),
            TextColor(INK),
        ));
    }

    fn top_up(&mut self, body: Entity) {
        let node = Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(14.),
            ..default()
        };
        let column = self.pen.cmd.spawn((ChildOf(body), node)).id();
        let terms = "Test mode: these add Embers for free, and no money is taken.";
        self.text(column, terms, 16., INK);
        let line = self.row(column, default());
        for (i, pack) in CATALOG.packs.iter().enumerate() {
            let node = Node {
                width: px(200.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8.),
                padding: UiRect::all(px(12.)),
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::all(px(4.)),
                ..default()
            };
            let card = (
                ChildOf(line),
                node,
                BackgroundColor(CARD),
                BorderColor::all(LINE),
            );
            let card = self.pen.cmd.spawn(card).id();
            let node = Node {
                width: px(150.),
                height: px(150.),
                ..default()
            };
            self.image(card, node, &format!("farm/store/pack-{}.webp", i.min(3)));
            self.text(card, &pack.name, 19., INK);
            let amount = self.row(card, default());
            self.money(amount, pack.coins, false, 18., INK);
            let press = Some(Press::Pack(pack.id.clone()));
            self.action(card, "Add for free", None, Look::Main, press);
            // So that the scripted test run can tell the packs apart.
            if let Some(order) = self.orders.last_mut() {
                order.0 = pack.name.clone();
            }
        }
    }
}

/// Twelve hues from light to deep, and greys.
static RANGE: LazyLock<Vec<String>> = LazyLock::new(|| {
    let code = |color: Color| color.to_srgba().to_hex()[..7].to_lowercase();
    let mut all = vec![];
    for (strength, light) in [(0.75, 0.78), (0.72, 0.55), (0.65, 0.32)] {
        all.extend((0..9).map(|hue| code(Color::hsl(hue as f32 * 40., strength, light))));
    }
    all.extend((0..9).map(|step| {
        let light = step as f32 / 8.;
        code(Color::srgb(light, light, light))
    }));
    all
});

#[cfg(test)]
mod tests {
    use super::*;

    fn market() -> Market {
        let mut market = Market::default();
        for press in [Press::Pack("beacon".into()), Press::Pack("beacon".into())] {
            tell(&mut market, press);
        }
        market
    }

    fn tell(market: &mut Market, press: Press) {
        market.orders = vec![(String::new(), press)];
        market.press(0);
    }

    #[test]
    fn what_is_bought_is_in_the_wardrobe_and_can_be_dyed() {
        let mut market = market();
        let item = CATALOG.items.iter().find(|item| !item.prints.is_empty());
        let item = item.unwrap();
        tell(&mut market, Press::Item(item.id.clone()));
        tell(&mut market, Press::Buy(false));
        assert!(market.state.owns(&item.id));
        tell(&mut market, Press::Customize);
        assert_eq!(market.tab, WARDROBE);
        tell(&mut market, Press::Area(item.prints[0].clone()));
        tell(&mut market, Press::Print(Some("dots".into())));
        let dye = CATALOG.dyes[5].1.clone();
        tell(&mut market, Press::Color(dye.clone()));
        tell(&mut market, Press::Save);
        assert_eq!(market.notice, "");
        assert_eq!(market.state.colors(item)[&item.prints[0]], dye);
        assert_eq!(market.state.printed(item).len(), 1);
    }

    #[test]
    fn capsules_are_kept_before_they_are_shown() {
        let mut market = market();
        tell(&mut market, Press::Open(10));
        assert_eq!((market.act, market.drops.len()), (Act::Pull, 10));
        assert!(market.drops.iter().all(|drop| market.state.owns(&drop.id)));
        tell(&mut market, Press::Done);
        assert!(market.drops.is_empty() && !market.state.owned.is_empty());
    }

    #[test]
    fn every_item_and_every_wider_colour_can_be_shown() {
        assert!(
            CATALOG
                .items
                .iter()
                .all(|item| ATLAS.contains_key(&item.id))
        );
        let whole = |code: &String| crate::character::farmer::is_color(code);
        assert!(RANGE.iter().all(whole));
    }
}
