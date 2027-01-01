//! What is heard and felt: the corner log, the farmer's own words over their head, the cards
//! for a find or a dish, and being high.
use super::{
    banter::{Banter, Cue},
    *,
};
use crate::farm::{
    cooking::Method,
    dining,
    high::{self, Perk},
    home::Room,
    lamps, reward,
    wild::VARIETIES,
};

/// How many lines the log shows, how long each stays, and how it goes.
const SHOWN: usize = 6;
const LINGER: f32 = 14.;
const FADE: f32 = 1.4;
/// The same words within this long are counted and not said again.
const AGAIN: f32 = 6.;
const BUBBLE: f32 = 5.6;
const CARD: f32 = 6.;
const DISH: f32 = 4.;
const CREAM: Color = Color::srgb(0.91, 0.862, 0.753);
const WARM: Color = Color::srgb(1., 0.91, 0.741);
/// From common to legendary.
const RARITY: [Color; 5] = [
    INK,
    Color::srgb(0.247, 0.42, 0.165),
    Color::srgb(0.114, 0.361, 0.525),
    Color::srgb(0.427, 0.231, 0.471),
    Color::srgb(0.541, 0.353, 0.),
];

#[derive(Clone, PartialEq, Debug)]
struct Line {
    text: String,
    count: u32,
    /// The farmer's own words, and not what happened.
    own: bool,
    at: f32,
}

#[derive(Default)]
pub(super) struct Heard {
    banter: Option<Banter>,
    lines: Vec<Line>,
    bubble: Option<(String, f32)>,
    message: &'static str,
    high: f32,
    hour: &'static str,
    inside: bool,
    caught: Option<f32>,
    /// When something was last pressed, and when it was last looked whether nothing is.
    touched: f32,
    passed: f32,
    look: Option<Look>,
}

impl Heard {
    fn note(&mut self, text: &str, now: f32) {
        if let Some(last) = self.lines.last_mut()
            && last.text == text
            && now - last.at < AGAIN
        {
            last.count += 1;
            last.at = now;
            return;
        }
        self.add(text, false, now);
    }

    fn add(&mut self, text: &str, own: bool, now: f32) {
        if self.lines.len() == SHOWN {
            self.lines.remove(0);
        }
        self.lines.push(Line {
            text: text.into(),
            count: 1,
            own,
            at: now,
        });
    }

    fn say(&mut self, text: String, now: f32) {
        self.add(&text, true, now);
        self.bubble = Some((text, now));
    }

    fn cue(&mut self, cue: Cue, now: f32) {
        let banter = self
            .banter
            .get_or_insert_with(|| Banter::new((now * 1000.) as u32 ^ 0x9e37));
        if let Some(line) = banter.hears(now, cue) {
            self.say(line, now);
        }
    }

    /// Everything since the last frame.
    fn listen(&mut self, farm: &Farm, hour: &'static str, touched: bool, now: f32) {
        self.lines.retain(|line| now - line.at < LINGER + FADE);
        if self
            .bubble
            .as_ref()
            .is_some_and(|(_, at)| now - at > BUBBLE)
        {
            self.bubble = None;
        }
        if farm.message != self.message {
            self.message = farm.message;
            if !farm.message.is_empty() {
                self.note(farm.message, now);
                self.cue(Cue::Said(farm.message), now);
            }
        }
        for text in reward::said() {
            self.note(&text, now);
            if text == "Planted" || text == "Watered" {
                self.cue(Cue::Said(&text), now);
            }
        }
        let caught = farm.catch_card(now).map(|card| card.at);
        if caught != self.caught {
            self.caught = caught;
            if caught.is_some() {
                self.cue(Cue::Caught, now);
            }
        }
        let high = farm.high.level();
        if high > 0. && self.high == 0. {
            self.cue(Cue::High, now);
        }
        self.high = high;
        let inside = farm.is_indoors() && farm.indoors.room == Room::Farmhouse;
        let turned = hour != self.hour;
        if turned {
            self.hour = hour;
            self.cue(Cue::Hour(hour), now);
        }
        if inside
            && (turned || !self.inside)
            && lamps::count(&farm.home) <= 2
            && matches!(hour, "evening" | "night" | "midnight")
        {
            self.cue(Cue::Dim, now);
        }
        self.inside = inside;
        if touched {
            self.touched = now;
        }
        if now - self.passed > 9. {
            self.passed = now;
            self.cue(Cue::Passing(high, now - self.touched), now);
        }
        if let Some(line) = self.banter.as_mut().and_then(|banter| banter.sings(now)) {
            self.say(line, now);
        }
    }
}

/// A card for a moment: a strain found wild, or what came off the fire.
#[derive(Clone, PartialEq, Debug)]
struct Card {
    art: String,
    cell: Option<Rect>,
    title: String,
    lines: Vec<(String, Color)>,
    prized: bool,
}

fn found(farm: &Farm, now: f32) -> Option<Card> {
    let found = farm.discovery.filter(|found| now - found.at < CARD)?;
    let variety = &VARIETIES[found.variety];
    let (row, column) = scenery::buds(variety.crop as usize);
    let rank = variety.rarity as usize;
    let mut lines = vec![
        (variety.rarity.name().into(), RARITY[rank.min(4)]),
        (
            format!("+{} {} and a seed", variety.plants, variety.crop.name()),
            INK,
        ),
    ];
    if found.first {
        lines.push((format!("New strain / {} coins", variety.bonus), RED));
    }
    Some(Card {
        art: format!("farm/items/kush-rarity/r{row:02}-c{column:02}.png"),
        cell: None,
        title: panel::plain(variety.name),
        lines,
        prized: rank == 4,
    })
}

fn dish(farm: &Farm, now: f32) -> Option<Card> {
    let meal = farm.meal.filter(|meal| now - meal.at < DISH)?;
    let name = dining::dish_name(meal.method, meal.species);
    let how = ["Charred or thin", "Tasty", "Perfect"][usize::from(meal.quality.min(2))];
    let column = if meal.method == Method::Grill { 2. } else { 3. };
    let corner = Vec2::new(column, 2.) * 313.5;
    Some(Card {
        art: "farm/ui/kitchen-lab.webp".into(),
        cell: Some(Rect::from_corners(corner, corner + Vec2::splat(313.5))),
        title: panel::plain(&name),
        lines: vec![(format!("{how} / {} coins", meal.coins), INK)],
        prized: false,
    })
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Look {
    size: Vec2,
    scale: usize,
    lines: Vec<(String, bool, f32)>,
    bubble: Option<(String, f32)>,
    found: Option<Card>,
    dish: Option<Card>,
    perks: Option<[bool; 3]>,
    problem: &'static str,
}

#[derive(Component)]
pub(super) struct Voice;

/// What moves while it goes on saying the same.
#[derive(Component)]
pub(super) enum Live {
    Bubble,
    Line(f32),
    Meter,
}

/// The light and the edges of the view, under every word.
#[derive(Component, Default)]
pub(super) struct Air(Option<(Vec2, Vec2, f32, f32)>);

fn paper(assets: &AssetServer) -> ImageNode {
    ImageNode {
        image: assets.load("farm/ui/paper/page.webp"),
        visual_box: VisualBox::BorderBox,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(90.),
            max_corner_scale: 0.3,
            ..default()
        }),
        ..default()
    }
}

impl Card {
    fn draw(&self, cmd: &mut Commands, root: Entity, middle: f32, top: f32, assets: &AssetServer) {
        let longest = self
            .lines
            .iter()
            .map(|(line, _)| line.len() as f32 * 8.4)
            .fold(self.title.len() as f32 * 11., f32::max);
        let wide = (longest + 150.).clamp(280., 420.);
        let mut node = rect(middle - wide / 2., top, wide, 116.);
        if self.prized {
            node.border = UiRect::all(px(3.));
            node.border_radius = BorderRadius::all(px(8.));
        }
        let page = cmd
            .spawn((
                ChildOf(root),
                node,
                paper(assets),
                BorderColor::all(Color::srgb(0.722, 0.525, 0.043)),
            ))
            .id();
        let mut image = ImageNode::new(assets.load(self.art.clone()));
        image.rect = self.cell;
        cmd.spawn((ChildOf(page), rect(18., 15., 84., 84.), image));
        let tall = 28. + self.lines.len() as f32 * 21.;
        let mut y = (114. - tall) / 2.;
        let mut write = |text: &str, size: f32, color: Color| {
            let id = label(
                cmd,
                page,
                rect(114., y, wide - 126., size * 1.35),
                text,
                size,
                color,
            );
            cmd.entity(id).insert(TextLayout::justify(Justify::Left));
            y += if size > 18. { 28. } else { 21. };
        };
        write(&self.title, 20., RED);
        for (line, color) in &self.lines {
            write(line, 15., *color);
        }
    }
}

impl Look {
    fn draw(&self, cmd: &mut Commands, root: Entity, room: Vec2, assets: &AssetServer) {
        let list = Node {
            position_type: PositionType::Absolute,
            left: px(16.),
            bottom: px(112.),
            width: px(430.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexStart,
            row_gap: px(3.),
            ..default()
        };
        let list = cmd.spawn((ChildOf(root), list)).id();
        for (text, own, at) in &self.lines {
            let row = Node {
                max_width: percent(100),
                padding: UiRect::new(px(10.), px(11.), px(4.), px(5.)),
                border: UiRect::left(px(3.)),
                border_radius: BorderRadius::all(px(4.)),
                ..default()
            };
            let edge = if *own {
                Color::srgb(0.561, 0.69, 0.478)
            } else {
                Color::srgb(0.541, 0.416, 0.227)
            };
            let back = BackgroundColor(Color::srgba(0.165, 0.106, 0.059, 0.72));
            let row = (ChildOf(list), row, back, BorderColor::all(edge));
            let row = cmd.spawn((row, Live::Line(*at))).id();
            cmd.spawn((
                ChildOf(row),
                Text::new(panel::plain(text)),
                TextFont::from_font_size(15.),
                TextColor(if *own { PAPER } else { CREAM }),
                Live::Line(*at),
            ));
        }
        if let Some((text, _)) = &self.bubble {
            let over = Node {
                position_type: PositionType::Absolute,
                width: px(360.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(5.),
                ..default()
            };
            let over = (ChildOf(root), over, Live::Bubble, Visibility::Hidden);
            let over = cmd.spawn(over).id();
            let shadow = |x: f32, y: f32| TextShadow {
                offset: Vec2::new(x, y),
                color: Color::srgba(0.086, 0.047, 0.024, 0.92),
            };
            cmd.spawn((
                ChildOf(over),
                Text::new(panel::plain(text)),
                TextFont::from_font_size(18.),
                TextColor(WARM),
                TextLayout::justify(Justify::Center),
                shadow(1.5, 2.),
            ));
            let mut caret = Node {
                width: px(8.),
                height: px(8.),
                ..default()
            };
            caret.border = UiRect::new(px(0.), px(2.), px(0.), px(2.));
            cmd.spawn((
                ChildOf(over),
                caret,
                BorderColor::all(Color::srgb(1., 0.816, 0.49)),
                UiTransform::from_rotation(Rot2::degrees(45.)),
            ));
        }
        if let Some(perks) = self.perks {
            let image = |name: &str| ImageNode::new(assets.load(format!("farm/ui/{name}.webp")));
            let mut track = rect(266., 117., 150., 14.);
            track.border = UiRect::all(px(2.));
            track.border_radius = BorderRadius::all(px(8.));
            track.overflow = Overflow::clip();
            let track = cmd
                .spawn((
                    ChildOf(root),
                    track,
                    BackgroundColor(PAPER),
                    BorderColor::all(Color::srgb(0.753, 0.541, 0.259)),
                ))
                .id();
            let fill = Node {
                height: percent(100),
                ..default()
            };
            cmd.spawn((
                ChildOf(track),
                fill,
                BackgroundColor(Color::srgb(0.435, 0.541, 0.227)),
                Live::Meter,
            ));
            cmd.spawn((
                ChildOf(root),
                rect(237., 109., 30., 30.),
                image("leisure/smoke"),
            ));
            let mut x = 424.;
            for perk in Perk::ALL.into_iter().filter(|perk| perks[*perk as usize]) {
                let name = format!("journal/{}", perk.key());
                cmd.spawn((ChildOf(root), rect(x, 110., 28., 28.), image(&name)));
                x += 32.;
            }
        }
        let middle = room.x / 2.;
        let mut top = 134.;
        if !self.problem.is_empty() {
            let wide = 60. + self.problem.len() as f32 * 8.6;
            let strip = rect(middle - wide / 2., top, wide, 52.);
            let strip = cmd.spawn((ChildOf(root), strip, paper(assets))).id();
            let node = rect(0., 16., wide, 24.);
            label(cmd, strip, node, self.problem, 15., RED);
            top += 62.;
        }
        if let Some(card) = &self.found {
            card.draw(cmd, root, middle, top, assets);
        }
        if let Some(card) = &self.dish {
            card.draw(cmd, root, middle, room.y - 250., assets);
        }
    }
}

/// The view pales past what the farmer sees clearly, and turns warm with the edges breathing
/// as the meter fills.
fn air(size: Vec2, haze: Option<(Vec2, Vec2)>, high: f32, breath: f32, low: bool) -> Vec<Gradient> {
    let radial = |at: Vec2, reach: Vec2, stops: [(Color, f32); 2]| {
        Gradient::Radial(RadialGradient::new(
            UiPosition::TOP_LEFT.at(px(at.x), px(at.y)),
            RadialGradientShape::Ellipse(px(reach.x), px(reach.y)),
            stops
                .map(|(color, at)| ColorStop::new(color, percent(at)))
                .into(),
        ))
    };
    let mut all = vec![];
    if let Some((at, reach)) = haze {
        let pale = Color::srgb(0.886, 0.871, 0.808);
        // Full only pales what lies far off.
        let (from, to, most) = if low {
            (1.25, 2.1, 0.13)
        } else {
            (1.7, 3., 0.09)
        };
        let stops = [
            (pale.with_alpha(0.), from / to * 100.),
            (pale.with_alpha(most), 100.),
        ];
        all.push(radial(at, reach * to, stops));
    }
    if high > 0. {
        let middle = size * Vec2::new(0.5, 0.55);
        let corner = size * 0.72;
        let near = Color::srgba(1., 0.72, 0.32, 0.13 * high);
        let far = Color::srgba(0.9, 0.46, 0.16, 0.2 * high);
        all.push(radial(middle, corner, [(near, 0.), (far, 100.)]));
        let edge = Color::srgb(0.25, 0.11, 0.27);
        let stops = [
            (edge.with_alpha(0.), 45.),
            (edge.with_alpha(0.5 * high * breath), 100.),
        ];
        all.push(radial(middle, corner, stops));
    }
    all
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw(
    mut cmd: Commands,
    assets: Res<AssetServer>,
    (farm, hud, prefs, day): (Res<Farm>, Res<Hud>, Res<Settings>, Res<Daylight>),
    time: Res<Time>,
    (keys, mouse): (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    camera: Query<Entity, With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    roots: Query<Entity, With<Voice>>,
    mut airs: Query<(&mut Air, &mut BackgroundGradient)>,
    mut parts: Query<(
        &Live,
        &mut Node,
        &mut Visibility,
        Option<&mut TextColor>,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
    )>,
    mut heard: Local<Heard>,
) {
    let (Ok(camera), Ok(window)) = (camera.single(), windows.single()) else {
        return;
    };
    let size = window.resolution.size();
    if size.min_element() <= 0. {
        return;
    }
    let now = time.elapsed_secs();
    let touched = keys.get_pressed().next().is_some() || mouse.get_pressed().next().is_some();
    heard.listen(&farm, day.phase(), touched, now);

    let book = matches!(hud.view, View::Bag | View::Badges | View::Journal(_));
    let clear = !hud.counter.open()
        && !hud.panel.takes_the_belt()
        && !farm.bench
        && farm.boat_preview.is_none();
    let yard = clear && hud.view == View::Yard;
    let level = farm.high.level();
    let look = Look {
        size,
        scale: prefs.scale,
        lines: if yard || clear && book {
            let text = |line: &Line| match line.count {
                1 => line.text.clone(),
                count => format!("{} x{count}", line.text),
            };
            let all = heard.lines.iter();
            all.map(|line| (text(line), line.own, line.at)).collect()
        } else {
            vec![]
        },
        bubble: heard.bubble.clone().filter(|_| yard),
        found: found(&farm, now).filter(|_| yard),
        dish: dish(&farm, now).filter(|_| hud.view == View::Yard),
        perks: (yard && level > 0.).then(|| Perk::ALL.map(|perk| farm.high.has(perk))),
        problem: if yard { farm.save_problem } else { "" },
    };
    let (scale, room) = canvas(size, &prefs);
    if heard.look.as_ref() != Some(&look) || roots.is_empty() {
        for root in &roots {
            cmd.entity(root).despawn();
        }
        let root = spread(&mut cmd, camera, size, scale, room);
        cmd.entity(root).insert(Voice);
        look.draw(&mut cmd, root, room, &assets);
        heard.look = Some(look);
    }

    for (live, mut node, mut seen, text, back, edge) in &mut parts {
        match live {
            Live::Meter => {
                let width = percent((level * 100.).ceil());
                if node.width != width {
                    node.width = width;
                }
            }
            Live::Line(at) => {
                let share = (1. - (now - at - LINGER) / FADE).clamp(0., 1.);
                if share == 1. {
                    continue;
                }
                if let Some(mut text) = text {
                    text.0.set_alpha(share);
                }
                if let Some(mut back) = back {
                    back.0.set_alpha(0.72 * share);
                }
                if let Some(mut edge) = edge {
                    *edge = BorderColor::all(edge.left.with_alpha(share));
                }
            }
            Live::Bubble => {
                let at = reward::over() / 100. * room;
                let x = (at.x - 180.).clamp(8., (room.x - 368.).max(8.));
                let foot = (room.y - at.y).clamp(110., (room.y - 190.).max(110.));
                let (left, bottom) = (px(x.round()), px(foot.round()));
                if (node.left, node.bottom) != (left, bottom) {
                    (node.left, node.bottom) = (left, bottom);
                }
                if *seen != Visibility::Inherited {
                    *seen = Visibility::Inherited;
                }
            }
        }
    }

    let Ok((mut air_now, mut gradient)) = airs.single_mut() else {
        cmd.spawn((
            DespawnOnExit(Session::Yard),
            UiTargetCamera(camera),
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Air::default(),
            BackgroundGradient(vec![]),
        ));
        return;
    };
    let haze = high::haze().filter(|_| prefs.soft).map(|(at, radius)| {
        let reach = radius / 100. * size.y;
        (at / 100. * size, Vec2::new(reach * 1.25, reach))
    });
    let breath = if crate::farm::calm() {
        0.6
    } else {
        // There and back in eight seconds.
        0.65 - 0.35 * (now * std::f32::consts::PI / 4.).cos()
    };
    let (at, reach) = haze.unwrap_or_default();
    let next = (
        at.round(),
        reach.round(),
        level,
        if level > 0. { breath } else { 0. },
    );
    if air_now.0 != Some(next) {
        air_now.0 = Some(next);
        gradient.0 = air(size, haze, level, breath, prefs.low);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_words_are_counted_and_the_oldest_line_goes_first() {
        let mut heard = Heard::default();
        heard.note("Watered", 0.);
        heard.note("Watered", 2.);
        assert_eq!((heard.lines.len(), heard.lines[0].count), (1, 2));
        heard.note("Watered", 20.);
        assert_eq!(heard.lines.len(), 2);
        for i in 0..SHOWN {
            heard.note(&format!("line {i}"), 21.);
        }
        assert_eq!(heard.lines.len(), SHOWN);
        assert_eq!(heard.lines[0].text, "line 0");
    }

    #[test]
    fn a_find_and_a_dish_each_show_a_card_for_a_while() {
        use crate::farm::{cooking::Meal, wild::Discovery};
        let farm = Farm {
            discovery: Some(Discovery {
                variety: 1,
                first: true,
                at: 10.,
            }),
            meal: Some(Meal {
                method: Method::Soup,
                species: 0,
                quality: 2,
                coins: 14,
                at: 10.,
            }),
            ..default()
        };
        assert_eq!(found(&farm, 11.).unwrap().lines.len(), 3);
        assert!(found(&farm, 10. + CARD).is_none());
        assert_eq!(dish(&farm, 11.).unwrap().lines[0].0, "Perfect / 14 coins");
        assert!(dish(&farm, 10. + DISH).is_none());
    }

    #[test]
    fn a_sober_farmer_sees_no_glow() {
        let size = Vec2::new(1280., 720.);
        assert!(air(size, None, 0., 1., false).is_empty());
        assert_eq!(
            air(size, Some((size / 2., size / 4.)), 0.5, 1., true).len(),
            3
        );
    }
}
