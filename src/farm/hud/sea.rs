//! The boat's wheel, the reel, the reef's finds and the catch card: the browser's sea HUD in its
//! own art, from the same `Dial`, `Reel` and `Card` that the page is given.
use super::*;
use crate::farm::{
    catch::{Card, Reel},
    horizontal,
    sailing::{Dial, Order},
};
use std::f32::consts::{PI, TAU};

/// How far the camera sees above the farmer's feet to the fish held up.
const OVER_CATCH: f32 = 2.8 * crate::character::SIZE;
/// How long the card takes to come up, and when its key shows.
const POP: f32 = 0.45;
const KEY: f32 = 1.6;
/// Full turn of the wheel under the pointer for full rudder.
const LOCK: f32 = PI / 3.;

const CREAM: Color = Color::srgb(1., 0.941, 0.8);
const BRASS: Color = Color::srgb(0.788, 0.604, 0.322);
const DEEP: Color = Color::srgb(0.063, 0.122, 0.2);
const FOUND: Color = Color::srgb(0.651, 1., 0.855);
const TIERS: [(&str, Color); 5] = [
    ("common", Color::srgb(0.478, 0.392, 0.267)),
    ("uncommon", Color::srgb(0.247, 0.42, 0.165)),
    ("rare", Color::srgb(0.114, 0.361, 0.525)),
    ("epic", Color::srgb(0.427, 0.231, 0.471)),
    ("legendary", Color::srgb(0.541, 0.353, 0.)),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hand {
    Wheel,
    Pilot,
    Slower,
    Faster,
    Stop,
}

impl Hand {
    pub(super) fn order(self) -> Option<Command> {
        Some(Command::Helm(match self {
            Self::Wheel => return None,
            Self::Pilot => Order::Pilot,
            Self::Slower => Order::Shift(-1),
            Self::Faster => Order::Shift(1),
            Self::Stop => Order::Stop,
        }))
    }
}

pub(super) fn named(name: &str) -> Option<Hit> {
    Some(Hit::Helm(match name {
        "Sail home" => Hand::Pilot,
        "Slower" => Hand::Slower,
        "Faster" => Hand::Faster,
        "Anchor" => Hand::Stop,
        _ => return None,
    }))
}

/// The angle round the wheel's middle that the pointer holds it at.
pub(super) fn bearing(cursor: Vec2) -> f32 {
    cursor.y.atan2(cursor.x)
}

/// Rudder for a wheel dragged from one angle to another, port positive.
pub(super) fn rudder(from: f32, to: f32) -> f32 {
    let turned = (to - from + PI).rem_euclid(TAU) - PI;
    (-turned / LOCK).clamp(-1., 1.)
}

pub(super) fn portrait(name: &str) -> String {
    format!("farm/icons/catch/{name}.webp")
}

/// How far up the card with what can be done here sits, clear of what is drawn at the foot.
pub(super) fn lift(farm: &Farm) -> f32 {
    if farm.cast.is_some() {
        186.
    } else if farm.is_sailing() && !farm.is_diving() {
        206.
    } else {
        94.
    }
}

/// What stands at the foot of the screen. It is only built again when this changes.
#[derive(Clone, PartialEq)]
enum Foot {
    None,
    Helm {
        gear: i8,
        sail: bool,
        anchored: bool,
        pilot: bool,
    },
    Reel {
        kind: &'static str,
        act: &'static str,
        taut: bool,
        pulling: bool,
        word: &'static str,
    },
    Reef([(String, bool); 3]),
}

#[derive(Clone, PartialEq)]
pub(super) struct Look {
    size: Vec2,
    scale: usize,
    foot: Foot,
    afloat: bool,
    /// When the fish on the card was landed.
    card: Option<f32>,
}

#[derive(Component)]
pub(super) struct Sea;

/// What moves between one look and the next.
#[derive(Component)]
pub(super) enum Live {
    Where,
    Way,
    Wheel,
    Home,
    /// The whole reel, which shakes and swells with the fish.
    Reel,
    Fill,
    Progress,
    Spool,
    Float,
    Splash,
    Card,
    Rays,
    Key,
}

fn hue(kind: &str, taut: bool, pulling: bool) -> Color {
    if kind == "bite" || taut && !pulling {
        Color::srgb(1., 0.827, 0.353)
    } else if pulling {
        Color::srgb(1., 0.416, 0.259)
    } else if kind == "cast" {
        Color::srgb(0.949, 0.757, 0.306)
    } else {
        Color::srgb(0.447, 0.882, 0.808)
    }
}

/// A band round a dial from lower left to lower right: colours, each up to an angle in degrees.
fn band(parts: &[(Color, f32)]) -> BackgroundGradient {
    let mut stops = Vec::new();
    let mut from = 0.;
    for &(color, to) in parts {
        stops.push(AngularColorStop::new(color, f32::to_radians(from)));
        stops.push(AngularColorStop::new(color, f32::to_radians(to)));
        from = to;
    }
    let clear = parts[parts.len() - 1].0.with_alpha(0.);
    stops.push(AngularColorStop::new(clear, f32::to_radians(from)));
    stops.push(AngularColorStop::new(clear, TAU));
    let start = f32::to_radians(210.);
    BackgroundGradient(vec![Gradient::Conic(
        ConicGradient::new(UiPosition::CENTER, stops).with_start(start),
    )])
}

fn porthole() -> BackgroundGradient {
    BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(
        UiPosition::anchor(Vec2::new(-0.15, -0.2)),
        RadialGradientShape::FarthestCorner,
        vec![
            ColorStop::auto(Color::srgb_u8(0x24, 0x57, 0x5a)),
            ColorStop::auto(Color::srgb_u8(0x0f, 0x2c, 0x33)),
        ],
    ))])
}

/// A circle about the middle of a square `side` wide.
fn disc(side: f32, across: f32) -> Node {
    let edge = (side - across) / 2.;
    Node {
        border_radius: BorderRadius::MAX,
        ..rect(edge, edge, across, across)
    }
}

fn piece(assets: &AssetServer, x: f32, y: f32) -> ImageNode {
    let at = Vec2::new(x, y) * 418.;
    ImageNode {
        image: assets.load("farm/ui/coast/pieces.webp"),
        rect: Some(Rect::from_corners(at, at + Vec2::splat(418.))),
        ..default()
    }
}

fn art(assets: &AssetServer, name: &str) -> ImageNode {
    ImageNode::new(assets.load(format!("farm/ui/coast/{name}")))
}

/// The painted ribbons are drawn at their own proportions, 510 by 76.
fn ribbon(
    cmd: &mut Commands,
    parent: Entity,
    assets: &AssetServer,
    (x, y, width): (f32, f32, f32),
    name: &str,
    text: &str,
    size: f32,
) {
    let height = width * 76. / 510.;
    let id = cmd
        .spawn((
            ChildOf(parent),
            rect(x, y, width, height),
            art(assets, &format!("{name}.webp")),
        ))
        .id();
    let up = (height - size * 1.2) / 2. - 1.;
    let node = rect(0., up, width, size * 1.2);
    let id = label(cmd, id, node, text, size, CREAM);
    cmd.entity(id).insert(shade());
}

fn shade() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(1.),
        color: Color::srgba(0.1, 0.05, 0.02, 0.9),
    }
}

/// The lettering has only plain characters.
fn plain(text: &str) -> String {
    let text = text.trim_end_matches(" ✓").replace('…', "...");
    panel::plain(&text)
}

fn helm(cmd: &mut Commands, root: Entity, room: Vec2, assets: &AssetServer, foot: &Foot) {
    let &Foot::Helm {
        gear,
        sail,
        anchored,
        pilot,
    } = foot
    else {
        return;
    };
    const SIDE: f32 = 128.;
    let middle = room.x / 2.;
    let top = room.y - 14. - 44. - 8. - SIDE;
    let wheel = button(
        cmd,
        root,
        rect(middle - SIDE / 2., top, SIDE, SIDE),
        Hit::Helm(Hand::Wheel),
    );
    cmd.spawn((
        ChildOf(wheel),
        rect(0., 0., SIDE, SIDE),
        UiTransform::default(),
        piece(assets, 0., 0.),
        Live::Wheel,
    ));
    let home = button(
        cmd,
        root,
        rect(middle - 22., top + SIDE / 2. - 22., 44., 44.),
        Hit::Helm(Hand::Pilot),
    );
    let mut arrow = art(assets, "home.png");
    arrow.color = if pilot {
        Color::srgb(0.561, 0.941, 0.812)
    } else {
        Color::srgb(0.957, 0.769, 0.412)
    };
    cmd.entity(home)
        .insert((UiTransform::default(), Live::Home));
    cmd.spawn((ChildOf(home), rect(15., 14., 14., 16.), arrow));
    let row = room.y - 14. - 44.;
    for (hand, x, y) in [
        (Hand::Slower, middle - 31. - 44., row),
        (Hand::Faster, middle + 31., row),
        (Hand::Stop, middle + SIDE / 2. + 20., top + SIDE * 0.3),
    ] {
        let mut node = rect(x, y, 44., 44.);
        node.border = UiRect::all(px(2.));
        node.border_radius = BorderRadius::MAX;
        let id = button(cmd, root, node, Hit::Helm(hand));
        let lit = hand == Hand::Stop && anchored;
        cmd.entity(id).insert(BorderColor::all(if lit {
            Color::srgb(0.749, 0.961, 0.875)
        } else {
            BRASS
        }));
        if lit {
            cmd.entity(id)
                .insert(BackgroundColor(Color::srgb(0.184, 0.561, 0.49)));
        } else {
            cmd.entity(id).insert(porthole());
        }
        let ink = Color::srgb(1., 0.902, 0.69);
        if hand == Hand::Stop {
            let mut anchor = art(assets, "anchor.png");
            anchor.color = ink;
            cmd.spawn((ChildOf(id), rect(8., 8., 24., 24.), anchor));
        } else {
            // Drawn rather than lettered, to sit in the very middle.
            cmd.spawn((ChildOf(id), rect(13., 18.5, 14., 3.), BackgroundColor(ink)));
            if hand == Hand::Faster {
                cmd.spawn((ChildOf(id), rect(18.5, 13., 3., 14.), BackgroundColor(ink)));
            }
        }
    }
    for i in 0..3 {
        let height = 8. + 4. * i as f32;
        let mut node = rect(
            middle - 25. + 18. * i as f32,
            row + 32. - height,
            14.,
            height,
        );
        node.border = UiRect::all(px(1.));
        node.border_radius = BorderRadius::all(px(3.));
        let color = if gear > i {
            Color::srgb(0.941, 0.659, 0.235)
        } else if gear < 0 && i == 0 {
            Color::srgb(0.435, 0.722, 0.847)
        } else {
            Color::srgba(0.059, 0.173, 0.2, 0.8)
        };
        // Without a sail there is only rowing.
        let solid = if sail || i == 0 { 1. } else { 0.25 };
        cmd.spawn((
            ChildOf(root),
            node,
            BorderColor::all(BRASS.with_alpha(solid)),
            BackgroundColor(color.with_alpha(color.alpha() * solid)),
        ));
    }
}

fn reel(cmd: &mut Commands, root: Entity, room: Vec2, assets: &AssetServer, foot: &Foot) {
    let &Foot::Reel {
        kind,
        act,
        pulling,
        word,
        ..
    } = foot
    else {
        return;
    };
    const SIDE: f32 = 156.;
    // A click goes through to the farm, which hooks and reels wherever the pointer is.
    let dial = cmd
        .spawn((
            ChildOf(root),
            rect((room.x - SIDE) / 2., room.y - SIDE - 22., SIDE, SIDE),
            UiTransform::default(),
            Live::Reel,
        ))
        .id();
    let round = |cmd: &mut Commands, across: f32| {
        cmd.spawn((ChildOf(dial), disc(SIDE, SIDE * across))).id()
    };
    cmd.spawn((
        ChildOf(dial),
        rect(0., 0., SIDE, SIDE),
        art(assets, "spool.webp"),
    ));
    let back = round(cmd, 0.75);
    cmd.entity(back).insert(BackgroundColor(DEEP));
    // Where the line wants to be: gold brings the fish in, red breaks it.
    let zones = round(cmd, 0.74);
    let edge = Color::srgb_u8(0xff, 0xf3, 0xc6);
    cmd.entity(zones).insert(if kind == "reel" {
        band(&[
            (Color::srgb_u8(0x26, 0x51, 0x5a), 149.),
            (edge, 151.),
            (Color::srgb_u8(0x93, 0x62, 0x1d), 254.),
            (edge, 256.),
            (Color::srgb_u8(0xa4, 0x38, 0x28), 300.),
        ])
    } else {
        band(&[(Color::srgb_u8(0x0a, 0x26, 0x2c), 300.)])
    });
    let fill = round(cmd, 0.74);
    cmd.entity(fill)
        .insert((BackgroundGradient::default(), Live::Fill));
    let middle = round(cmd, 0.548);
    cmd.entity(middle).insert(BackgroundColor(DEEP));
    if kind == "reel" {
        let progress = round(cmd, 0.52);
        cmd.entity(progress)
            .insert((BackgroundGradient::default(), Live::Progress));
        let middle = round(cmd, 0.447);
        cmd.entity(middle).insert(BackgroundColor(DEEP));
        let spool = round(cmd, 0.43);
        let mut image = art(assets, "spool.webp");
        image.rect = Some(Rect::from_center_size(Vec2::splat(254.), Vec2::splat(379.)));
        cmd.entity(spool)
            .insert((image, UiTransform::default(), Live::Spool));
    } else {
        let float = round(cmd, 0.45);
        cmd.entity(float)
            .insert((piece(assets, 2., 1.), UiTransform::default(), Live::Float));
    }
    // Water bursting up where the float went under, or where the fish leaps.
    if kind == "bite" || act == "leap" {
        let splash = round(cmd, 1.24);
        let mut image = art(assets, "motion.webp");
        image.rect = Some(Rect::new(0., 630.5, 623.5, 1261.));
        cmd.entity(splash)
            .insert((image, UiTransform::default(), Live::Splash));
    }
    let name = if pulling || kind == "bite" {
        "legendary"
    } else {
        "common"
    };
    let wide = SIDE * 0.96;
    let at = ((SIDE - wide) / 2., SIDE - 19., wide);
    ribbon(cmd, dial, assets, at, name, &plain(word), 15.);
}

fn reef(cmd: &mut Commands, root: Entity, room: Vec2, assets: &AssetServer, foot: &Foot) {
    let Foot::Reef(finds) = foot else { return };
    for (i, (text, found)) in finds.iter().enumerate() {
        const WIDE: f32 = 120.;
        let x = room.x / 2. + (i as f32 - 1.5) * WIDE;
        let mut node = rect(x + (WIDE - 50.) / 2., room.y - 84., 50., 50.);
        node.border = UiRect::all(px(2.));
        node.border_radius = BorderRadius::MAX;
        let ink = if *found { FOUND } else { CREAM };
        let ring = cmd
            .spawn((
                ChildOf(root),
                node,
                porthole(),
                BorderColor::all(if *found { FOUND } else { BRASS }),
            ))
            .id();
        cmd.spawn((
            ChildOf(ring),
            rect(0., 0., 46., 46.),
            piece(assets, i as f32, 2.),
        ));
        let node = rect(x, room.y - 31., WIDE, 18.);
        let id = label(cmd, root, node, plain(text), 14., ink);
        cmd.entity(id).insert(shade());
    }
}

/// Clear of the clock and the wallet on one side and the small map on the other.
fn pill(cmd: &mut Commands, root: Entity, room: Vec2) {
    let mut row = rect(560., 22., room.x - 560. - 250., 60.);
    row.justify_content = JustifyContent::Center;
    row.align_items = AlignItems::FlexStart;
    let row = cmd.spawn((ChildOf(root), row)).id();
    let pill = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(px(18.), px(5.)),
        border: UiRect::all(px(1.)),
        border_radius: BorderRadius::all(px(22.)),
        ..default()
    };
    let pill = cmd
        .spawn((
            ChildOf(row),
            pill,
            BorderColor::all(Color::srgb(0.835, 0.639, 0.361)),
            BackgroundGradient(vec![Gradient::Linear(LinearGradient::to_bottom(vec![
                ColorStop::auto(Color::srgb_u8(0x21, 0x4e, 0x50)),
                ColorStop::auto(Color::srgb_u8(0x10, 0x2f, 0x36)),
            ]))]),
        ))
        .id();
    let gold = Color::srgb(1., 0.855, 0.525);
    let id = label(cmd, pill, default(), "", 15., gold);
    cmd.entity(id).insert(Live::Where);
    let id = label(cmd, pill, default(), "", 13., CREAM);
    cmd.entity(id).insert(Live::Way);
}

fn catch(cmd: &mut Commands, root: Entity, assets: &AssetServer, card: &Card) {
    const WIDE: f32 = 300.;
    // The frame's own proportions, 528 by 504, stood taller as the page has it.
    const TALL: f32 = 330.;
    let (badge, tier) = TIERS[usize::from(card.rank).min(4)];
    let page = cmd
        .spawn((
            ChildOf(root),
            rect(0., 0., WIDE, TALL),
            ImageNode {
                image_mode: NodeImageMode::Stretch,
                ..art(assets, "reward.webp")
            },
            UiTransform::from_scale(Vec2::ZERO),
            Live::Card,
        ))
        .id();
    let mut rays = art(assets, "rays.png");
    rays.color = tier.with_alpha(0.38);
    cmd.spawn((
        ChildOf(page),
        rect((WIDE - 200.) / 2., -8., 200., 200.),
        rays,
        UiTransform::default(),
        Live::Rays,
    ));
    let at = (55., 0., 190.);
    ribbon(cmd, page, assets, at, badge, card.rarity, 16.);
    let picture = Node {
        justify_content: JustifyContent::Center,
        ..rect(34., 36., WIDE - 68., 112.)
    };
    let picture = cmd.spawn((ChildOf(page), picture)).id();
    cmd.spawn((
        ChildOf(picture),
        Node {
            height: percent(100.),
            ..default()
        },
        ImageNode::new(assets.load(portrait(card.portrait))),
    ));
    let line = |cmd: &mut Commands, y: f32, text: &str, size: f32, color: Color| {
        let node = rect(20., y, WIDE - 40., size * 1.25);
        label(cmd, page, node, plain(text), size, color)
    };
    line(cmd, 152., card.name, 22., INK);
    line(cmd, 262., &card.tally, 13., INK);
    for i in 0..5 {
        let mut node = rect(WIDE / 2. - 33. + 14. * i as f32, 187., 8., 8.);
        node.border = UiRect::all(px(1.));
        let color = if i <= card.rank { tier } else { Color::NONE };
        cmd.spawn((
            ChildOf(page),
            node,
            BorderColor::all(tier),
            BackgroundColor(color),
            UiTransform::from_rotation(Rot2::degrees(45.)),
        ));
    }
    let rule = Color::srgba(0.569, 0.384, 0.243, 0.4);
    for y in [204., 232.] {
        cmd.spawn((
            ChildOf(page),
            rect(36., y, WIDE - 72., 1.),
            BackgroundColor(rule),
        ));
    }
    label(
        cmd,
        page,
        rect(44., 208., 100., 20.),
        &card.weight,
        15.,
        INK,
    );
    let coins = rect(150., 208., 60., 20.);
    let id = label(cmd, page, coins, card.coins.to_string(), 15., INK);
    cmd.entity(id).insert(TextLayout::justify(Justify::Right));
    cmd.spawn((
        ChildOf(page),
        rect(215., 208., 16., 20.),
        ImageNode::new(assets.load("farm/ui/theme/coin.webp")),
    ));
    if !card.note.is_empty() {
        let mut stamp = rect(WIDE / 2. - 56., 237., 112., 22.);
        stamp.border = UiRect::all(px(2.));
        stamp.border_radius = BorderRadius::all(px(5.));
        let stamp = cmd
            .spawn((
                ChildOf(page),
                stamp,
                BorderColor::all(RED),
                UiTransform::from_rotation(Rot2::degrees(-4.)),
            ))
            .id();
        label(cmd, stamp, rect(0., 0., 108., 18.), card.note, 13., RED);
    }
    let mut key = rect(WIDE / 2. - 12., TALL - 31., 24., 22.);
    key.border = UiRect::new(px(1.), px(1.), px(1.), px(3.));
    key.border_radius = BorderRadius::all(px(4.));
    let key = cmd
        .spawn((
            ChildOf(page),
            key,
            BorderColor::all(INK),
            BackgroundColor(PAPER),
            Visibility::Hidden,
            Live::Key,
        ))
        .id();
    label(cmd, key, rect(0., 0., 22., 18.), "F", 13., INK);
}

/// Whether there is room for it: nothing is open over the farm.
fn clear(hud: &Hud, farm: &Farm) -> bool {
    hud.view == View::Yard
        && !hud.counter.open()
        && !hud.panel.takes_the_belt()
        && !farm.bench
        && !farm.is_indoors()
        && farm.boat_preview.is_none()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw(
    mut cmd: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    hud: Res<Hud>,
    time: Res<Time>,
    prefs: Res<Settings>,
    players: Query<(&Player, &Transform)>,
    cameras: Query<(Entity, &Camera, &GlobalTransform), With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    roots: Query<Entity, With<Sea>>,
    mut parts: Query<(
        &Live,
        &mut Node,
        Option<&mut UiTransform>,
        Option<&mut BackgroundGradient>,
        Option<&mut Text>,
        Option<&mut ImageNode>,
        &mut Visibility,
    )>,
    mut last: Local<Option<Look>>,
    mut turned: Local<f32>,
    mut hooked: Local<Option<Handle<Image>>>,
) {
    let (Ok((player, at)), Ok((camera, view, eye)), Ok(window)) =
        (players.single(), cameras.single(), windows.single())
    else {
        return;
    };
    let size = window.resolution.size();
    if size.min_element() <= 0.0 {
        return;
    }
    let now = time.elapsed_secs();
    // Fetched while the fish is still on the line, so the card never opens without its picture.
    if let Some(tackle) = farm.tackle(now).filter(|tackle| tackle.tension.is_some())
        && hooked.is_none()
    {
        let fish = &super::super::species::SPECIES[tackle.species];
        *hooked = Some(assets.load(portrait(fish.portrait)));
    } else if farm.cast.is_none() && farm.catch_card(now).is_none() {
        *hooked = None;
    }
    let clear = clear(&hud, &farm);
    let line = farm.reel(now).filter(|_| clear);
    let card = farm.catch_card(now).filter(|_| clear);
    let afloat = clear && (farm.is_sailing() || farm.is_diving());
    let dial = player.helm.dial(at, at.rotation);
    let foot = if let Some(reel) = line {
        let Reel {
            kind,
            act,
            taut,
            pulling,
            word,
            ..
        } = reel;
        Foot::Reel {
            kind,
            act,
            taut,
            pulling,
            word,
        }
    } else if !afloat {
        Foot::None
    } else if farm.is_diving() {
        Foot::Reef(scenery::reef(&farm, horizontal(at.translation)))
    } else {
        let Dial {
            gear,
            anchored,
            pilot,
            ..
        } = dial;
        Foot::Helm {
            gear,
            sail: farm.under_sail(),
            anchored,
            pilot,
        }
    };
    let look = Look {
        size,
        scale: prefs.scale,
        foot,
        afloat,
        card: card.as_ref().map(|card| card.at),
    };
    let (scale, room) = canvas(size, &prefs);
    let here = roots.is_empty();
    if last.as_ref() != Some(&look) || here && look.any() {
        for root in &roots {
            cmd.entity(root).despawn();
        }
        if look.any() {
            let root = spread(&mut cmd, camera, size, scale, room);
            cmd.entity(root).insert(Sea);
            helm(&mut cmd, root, room, &assets, &look.foot);
            reel(&mut cmd, root, room, &assets, &look.foot);
            reef(&mut cmd, root, room, &assets, &look.foot);
            if afloat {
                pill(&mut cmd, root, room);
            }
            if let Some(card) = &card {
                catch(&mut cmd, root, &assets, card);
            }
        }
        *last = Some(look);
        // What moves is set from the next frame on.
        return;
    }

    let calm = crate::desktop_settings::calm();
    let wave = |period: f32| if calm { 0. } else { (now * TAU / period).sin() };
    let voyage = afloat
        .then(|| scenery::voyage(&farm, player.helm, at))
        .flatten();
    if let Some(reel) = line.filter(|_| !calm) {
        // A running fish strips line off backwards.
        let speed = match (reel.holding, reel.act) {
            (true, _) if reel.taut => 1. / 0.28,
            (true, _) => 1. / 0.45,
            (false, "run" | "leap") => -4.,
            _ => 0.,
        };
        *turned = (*turned + speed * time.delta_secs()).fract();
    }
    for (live, mut node, moved, gradient, text, image, mut visibility) in &mut parts {
        let mut place = UiTransform::default();
        match live {
            Live::Where | Live::Way => {
                let (Some((spot, way)), Some(mut text)) = (&voyage, text) else {
                    continue;
                };
                let next = match live {
                    Live::Where => plain(spot),
                    _ => plain(way),
                };
                if text.0 != next {
                    text.0 = next;
                }
                continue;
            }
            Live::Fill | Live::Progress => {
                let (Some(reel), Some(mut gradient)) = (line, gradient) else {
                    continue;
                };
                gradient.set_if_neq(if matches!(live, Live::Fill) {
                    band(&[(hue(reel.kind, reel.taut, reel.pulling), reel.fill * 300.)])
                } else {
                    band(&[
                        (Color::srgb(0.749, 0.961, 0.875), reel.progress * 300.),
                        (Color::srgba(1., 1., 1., 0.12), 300.),
                    ])
                });
                continue;
            }
            Live::Key => {
                visibility.set_if_neq(
                    if farm.showing_catch_for(now).is_some_and(|age| age > KEY) {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    },
                );
                continue;
            }
            Live::Wheel => place.rotation = Rot2::degrees(dial.wheel),
            Live::Home => {
                let way = dial.home.to_radians();
                place.rotation = Rot2::radians(way);
                place.translation = Val2::px(way.sin() * 80., -way.cos() * 80.);
            }
            Live::Reel => {
                let Some(reel) = line else { continue };
                match (reel.kind, reel.act) {
                    ("bite", _) => place.scale = Vec2::splat(1.05 + 0.05 * wave(0.56)),
                    (_, "leap") => place.scale = Vec2::splat(1.05 + 0.05 * wave(0.4)),
                    (_, "tell") => place.translation = Val2::px(2. * wave(0.12), 0.),
                    _ if reel.pulling && reel.holding => {
                        place.translation = Val2::px(2. * wave(0.16), 0.);
                    }
                    _ => {}
                }
            }
            Live::Spool => place.rotation = Rot2::turn_fraction(*turned),
            Live::Float => {
                let down = match line.map(|reel| reel.kind) {
                    Some("wait") => 3. + 3. * wave(2.6),
                    Some("bite") => 6.,
                    _ => 0.,
                };
                place.translation = Val2::px(0., down);
            }
            Live::Splash => {
                let share = if calm { 0.4 } else { (now / 0.55).fract() };
                place.scale = Vec2::splat(0.5 + 0.65 * share);
                if let Some(mut image) = image {
                    image.color = Color::WHITE.with_alpha(1. - share);
                }
            }
            Live::Rays => {
                if !calm {
                    place.rotation = Rot2::turn_fraction((now / 14.).fract());
                }
            }
            Live::Card => {
                let age = farm.showing_catch_for(now).unwrap_or_default();
                let back = (age / POP).min(1.) - 1.;
                if !calm {
                    place.scale =
                        Vec2::splat((1. + 2.7 * back.powi(3) + 1.7 * back.powi(2)).max(0.));
                }
                // Its foot is over the fish held up, but it never leaves the screen.
                let head = at.translation + Vec3::Y * OVER_CATCH;
                let head = view
                    .world_to_ndc(eye, head)
                    .map_or(Vec2::splat(0.5), |ndc| {
                        Vec2::new(ndc.x + 1., 1. - ndc.y) / 2.
                    });
                let left = (head.x * room.x - 150.).clamp(8., room.x - 308.);
                let top = (head.y * room.y - 330.).clamp(8., room.y - 338.);
                let (left, top) = (px(left.round()), px(top.round()));
                if (node.left, node.top) != (left, top) {
                    (node.left, node.top) = (left, top);
                }
            }
        }
        if let Some(mut moved) = moved {
            moved.set_if_neq(place);
        }
    }
}

impl Look {
    fn any(&self) -> bool {
        self.foot != Foot::None || self.afloat || self.card.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_the_wheel_steers_the_same_way_across_the_seam() {
        assert_eq!(rudder(0., 0.), 0.);
        // Clockwise is to starboard, which is negative.
        assert!(rudder(0., 0.3) < 0.);
        assert!((rudder(PI - 0.1, -PI + 0.1) - rudder(0., 0.2)).abs() < 1e-3);
        assert_eq!(rudder(0., -PI / 2.), 1.);
    }

    #[test]
    fn every_picture_of_the_sea_hud_exists() {
        let file = |name: &str| {
            let path = format!("{}/assets/farm/{name}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&path).is_file(), "{path}");
        };
        for (tier, _) in TIERS {
            file(&format!("ui/coast/{tier}.webp"));
        }
        for name in [
            "pieces.webp",
            "spool.webp",
            "motion.webp",
            "reward.webp",
            "rays.png",
            "home.png",
            "anchor.png",
        ] {
            file(&format!("ui/coast/{name}"));
        }
        for species in &crate::farm::species::SPECIES {
            file(&format!("icons/catch/{}.webp", species.portrait));
        }
    }
}
