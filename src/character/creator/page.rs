//! The choices beside the farmer on the desktop, as `assets/farm/ui/creator.js` draws them in the
//! browser.
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
    ui::{RelativeCursorPosition, ScrollPosition},
};

use super::{Eye, Stand};
use crate::{
    character::{
        farmer::{self, CHOICES, Farmer},
        villagers::hex,
    },
    startup::{self, Curtain, Session},
};

const WIDE: f32 = 468.;
const INK: Color = Color::srgb(0.263, 0.161, 0.102);
const PALE: Color = Color::srgb(1., 0.89, 0.69);
const TAN: Color = Color::srgb(0.863, 0.773, 0.608);
const GOLD: Color = Color::srgb(0.941, 0.651, 0.235);
const BOARD: Color = Color::srgba(0.165, 0.106, 0.067, 0.94);
const LINE: Color = Color::srgba(0.788, 0.604, 0.322, 0.35);

enum Kind {
    Pictures,
    Words,
    Colors(&'static [(String, String)]),
    Skins,
}

struct Group {
    key: &'static str,
    /// Empty for a colour, which goes with the choice above it.
    name: &'static str,
    kind: fn() -> Kind,
}

const fn group(key: &'static str, name: &'static str, kind: fn() -> Kind) -> Group {
    Group { key, name, kind }
}

const PICTURES: fn() -> Kind = || Kind::Pictures;
const CLOTH: fn() -> Kind = || Kind::Colors(&CHOICES.cloth_colors);

/// Each tab: what it holds, and whether it is about the head.
static TABS: [(&str, bool, &[Group]); 4] = [
    (
        "Body",
        false,
        &[
            group("build", "Build", || Kind::Words),
            group("skin", "Skin", || Kind::Skins),
        ],
    ),
    (
        "Face",
        true,
        &[
            group("head", "Shape", PICTURES),
            group("eyes", "Eyes", PICTURES),
            group("eyeColor", "", || Kind::Colors(&CHOICES.eye_colors)),
            group("brows", "Brows", PICTURES),
            group("nose", "Nose", PICTURES),
            group("mouth", "Mouth", PICTURES),
            group("cheeks", "Cheeks", PICTURES),
            group("glasses", "Glasses", PICTURES),
        ],
    ),
    (
        "Hair",
        true,
        &[
            group("hair", "Hair", PICTURES),
            group("hairColor", "", || Kind::Colors(&CHOICES.hair_colors)),
            group("beard", "Beard", PICTURES),
        ],
    ),
    (
        "Clothes",
        false,
        &[
            group("top", "Top", PICTURES),
            group("topColor", "", CLOTH),
            group("secondColor", "Trim", CLOTH),
            group("bottom", "Bottoms", PICTURES),
            group("bottomColor", "", CLOTH),
            group("shoes", "Shoes", PICTURES),
            group("shoesColor", "", CLOTH),
            group("bag", "Bag", PICTURES),
        ],
    ),
];

fn shows(key: &str, farmer: &Farmer) -> bool {
    let top = CHOICES.picked(farmer, "top");
    match key {
        "secondColor" => top.second.is_some(),
        "bottom" | "bottomColor" => !top.whole,
        _ => true,
    }
}

#[derive(Resource)]
pub(crate) struct Making {
    farmer: Farmer,
    past: Vec<Farmer>,
    tab: usize,
    turn: f32,
    dragged: bool,
    /// How far down the choices are.
    down: f32,
    /// Kept, so that no picture is read twice.
    _art: Vec<Handle<Image>>,
}

#[derive(Clone)]
enum Press {
    Tab(usize),
    Pick(&'static str, String),
    Undo,
    Random,
}

impl Making {
    fn press(&mut self, press: &Press) {
        let next = match press {
            Press::Tab(tab) => {
                self.tab = *tab;
                self.down = 0.;
                return;
            }
            Press::Undo => {
                let Some(last) = self.past.pop() else { return };
                self.farmer = last;
                farmer::change(&self.farmer);
                return;
            }
            Press::Pick(key, value) => {
                let mut next = self.farmer.clone();
                next.insert((*key).into(), value.clone());
                next
            }
            Press::Random => farmer::anyone(),
        };
        if next != self.farmer {
            self.past.push(std::mem::replace(&mut self.farmer, next));
            farmer::change(&self.farmer);
        }
    }

    /// Does what a button with this name does, for the tour: a tab, or a choice such as `hair locs`.
    pub(crate) fn told(&mut self, what: &str) -> bool {
        let press = match what {
            "undo" => Press::Undo,
            "random" => Press::Random,
            "done" => return true,
            _ => {
                if let Some(tab) = TABS.iter().position(|(name, ..)| *name == what) {
                    Press::Tab(tab)
                } else {
                    let Some((key, value)) = what.split_once(' ') else {
                        return false;
                    };
                    let groups = TABS.iter().flat_map(|(_, _, groups)| *groups);
                    let Some(group) = groups.into_iter().find(|group| group.key == key) else {
                        return false;
                    };
                    Press::Pick(group.key, value.into())
                }
            }
        };
        self.press(&press);
        true
    }
}

pub(super) fn enter(mut cmd: Commands, assets: Res<AssetServer>) {
    let farmer = farmer::current();
    // Without anything from the store, to see the farmer who is being made.
    farmer::show(&farmer, true);
    let art = CHOICES.options.iter().flat_map(|(kind, list)| {
        list.iter()
            .filter(|choice| !choice.parts.is_empty())
            .map(|choice| assets.load(picture(kind, &choice.id)))
    });
    cmd.insert_resource(Making {
        past: vec![],
        tab: 0,
        turn: 18.,
        dragged: false,
        down: 0.,
        _art: art.collect(),
        farmer,
    });
}

pub(super) fn leave(mut cmd: Commands) {
    farmer::show(&farmer::current(), false);
    cmd.remove_resource::<Making>();
}

fn picture(kind: &str, id: &str) -> String {
    format!("farm/people/creator/{kind}-{id}.webp")
}

/// Turns the farmer, and says where there is room for them.
pub(super) fn stand(
    making: Option<ResMut<Making>>,
    mut stand: ResMut<Stand>,
    windows: Query<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    boards: Query<&RelativeCursorPosition, With<Board>>,
) {
    let (Some(mut making), Ok(window)) = (making, windows.single()) else {
        return;
    };
    let size = window.size();
    if size.min_element() <= 0. {
        return;
    }
    // The pointer alone must not have the page drawn again.
    let own = making.bypass_change_detection();
    if mouse.just_pressed(MouseButton::Left) {
        own.dragged =
            window.cursor_position().is_some() && !boards.iter().any(|board| board.cursor_over);
    } else if !mouse.pressed(MouseButton::Left) {
        own.dragged = false;
    }
    if own.dragged {
        own.turn += motion.delta.x * 0.55;
    }
    for (key, by) in [(KeyCode::ArrowRight, 15.), (KeyCode::ArrowLeft, -15.)] {
        if keys.just_pressed(key) {
            own.turn += by;
        }
    }
    let wide = 1. - WIDE.min(size.x / 2.) / size.x;
    stand.set_if_neq(Stand {
        middle: Vec2::new(wide / 2., 0.49),
        size: Vec2::new(wide, 0.92),
        turn: own.turn,
        close: TABS[own.tab].1,
    });
}

#[derive(Component)]
pub(super) struct Board;

#[derive(Component)]
pub(super) struct Choosing;

pub(super) fn scroll(
    making: Option<ResMut<Making>>,
    wheel: Res<AccumulatedMouseScroll>,
    mut panes: Query<(&ComputedNode, &mut ScrollPosition), With<Choosing>>,
) {
    let Some(mut making) = making else { return };
    let step = match wheel.unit {
        MouseScrollUnit::Line => 56.,
        MouseScrollUnit::Pixel => 1.,
    };
    let own = making.bypass_change_detection();
    for (node, mut at) in &mut panes {
        let most = (node.content_size.y - node.size.y) * node.inverse_scale_factor;
        // A new page has no size yet.
        if node.size.y > 0. {
            own.down = (own.down - wheel.delta.y * step).clamp(0., most.max(0.));
        }
        if at.y != own.down {
            at.y = own.down;
        }
    }
}

fn says(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

fn on_press(cmd: &mut Commands, id: Entity, press: Press) {
    cmd.entity(id)
        .observe(move |click: On<PointerClick>, mut making: ResMut<Making>| {
            if click.button == PointerButton::Primary {
                making.press(&press);
            }
        });
}

pub(super) fn draw(
    mut cmd: Commands,
    making: Option<Res<Making>>,
    assets: Res<AssetServer>,
    boards: Query<Entity, With<Board>>,
    eyes: Query<Entity, With<Eye>>,
) {
    let (Some(making), Ok(eye)) = (making, eyes.single()) else {
        return;
    };
    if !making.is_changed() && !boards.is_empty() {
        return;
    }
    for board in &boards {
        cmd.entity(board).despawn();
    }
    let board = Node {
        position_type: PositionType::Absolute,
        right: px(0.),
        width: px(WIDE),
        max_width: percent(50.),
        height: percent(100.),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let board = cmd
        .spawn((
            Board,
            DespawnOnExit(Session::Character),
            UiTargetCamera(eye),
            RelativeCursorPosition::default(),
            BackgroundColor(BOARD),
            board,
        ))
        .id();

    let tabs = Node {
        height: px(65.),
        flex_shrink: 0.,
        padding: UiRect::new(px(18.), px(18.), px(14.), px(0.)),
        border: UiRect::bottom(px(1.)),
        ..default()
    };
    let tabs = cmd
        .spawn((ChildOf(board), tabs, BorderColor::all(LINE)))
        .id();
    for (i, (name, ..)) in TABS.iter().enumerate() {
        let on = i == making.tab;
        let node = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::bottom(px(3.)),
            ..default()
        };
        let edge = BorderColor::all(if on { GOLD } else { Color::NONE });
        let id = cmd.spawn((ChildOf(tabs), node, edge)).id();
        cmd.spawn((ChildOf(id), says(name, 18., if on { PALE } else { TAN })));
        on_press(&mut cmd, id, Press::Tab(i));
    }

    let pane = Node {
        flex_grow: 1.,
        flex_basis: px(0.),
        min_height: px(0.),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::scroll_y(),
        padding: UiRect::axes(px(24.), px(20.)),
        ..default()
    };
    let at = ScrollPosition(Vec2::new(0., making.down));
    let pane = cmd.spawn((ChildOf(board), Choosing, pane, at)).id();
    let groups: Vec<_> = TABS[making.tab]
        .2
        .iter()
        .filter(|group| shows(group.key, &making.farmer))
        .collect();
    for (i, group) in groups.iter().enumerate() {
        if !group.name.is_empty() {
            let gap = Node {
                margin: UiRect::bottom(px(9.)),
                flex_shrink: 0.,
                ..default()
            };
            cmd.spawn((ChildOf(pane), says(group.name, 17., PALE), gap));
        }
        let joined = groups.get(i + 1).is_some_and(|next| next.name.is_empty());
        let node = Node {
            flex_wrap: FlexWrap::Wrap,
            flex_shrink: 0.,
            margin: UiRect::bottom(px(if joined { 8. } else { 24. })),
            ..default()
        };
        let line = cmd.spawn((ChildOf(pane), node)).id();
        choices(&mut cmd, &assets, line, group, &making.farmer[group.key]);
    }

    let foot = Node {
        flex_shrink: 0.,
        align_items: AlignItems::Center,
        column_gap: px(4.),
        padding: UiRect::new(px(20.), px(20.), px(14.), px(18.)),
        border: UiRect::top(px(1.)),
        ..default()
    };
    let foot = cmd
        .spawn((ChildOf(board), foot, BorderColor::all(LINE)))
        .id();
    for (name, press, open) in [
        ("Undo", Press::Undo, !making.past.is_empty()),
        ("Random", Press::Random, true),
    ] {
        let node = Node {
            min_height: px(48.),
            padding: UiRect::horizontal(px(12.)),
            align_items: AlignItems::Center,
            ..default()
        };
        let id = cmd.spawn((ChildOf(foot), node)).id();
        let color = PALE.with_alpha(if open { 1. } else { 0.45 });
        cmd.spawn((ChildOf(id), says(name, 17., color)));
        on_press(&mut cmd, id, press);
    }
    let gap = Node {
        flex_grow: 1.,
        ..default()
    };
    cmd.spawn((ChildOf(foot), gap));
    let go = startup::walnut(&mut cmd, &assets, foot, "Start farming", 236.);
    cmd.entity(go)
        .observe(|click: On<PointerClick>, mut curtain: ResMut<Curtain>| {
            if click.button == PointerButton::Primary {
                curtain.press();
            }
        });
}

fn choices(cmd: &mut Commands, assets: &AssetServer, line: Entity, group: &Group, now: &str) {
    let key = group.key;
    let colors = |cmd: &mut Commands, code: &str, side: f32| {
        let on = code == now;
        let node = Node {
            width: px(side),
            height: px(side),
            margin: UiRect::all(px(if side > 40. { 7. } else { 6. })),
            border: UiRect::all(px(1.)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let edge = BorderColor::all(Color::srgba(0.97, 0.93, 0.82, 0.4));
        let ring = Outline::new(px(3.), px(3.), if on { GOLD } else { Color::NONE });
        let id = cmd
            .spawn((ChildOf(line), node, BackgroundColor(hex(code)), edge, ring))
            .id();
        on_press(cmd, id, Press::Pick(key, code.into()));
    };
    let words = |cmd: &mut Commands, id: &str, name: &str, art: Option<String>| {
        let on = id == now;
        let node = Node {
            width: px(77.),
            height: px(if matches!((group.kind)(), Kind::Words) {
                48.
            } else {
                77.
            }),
            margin: UiRect::new(px(0.), px(6.5), px(0.), px(8.)),
            border: UiRect::all(px(3.)),
            border_radius: BorderRadius::all(px(9.)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        };
        let back = if on {
            Color::srgb(1., 0.953, 0.847)
        } else {
            Color::srgb(0.918, 0.851, 0.714)
        };
        let edge = BorderColor::all(if on { GOLD } else { Color::NONE });
        let tile = cmd
            .spawn((ChildOf(line), node, BackgroundColor(back), edge))
            .id();
        if let Some(art) = art {
            let node = Node {
                width: px(71.),
                height: px(71.),
                ..default()
            };
            cmd.spawn((ChildOf(tile), node, ImageNode::new(assets.load(art))));
        } else {
            cmd.spawn((ChildOf(tile), says(name, 15., INK)));
        }
        on_press(cmd, tile, Press::Pick(key, id.into()));
    };
    match (group.kind)() {
        Kind::Skins => {
            for skin in &CHOICES.skins {
                colors(cmd, &skin["skin"], 42.);
            }
            // Two rows, from light to dark.
            cmd.entity(line)
                .entry::<Node>()
                .and_modify(|mut node| node.max_width = px(282.));
        }
        Kind::Colors(list) => {
            for (_, code) in list {
                colors(cmd, code, 32.);
            }
        }
        Kind::Words => {
            for build in &CHOICES.builds {
                words(cmd, &build.id, &build.name, None);
            }
        }
        Kind::Pictures => {
            for choice in &CHOICES.options[key] {
                let art = (!choice.parts.is_empty()).then(|| picture(key, &choice.id));
                words(cmd, &choice.id, &choice.name, art);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_hold_every_choice_there_is() {
        let farmer = farmer::current();
        let held: Vec<_> = TABS
            .iter()
            .flat_map(|(_, _, groups)| groups.iter().map(|group| group.key))
            .collect();
        assert_eq!(held.len(), farmer.len());
        assert!(farmer.keys().all(|key| held.contains(&key.as_str())));
    }

    #[test]
    fn a_change_can_be_undone() {
        let mut making = Making {
            farmer: farmer::current(),
            past: vec![],
            tab: 0,
            turn: 0.,
            dragged: false,
            down: 0.,
            _art: vec![],
        };
        let first = making.farmer.clone();
        assert!(making.told("hair locs"));
        assert_eq!(making.farmer["hair"], "locs");
        assert!(making.told("undo"));
        assert_eq!(making.farmer, first);
        farmer::show(&first, false);
    }
}
