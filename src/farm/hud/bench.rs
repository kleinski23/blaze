//! The breeding table, close up. The pictures and the places in them are the ones the page
//! uses, from `scripts/render-breeding-table.py`; the rules are the farm's.
use std::{collections::HashMap, sync::LazyLock};

use serde::Deserialize;

use super::*;
use crate::farm::{
    lab::{Action, Extra, Outcome, rarity},
    species::Rarity,
};

const TRAY: Color = Color::srgba(0.23, 0.14, 0.09, 0.95);
const TRIM: Color = Color::srgb(0.54, 0.38, 0.22);
const GREEN: Color = Color::srgb(0.18, 0.44, 0.29);
const SPENT: Color = Color::srgb(0.34, 0.28, 0.23);
/// Room the tray takes from the picture.
const TRAY_HEIGHT: f32 = 132.;
/// How large a strain's plant is under the bell and on the shelf, against one in a pot.
const UNCOVERED: f32 = 0.95;
const ON_SHELF: f32 = 0.26;

type Area = [f32; 4];
/// Where a piece stands, across and down, and how wide a metre is there.
type Spot = [f32; 3];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Places {
    size: [f32; 2],
    safe: Area,
    pots: [Spot; 2],
    pot_at: [Area; 2],
    stand: Spot,
    stand_at: Area,
    shelf: Vec<Spot>,
    brush: Spot,
    boxes: [Area; 5],
    full: Area,
    dishes: [Area; 2],
    held: Area,
}

static PLACES: LazyLock<Places> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/farm/breeding/wide.json"))
        .expect("the table's places are valid")
});
/// Each piece's width in metres, shape, and where its foot is across and down.
static PIECES: LazyLock<HashMap<String, [f32; 4]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/farm/breeding/pieces.json"))
        .expect("the table's pieces are valid")
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Open,
    Waiting,
    Ready,
    Shown,
}

/// What is on the table.
#[derive(Clone, PartialEq)]
pub(super) struct Bench {
    phase: Phase,
    pots: [Option<Crop>; 2],
    dishes: [Option<Extra>; 2],
    seeds: [u32; Crop::COUNT],
    extras: [u32; 5],
    bred: [bool; Crop::COUNT],
    chance: Option<u32>,
    /// How rare what the light tells of is.
    light: Option<Rarity>,
    shown: Option<Outcome>,
    said: &'static str,
}

/// A piece on its way to where it belongs, or off the table.
#[derive(Component)]
pub(super) struct Stir {
    wait: f32,
    secs: f32,
    age: f32,
    /// Pixels up, size and how solid, before and after.
    from: [f32; 3],
    to: [f32; 3],
    /// From the middle of the picture down to its foot, which stays put.
    foot: f32,
}

/// Shown while the spot it belongs to is pointed at.
#[derive(Component)]
pub(super) struct Tip(Entity);

fn tone(rarity: Option<Rarity>) -> Color {
    match rarity {
        Some(Rarity::Rare) => Color::srgb(0.55, 0.77, 0.94),
        Some(Rarity::Epic) => Color::srgb(0.84, 0.61, 0.94),
        Some(Rarity::Legendary) => Color::srgb(1., 0.79, 0.29),
        _ => PAPER,
    }
}

fn picture(crop: Crop) -> &'static str {
    crop.strain().id.trim_start_matches("base:")
}

/// What a scripted test run calls each thing on the table.
pub(super) fn named(name: &str) -> Option<Action> {
    let (what, which) = name.split_once(' ').unwrap_or((name, ""));
    let which = which.parse();
    Some(match what {
        "breed" => Action::Breed,
        "leave" => Action::Close,
        "seed" => Action::Seed(which.ok()?),
        "mix" => Action::Mix(which.ok()?),
        "pot" => Action::Pot(which.ok()?),
        "dish" => Action::Dish(which.ok()?),
        _ => return None,
    })
}

/// The picture of the table, scaled to fill the window with the table above the tray.
struct Table {
    id: Entity,
    size: Vec2,
}

impl Table {
    fn area(&self, [left, top, right, bottom]: Area) -> Node {
        rect(
            left * self.size.x,
            top * self.size.y,
            (right - left) * self.size.x,
            (bottom - top) * self.size.y,
        )
    }

    /// Stands a piece with its foot at a spot, and says how far below its middle the foot is.
    fn piece(
        &self,
        cmd: &mut Commands,
        assets: &AssetServer,
        name: &str,
        [x, y, metre]: Spot,
        scale: f32,
    ) -> (Entity, f32) {
        let [across, shape, foot_x, foot_y] = PIECES[name];
        let width = across * metre * scale * self.size.x;
        let height = width / shape;
        let node = rect(
            x * self.size.x - foot_x * width,
            y * self.size.y - foot_y * height,
            width,
            height,
        );
        let image = ImageNode::new(assets.load(format!("farm/breeding/{name}.webp")));
        let id = cmd
            .spawn((ChildOf(self.id), node, image, UiTransform::IDENTITY))
            .id();
        (id, (foot_y - 0.5) * height)
    }

    /// The part of a picture that belongs in `at`, when the whole of it covers `whole`.
    fn part(&self, cmd: &mut Commands, assets: &AssetServer, name: &str, at: Area, whole: Area) {
        let mut frame = self.area(at);
        frame.overflow = Overflow::clip();
        let frame = cmd.spawn((ChildOf(self.id), frame)).id();
        let mut node = self.area(whole);
        node.left = px((whole[0] - at[0]) * self.size.x);
        node.top = px((whole[1] - at[1]) * self.size.y);
        let image = ImageNode::new(assets.load(format!("farm/breeding/{name}.webp")));
        cmd.spawn((ChildOf(frame), node, image));
    }

    fn glow(&self, cmd: &mut Commands, rarity: Option<Rarity>, strength: f32, wide: f32) {
        let [x, _, metre] = PLACES.stand;
        let [_, top, _, bottom] = PLACES.stand_at;
        let (middle, tall) = ((top + bottom) / 2., (bottom - top) / 2. + 0.03);
        let area = [
            x - 0.28 * metre * wide,
            middle - tall * wide,
            x + 0.28 * metre * wide,
            middle + tall * wide,
        ];
        let color = match rarity {
            Some(Rarity::Rare) => Color::srgb(0.25, 0.62, 1.),
            Some(Rarity::Epic) => Color::srgb(0.71, 0.30, 1.),
            Some(Rarity::Legendary) => Color::srgb(1., 0.66, 0.12),
            _ => Color::srgb(1., 0.85, 0.54),
        };
        cmd.spawn((
            ChildOf(self.id),
            self.area(area),
            BackgroundGradient::from(RadialGradient::new(
                UiPosition::CENTER,
                RadialGradientShape::ClosestCorner,
                vec![
                    ColorStop::percent(color.with_alpha(strength), 10.),
                    ColorStop::percent(color.with_alpha(strength * 0.45), 60.),
                    ColorStop::percent(color.with_alpha(0.), 100.),
                ],
            )),
        ));
    }
}

fn pop(foot: f32, wait: f32) -> Stir {
    Stir {
        wait,
        secs: 0.35,
        age: 0.,
        from: [0., 0., 1.],
        to: [0., 1., 1.],
        foot,
    }
}

/// A number on a dark tag in the corner of a picture.
fn tag(cmd: &mut Commands, parent: Entity, right: f32, bottom: f32, text: String) {
    let node = Node {
        position_type: PositionType::Absolute,
        right: px(right),
        bottom: px(bottom),
        padding: UiRect::horizontal(px(4.)),
        border_radius: BorderRadius::all(px(6.)),
        ..default()
    };
    let id = cmd
        .spawn((ChildOf(parent), node, BackgroundColor(DARK)))
        .id();
    cmd.spawn((
        ChildOf(id),
        Text::new(text),
        TextFont::from_font_size(13.),
        TextColor(PAPER),
    ));
}

fn packet(crop: Crop) -> String {
    let (row, col) = crop.seed_art();
    item_path(&format!("k{row}{col}"))
}

impl Bench {
    pub(super) fn of(farm: &Farm) -> Option<Self> {
        let lab = farm.lab;
        let phase = if lab.ready(farm.day) {
            Phase::Ready
        } else if lab.brewing() {
            Phase::Waiting
        } else if lab.shown.is_some() {
            Phase::Shown
        } else {
            Phase::Open
        };
        let light = match phase {
            Phase::Open => lab.hint(),
            Phase::Waiting => None,
            Phase::Ready => lab
                .outcome()
                .filter(|outcome| outcome.rare)
                .and_then(|outcome| rarity(outcome.crop)),
            Phase::Shown => lab
                .shown
                .filter(|outcome| outcome.rare)
                .and_then(|outcome| rarity(outcome.crop)),
        };
        farm.bench.then(|| Self {
            phase,
            pots: lab.parents(),
            dishes: lab.dishes,
            seeds: farm.market.seeds,
            extras: Extra::ALL.map(|extra| farm.extra_stock(extra)),
            bred: Crop::ALL.map(|crop| lab.has_bred(crop)),
            chance: lab.chance(),
            light,
            shown: lab.shown,
            said: farm.message,
        })
    }

    /// Draws the table. What changed since `last` moves into place.
    pub(super) fn draw(
        &self,
        cmd: &mut Commands,
        root: Entity,
        room: Vec2,
        assets: &AssetServer,
        last: Option<&Self>,
    ) {
        let places = &*PLACES;
        let [wide, high] = places.size;
        let size = Vec2::new(wide, high) * (room.x / wide).max(room.y / high);
        let middle = (places.safe[1] + places.safe[3]) / 2. * size.y;
        let top = ((room.y - TRAY_HEIGHT) / 2. - middle)
            .max(room.y - size.y)
            .min(0.);
        let back = button(cmd, root, rect(0., 0., room.x, room.y), Hit::Panel);
        cmd.entity(back)
            .insert(BackgroundColor(Color::srgb(0.15, 0.21, 0.16)));
        let node = rect((room.x - size.x) / 2., top, size.x, size.y);
        let ground = ImageNode::new(assets.load("farm/breeding/wide.webp"));
        let id = cmd.spawn((ChildOf(back), node, ground)).id();
        let table = Table { id, size };
        let from = last.map(|last| last.phase);
        let uncovered = from == Some(Phase::Ready) && self.phase == Phase::Shown;

        for (spot, crop) in places.shelf.iter().zip(&Crop::ALL[Crop::SOLD..]) {
            if self.bred[*crop as usize] {
                let (id, foot) = table.piece(cmd, assets, picture(*crop), *spot, ON_SHELF);
                if last.is_some_and(|last| !last.bred[*crop as usize]) {
                    cmd.entity(id).insert(pop(foot, 1.5));
                }
            }
        }
        for (i, extra) in Extra::ALL.into_iter().enumerate() {
            if self.left(extra) > 0 {
                table.part(cmd, assets, "wide-boxes", places.boxes[i], places.full);
            }
        }
        for (at, extra) in places.dishes.iter().zip(self.dishes) {
            if let Some(extra) = extra {
                let name = ["kelp", "shell", "egg", "flowers", "glass"][extra as usize];
                table.part(cmd, assets, &format!("wide-{name}"), *at, places.held);
            }
        }
        if self.phase != Phase::Shown {
            for (i, crop) in self.pots.into_iter().enumerate() {
                let Some(crop) = crop else { continue };
                let (id, foot) = table.piece(cmd, assets, picture(crop), places.pots[i], 1.);
                if last.is_some_and(|last| last.pots[i] != Some(crop)) {
                    cmd.entity(id).insert(pop(foot, 0.));
                }
            }
        }
        table.piece(cmd, assets, "brush", places.brush, 1.);
        let covered = matches!(self.phase, Phase::Waiting | Phase::Ready);
        if self.light.is_some() && !covered {
            let (strength, wide) = if uncovered || self.phase == Phase::Shown {
                (0.5, 1.4)
            } else {
                (0.35, 1.)
            };
            table.glow(cmd, self.light, strength, wide);
        }
        if covered {
            table.piece(cmd, assets, "sprout", places.stand, 1.4);
        } else if let Some(shown) = self.shown {
            let (id, foot) = table.piece(cmd, assets, picture(shown.crop), places.stand, UNCOVERED);
            if uncovered {
                cmd.entity(id).insert(pop(foot, 0.75));
            }
        }
        // Lifted off: the cloth first, then the bell.
        let away = |foot, wait| Stir {
            wait,
            secs: 0.6,
            age: 0.,
            from: [0., 1., 1.],
            to: [size.y * 0.28, 1., 0.],
            foot,
        };
        if self.phase != Phase::Shown || uncovered {
            let (id, foot) = table.piece(cmd, assets, "bell", places.stand, 1.);
            if uncovered {
                cmd.entity(id).insert(away(foot, 0.4));
            }
        }
        if covered || uncovered {
            let (id, foot) = table.piece(cmd, assets, "cloth", places.stand, 1.);
            if uncovered {
                cmd.entity(id).insert(away(foot, 0.1));
            } else if from == Some(Phase::Open) {
                cmd.entity(id).insert(Stir {
                    wait: 0.2,
                    secs: 0.5,
                    age: 0.,
                    from: [size.y * 0.2, 1., 0.],
                    to: [0., 1., 1.],
                    foot,
                });
            }
        }
        if self.phase == Phase::Ready {
            table.glow(cmd, self.light, 0.6, 1.3);
        }
        self.spots(cmd, &table);
        self.tray(cmd, back, room, assets);
        if self.phase != Phase::Shown && !self.said.is_empty() {
            let mut line = rect(room.x / 2. - 200., 18., 400., 34.);
            line.padding = UiRect::top(px(6.));
            line.border_radius = BorderRadius::all(px(8.));
            let id = cmd
                .spawn((ChildOf(back), line, BackgroundColor(PAPER)))
                .id();
            label(cmd, id, rect(0., 7., 400., 22.), self.said, 16., INK);
        }
        let mut corner = rect(room.x - 62., 14., 48., 48.);
        corner.border_radius = BorderRadius::all(px(24.));
        let shut = button(cmd, back, corner, Hit::Bench(Action::Close));
        cmd.entity(shut).insert(BackgroundColor(TRAY));
        label(cmd, shut, rect(0., 12., 48., 26.), "x", 20., PAPER);
    }

    /// How many are in the box, less what is on a dish.
    fn left(&self, extra: Extra) -> u32 {
        self.extras[extra as usize].saturating_sub(u32::from(self.dishes.contains(&Some(extra))))
    }

    /// What can be pressed on the table itself.
    fn spots(&self, cmd: &mut Commands, table: &Table) {
        let places = &*PLACES;
        if self.phase == Phase::Ready {
            let bell = table.area(places.stand_at);
            button(cmd, table.id, bell, Hit::Bench(Action::Breed));
        }
        let open = matches!(self.phase, Phase::Open | Phase::Shown);
        for i in 0..2 {
            if open && self.pots[i].is_some() {
                let node = table.area(places.pot_at[i]);
                button(cmd, table.id, node, Hit::Bench(Action::Pot(i)));
            }
            if open && self.dishes[i].is_some() {
                let node = table.area(places.dishes[i]);
                button(cmd, table.id, node, Hit::Bench(Action::Dish(i)));
            }
        }
        for (i, extra) in Extra::ALL.into_iter().enumerate() {
            let node = table.area(places.boxes[i]);
            let hit = if open {
                Hit::Bench(Action::Mix(i))
            } else {
                Hit::Panel
            };
            let id = button(cmd, table.id, node, hit);
            tag(cmd, id, 4., 4., self.left(extra).to_string());
            let mut tip = rect(-20., -28., 0., 26.);
            tip.width = auto();
            tip.padding = UiRect::axes(px(8.), px(4.));
            tip.border_radius = BorderRadius::all(px(6.));
            let tip = cmd
                .spawn((
                    ChildOf(id),
                    tip,
                    BackgroundColor(PAPER),
                    Tip(id),
                    Visibility::Hidden,
                ))
                .id();
            cmd.spawn((
                ChildOf(tip),
                Text::new(format!("{} / {}", extra.name(), extra.does())),
                TextFont::from_font_size(14.),
                TextColor(INK),
                TextLayout::no_wrap(),
            ));
        }
    }

    fn tray(&self, cmd: &mut Commands, back: Entity, room: Vec2, assets: &AssetServer) {
        // The bred ones come first.
        let packets: Vec<_> = Crop::ALL[Crop::SOLD..]
            .iter()
            .chain(&Crop::ALL[..Crop::SOLD])
            .copied()
            .filter(|crop| self.phase == Phase::Open && self.seeds[*crop as usize] > 0)
            .collect();
        let each = ((room.x - 250.) / packets.len().max(1) as f32).min(82.);
        let width = match self.phase {
            Phase::Open => each * packets.len() as f32 + 196.,
            Phase::Shown => 560.,
            Phase::Waiting | Phase::Ready => 230.,
        };
        let mut node = rect((room.x - width) / 2., room.y - 126., width, 112.);
        node.border = UiRect::all(px(1.5));
        node.border_radius = BorderRadius::all(px(12.));
        let tray = cmd
            .spawn((
                ChildOf(back),
                node,
                BorderColor::all(TRIM),
                BackgroundColor(TRAY),
            ))
            .id();
        for (i, crop) in packets.into_iter().enumerate() {
            let index = crop as usize;
            let chosen = self.pots.contains(&Some(crop));
            let mut node = rect(8. + i as f32 * each, 8., each - 2., 93.);
            node.border = UiRect::all(px(2.));
            node.border_radius = BorderRadius::all(px(8.));
            let id = button(cmd, tray, node, Hit::Bench(Action::Seed(index)));
            if chosen {
                cmd.entity(id).insert((
                    BorderColor::all(Color::srgb(0.9, 0.76, 0.49)),
                    BackgroundColor(PAPER.with_alpha(0.15)),
                ));
            }
            let art = 50_f32.min(each - 6.);
            let picture = cmd
                .spawn((
                    ChildOf(id),
                    rect((each - 6. - art) / 2., 2., art, art),
                    ImageNode::new(assets.load(packet(crop))),
                ))
                .id();
            let left = self.seeds[index] - u32::from(chosen).min(self.seeds[index]);
            tag(cmd, picture, -4., -2., left.to_string());
            // Too many packets to name them all leaves the pictures.
            if each > 70. {
                let color = tone(rarity(crop));
                label(
                    cmd,
                    id,
                    rect(0., 55., each - 6., 32.),
                    crop.name(),
                    12.,
                    color,
                );
            }
        }
        if let Some(shown) = self.shown {
            result(cmd, tray, assets, shown);
        }
        let ready = match self.phase {
            Phase::Open => self.chance.is_some(),
            Phase::Waiting => false,
            Phase::Ready | Phase::Shown => true,
        };
        let wide = if covered(self.phase) { 200. } else { 168. };
        let mut node = rect(width - 15. - wide, 26., wide, 56.);
        node.border_radius = BorderRadius::all(px(9.));
        let act = button(
            cmd,
            tray,
            node,
            if ready {
                Hit::Bench(Action::Breed)
            } else {
                Hit::Panel
            },
        );
        cmd.entity(act)
            .insert(BackgroundColor(if ready { GREEN } else { SPENT }));
        let text = match (self.phase, self.chance) {
            (Phase::Open, Some(chance)) => format!("Breed  {chance}%"),
            (Phase::Open, None) => "Breed".into(),
            (Phase::Waiting, _) => "Ready tomorrow".into(),
            (Phase::Ready, _) => "Lift the bell".into(),
            (Phase::Shown, _) => "Breed again".into(),
        };
        let color = if self.phase == Phase::Open {
            tone(self.light)
        } else {
            PAPER
        };
        label(cmd, act, rect(0., 16., wide, 28.), text, 18., color);
    }
}

fn covered(phase: Phase) -> bool {
    matches!(phase, Phase::Waiting | Phase::Ready)
}

fn result(cmd: &mut Commands, tray: Entity, assets: &AssetServer, shown: Outcome) {
    let won: &[Crop] = if shown.rare {
        &[shown.crop]
    } else {
        &shown.parents
    };
    for (i, crop) in won.iter().enumerate() {
        let picture = cmd
            .spawn((
                ChildOf(tray),
                rect(14. + i as f32 * 74., 20., 68., 68.),
                ImageNode::new(assets.load(packet(*crop))),
            ))
            .id();
        tag(cmd, picture, 0., 0., format!("x{}", shown.seeds));
    }
    let left = 14. + won.len() as f32 * 74.;
    let name = if shown.rare || shown.stronger {
        shown.crop.name().to_string()
    } else {
        shown.parents.map(Crop::name).join(" and ")
    };
    let grade = rarity(shown.crop).filter(|_| shown.rare);
    let note = match grade {
        Some(rarity) if shown.first => format!("{} / New strain", rarity.name()),
        Some(rarity) => rarity.name().into(),
        None if shown.stronger => shown.line.describe().replace('·', "/"),
        None => "Seeds".into(),
    };
    let width = 366. - left;
    label(cmd, tray, rect(left, 18., width, 46.), name, 19., PAPER);
    label(
        cmd,
        tray,
        rect(left, 66., width, 36.),
        note,
        14.,
        tone(grade),
    );
}

pub(super) fn animate(
    time: Res<Time>,
    mut moving: Query<(&mut Stir, &mut UiTransform, &mut ImageNode)>,
    mut tips: Query<(&Tip, &mut Visibility)>,
    spots: Query<&RelativeCursorPosition>,
) {
    for (mut stir, mut place, mut image) in &mut moving {
        // The first moment is drawn as well, so nothing shows in place before it moves.
        let done = if crate::desktop_settings::calm() {
            1.
        } else {
            ((stir.age - stir.wait) / stir.secs).clamp(0., 1.)
        };
        if stir.age > stir.wait + stir.secs + 0.5 {
            continue;
        }
        // A long frame while the pictures load does not swallow the movement.
        stir.age += time.delta_secs().min(0.05);
        let eased = if stir.to[1] > stir.from[1] {
            // Overshoots a little as it pops up.
            let back = done - 1.;
            1. + 2.7 * back.powi(3) + 1.7 * back.powi(2)
        } else {
            done * done * (3. - 2. * done)
        };
        let [up, scale, solid] =
            std::array::from_fn(|i| stir.from[i] + (stir.to[i] - stir.from[i]) * eased);
        place.scale = Vec2::splat(scale.max(0.));
        place.translation = Val2::px(0., stir.foot * (1. - scale) - up);
        image.color = Color::WHITE.with_alpha(solid.clamp(0., 1.));
    }
    for (tip, mut shown) in &mut tips {
        let over = spots.get(tip.0).is_ok_and(|spot| spot.cursor_over);
        shown.set_if_neq(if over {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_on_the_table_exists() {
        let file = |name: &str| {
            let path = format!(
                "{}/assets/farm/breeding/{name}.webp",
                env!("CARGO_MANIFEST_DIR")
            );
            assert!(std::path::Path::new(&path).is_file(), "{path}");
        };
        for crop in Crop::ALL {
            assert!(PIECES.contains_key(picture(crop)));
            file(picture(crop));
        }
        for name in [
            "wide",
            "wide-boxes",
            "wide-kelp",
            "wide-shell",
            "wide-egg",
            "wide-flowers",
            "wide-glass",
        ] {
            file(name);
        }
        for name in ["sprout", "bell", "cloth", "brush"] {
            assert!(PIECES.contains_key(name));
            file(name);
        }
        assert_eq!(PLACES.shelf.len(), Crop::COUNT - Crop::SOLD);
    }

    #[test]
    fn the_table_shows_what_was_put_on_it() {
        let mut farm = Farm::default();
        assert!(Bench::of(&farm).is_none(), "nobody is at the table");
        farm.open_bench();
        farm.finds.glass = 1;
        for step in ["seed 0", "seed 1", "mix 4"] {
            farm.lab_action(named(step).unwrap());
        }
        let bench = Bench::of(&farm).unwrap();
        assert_eq!(bench.phase, Phase::Open);
        assert_eq!(bench.pots, [Some(Crop::Radish), Some(Crop::Bean)]);
        assert!(bench.chance.is_some());
        assert_eq!(bench.left(Extra::Glass), 0);
        farm.lab_action(named("breed").unwrap());
        assert_eq!(Bench::of(&farm).unwrap().phase, Phase::Waiting);
        farm.day += 1;
        assert_eq!(Bench::of(&farm).unwrap().phase, Phase::Ready);
        farm.lab_action(named("breed").unwrap());
        assert_eq!(Bench::of(&farm).unwrap().phase, Phase::Shown);
    }
}
