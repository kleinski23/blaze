//! The match's HUD on the desktop: what `hud.rs` writes to the page, drawn here as
//! `assets/farm/ui/football.css` has it. Each part is only built again when what it says changes.

use bevy::{prelude::*, ui::RelativeCursorPosition};

use super::{
    Asked, RIVALS,
    hud::{Board, CLUBS, FACES, HIDDEN, LINE_UP, SHEET, TABLE, TEXT},
};
use crate::{
    character::villagers::{BLAZE, club_names},
    startup::Session,
    world::YardCamera,
};

const INK: Color = Color::srgb(0.122, 0.141, 0.188);
const PAPER: Color = Color::srgb(0.969, 0.945, 0.882);
const OURS: Color = Color::srgb(0.824, 0.333, 0.122);
const GOLD: Color = Color::srgb(1., 0.788, 0.235);
const RED: Color = Color::srgb(0.784, 0.216, 0.176);
const RUST: Color = Color::srgb(0.722, 0.275, 0.102);
const GLASS: Color = Color::srgba(0.082, 0.102, 0.141, 0.72);
const AMBER: Color = Color::srgb(1., 0.863, 0.478);

/// The condensed face the page finds on the same computer, and the one of the camcorder. The
/// game's own lettering stands in where they are missing.
#[derive(Resource)]
pub(super) struct Faces {
    print: Handle<Font>,
    tape: Handle<Font>,
}

impl FromWorld for Faces {
    fn from_world(world: &mut World) -> Self {
        let folder =
            std::env::var_os("WINDIR").map(|dir| std::path::PathBuf::from(dir).join("Fonts"));
        let mut fonts = world.resource_mut::<Assets<Font>>();
        let mut find = |name: &str| {
            folder
                .as_ref()
                .and_then(|folder| std::fs::read(folder.join(name)).ok())
                .map_or_else(Handle::default, |bytes| fonts.add(Font::from_bytes(bytes)))
        };
        Self {
            print: find("bahnschrift.ttf"),
            tape: find("lucon.ttf"),
        }
    }
}

/// Something to click, and what it asks for.
#[derive(Component)]
pub(super) struct Press(&'static str);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Part {
    Shade,
    Score,
    Pause,
    Call,
    Keys,
    Meter,
    Lead,
    Mate,
    Rival,
    Partner,
    Session,
    Tape,
    Banner,
    Skip,
    Card,
}

const PARTS: [Part; 15] = [
    Part::Shade,
    Part::Score,
    Part::Pause,
    Part::Call,
    Part::Keys,
    Part::Meter,
    Part::Lead,
    Part::Mate,
    Part::Rival,
    Part::Partner,
    Part::Session,
    Part::Tape,
    Part::Banner,
    Part::Skip,
    Part::Card,
];

const POWERS: [(&str, &str); 8] = [
    ("fb-ours-fire", "Fire shot"),
    ("fb-ours-boots", "Quick boots"),
    ("fb-ours-frost", "Frost"),
    ("fb-ours-wall", "Giant keeper"),
    ("fb-theirs-fire", "Fire shot"),
    ("fb-theirs-boots", "Quick boots"),
    ("fb-theirs-frost", "Frost"),
    ("fb-theirs-wall", "Giant keeper"),
];
const LEVELS: [(&str, &str, &str); 4] = [
    ("fb-easy", "easy", "Easy"),
    ("fb-normal", "normal", "Normal"),
    ("fb-hard", "hard", "Hard"),
    ("fb-legend", "legend", "Legend"),
];

impl Board {
    pub(super) fn text(&self, id: &'static str) -> &str {
        self.says(id, TEXT)
    }

    /// Nothing shows before the page would have been told of it.
    fn up(&self, id: &'static str) -> bool {
        self.told(id, HIDDEN) == Some("")
    }

    fn doing(&self) -> &str {
        self.says("football-ui", "data-doing")
    }

    /// The colour and the crest of the other side.
    fn theirs(&self) -> Color {
        let style = self.says("football-ui", "style");
        let code = style.strip_prefix("--theirs:").unwrap_or_default();
        Srgba::hex(code).map_or(INK, Color::from)
    }

    fn rival(&self) -> &str {
        self.says("football-ui", "data-club")
    }

    /// Where on the sheet of portraits the one in `id` is.
    fn face(&self, id: &'static str) -> (usize, usize) {
        let at = |name| self.number(id, name) as usize;
        (at("--who"), at("--row"))
    }

    /// A number the page is given in a style, such as `--left:0.60`.
    fn number(&self, id: &'static str, name: &str) -> f32 {
        self.says(id, "style")
            .split(';')
            .find_map(|rule| rule.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|value| value.trim_end_matches('%').parse().ok())
            .unwrap_or_default()
    }
}

impl Part {
    /// Everything it shows, or nothing when it is put away. The page hides the same by
    /// `football.css`.
    fn says(self, board: &Board) -> Option<String> {
        let card = board.up("fb-card");
        let doing = board.doing();
        let text = |ids: &[&'static str]| {
            let all: Vec<_> = ids.iter().map(|id| board.text(id)).collect();
            all.join("|")
        };
        let quiet = card || doing == "replay" || board.up("fb-banner");
        match self {
            Self::Shade => card.then(String::new),
            Self::Score => (!quiet
                && !matches!(
                    board.says("football-ui", "data-mode"),
                    "shooting" | "passing" | "tackling" | "free-kick"
                ))
            .then(|| {
                let powers: Vec<_> = POWERS
                    .iter()
                    .filter(|(id, _)| board.up(id))
                    .map(|(id, _)| format!("{id}{}", board.says(id, "style")))
                    .collect();
                let urgent = board.says("fb-clock", "data-urgent");
                text(&["fb-ours", "fb-theirs", "fb-clock"]) + urgent + &powers.concat()
            }),
            Self::Pause => (!quiet).then(String::new),
            Self::Call => (!card && board.up("fb-call"))
                .then(|| text(&["fb-call"]) + board.says("fb-call", "data-call")),
            Self::Keys => {
                let paused = board.says("fb-card", "data-card") == "paused";
                let novice = board.says("football-ui", "data-novice") == "yes";
                let told = novice
                    || board.says("football-ui", "data-mode") == "free-kick"
                    || matches!(doing, "scored" | "keeper");
                let shown = if card {
                    paused
                } else {
                    told && !matches!(doing, "goal" | "replay")
                };
                shown.then(|| {
                    let of = |name| board.says("football-ui", name);
                    let doing = if card { "paused" } else { doing };
                    [
                        doing,
                        of("data-hands"),
                        of("data-dash"),
                        of("data-chosen"),
                        board.text("fb-custom-keys"),
                        &text(&["fb-trick-key", "fb-air-key"]),
                    ]
                    .join("|")
                })
            }
            Self::Meter => (!card && board.up("fb-meter"))
                .then(|| text(&["fb-word"]) + board.says("fb-meter", "data-zone")),
            Self::Lead | Self::Mate | Self::Rival | Self::Partner => {
                (!card && board.up(self.id())).then(|| text(&[self.id()]))
            }
            Self::Session => (!card
                && (board.up("fb-session") || board.up("fb-intro") || board.up("fb-objective")))
            .then(|| text(&["fb-session", "fb-intro", "fb-objective"])),
            Self::Tape => (!card && board.up("fb-cam")).then(|| {
                text(&["fb-cam-pace", "fb-cam-who", "fb-cam-when"])
                    + board.says("fb-cam", "data-tape")
            }),
            Self::Banner => (!card && board.up("fb-banner")).then(|| {
                text(&[
                    "fb-banner-who",
                    "fb-banner-when",
                    "fb-banner-ours",
                    "fb-banner-theirs",
                ]) + board.says("fb-banner", "data-side")
                    + board.says("fb-banner-face", "style")
            }),
            Self::Skip => (!card && board.up("fb-skip")).then(String::new),
            Self::Card if board.up("fb-table") => card.then(|| {
                let lines = TABLE.iter().map(|line| {
                    let club = board.says(line.row, "data-club");
                    format!("{club}{}{}", board.up(line.cup), text(&line.numbers))
                });
                lines.collect::<Vec<_>>().join("|")
            }),
            Self::Card => card.then(|| {
                let levels: Vec<_> = LEVELS
                    .iter()
                    .map(|(id, ..)| board.says(id, "aria-checked"))
                    .collect();
                let clubs = CLUBS.iter().flat_map(|id| {
                    ["aria-checked", "aria-disabled", "data-beaten"]
                        .map(|name| board.says(id, name))
                });
                let faces = FACES.iter().map(|id| board.says(id, "style"));
                let teams: Vec<_> = clubs.chain(faces).collect();
                text(&[
                    "fb-news",
                    "fb-card-title",
                    "fb-go-words",
                    "fb-card-ours",
                    "fb-card-theirs",
                    "fb-ours-by",
                    "fb-theirs-by",
                    "fb-mode-text",
                    "fb-progress",
                    "fb-stats",
                    "fb-rivalry",
                    "fb-problem",
                    "fb-binding",
                    "fb-assist",
                    "fb-motion",
                    "fb-flashes",
                ]) + &super::hud::BIND_IDS
                    .iter()
                    .map(|id| board.text(id))
                    .collect::<Vec<_>>()
                    .join("|")
                    + board.says("fb-card", "data-panel")
                    + &levels.concat()
                    + &teams.join("|")
                    + board.says("fb-line-up", HIDDEN)
                    + board.says("fb-card", "data-card")
            }),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Lead => "fb-lead",
            Self::Mate => "fb-mate",
            Self::Rival => "fb-rival",
            Self::Partner => "fb-partner",
            _ => "",
        }
    }
}

/// What moves while a part goes on saying the same.
#[derive(Component)]
pub(super) enum Live {
    Name(Part),
    Meter,
    Fill,
    Time,
    Shown,
}

/// What a part is drawn with.
struct Pen<'a, 'w, 's> {
    cmd: &'a mut Commands<'w, 's>,
    faces: &'a Faces,
    assets: &'a AssetServer,
    size: Vec2,
    gap: f32,
}

fn clamped(least: f32, share: f32, most: f32) -> f32 {
    share.max(least).min(most)
}

fn flex(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        ..default()
    }
}

fn sized(width: f32, height: f32) -> Node {
    Node {
        width: px(width),
        height: px(height),
        flex_shrink: 0.,
        ..default()
    }
}

/// A row over the whole width that puts what is in it in the middle.
fn across() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0.),
        width: percent(100.),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

impl Pen<'_, '_, '_> {
    fn lay(&mut self, parent: Entity, node: Node, color: Color) -> Entity {
        self.cmd
            .spawn((ChildOf(parent), node, BackgroundColor(color)))
            .id()
    }

    fn write(
        &mut self,
        parent: Entity,
        text: impl Into<String>,
        size: f32,
        color: Color,
    ) -> Entity {
        let font = TextFont {
            font: self.faces.print.clone().into(),
            weight: FontWeight::BOLD,
            width: FontWidth::SEMI_CONDENSED,
            ..TextFont::from_font_size(size)
        };
        self.cmd
            .spawn((
                ChildOf(parent),
                Text::new(text),
                font,
                TextColor(color),
                TextLayout::no_wrap(),
            ))
            .id()
    }

    fn key(&mut self, parent: Entity, name: &str, color: Color) {
        let mut node = sized(0., 21.);
        node.width = auto();
        node.min_width = px(21.);
        node.padding = UiRect::horizontal(px(5.));
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
        node.border_radius = BorderRadius::all(px(2.));
        let id = self.lay(parent, node, color);
        let turned = match name {
            "left" => Some(-90.),
            "up" => Some(0.),
            "down" => Some(180.),
            "right" => Some(90.),
            _ => None,
        };
        if let Some(turned) = turned {
            let image = self.assets.load("farm/ui/coast/home.png");
            self.cmd.spawn((
                ChildOf(id),
                sized(9., 11.),
                ImageNode {
                    color: INK,
                    ..ImageNode::new(image)
                },
                UiTransform::from_rotation(Rot2::degrees(turned)),
            ));
        } else {
            self.write(id, name, 14., INK);
        }
    }

    fn crest(&mut self, parent: Entity, club: &str, height: f32) -> Entity {
        let image = self.assets.load(format!("farm/football/crest-{club}.png"));
        let crest = (
            ChildOf(parent),
            sized(height, height),
            ImageNode::new(image),
        );
        self.cmd.spawn(crest).id()
    }

    fn frame(&mut self, entity: Entity, name: &str, border: Vec2) {
        self.cmd.entity(entity).insert(ImageNode {
            image: self.assets.load(format!("farm/football/art/{name}.png")),
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect {
                    min_inset: border,
                    max_inset: border,
                },
                max_corner_scale: 0.25,
                ..default()
            }),
            ..default()
        });
    }

    /// A player as `scripts/render-football-portraits.py` took them.
    fn face(&mut self, parent: Entity, node: Node, (who, row): (usize, usize)) {
        debug_assert!(who < SHEET);
        let at = Vec2::new(who as f32, row as f32) * 240.;
        self.cmd.spawn((
            ChildOf(parent),
            node,
            ImageNode {
                image: self.assets.load("farm/football/portraits.webp"),
                rect: Some(Rect::from_corners(at, at + Vec2::splat(240.))),
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
        ));
    }

    fn checks(&mut self, parent: Entity) {
        self.cmd.spawn((
            ChildOf(parent),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100.),
                height: percent(100.),
                ..default()
            },
            ImageNode {
                image: self.assets.load("farm/football/checks.png"),
                color: Color::WHITE.with_alpha(0.13),
                image_mode: NodeImageMode::Tiled {
                    tile_x: true,
                    tile_y: true,
                    stretch_value: 0.5,
                },
                ..default()
            },
        ));
    }

    fn press(&mut self, id: Entity, asks: &'static str) {
        self.cmd
            .entity(id)
            .insert((Press(asks), RelativeCursorPosition::default()));
    }

    fn score(&mut self, root: Entity, board: &Board) {
        let mut node = column();
        node.position_type = PositionType::Absolute;
        (node.left, node.top) = (px(self.gap), px(self.gap));
        node.row_gap = px(4.);
        node.align_items = AlignItems::FlexStart;
        let score = self.lay(root, node, Color::NONE);
        let bug = self.lay(score, sized(0., 36.), Color::NONE);
        self.cmd.entity(bug).insert(Node {
            height: px(36.),
            ..default()
        });
        self.frame(bug, "score-strip", Vec2::new(200., 18.));
        for ours in [true, false] {
            let mut node = flex(11.);
            node.padding = UiRect::horizontal(px(11.));
            node.border = if ours {
                UiRect::left(px(5.))
            } else {
                UiRect::right(px(5.))
            };
            let side = self.lay(bug, node, Color::NONE);
            let edge = if ours { OURS } else { board.theirs() };
            self.cmd.entity(side).insert(BorderColor::all(edge));
            if ours {
                self.crest(side, BLAZE, 26.);
                self.write(side, "BLZ", 24., PAPER);
                self.write(side, board.text("fb-ours"), 28., PAPER);
                let urgent = board.says("fb-clock", "data-urgent") == "true";
                let mut node = flex(0.);
                node.min_width = px(62.);
                node.justify_content = JustifyContent::Center;
                let clock = self.lay(bug, node, if urgent { RED } else { INK });
                self.write(clock, board.text("fb-clock"), 21., PAPER);
            } else {
                self.write(side, board.text("fb-theirs"), 28., PAPER);
                self.write(side, board.text("fb-tag-score"), 24., PAPER);
                self.crest(side, board.rival(), 26.);
            }
        }
        for (powers, team) in [(&POWERS[..4], OURS), (&POWERS[4..], board.theirs())] {
            if !powers.iter().any(|(id, _)| board.up(id)) {
                continue;
            }
            let row = self.lay(score, flex(4.), Color::NONE);
            for (id, name) in powers.iter().filter(|(id, _)| board.up(id)) {
                let mut node = flex(0.);
                node.padding = UiRect::new(px(9.), px(12.), px(3.), px(6.));
                node.border = UiRect::left(px(4.));
                let tag = self.lay(row, node, GLASS);
                self.cmd.entity(tag).insert(BorderColor::all(team));
                self.write(tag, *name, 16., PAPER);
                let left = Node {
                    position_type: PositionType::Absolute,
                    left: px(0.),
                    bottom: px(0.),
                    height: px(3.),
                    width: percent(board.number(id, "--left") * 100.),
                    ..default()
                };
                self.lay(tag, left, GOLD);
            }
        }
    }

    fn pause(&mut self, root: Entity) {
        let mut node = sized(44., 44.);
        node.position_type = PositionType::Absolute;
        (node.right, node.top) = (px(self.gap), px(self.gap));
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
        node.column_gap = px(5.);
        node.border_radius = BorderRadius::all(px(3.));
        let id = self.lay(root, node, GLASS);
        self.press(id, "pause");
        let image = self.assets.load("farm/football/art/pause.png");
        self.cmd
            .spawn((ChildOf(id), sized(30., 30.), ImageNode::new(image)));
    }

    fn call(&mut self, root: Entity, board: &Board) {
        let mut row = across();
        row.top = px(self.gap + 1.);
        let row = self.lay(root, row, Color::NONE);
        let mut node = flex(0.);
        node.padding = UiRect::axes(px(18.), px(6.));
        node.border = UiRect::left(px(8.));
        let id = self.lay(row, node, INK);
        self.cmd
            .entity(id)
            .insert(BorderColor::all(match board.says("fb-call", "data-call") {
                "ours" => OURS,
                "against" => board.theirs(),
                _ => GOLD,
            }));
        let size = clamped(22., self.size.x * 0.026, 34.);
        self.write(id, board.text("fb-call"), size, PAPER);
    }

    fn keys(&mut self, root: Entity, board: &Board) {
        if board.says("football-ui", "data-custom") == "yes" {
            let mut node = across();
            node.bottom = px(self.gap);
            node.max_width = px(self.size.x - self.gap * 2.0);
            let row = self.lay(root, node, GLASS);
            let text = self.write(row, board.text("fb-custom-keys"), 15., PAPER);
            self.cmd.entity(text).insert((
                TextLayout::default(),
                Node {
                    max_width: px(self.size.x - self.gap * 2.0 - 20.0),
                    ..default()
                },
            ));
            return;
        }
        let doing = if board.up("fb-card") {
            "paused"
        } else {
            board.doing()
        };
        let of = |name| board.says("football-ui", name);
        let rows = uses(
            doing,
            of("data-hands") == "letters",
            (board.text("fb-trick-key"), board.text("fb-air-key")),
            of("data-chosen"),
        );
        if rows.iter().all(Vec::is_empty) {
            return;
        }
        let mut row = across();
        row.bottom = px(self.gap);
        let row = self.lay(root, row, Color::NONE);
        let mut node = column();
        node.align_items = AlignItems::Center;
        node.row_gap = px(5.);
        node.padding = UiRect::axes(px(14.), px(8.));
        node.border_radius = BorderRadius::all(px(3.));
        node.max_width = px(self.size.x - 2. * self.gap);
        let back = if doing == "paused" {
            Color::NONE
        } else {
            GLASS
        };
        let sheet = self.lay(row, node, back);
        for uses in rows {
            let mut node = flex(14.);
            node.flex_wrap = FlexWrap::Wrap;
            node.justify_content = JustifyContent::Center;
            node.row_gap = px(5.);
            let row = self.lay(sheet, node, Color::NONE);
            for Use { keys, does, gold } in uses {
                let tired = does == "Dash" && of("data-dash") != "ready";
                let item = self.lay(row, flex(6.), Color::NONE);
                let icon = match does.as_str() {
                    "Pass" => Some("pass"),
                    "Hold to shoot" => Some("shoot"),
                    "Lob" | "Long kick" => Some("lob"),
                    "Dash" => Some("dash"),
                    "Poke" | "Slide" => Some("tackle"),
                    _ => None,
                };
                if let Some(icon) = icon {
                    let image = self.assets.load(format!("farm/football/art/{icon}.png"));
                    self.cmd
                        .spawn((ChildOf(item), sized(22., 22.), ImageNode::new(image)));
                }
                let set = self.lay(item, flex(2.), Color::NONE);
                for key in keys {
                    let color = if gold { GOLD } else { PAPER };
                    let color = color.with_alpha(if tired { 0.5 } else { 1. });
                    self.key(set, key, color);
                }
                let ink = PAPER.with_alpha(if tired { 0.5 } else { 1. });
                self.write(item, does, 17., ink);
            }
        }
    }

    fn shaded(&mut self, id: Entity) {
        self.cmd.entity(id).insert(TextShadow {
            offset: Vec2::splat(1.),
            color: Color::srgba(0., 0., 0., 0.85),
        });
    }

    /// Over the head of a player: its foot in the middle is the point it is put at.
    fn name(&mut self, root: Entity, part: Part, board: &Board) {
        let size = if part == Part::Lead {
            clamped(13., self.size.x * 0.0094, 17.)
        } else {
            clamped(12., self.size.x * 0.0082, 15.)
        };
        let mut node = column();
        node.position_type = PositionType::Absolute;
        node.align_items = AlignItems::Center;
        node.row_gap = px(2.);
        let spot = self.lay(root, node, Color::NONE);
        self.cmd.entity(spot).insert((
            UiTransform::from_translation(Val2::percent(-50., -100.)),
            Live::Name(part),
        ));
        let color = Color::WHITE.with_alpha(if part == Part::Mate { 0.8 } else { 1. });
        let mut plate = flex(0.);
        plate.padding = UiRect::axes(px(9.), px(5.));
        let plate = self.lay(spot, plate, Color::NONE);
        self.frame(plate, "name-plate", Vec2::new(40., 20.));
        self.write(
            plate,
            board.text(part.id()),
            size,
            INK.with_alpha(color.alpha()),
        );
        if part == Part::Rival {
            let image = self.assets.load("farm/ui/coast/home.png");
            self.cmd.spawn((
                ChildOf(spot),
                sized(8., 8.),
                ImageNode::new(image),
                UiTransform::from_rotation(Rot2::degrees(180.)),
            ));
        }
    }

    /// The shot, at the feet of whoever takes it. Its gold part is where to let go.
    fn meter(&mut self, root: Entity, board: &Board) {
        let wide = clamped(58., self.size.x * 0.046, 80.);
        let mut node = sized(wide, 5.);
        node.position_type = PositionType::Absolute;
        node.border = UiRect::all(px(1.));
        let bar = self.lay(root, node, INK.with_alpha(0.75));
        self.cmd
            .entity(bar)
            .insert((BorderColor::all(INK), Live::Meter));
        let part = |from: f32, to: f32| Node {
            position_type: PositionType::Absolute,
            left: percent(from),
            width: percent(to - from),
            height: percent(100.),
            ..default()
        };
        let zone = board.says("fb-meter", "data-zone");
        let from = board.number("fb-meter", "--gold-start");
        let to = board.number("fb-meter", "--gold-end");
        if zone != "pass" {
            self.lay(bar, part(from, to), GOLD.with_alpha(0.45));
        }
        let color = match zone {
            "pass" => PAPER,
            "good" => Color::srgb(0.388, 0.753, 0.561),
            "gold" => GOLD,
            "late" => Color::srgb(0.898, 0.349, 0.247),
            _ => Color::srgb(0.875, 0.898, 0.918),
        };
        let fill = self.lay(bar, part(0., 0.), color);
        self.cmd.entity(fill).insert(Live::Fill);
        if zone != "pass" {
            for at in [from, to] {
                let mut tick = part(at, at);
                (tick.width, tick.height, tick.top) = (px(1.), px(7.), px(-2.));
                self.lay(bar, tick, Color::WHITE);
            }
        }
        let word = board.text("fb-word");
        if !word.is_empty() {
            let mut row = across();
            row.top = px(8.);
            let row = self.lay(bar, row, Color::NONE);
            let color = match zone {
                "gold" => GOLD,
                "early" | "late" => Color::srgb(1., 0.718, 0.651),
                _ => Color::WHITE,
            };
            let id = self.write(row, word, clamped(13., self.size.x * 0.0094, 17.), color);
            self.shaded(id);
        }
    }

    /// What the camcorder writes over the goal it shows again.
    fn tape(&mut self, root: Entity, board: &Board) {
        let em = clamped(12., self.size.min_element() * 0.024, 26.);
        let whole = Node {
            position_type: PositionType::Absolute,
            width: percent(100.),
            height: percent(100.),
            ..default()
        };
        let tube = self.lay(root, whole, Color::NONE);
        let dark = Color::srgb(0.039, 0.063, 0.094);
        self.cmd
            .entity(tube)
            .insert(BackgroundGradient(vec![Gradient::Radial(
                RadialGradient::new(
                    UiPosition::CENTER,
                    RadialGradientShape::FarthestCorner,
                    vec![
                        ColorStop::percent(dark.with_alpha(0.), 55.),
                        ColorStop::percent(dark.with_alpha(0.6), 100.),
                    ],
                ),
            )]));
        let rewinds = board.says("fb-cam", "data-tape") == "rewind";
        let cream = Color::srgb(0.992, 0.984, 0.91);
        let corner = |left: bool, top: bool, up: f32| {
            let mut node = flex(em * 0.6);
            node.position_type = PositionType::Absolute;
            if left {
                node.left = px(em * 1.8);
            } else {
                node.right = px(em * 1.8);
            }
            if top {
                node.top = px(em * up);
            } else {
                node.bottom = px(em * up);
            }
            node
        };
        let at = self.lay(tube, corner(true, true, 1.5), Color::NONE);
        for _ in 0..if rewinds { 2 } else { 1 } {
            let image = self.assets.load("farm/ui/coast/home.png");
            let turned = if rewinds { -90. } else { 90. };
            self.cmd.spawn((
                ChildOf(at),
                sized(em * 0.8, em * 0.85),
                ImageNode {
                    color: AMBER,
                    ..ImageNode::new(image)
                },
                UiTransform::from_rotation(Rot2::degrees(turned)),
            ));
        }
        self.typed(at, if rewinds { "REWIND" } else { "REPLAY" }, em, AMBER);
        let at = self.lay(tube, corner(false, true, 1.5), Color::NONE);
        self.typed(at, board.text("fb-cam-pace"), em, cream);
        let mut node = corner(true, false, 1.5);
        node.flex_direction = FlexDirection::Column;
        node.align_items = AlignItems::FlexStart;
        let at = self.lay(tube, node, Color::NONE);
        let who = [board.text("fb-cam-who"), board.text("fb-cam-when")].join(" ");
        self.typed(at, &who.to_uppercase(), em, cream);
        let time = self.typed(at, "SP", em, cream);
        self.cmd.entity(time).insert(Live::Time);
        let at = self.lay(tube, corner(false, false, 5.), Color::NONE);
        self.typed(at, "1998", em, AMBER);
        let bar = Node {
            position_type: PositionType::Absolute,
            left: percent(32.),
            right: percent(24.),
            bottom: px(em * 1.95),
            height: px((em * 0.22).max(3.)),
            ..default()
        };
        let bar = self.lay(tube, bar, dark.with_alpha(0.6));
        let shown = Node {
            height: percent(100.),
            width: percent(0.),
            ..default()
        };
        let shown = self.lay(bar, shown, AMBER);
        self.cmd.entity(shown).insert(Live::Shown);
    }

    fn typed(&mut self, parent: Entity, text: &str, size: f32, color: Color) -> Entity {
        let font = TextFont {
            font: self.faces.tape.clone().into(),
            ..TextFont::from_font_size(size)
        };
        let id = self
            .cmd
            .spawn((
                ChildOf(parent),
                Text::new(text),
                font,
                TextColor(color),
                TextLayout::no_wrap(),
            ))
            .id();
        self.shaded(id);
        id
    }

    /// Whoever scored, over the foot of the picture, with the score at the end.
    fn banner(&mut self, root: Entity, board: &Board) {
        let tall = clamped(76., self.size.x * 0.096, 132.);
        let ours = board.says("fb-banner", "data-side") == "ours";
        let (who, row) = board.face("fb-banner-face");
        // A farmer the player made looks like nobody in the pictures.
        let own = board.says("fb-banner", "data-own") == "yes";
        let inset = if own {
            self.gap
        } else {
            self.gap * 0.4 + tall * 1.66
        };
        let mut node = sized(0., tall);
        node.width = auto();
        node.position_type = PositionType::Absolute;
        (node.left, node.bottom) = (px(0.), px(self.gap + 66.));
        let banner = self.lay(root, node, Color::NONE);
        let mut node = column();
        node.min_width = px(inset + tall * 1.9);
        let shout = self.lay(banner, node, Color::NONE);
        self.frame(shout, "goal-ribbon", Vec2::new(90., 18.));
        self.cmd
            .entity(shout)
            .insert(BorderColor::all(if ours { OURS } else { board.theirs() }));
        let mut node = flex(0.);
        node.flex_grow = 1.;
        node.padding = UiRect::new(px(inset), px(tall * 0.2), px(0.), px(0.));
        let line = self.lay(shout, node, Color::NONE);
        self.write(line, "GOAL", tall * 0.6, Color::WHITE);
        let small = tall * 0.22;
        let mut node = flex(small);
        node.justify_content = JustifyContent::SpaceBetween;
        node.padding = UiRect::new(px(inset), px(small * 0.7), px(small * 0.2), px(small * 0.2));
        let line = self.lay(shout, node, INK);
        self.write(line, board.text("fb-banner-who"), small, Color::WHITE);
        self.write(line, board.text("fb-banner-when"), small, GOLD);
        let tally = self.lay(banner, column(), PAPER);
        let size = tall * 0.27;
        for (ours, name, id) in [
            (true, "BLZ", "fb-banner-ours"),
            (false, board.text("fb-tag-banner"), "fb-banner-theirs"),
        ] {
            let mut node = flex(size * 0.45);
            node.flex_grow = 1.;
            node.flex_basis = px(0.);
            node.padding = UiRect::horizontal(px(size * 0.55));
            if !ours {
                node.border = UiRect::top(px(2.));
            }
            let row = self.lay(tally, node, Color::NONE);
            self.cmd
                .entity(row)
                .insert(BorderColor::all(Color::srgb(0.839, 0.804, 0.714)));
            self.crest(row, if ours { BLAZE } else { board.rival() }, size * 1.35);
            self.write(row, name, size, INK);
            self.write(row, board.text(id), size * 1.35, INK);
        }
        if !own {
            let side = tall * 1.62;
            let mut node = sized(side, side);
            node.position_type = PositionType::Absolute;
            (node.left, node.bottom) = (px(self.gap * 0.4), px(0.));
            self.face(banner, node, (who, row + 1));
        }
    }

    fn skip(&mut self, root: Entity) {
        let mut node = flex(7.);
        node.position_type = PositionType::Absolute;
        (node.right, node.bottom) = (px(self.gap), px(self.gap));
        node.height = px(44.);
        node.padding = UiRect::horizontal(px(18.));
        node.border_radius = BorderRadius::all(px(3.));
        let id = self.lay(root, node, GLASS);
        self.press(id, "skip");
        self.write(id, "Skip", 19., PAPER);
        self.key(id, "Enter", PAPER);
    }

    /// Before the match, while it waits, and after it.
    fn card(&mut self, root: Entity, board: &Board) {
        if !matches!(board.says("fb-card", "data-panel"), "" | "match" | "table") {
            self.matchday_panel(root, board);
            return;
        }
        const WIDE: f32 = 480.;
        const FACE: f32 = 112.;
        let kind = board.says("fb-card", "data-card");
        let own = board.says("football-ui", "data-own") == "yes";
        let mut row = across();
        row.height = percent(100.);
        if kind == "paused" && self.size.y >= 690. {
            row.align_items = AlignItems::FlexStart;
            row.padding = UiRect::top(px(self.gap));
        } else {
            row.align_items = AlignItems::Center;
        }
        let row = self.lay(root, row, Color::NONE);
        let mut node = column();
        node.width = px(WIDE);
        node.padding = UiRect::bottom(px(10.));
        let card = self.lay(row, node, PAPER);
        self.cmd.entity(card).insert(BoxShadow::new(
            Color::srgba(0., 0., 0., 0.45),
            px(0.),
            px(12.),
            px(0.),
            px(32.),
        ));

        if board.up("fb-table") {
            self.table(card, board);
            return;
        }

        let mut node = sized(WIDE, FACE * 0.94);
        node.overflow = Overflow::clip();
        let art = self.lay(
            card,
            node,
            if kind == "lost" { board.theirs() } else { OURS },
        );
        // Who stands where: how far along, and who.
        let mut faces: Vec<(f32, usize)> = Vec::new();
        if matches!(kind, "won" | "lost") {
            let side = if kind == "won" { 0 } else { 5 };
            for (i, who) in [3, 1, 0, 2, 4].into_iter().enumerate() {
                if kind == "won" && who == 0 && own {
                    continue;
                }
                faces.push((WIDE / 2. + (i as f32 - 2.) * FACE * 0.6, side + who));
            }
        } else {
            let (half, edge) = (50., 0.7);
            let split = LinearGradient::new(
                102_f32.to_radians(),
                vec![
                    ColorStop::percent(OURS, half - edge),
                    ColorStop::percent(PAPER, half - edge + 0.2),
                    ColorStop::percent(PAPER, half + edge - 0.2),
                    ColorStop::percent(board.theirs(), half + edge),
                ],
            );
            self.cmd
                .entity(art)
                .insert(BackgroundGradient(vec![Gradient::Linear(split)]));
            for (middle, side) in [(WIDE * 0.25, 0), (WIDE * 0.75, 5)] {
                for (along, who) in [(-1., 1), (1., 2), (0., 0)] {
                    if side + who == 0 && own {
                        continue;
                    }
                    faces.push((middle + along * FACE * 0.42, side + who));
                }
            }
        }
        self.checks(art);
        for (middle, who) in faces {
            let side = if matches!(kind, "won" | "lost") || who % 5 == 0 {
                FACE
            } else {
                FACE * 0.92
            };
            let mut node = sized(side, side);
            node.position_type = PositionType::Absolute;
            (node.left, node.bottom) = (px(middle - side / 2.), px(0.));
            let (at, row) = board.face(FACES[who]);
            let cheers = usize::from(matches!(kind, "won" | "lost"));
            self.face(art, node, (at, row + cheers));
        }

        let mut node = flex(0.);
        node.justify_content = JustifyContent::Center;
        node.padding = UiRect::new(px(22.), px(22.), px(9.), px(7.));
        let title = self.lay(card, node, INK);
        self.write(title, board.text("fb-card-title"), 42., PAPER);

        if board.up("fb-card-score") {
            let mut node = flex(12.);
            node.padding = UiRect::new(px(22.), px(22.), px(9.), px(0.));
            let line = self.lay(card, node, Color::NONE);
            self.crest(line, BLAZE, 38.);
            let grow = |end: bool| Node {
                flex_grow: 1.,
                flex_basis: px(0.),
                justify_content: if end {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::FlexStart
                },
                ..default()
            };
            let side = self.lay(line, grow(false), Color::NONE);
            self.write(side, "Blaze", 26., INK);
            let goals = self.lay(line, flex(4.), Color::NONE);
            for id in ["fb-card-ours", "fb-card-theirs"] {
                let mut node = flex(0.);
                node.min_width = px(42.);
                node.justify_content = JustifyContent::Center;
                node.padding = UiRect::vertical(px(2.));
                let square = self.lay(goals, node, INK);
                self.write(square, board.text(id), 35., PAPER);
            }
            let side = self.lay(line, grow(true), Color::NONE);
            self.write(side, board.text("fb-card-club"), 26., INK);
            self.crest(line, board.rival(), 38.);
        }
        if board.up("fb-card-by") {
            let mut node = flex(20.);
            node.align_items = AlignItems::FlexStart;
            node.justify_content = JustifyContent::SpaceBetween;
            node.padding = UiRect::new(px(22.), px(22.), px(7.), px(0.));
            let line = self.lay(card, node, Color::NONE);
            for (id, side) in [
                ("fb-ours-by", Justify::Left),
                ("fb-theirs-by", Justify::Right),
            ] {
                let grey = Color::srgb(0.298, 0.314, 0.349);
                let id = self.write(line, board.text(id), 16., grey);
                self.cmd.entity(id).insert(TextLayout::justify(side));
            }
        }

        if board.up("fb-news") {
            let mut node = flex(0.);
            node.padding = UiRect::new(px(22.), px(22.), px(9.), px(0.));
            let line = self.lay(card, node, Color::NONE);
            let id = self.write(line, board.text("fb-news"), 18., INK);
            self.cmd.entity(id).insert(TextLayout::default());
        }

        if board.up("fb-line-up") {
            self.line_up(card, board);
        }

        let mut node = column();
        node.row_gap = px(6.);
        node.padding = UiRect::new(px(22.), px(22.), px(16.), px(0.));
        let sheet = self.lay(card, node, Color::NONE);
        if kind != "paused" {
            let mut node = flex(6.);
            node.height = px(44.);
            node.justify_content = JustifyContent::Center;
            let item = self.lay(sheet, node, Color::NONE);
            self.press(item, "modes");
            self.write(item, board.text("fb-mode-text"), 18., INK);
        }
        if board.up("fb-clubs") {
            self.clubs(sheet, board);
        }
        if board.up("fb-progress") {
            self.write(sheet, board.text("fb-progress"), 16., INK);
        }
        if board.up("fb-rivalry") {
            self.write(sheet, board.text("fb-rivalry"), 14., INK);
        }
        if board.up("fb-stats") {
            self.write(sheet, board.text("fb-stats"), 15., INK);
        }
        if board.up("fb-problem") {
            self.write(sheet, board.text("fb-problem"), 15., RED);
        }
        let mut node = sized(0., 48.);
        node.width = percent(100.);
        node.border = UiRect::all(px(2.));
        node.margin = UiRect::bottom(px(10.));
        let levels = self.lay(sheet, node, Color::NONE);
        self.cmd.entity(levels).insert(BorderColor::all(INK));
        let middle = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        };
        for (i, (id, asks, name)) in LEVELS.into_iter().enumerate() {
            let mut node = middle.clone();
            if i > 0 {
                node.border = UiRect::left(px(2.));
            }
            let chosen = board.says(id, "aria-checked") == "true";
            let level = self.lay(levels, node, if chosen { INK } else { Color::NONE });
            self.cmd.entity(level).insert(BorderColor::all(INK));
            self.press(level, asks);
            self.write(level, name, 19., if chosen { GOLD } else { INK });
        }
        let mut node = middle.clone();
        node.flex_basis = px(56.);
        node.column_gap = px(8.);
        let go = self.lay(sheet, node, RUST);
        self.press(go, "go");
        self.write(go, board.text("fb-go-words"), 27., Color::WHITE);
        self.key(go, "Enter", PAPER);
        let mut node = flex(8.);
        node.min_height = px(44.);
        node.justify_content = JustifyContent::SpaceBetween;
        let footer = self.lay(sheet, node, Color::NONE);
        for (ask, label) in [
            ("table", "Table"),
            ("controls", "Controls"),
            ("settings", "Settings"),
            ("leave", "Leave the pitch"),
        ] {
            let mut node = flex(4.);
            node.min_height = px(44.);
            node.align_items = AlignItems::Center;
            let button = self.lay(footer, node, Color::NONE);
            self.press(button, ask);
            self.write(button, label, 17., INK);
        }
    }
}

impl Pen<'_, '_, '_> {
    /// The card turned over to the league's table.
    fn table(&mut self, card: Entity, board: &Board) {
        let grey = Color::srgb(0.388, 0.4, 0.427);
        let rule = Color::srgb(0.839, 0.804, 0.714);
        let cell = |width: f32| Node {
            justify_content: JustifyContent::Center,
            ..sized(width, 24.)
        };
        let mut node = flex(0.);
        node.justify_content = JustifyContent::Center;
        node.padding = UiRect::new(px(22.), px(22.), px(9.), px(7.));
        let title = self.lay(card, node, INK);
        self.write(title, "Valley League", 42., PAPER);
        let mut node = flex(0.);
        node.justify_content = JustifyContent::FlexEnd;
        node.padding = UiRect::new(px(14.), px(14.), px(8.), px(0.));
        let head = self.lay(card, node, Color::NONE);
        for name in ["P", "W", "D", "L", "+/\u{2013}", "Pts"] {
            let at = self.lay(head, cell(42.), Color::NONE);
            self.write(at, name, 16., grey);
        }
        for line in &TABLE {
            let club = board.says(line.row, "data-club");
            let mut node = flex(0.);
            node.height = px(42.);
            node.margin = UiRect::horizontal(px(14.));
            node.padding = UiRect::left(px(8.));
            node.border = UiRect::top(px(1.));
            let ours = Color::srgb(0.953, 0.863, 0.753);
            let row = self.lay(card, node, if club == BLAZE { ours } else { Color::NONE });
            self.cmd.entity(row).insert(BorderColor::all(rule));
            self.crest(row, club, 28.);
            let mut node = flex(7.);
            node.flex_grow = 1.;
            node.padding = UiRect::left(px(9.));
            let name = self.lay(row, node, Color::NONE);
            self.write(name, board.text(line.name), 20., INK);
            if board.up(line.cup) {
                let image = self.assets.load("farm/football/art/cup.png");
                self.cmd
                    .spawn((ChildOf(name), sized(22., 22.), ImageNode::new(image)));
            }
            for id in line.numbers {
                let at = self.lay(row, cell(42.), Color::NONE);
                let size = if id.ends_with("points") { 23. } else { 20. };
                self.write(at, board.text(id), size, INK);
            }
        }
        let mut node = sized(0., 44.);
        node.width = percent(100.);
        node.margin = UiRect::top(px(6.));
        node.justify_content = JustifyContent::Center;
        node.align_items = AlignItems::Center;
        let back = self.lay(card, node, Color::NONE);
        self.press(back, "back");
        self.write(back, "Back", 19., INK);
    }

    /// Whom to play: a tick on those beaten, and a pale crest for whoever will not play yet.
    fn clubs(&mut self, sheet: Entity, board: &Board) {
        let mut node = flex(0.);
        node.margin = UiRect::bottom(px(6.));
        let row = self.lay(sheet, node, Color::NONE);
        for (club, id) in RIVALS.into_iter().zip(CLUBS) {
            let is = |name| board.says(id, name) == "true";
            let mut node = column();
            node.flex_grow = 1.;
            node.flex_basis = px(0.);
            node.height = px(76.);
            node.row_gap = px(3.);
            node.align_items = AlignItems::Center;
            node.padding = UiRect::top(px(7.));
            node.border = UiRect::bottom(px(4.));
            let button = self.lay(row, node, Color::NONE);
            if is("aria-checked") {
                let edge = BorderColor::all(board.theirs());
                self.cmd.entity(button).insert(edge);
            }
            let locked = is("aria-disabled");
            let crest = self.crest(button, club, 40.);
            if locked {
                let image = self.assets.load(format!("farm/football/crest-{club}.png"));
                self.cmd.entity(crest).insert(ImageNode {
                    color: Color::WHITE.with_alpha(0.38),
                    ..ImageNode::new(image)
                });
            } else {
                self.press(button, club);
            }
            let grey = Color::srgb(0.388, 0.4, 0.427);
            let [_, short, _] = club_names(club);
            self.write(button, short, 17., if locked { grey } else { INK });
            if locked || is("data-beaten") {
                let mut node = sized(22., 22.);
                node.position_type = PositionType::Absolute;
                (node.left, node.top) = (percent(50.), px(28.));
                node.margin = UiRect::left(px(6.));
                let name = if locked { "lock" } else { "tick" };
                let image = self.assets.load(format!("farm/football/{name}.png"));
                self.cmd
                    .spawn((ChildOf(button), node, ImageNode::new(image)));
            }
        }
    }

    /// Who starts beside the farmer. A click brings the next one on.
    fn line_up(&mut self, card: Entity, board: &Board) {
        let mut node = flex(6.);
        node.padding = UiRect::new(px(22.), px(22.), px(12.), px(0.));
        let row = self.lay(card, node, Color::NONE);
        for (place, [id, face, name, gift]) in LINE_UP.into_iter().enumerate() {
            let spare = board.says(id, "aria-disabled") != "true";
            let mut node = column();
            node.flex_grow = 1.;
            node.flex_basis = px(0.);
            node.height = px(108.);
            node.align_items = AlignItems::Center;
            if spare {
                node.border = UiRect::bottom(px(3.));
            }
            let shade = Color::srgb(0.902, 0.863, 0.765);
            let button = self.lay(row, node, if spare { shade } else { Color::NONE });
            if spare {
                self.cmd.entity(button).insert(BorderColor::all(OURS));
                self.press(button, ["place-0", "place-1", "place-2", "place-3"][place]);
            }
            self.face(button, sized(62., 62.), board.face(face));
            self.write(button, board.text(name), 17., INK);
            let brown = Color::srgb(0.388, 0.314, 0.227);
            self.write(button, board.text(gift), 14., brown);
        }
    }

    fn session(&mut self, root: Entity, board: &Board) {
        if board.up("fb-session") {
            let mut node = flex(8.);
            node.position_type = PositionType::Absolute;
            node.left = px(self.gap);
            node.top = px(self.gap + 105.);
            let row = self.lay(root, node, GLASS);
            self.write(row, board.text("fb-session"), 17., PAPER);
        }
        if board.up("fb-objective") {
            let mut node = across();
            node.top = px(self.gap + 60.);
            let row = self.lay(root, node, INK);
            self.write(row, board.text("fb-objective"), 19., PAPER);
        }
        if board.up("fb-intro") {
            let mut node = across();
            node.top = percent(20.);
            let row = self.lay(root, node, INK);
            self.write(row, board.text("fb-intro"), 22., PAPER);
        }
    }
    fn matchday_panel(&mut self, root: Entity, board: &Board) {
        let panel = board.says("fb-card", "data-panel");
        let title = match panel {
            "controls" => "Controls",
            _ => "Match mode",
        };
        let mut node = across();
        node.height = percent(100.);
        node.align_items = AlignItems::Center;
        let row = self.lay(root, node, Color::NONE);
        let mut node = column();
        node.width = px(480.0_f32.min(self.size.x - self.gap * 2.));
        node.padding = UiRect::all(px(20.));
        node.row_gap = px(10.);
        let sheet = self.lay(row, node, PAPER);
        self.write(sheet, title, 32., INK);
        if panel == "controls" {
            for ids in super::hud::BIND_IDS.chunks(3) {
                let mut node = flex(8.);
                node.justify_content = JustifyContent::SpaceBetween;
                let row = self.lay(sheet, node, Color::NONE);
                for &id in ids {
                    self.menu_button(
                        row,
                        id.strip_prefix("fb-").unwrap_or(""),
                        board.text(id),
                        false,
                    );
                }
            }
            if board.up("fb-binding") {
                self.write(sheet, board.text("fb-binding"), 17., RED);
            }
            let row = self.lay(sheet, flex(6.), Color::NONE);
            for (ask, id) in [
                ("assist", "fb-assist"),
                ("motion", "fb-motion"),
                ("flashes", "fb-flashes"),
            ] {
                if board.says(id, "disabled") == "yes" {
                    self.write(row, board.text(id), 16., INK.with_alpha(0.55));
                } else {
                    self.menu_button(row, ask, board.text(id), false);
                }
            }
            self.menu_button(sheet, "default-keys", "Default controls", false);
            let text = self.write(sheet, board.text("fb-controls-help"), 14., INK);
            self.cmd.entity(text).insert(TextLayout::default());
        } else {
            const COMMANDS: [&str; 6] = [
                "mode-season",
                "mode-shooting",
                "mode-passing",
                "mode-tackling",
                "mode-coop",
                "mode-free-kick",
            ];
            for (i, mode) in super::matchday::Mode::ALL.into_iter().enumerate() {
                self.menu_button(
                    sheet,
                    COMMANDS[i],
                    mode.name(),
                    board.says(super::hud::MODE_IDS[i], "aria-checked") == "true",
                );
            }
        }
        if board.up("fb-problem") {
            self.write(sheet, board.text("fb-problem"), 15., RED);
        }
        self.menu_button(sheet, "back", "Back", false);
    }
    fn menu_button(&mut self, root: Entity, asks: &'static str, text: &str, chosen: bool) {
        let mut node = flex(6.);
        node.min_height = px(44.);
        node.flex_grow = 1.;
        node.align_items = AlignItems::Center;
        node.justify_content = JustifyContent::Center;
        let button = self.lay(root, node, if chosen { INK } else { Color::NONE });
        self.press(button, asks);
        self.write(button, text, 18., if chosen { GOLD } else { INK });
    }
}

/// Keys, and what they do now.
#[derive(Debug, PartialEq)]
struct Use {
    keys: Vec<&'static str>,
    does: String,
    gold: bool,
}

/// The keys there is a use for, as the page's `.fb-keys` lists them.
fn uses(doing: &str, letters: bool, (trick, air): (&str, &str), chosen: &str) -> Vec<Vec<Use>> {
    let hand = |arrows, own| if letters { own } else { arrows };
    let (pass, through) = (hand("S", "J"), hand("W", "U"));
    let (shoot, lob, turn) = (hand("D", "K"), hand("A", "L"), hand("F", "I"));
    let run = if letters {
        ["W", "A", "S", "D"]
    } else {
        ["left", "up", "down", "right"]
    };
    let does = |keys: &[&'static str], does: &str| Use {
        keys: keys.to_vec(),
        does: does.into(),
        gold: false,
    };
    let gold = |key, what: &str, lit| Use {
        gold: lit,
        ..does(&[key], what)
    };
    let with_ball = || {
        vec![
            does(&[pass], "Pass"),
            does(&[through], "Through"),
            gold(shoot, "Hold to shoot", true),
            does(&[lob], "Lob"),
            does(&[turn], trick),
        ]
    };
    let without = || {
        vec![
            does(&[pass], "Hold to press"),
            does(&[shoot], "Poke"),
            does(&[through], "Slide"),
            does(&[lob], "Switch"),
        ]
    };
    let dash = || does(&["Space"], "Dash");
    let taunt = || does(&["T"], "Taunt");
    let running = || vec![does(&run, "Run")];
    match doing {
        "ball" => {
            let mut all = running();
            all.extend(with_ball());
            all.extend([dash(), taunt()]);
            vec![all]
        }
        "chase" => {
            let mut all = running();
            all.extend(without());
            all.push(dash());
            vec![all]
        }
        "wait" => vec![vec![does(&run, "Run"), dash()]],
        "aim" => vec![vec![
            does(&if letters { ["W", "S"] } else { ["up", "down"] }, "Aim"),
            gold(shoot, "Release on gold", true),
            gold(lob, "Curve", chosen == "curve"),
            gold(turn, "Knuckleball", chosen == "knuckle"),
            gold(through, "Low power", chosen == "drive"),
        ]],
        "cross" => vec![vec![
            gold(shoot, &format!("Hold for a {air}"), true),
            does(&[turn], "Bicycle kick"),
        ]],
        "keeper" => vec![vec![
            does(&run, "Aim"),
            does(&[pass], "Pass"),
            does(&[through], "Throw"),
            does(&[lob], "Long kick"),
        ]],
        "scored" => vec![vec![does(&["T"], "Next celebration")]],
        "paused" => {
            let mut ball = running();
            ball.extend(with_ball());
            let mut chase = without();
            chase.extend([dash(), taunt()]);
            vec![
                ball,
                chase,
                vec![
                    does(&[turn], "Running on: Scissors"),
                    does(&[], "Turning aside: Feint"),
                    does(&[], "Turning back: Cut"),
                    does(&[], "Standing: Spin"),
                ],
                vec![
                    does(&[pass, through, lob], "Hold for power"),
                    does(&[lob, shoot], "Lob, then header"),
                    does(&[shoot, lob], "Together: Curved shot"),
                ],
            ]
        }
        _ => Vec::new(),
    }
}

/// What was clicked, for `choose` to answer like a click on the page.
pub(super) fn click(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    presses: Query<(Entity, &Press, &RelativeCursorPosition, Option<&Outline>)>,
    mut board: ResMut<Board>,
    mut commands: Commands,
    mut focused: Local<Option<&'static str>>,
) {
    if board.up("fb-card") && !board.up("fb-binding") {
        let order = menu_order(board.says("fb-card", "data-panel"));
        let available: Vec<_> = order
            .iter()
            .copied()
            .filter(|name| presses.iter().any(|(_, press, _, _)| press.0 == *name))
            .collect();
        if !available.contains(&focused.unwrap_or("")) {
            *focused = None;
        }
        let backward = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
            || keys.just_pressed(KeyCode::ArrowUp);
        let navigate = keys.any_just_pressed([KeyCode::Tab, KeyCode::ArrowUp, KeyCode::ArrowDown]);
        if navigate && !available.is_empty() {
            let next =
                match focused.and_then(|name| available.iter().position(|&item| item == name)) {
                    Some(i) if backward => (i + available.len() - 1) % available.len(),
                    Some(i) => (i + 1) % available.len(),
                    None if backward => available.len() - 1,
                    None => 0,
                };
            *focused = Some(available[next]);
            board.asked = Some(Asked::Navigate);
        } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::Space])
            && let Some(name) = *focused
        {
            board.asked = Asked::named(name);
        }
    }
    for (entity, press, _, outline) in &presses {
        let chosen = board.up("fb-card") && *focused == Some(press.0);
        if chosen && outline.is_none() {
            commands.entity(entity).insert(Outline {
                width: px(2.),
                offset: px(1.),
                color: INK,
            });
        } else if !chosen && outline.is_some() {
            commands.entity(entity).remove::<Outline>();
        }
    }
    if mouse.just_pressed(MouseButton::Left)
        && let Some((_, press, _, _)) = presses.iter().find(|(_, _, at, _)| at.cursor_over())
    {
        *focused = Some(press.0);
        board.asked = Asked::named(press.0);
    }
}
fn menu_order(panel: &str) -> &'static [&'static str] {
    match panel {
        "modes" => &[
            "mode-season",
            "mode-shooting",
            "mode-passing",
            "mode-tackling",
            "mode-coop",
            "mode-free-kick",
            "back",
        ],
        "table" => &["back"],
        "controls" => &[
            "bind-0",
            "bind-1",
            "bind-2",
            "bind-3",
            "bind-4",
            "bind-5",
            "bind-6",
            "bind-7",
            "bind-8",
            "bind-9",
            "bind-10",
            "bind-11",
            "assist",
            "motion",
            "flashes",
            "default-keys",
            "back",
        ],
        _ => &[
            "modes", "town", "harbour", "foundry", "summit", "place-0", "place-1", "place-2",
            "place-3", "easy", "normal", "hard", "legend", "go", "table", "controls", "settings",
            "leave",
        ],
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn draw(
    mut commands: Commands,
    board: Res<Board>,
    faces: Res<Faces>,
    assets: Res<AssetServer>,
    cameras: Query<Entity, With<YardCamera>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    writers: Query<Entity, With<super::screen::Writer>>,
    roots: Query<(Entity, &Part)>,
    mut parts: Query<(&Live, &mut Node, Option<&mut Text>)>,
    mut last: Local<Option<(Vec2, Vec<Option<String>>)>>,
) {
    let (Ok(camera), Ok(window)) = (cameras.single(), windows.single()) else {
        return;
    };
    let size = window.resolution.size();
    if size.min_element() <= 0. {
        return;
    }
    let says: Vec<_> = PARTS.iter().map(|part| part.says(&board)).collect();
    // Nothing is left of the last match, and nothing fits another window.
    let stale = last
        .as_ref()
        .filter(|(old, _)| *old == size && !roots.is_empty())
        .map(|(_, says)| says.clone());
    for (i, part) in PARTS.into_iter().enumerate() {
        if stale.as_ref().is_some_and(|old| old[i] == says[i]) {
            continue;
        }
        for (root, _) in roots.iter().filter(|(_, old)| **old == part) {
            commands.entity(root).despawn();
        }
        if says[i].is_none() {
            continue;
        }
        let whole = Node {
            position_type: PositionType::Absolute,
            width: percent(100.),
            height: percent(100.),
            ..default()
        };
        // The tape's lettering is on the glass along with the match.
        let onto = match part {
            Part::Tape => writers.single().unwrap_or(camera),
            _ => camera,
        };
        let root = commands
            .spawn((
                part,
                whole,
                GlobalZIndex(i as i32),
                UiTargetCamera(onto),
                DespawnOnExit(Session::Pitch),
            ))
            .id();
        let mut pen = Pen {
            cmd: &mut commands,
            faces: &faces,
            assets: &assets,
            size,
            gap: clamped(12., size.x * 0.019, 28.),
        };
        match part {
            Part::Shade => {
                let shade = Color::srgba(0.051, 0.071, 0.11, 0.55);
                pen.cmd.entity(root).insert(BackgroundColor(shade));
            }
            Part::Score => pen.score(root, &board),
            Part::Pause => pen.pause(root),
            Part::Call => pen.call(root, &board),
            Part::Keys => pen.keys(root, &board),
            Part::Meter => pen.meter(root, &board),
            Part::Lead | Part::Mate | Part::Rival | Part::Partner => pen.name(root, part, &board),
            Part::Session => pen.session(root, &board),
            Part::Tape => pen.tape(root, &board),
            Part::Banner => pen.banner(root, &board),
            Part::Skip => pen.skip(root),
            Part::Card => pen.card(root, &board),
        }
    }
    *last = Some((size, says));

    for (live, mut node, text) in &mut parts {
        let mut next = node.clone();
        match live {
            Live::Name(part) => {
                next.left = percent(board.number(part.id(), "left"));
                next.top = percent(board.number(part.id(), "top"));
            }
            Live::Meter => {
                let wide = clamped(58., size.x * 0.046, 80.);
                let edge = wide / 2. + 8.;
                let x = board.number("fb-meter", "--x") / 100. * size.x;
                let down = clamped(10., size.y * 0.02, 20.);
                next.left = px(x.clamp(edge, size.x - edge) - wide / 2.);
                next.top = px(board.number("fb-meter", "top") / 100. * size.y + down);
            }
            Live::Fill => next.width = percent(board.number("fb-meter", "--fill")),
            Live::Shown => {
                next.width = percent(board.number("fb-cam-bar", "--shown") * 100.);
            }
            Live::Time => {
                let time = format!("SP {}", board.text("fb-cam-time"));
                if let Some(mut text) = text.filter(|text| text.0 != time) {
                    text.0 = time;
                }
                continue;
            }
        }
        node.set_if_neq(next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(facts: &[(&'static str, &'static str, &str)]) -> Board {
        let mut board = Board::default();
        for &(id, attribute, value) in facts {
            board.tell(id, attribute, value.into());
        }
        board
    }

    #[test]
    fn every_native_setup_action_is_reachable_and_understood() {
        for panel in ["match", "modes", "table", "controls"] {
            let order = menu_order(panel);
            assert!(!order.is_empty());
            for &command in order {
                assert!(Asked::named(command).is_some(), "{panel}: {command}");
            }
        }
    }
    #[test]
    fn the_card_puts_everything_else_away() {
        let mut board = told(&[
            ("fb-card", HIDDEN, ""),
            ("fb-card", "data-card", "start"),
            ("fb-call", HIDDEN, ""),
            ("football-ui", "data-novice", "yes"),
            ("football-ui", "data-doing", "ball"),
        ]);
        let shown = |board: &Board| {
            PARTS
                .into_iter()
                .filter(|part| part.says(board).is_some())
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(&board), [Part::Shade, Part::Card]);
        board.tell("fb-card", "data-card", "paused".into());
        assert_eq!(shown(&board), [Part::Shade, Part::Keys, Part::Card]);
        board.tell("fb-card", HIDDEN, "yes".into());
        assert_eq!(
            shown(&board),
            [Part::Score, Part::Pause, Part::Call, Part::Keys]
        );
    }

    #[test]
    fn numbers_are_read_out_of_the_page_styles() {
        let board = told(&[(
            "fb-meter",
            "style",
            "--x:40.00%;top:65.50%;--fill:12.00%;--gold-start:70.00%",
        )]);
        assert_eq!(board.number("fb-meter", "top"), 65.5);
        assert_eq!(board.number("fb-meter", "--gold-start"), 70.);
        assert_eq!(board.number("fb-meter", "--gold-end"), 0.);
    }

    #[test]
    fn each_hand_is_told_its_own_keys() {
        for (letters, key) in [(false, "D"), (true, "K")] {
            let rows = uses("ball", letters, ("Spin", "volley"), "");
            let shoot = rows[0].iter().find(|one| one.gold).unwrap();
            assert_eq!(shoot.keys, [key]);
        }
        assert!(uses("goal", false, ("Spin", "volley"), "").is_empty());
    }

    #[test]
    fn everything_there_is_to_press_is_understood() {
        let buttons = ["pause", "skip", "go", "leave", "table"].into_iter();
        for name in buttons.chain(LEVELS.map(|(_, asks, _)| asks)) {
            assert!(Asked::named(name).is_some(), "{name}");
        }
    }
}
