//! The farmer's own leaves of Field Notes: who they are, what they can do, what was asked of
//! them, and every fish they landed.
use super::{panel::plain, *};
use crate::farm::{
    angler::{self, Achievement, Group, RARITIES},
    skills::{Kind, TIERS},
    species::SPECIES,
    wild::VARIETIES,
};
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    ui::ScrollPosition,
};

const RULE: Color = Color::srgba(0.45, 0.25, 0.07, 0.28);
const FAINT: Color = Color::srgba(0.25, 0.14, 0.08, 0.62);
const SHOWS: [&str; 3] = ["All", "Caught", "Missing"];
/// Where the two pages start, and how wide each is.
const LEFT: f32 = 66.;
const RIGHT: f32 = 592.;
const WIDE: f32 = 448.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    Farmer,
    Skills,
    Quests,
    Fishing,
}

/// Which fish the library shows.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Shelf {
    pub(super) show: usize,
    pub(super) rarity: Option<usize>,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Gear {
    kind: Kind,
    art: String,
    change: String,
    price: String,
    open: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Fish {
    art: String,
    name: String,
    lines: [String; 2],
    caught: bool,
}

/// Everything a leaf says.
#[derive(Clone, PartialEq, Debug)]
pub(super) enum Notes {
    Farmer {
        day: String,
        coins: String,
        rows: Vec<(&'static str, String)>,
    },
    Skills {
        rows: [(&'static str, String, f32); 2],
        gear: Vec<Gear>,
    },
    Quests {
        day: String,
        next: String,
        orders: Vec<(bool, String, String)>,
        rank: String,
        trust: String,
        heard: Vec<String>,
        found: String,
        wild: Vec<(Option<String>, String)>,
    },
    Fishing {
        level: String,
        share: f32,
        stats: [(&'static str, String); 5],
        done: String,
        feats: Vec<(String, Vec<Feat>)>,
        shelf: Shelf,
        rarities: Vec<String>,
        library: Vec<(String, String, Vec<Fish>)>,
    },
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Feat {
    name: &'static str,
    goal: &'static str,
    have: u32,
    need: u32,
    done: bool,
}

fn share(have: u32, need: Option<u32>) -> f32 {
    need.map_or(1., |need| have as f32 / need.max(1) as f32)
        .clamp(0., 1.)
}

fn upper(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters).collect()
}

impl Notes {
    pub(super) fn of(page: Page, shelf: Shelf, farm: &Farm, stamina: u32) -> Self {
        match page {
            Page::Farmer => {
                let growing: u32 = farm
                    .plots
                    .iter()
                    .filter(|plot| plot.crop.is_some())
                    .map(|plot| u32::from(plot.count()))
                    .sum();
                Self::Farmer {
                    day: format!("Day {} / 1998", farm.day),
                    coins: thousands(farm.market.coins),
                    rows: vec![
                        ("Stamina", format!("{stamina}%")),
                        ("Plants growing", growing.to_string()),
                        ("Beds to water", farm.thirsty_beds().to_string()),
                        ("Largest patch", farm.largest_patch().to_string()),
                    ],
                }
            }
            Page::Skills => Self::Skills {
                rows: [
                    (
                        "Farming",
                        format!("Level {} / {}", farm.level(), farm.level_progress()),
                        share(farm.xp, farm.next_level_xp()),
                    ),
                    (
                        "Fishing",
                        format!(
                            "Level {} / {} of {} species",
                            farm.fishing_level(),
                            farm.species_caught(),
                            SPECIES.len()
                        ),
                        share(farm.landed_fish(), farm.next_fishing_level_at()),
                    ),
                ],
                gear: Kind::ALL
                    .into_iter()
                    .map(|kind| {
                        let tier = farm.gear.tier(kind);
                        let offer = farm.offer(kind);
                        // The sheet runs wood, copper, steel, iron along each tool's row.
                        let (row, first) = match kind {
                            Kind::Hoe => (3, 1),
                            Kind::Can => (3, 5),
                            Kind::Basket => (4, 5),
                            Kind::Rod => (6, 5),
                        };
                        debug_assert!(tier < TIERS.len());
                        Gear {
                            kind,
                            art: item_path(&format!("t{row}{}", first + tier)),
                            change: plain(&offer.change),
                            price: plain(&offer.price),
                            open: offer.open,
                        }
                    })
                    .collect(),
            },
            Page::Quests => {
                let orders = farm.order_lines();
                let trust = farm.trust_lines();
                let mut trust = trust.lines();
                Self::Quests {
                    day: format!("Day {}", farm.day),
                    next: farm.objective().into(),
                    orders: orders
                        .lines()
                        .filter_map(|line| {
                            let mut parts = line.split('|');
                            let ready = parts.next()? == "true";
                            let want = upper(&plain(parts.next()?));
                            let (who, place) = (parts.next()?, parts.next()?);
                            Some((ready, want, plain(&format!("{who}, {place}"))))
                        })
                        .collect(),
                    rank: trust.next().unwrap_or_default().into(),
                    trust: trust
                        .next()
                        .filter(|next| !next.is_empty())
                        .map_or(String::new(), |next| format!("Trust {next}")),
                    heard: trust.map(plain).collect(),
                    found: format!("{} of {} found", farm.wild.discovered(), VARIETIES.len()),
                    wild: VARIETIES
                        .iter()
                        .zip(farm.wild.found)
                        .map(|(variety, found)| {
                            let rarity = variety.rarity.name();
                            if found == 0 {
                                (None, rarity.into())
                            } else {
                                (Some(plain(variety.name)), format!("{rarity} / x{found}"))
                            }
                        })
                        .collect(),
                }
            }
            Page::Fishing => Self::fishing(shelf, farm),
        }
    }

    fn fishing(shelf: Shelf, farm: &Farm) -> Self {
        let summary = farm.summary();
        let level = farm.fishing_level();
        let next = farm.next_fishing_level_at();
        let all = farm.achievements();
        let feat = |feat: &Achievement| Feat {
            name: feat.name,
            goal: feat.goal,
            have: feat.have,
            need: feat.need,
            done: feat.done(),
        };
        // The closest few first, then a shelf for each group with the done ones last.
        let mut closest: Vec<_> = all.iter().filter(|feat| !feat.done()).collect();
        closest.sort_by(|a, b| b.share().total_cmp(&a.share()));
        let closest: Vec<_> = closest.into_iter().take(3).map(feat).collect();
        let mut feats = vec![];
        if !closest.is_empty() {
            feats.push(("Next up".to_owned(), closest));
        }
        for group in Group::ALL {
            let mut of: Vec<_> = all.iter().filter(|feat| feat.group == group).collect();
            of.sort_by_key(|feat| feat.done());
            let done = of.iter().filter(|feat| feat.done()).count();
            let title = format!("{}  {done} of {}", group.name(), of.len());
            feats.push((title, of.into_iter().map(feat).collect()));
        }
        let library = RARITIES
            .into_iter()
            .enumerate()
            .filter(|(i, _)| shelf.rarity.is_none_or(|only| only == *i))
            .map(|(_, rarity)| {
                let (have, all) = farm.caught_of(rarity);
                let fish = SPECIES
                    .iter()
                    .enumerate()
                    .filter(|(i, fish)| {
                        fish.rarity == rarity
                            && match shelf.show {
                                1 => farm.waters.caught[*i] > 0,
                                2 => farm.waters.caught[*i] == 0,
                                _ => true,
                            }
                    })
                    .map(|(i, fish)| {
                        let caught = farm.waters.caught[i];
                        let (best, day) = (farm.waters.best[i], farm.waters.best_day[i]);
                        let lines = if caught == 0 {
                            [plain(&angler::found_in(i)), String::new()]
                        } else {
                            let heaviest = if best > 0 {
                                format!(" / best {}", angler::weight(best))
                            } else {
                                String::new()
                            };
                            let when = if day > 0 {
                                format!("Record on day {day}")
                            } else {
                                String::new()
                            };
                            [format!("x{caught}{heaviest}"), when]
                        };
                        Fish {
                            art: sea::portrait(fish.portrait),
                            name: if caught == 0 { "???" } else { fish.name }.into(),
                            lines,
                            caught: caught > 0,
                        }
                    })
                    .collect();
                (rarity.name().into(), format!("{have} of {all}"), fish)
            })
            .filter(|(.., fish): &(_, _, Vec<Fish>)| !fish.is_empty())
            .collect();
        Self::Fishing {
            level: match next {
                Some(at) => format!(
                    "Level {level} / {} more fish to level {}",
                    at - summary.landed.min(at),
                    level + 1
                ),
                None => format!("Level {level} / top level"),
            },
            share: share(summary.landed, next),
            stats: [
                ("Fish landed", summary.landed.to_string()),
                (
                    "Species found",
                    format!("{}/{}", summary.species, SPECIES.len()),
                ),
                ("In the basket", summary.basket.to_string()),
                (
                    "Biggest catch",
                    summary.biggest.map_or("-".into(), |(i, grams)| {
                        format!("{} / {}", SPECIES[i].name, angler::weight(grams))
                    }),
                ),
                (
                    "Rarest catch",
                    summary.rarest.map_or("-".into(), |i| {
                        format!("{} / {}", SPECIES[i].name, SPECIES[i].rarity.name())
                    }),
                ),
            ],
            done: format!(
                "{} of {}",
                all.iter().filter(|feat| feat.done()).count(),
                all.len()
            ),
            feats,
            shelf,
            rarities: RARITIES
                .into_iter()
                .map(|rarity| {
                    let (have, all) = farm.caught_of(rarity);
                    format!("{} {have}/{all}", rarity.name())
                })
                .collect(),
            library,
        }
    }
}

/// A part of a page longer than the page is, and how much longer.
#[derive(Component)]
pub(super) struct Pane(f32);

/// The wheel over a long part of a page moves that, and never the view behind the book.
pub(super) fn scroll(
    hud: Res<Hud>,
    wheel: Option<ResMut<AccumulatedMouseScroll>>,
    mut panes: Query<(&Pane, &RelativeCursorPosition, &mut ScrollPosition)>,
    mut longs: Query<
        (&ComputedNode, &RelativeCursorPosition, &mut ScrollPosition),
        (With<store::Long>, Without<Pane>),
    >,
) {
    let (Some(mut wheel), View::Journal(_) | View::Store) = (wheel, hud.view) else {
        return;
    };
    if wheel.delta.y == 0. {
        return;
    }
    let step = match wheel.unit {
        MouseScrollUnit::Line => 48.,
        MouseScrollUnit::Pixel => 1.,
    };
    for (node, _, mut at) in longs.iter_mut().filter(|(_, at, _)| at.cursor_over) {
        // The page is drawn smaller or larger than it is laid out, but both measures alike.
        let most = (node.content_size.y - node.size.y) * node.inverse_scale_factor;
        at.y = (at.y - wheel.delta.y * step).clamp(0., most.max(0.));
    }
    for (pane, _, mut at) in panes.iter_mut().filter(|(_, at, _)| at.cursor_over) {
        at.0.y = (at.0.y - wheel.delta.y * step).clamp(0., pane.0);
    }
    wheel.delta.y = 0.;
}

pub(super) fn named(name: &str) -> Option<Hit> {
    Some(match name {
        "Character" => Hit::Leaf(Some(Page::Farmer)),
        "Skills" => Hit::Leaf(Some(Page::Skills)),
        "Quests" => Hit::Leaf(Some(Page::Quests)),
        "Fishing" => Hit::Leaf(Some(Page::Fishing)),
        "Missing" => Hit::Shelf(2, None),
        "Legendary" => Hit::Shelf(0, Some(4)),
        _ => return None,
    })
}

/// The leaves to turn to, standing over the open book.
pub(super) fn tabs(cmd: &mut Commands, page: Entity, view: View, art: &Art, assets: &AssetServer) {
    let now = match view {
        View::Journal(page) => Some(page),
        View::Badges => Some(Page::Farmer),
        _ => None,
    };
    for (i, (leaf, file)) in [
        (None, "ui/sol-luna/bag"),
        (Some(Page::Farmer), "ui/sol-luna/profile"),
        (Some(Page::Skills), "ui/sol-luna/hat"),
        (Some(Page::Quests), "ui/sol-luna/book"),
        (Some(Page::Fishing), "icons/catch/mackerel"),
    ]
    .into_iter()
    .enumerate()
    {
        let node = rect(62. + i as f32 * 62., -62., 58., 58.);
        let id = button(cmd, page, node, Hit::Leaf(leaf));
        let lit = if leaf == now { 5 } else { 4 };
        cmd.entity(id).insert(sprite(&art.hud, lit, 313.5, 4));
        cmd.spawn((
            ChildOf(id),
            Node {
                align_items: AlignItems::Center,
                ..rect(11., 11., 36., 36.)
            },
        ))
        .with_child((
            Node {
                width: percent(100),
                ..default()
            },
            ImageNode::new(assets.load(format!("farm/{file}.webp"))),
        ));
    }
}

pub(super) struct Pen<'a, 'w, 's> {
    pub(super) cmd: &'a mut Commands<'w, 's>,
    pub(super) assets: &'a AssetServer,
    pub(super) art: &'a Art,
}

impl Pen<'_, '_, '_> {
    pub(super) fn words(
        &mut self,
        on: Entity,
        node: Node,
        text: &str,
        size: f32,
        color: Color,
        to: Justify,
    ) {
        let id = label(self.cmd, on, node, text, size, color);
        self.cmd.entity(id).insert(TextLayout::justify(to));
    }

    /// A name at the left of a line and what goes with it at the right.
    fn line(&mut self, on: Entity, at: (f32, f32, f32), text: (&str, &str), size: f32) {
        let (x, y, wide) = at;
        let tall = size * 1.4;
        let node = || rect(x, y, wide, tall);
        self.words(on, node(), text.0, size, INK, Justify::Left);
        self.words(on, node(), text.1, size, RED, Justify::Right);
    }

    pub(super) fn rule(&mut self, on: Entity, x: f32, y: f32, wide: f32) {
        self.cmd
            .spawn((ChildOf(on), rect(x, y, wide, 1.), BackgroundColor(RULE)));
    }

    pub(super) fn bar(&mut self, on: Entity, node: Node, share: f32) {
        let track = self
            .cmd
            .spawn((ChildOf(on), node, BackgroundColor(RULE)))
            .id();
        let fill = Node {
            width: percent(share * 100.),
            height: percent(100),
            ..default()
        };
        self.cmd
            .spawn((ChildOf(track), fill, BackgroundColor(GREEN)));
    }

    /// A picture as large as fits, in its own shape.
    fn picture(&mut self, on: Entity, node: Node, path: &str, color: Color) {
        let holder = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node
        };
        let holder = self.cmd.spawn((ChildOf(on), holder)).id();
        let mut image = ImageNode::new(self.assets.load(path.to_owned()));
        image.color = color;
        let fit = Node {
            max_width: percent(100),
            max_height: percent(100),
            ..default()
        };
        self.cmd.spawn((ChildOf(holder), fit, image));
    }

    /// Cut off at its foot, and moved by the wheel. `tall` is how much there is of it.
    fn pane(&mut self, on: Entity, node: Node, tall: f32) -> Entity {
        let Val::Px(shown) = node.height else {
            return on;
        };
        let node = Node {
            overflow: Overflow::scroll_y(),
            ..node
        };
        let pane = (
            Pane((tall - shown).max(0.)),
            RelativeCursorPosition::default(),
            ScrollPosition::default(),
        );
        let id = self.cmd.spawn((ChildOf(on), node, pane)).id();
        let whole = Node {
            width: percent(100),
            height: px(tall),
            flex_shrink: 0.,
            ..default()
        };
        self.cmd.spawn((ChildOf(id), whole)).id()
    }

    /// Something to choose, as wide as what it says.
    fn chip(&mut self, on: Entity, at: Vec2, text: &str, lit: bool, hit: Hit) -> f32 {
        let wide = 20. + text.len() as f32 * 7.6;
        let mut node = rect(at.x, at.y, wide, 30.);
        node.border = UiRect::all(px(1.5));
        node.border_radius = BorderRadius::all(px(4.));
        let id = button(self.cmd, on, node, hit);
        let color = if lit { RED } else { RULE };
        self.cmd
            .entity(id)
            .insert((BorderColor::all(color), BackgroundColor(PAPER)));
        let color = if lit { RED } else { INK };
        label(self.cmd, id, rect(0., 5., wide - 3., 20.), text, 14., color);
        wide + 6.
    }
}

pub(super) fn draw(
    cmd: &mut Commands,
    page: Entity,
    notes: &Notes,
    badge: Option<usize>,
    art: &Art,
    assets: &AssetServer,
) {
    let mut pen = Pen { cmd, assets, art };
    match notes {
        Notes::Farmer { day, coins, rows } => pen.farmer(page, badge, (day, coins), rows),
        Notes::Skills { rows, gear } => pen.skills(page, rows, gear),
        Notes::Quests { .. } => pen.quests(page, notes),
        Notes::Fishing { .. } => pen.fishing(page, notes),
    }
}

impl Pen<'_, '_, '_> {
    fn farmer(
        &mut self,
        page: Entity,
        badge: Option<usize>,
        (day, coins): (&str, &str),
        rows: &[(&'static str, String)],
    ) {
        let middle = LEFT + WIDE / 2.;
        let node = rect(middle - 84., 100., 168., 168.);
        let face = button(self.cmd, page, node, Hit::Portrait);
        if matches!(badge, None | Some(0)) {
            let path = "farm/ui/generated/market/player-badge.webp";
            self.picture(face, rect(0., 0., 168., 168.), path, Color::WHITE);
        } else {
            self.art.portrait(self.cmd, face, 168., badge);
        }
        let node = rect(LEFT, 284., WIDE, 28.);
        label(self.cmd, page, node, day, 19., INK);
        self.cmd.spawn((
            ChildOf(page),
            rect(middle - 62., 318., 30., 30.),
            sprite(&self.art.icons, 14, 313.5, 4),
        ));
        let node = rect(middle - 26., 321., 120., 26.);
        self.words(page, node, coins, 19., INK, Justify::Left);
        for (i, (name, value)) in rows.iter().enumerate() {
            let y = 144. + i as f32 * 42.;
            self.line(page, (RIGHT, y, WIDE), (name, value), 19.);
            self.rule(page, RIGHT, y + 33., WIDE);
        }
    }

    fn skills(&mut self, page: Entity, rows: &[(&'static str, String, f32)], gear: &[Gear]) {
        let art = [
            "farm/ui/journal/harvest.webp",
            "farm/icons/catch/perch.webp",
        ];
        for (i, (name, level, share)) in rows.iter().enumerate() {
            let y = 130. + i as f32 * 84.;
            let node = rect(LEFT, y, 52., 52.);
            self.picture(page, node, art[i], Color::WHITE);
            let (x, wide) = (LEFT + 64., WIDE - 64.);
            let node = rect(x, y + 1., wide, 30.);
            self.words(page, node, name, 22., INK, Justify::Left);
            let node = rect(x, y + 6., wide, 24.);
            self.words(page, node, level, 16., RED, Justify::Right);
            self.bar(page, rect(x, y + 38., wide, 9.), *share);
            self.rule(page, LEFT, y + 62., WIDE);
        }
        for (i, tool) in gear.iter().enumerate() {
            let side = WIDE / gear.len() as f32;
            let x = RIGHT + i as f32 * side;
            let node = rect(x + side / 2. - 32., 124., 64., 64.);
            self.picture(page, node, &tool.art, Color::WHITE);
            let node = rect(x, 200., side, 24.);
            label(self.cmd, page, node, &tool.change, 15., INK);
            let mut node = rect(x + 4., 234., side - 8., 44.);
            node.border_radius = BorderRadius::all(px(6.));
            let hit = if tool.open {
                Hit::Upgrade(tool.kind)
            } else {
                Hit::Panel
            };
            let id = button(self.cmd, page, node, hit);
            let (back, ink) = if tool.open {
                (GREEN, PAPER)
            } else {
                (RULE.with_alpha(0.16), FAINT)
            };
            self.cmd.entity(id).insert(BackgroundColor(back));
            let coins = tool.price.parse::<u32>().is_ok();
            let wide = side - 8.;
            if coins {
                self.cmd.spawn((
                    ChildOf(id),
                    rect(10., 9., 26., 26.),
                    sprite(&self.art.icons, 14, 313.5, 4),
                ));
            }
            let left = if coins { 30. } else { 0. };
            let node = rect(left, 12., wide - left, 22.);
            label(self.cmd, id, node, &tool.price, 15., ink);
        }
    }

    fn quests(&mut self, page: Entity, notes: &Notes) {
        let Notes::Quests {
            day,
            next,
            orders,
            rank,
            trust,
            heard,
            found,
            wild,
        } = notes
        else {
            return;
        };
        label(self.cmd, page, rect(LEFT, 26., WIDE, 26.), day, 18., RED);
        label(self.cmd, page, rect(LEFT, 56., WIDE, 32.), next, 23., INK);
        self.line(page, (LEFT, 98., WIDE), ("Orders", ""), 17.);
        let mut y = 128.;
        for (ready, want, who) in orders {
            let mut tick = rect(LEFT, y + 4., 14., 14.);
            tick.border = UiRect::all(px(1.5));
            tick.border_radius = BorderRadius::all(px(2.));
            let fill = if *ready { INK } else { Color::NONE };
            self.cmd.spawn((
                ChildOf(page),
                tick,
                BorderColor::all(INK),
                BackgroundColor(fill),
            ));
            let node = rect(LEFT + 24., y, WIDE - 24., 24.);
            self.words(page, node, want, 17., INK, Justify::Left);
            let node = rect(LEFT, y + 2., WIDE, 22.);
            self.words(page, node, who, 15., INK, Justify::Right);
            y += 28.;
        }
        y += 10.;
        self.rule(page, LEFT, y - 4., WIDE);
        self.line(page, (LEFT, y, WIDE), (rank, trust), 17.);
        y += 30.;
        let tall = heard.len() as f32 * 40.;
        let pane = self.pane(page, rect(LEFT, y, WIDE, (400. - y).max(40.)), tall);
        for (i, news) in heard.iter().enumerate() {
            let node = rect(0., i as f32 * 40., WIDE, 38.);
            self.words(pane, node, news, 14., INK, Justify::Left);
        }
        self.line(page, (RIGHT, 30., WIDE), ("Wild strains", found), 17.);
        for (i, (name, rarity)) in wild.iter().enumerate() {
            let x = RIGHT + (i % 2) as f32 * (WIDE / 2. + 8.);
            let y = 62. + (i / 2) as f32 * 34.;
            let wide = WIDE / 2. - 8.;
            self.rule(page, x, y, wide);
            let color = if name.is_some() { INK } else { FAINT };
            let name = name.as_deref().unwrap_or("Unknown");
            let node = rect(x, y + 3., wide, 17.);
            self.words(page, node, name, 13.5, color, Justify::Left);
            let node = rect(x, y + 17., wide, 15.);
            self.words(page, node, rarity, 11.5, color, Justify::Left);
        }
    }

    fn fishing(&mut self, page: Entity, notes: &Notes) {
        let Notes::Fishing {
            level,
            share,
            stats,
            done,
            feats,
            shelf,
            rarities,
            library,
        } = notes
        else {
            return;
        };
        let node = rect(LEFT, 22., WIDE, 32.);
        label(self.cmd, page, node, "Fishing", 24., RED);
        self.bar(page, rect(LEFT + 44., 58., WIDE - 88., 9.), *share);
        label(self.cmd, page, rect(LEFT, 72., WIDE, 22.), level, 15., INK);
        for (i, (name, value)) in stats.iter().enumerate() {
            let (of, at, y) = if i < 3 {
                (3., i, 98.)
            } else {
                (2., i - 3, 150.)
            };
            let side = (WIDE - 6. * (of - 1.)) / of;
            let mut node = rect(LEFT + at as f32 * (side + 6.), y, side, 46.);
            node.border_radius = BorderRadius::all(px(4.));
            let back = BackgroundColor(RULE.with_alpha(0.14));
            let id = self.cmd.spawn((ChildOf(page), node, back)).id();
            label(self.cmd, id, rect(0., 5., side, 18.), *name, 13., INK);
            label(self.cmd, id, rect(0., 23., side, 20.), value, 15., RED);
        }
        self.line(page, (LEFT, 204., WIDE), ("Achievements", done), 17.);
        let tall = feats
            .iter()
            .map(|(_, feats)| 30. + feats.len() as f32 * 50.)
            .sum();
        let pane = self.pane(page, rect(LEFT, 234., WIDE, 166.), tall);
        let mut y = 0.;
        for (title, feats) in feats {
            let node = rect(0., y + 4., WIDE, 20.);
            self.words(pane, node, title, 15., RED, Justify::Left);
            y += 30.;
            for feat in feats {
                let color = if feat.done { GREEN } else { INK };
                let node = rect(0., y, WIDE - 80., 20.);
                self.words(pane, node, feat.name, 15., color, Justify::Left);
                let node = rect(0., y + 18., WIDE - 80., 18.);
                self.words(pane, node, feat.goal, 13., INK, Justify::Left);
                let count = format!("{}/{}", feat.have, feat.need);
                let node = rect(WIDE - 90., y + 8., 78., 20.);
                self.words(pane, node, &count, 14., RED, Justify::Right);
                let node = rect(0., y + 38., WIDE - 12., 4.);
                self.bar(pane, node, self::share(feat.have, Some(feat.need)));
                y += 50.;
            }
        }
        let node = rect(RIGHT, 32., 120., 26.);
        self.words(page, node, "Library", 18., INK, Justify::Left);
        let mut at = Vec2::new(RIGHT + WIDE - 224., 28.);
        for (i, show) in SHOWS.into_iter().enumerate() {
            let hit = Hit::Shelf(i, shelf.rarity);
            at.x += self.chip(page, at, show, shelf.show == i, hit);
        }
        let mut at = Vec2::new(RIGHT, 66.);
        let chips = std::iter::once((None, "All"));
        let named = rarities.iter().enumerate();
        for (rarity, text) in chips.chain(named.map(|(i, text)| (Some(i), text.as_str()))) {
            if at.x + 20. + text.len() as f32 * 7.6 > RIGHT + WIDE {
                at = Vec2::new(RIGHT, at.y + 35.);
            }
            let hit = Hit::Shelf(shelf.show, rarity);
            at.x += self.chip(page, at, text, shelf.rarity == rarity, hit);
        }
        let top = at.y + 40.;
        let node = rect(RIGHT, top, WIDE, 400. - top);
        if library.is_empty() {
            let node = rect(RIGHT, top + 90., WIDE, 28.);
            label(self.cmd, page, node, "None", 18., INK);
            return;
        }
        let rows = |fish: usize| fish.div_ceil(3) as f32;
        let tall = library
            .iter()
            .map(|(.., fish)| 30. + rows(fish.len()) * 120.)
            .sum();
        let pane = self.pane(page, node, tall);
        let mut y = 0.;
        for (rarity, count, fish) in library {
            self.line(pane, (0., y + 2., WIDE - 8.), (rarity, count), 15.);
            y += 30.;
            for (i, fish) in fish.iter().enumerate() {
                let side = (WIDE - 20.) / 3.;
                let mut node = rect(
                    (i % 3) as f32 * (side + 6.),
                    y + (i / 3) as f32 * 120.,
                    side,
                    114.,
                );
                node.border_radius = BorderRadius::all(px(4.));
                let back = BackgroundColor(RULE.with_alpha(0.14));
                let id = self.cmd.spawn((ChildOf(pane), node, back)).id();
                let (color, ink) = if fish.caught {
                    (Color::WHITE, INK)
                } else {
                    (Color::srgba(0., 0., 0., 0.35), FAINT)
                };
                let node = rect(8., 6., side - 16., 54.);
                self.picture(id, node, &fish.art, color);
                let node = rect(0., 63., side, 18.);
                label(self.cmd, id, node, &fish.name, 13.5, ink);
                for (line, text) in fish.lines.iter().enumerate() {
                    let node = rect(0., 80. + line as f32 * 15., side, 16.);
                    label(self.cmd, id, node, text, 11.5, RED);
                }
            }
            y += rows(fish.len()) * 120.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_shows_what_was_asked_for() {
        let mut farm = Farm::default();
        farm.waters.caught[0] = 4;
        let count = |show, rarity| {
            let shelf = Shelf { show, rarity };
            let Notes::Fishing { library, .. } = Notes::of(Page::Fishing, shelf, &farm, 100) else {
                panic!()
            };
            library.iter().map(|(.., fish)| fish.len()).sum::<usize>()
        };
        assert_eq!(count(0, None), SPECIES.len());
        assert_eq!((count(1, None), count(2, None)), (1, SPECIES.len() - 1));
        let by_rarity: usize = (0..RARITIES.len()).map(|i| count(0, Some(i))).sum();
        assert_eq!(by_rarity, SPECIES.len());
    }

    #[test]
    fn strains_nobody_found_are_not_named() {
        let mut farm = Farm::default();
        farm.wild.found[2] = 3;
        let Notes::Quests { wild, orders, .. } =
            Notes::of(Page::Quests, Shelf::default(), &farm, 100)
        else {
            panic!()
        };
        assert_eq!(wild.iter().filter(|(name, _)| name.is_some()).count(), 1);
        assert_eq!(orders.len(), farm.order_lines().lines().count());
    }
}
