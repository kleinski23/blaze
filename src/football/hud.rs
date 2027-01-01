//! The score, the clock, the shot bar, the calls, the keys and the card that starts a match, drawn
//! by the page over the game. On the desktop `caption.rs` draws the same, from the same words.

#[cfg(target_arch = "wasm32")]
mod free_kick;

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    Asked, Card, Kickabout, RIVALS, Teams,
    controls::{Controls, Hands, Touch},
    league::{self, PLACES},
    play::{self, AWAY, Event, HOME, Holder, Level, Phase, Power, Style, Timing, Trick},
};
use crate::{
    character::{look, villagers},
    world::YardCamera,
};

/// How long a call stays up, and the word on how a shot was timed.
const CALL: f32 = 1.25;
const WORD: f32 = 0.75;
/// How long after a goal its banner comes up, and goes.
const BANNER: std::ops::Range<f32> = 0.9..2.7;

/// Something called out over the pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    Goal,
    /// One against the player's side.
    Against,
    Over,
    Got(Power),
    Given(Power),
    Blocked,
    Won,
    Foul,
    Advantage,
    FreeKick,
    TheirFreeKick,
    Trick(Style),
    /// Somebody of the other side went the wrong way.
    Beaten,
    Saved,
    Held,
    Post,
    ShowOff,
    Caught,
    /// The other side got away with it.
    Cheek,
    Revenge,
}

impl Call {
    /// `rival` is what the other side is called.
    fn words(self, rival: &str) -> String {
        let words = match self {
            Self::Against => "% SCORE",
            Self::Got(Power::Frost) => "% FROZEN!",
            Self::Given(Power::Fire) => "%: FIRE SHOT",
            Self::Given(Power::Boots) => "%: QUICK BOOTS",
            Self::Given(Power::Wall) => "%: GIANT KEEPER",
            Self::Goal => "GOAL!",
            Self::Over => "FULL TIME",
            Self::Got(Power::Fire) => "FIRE SHOT!",
            Self::Got(Power::Boots) => "QUICK BOOTS!",
            Self::Got(Power::Wall) => "GIANT KEEPER!",
            Self::Given(Power::Frost) => "YOU'RE FROZEN!",
            Self::Blocked => "BLOCKED!",
            Self::Won => "BALL WON!",
            Self::Foul => "FOUL",
            Self::Advantage => "ADVANTAGE",
            Self::FreeKick => "FREE KICK",
            Self::TheirFreeKick => "RIVALS' FREE KICK",
            Self::Trick(Style::Bicycle) => "BICYCLE KICK!",
            Self::Trick(Style::Drive) => "LOW POWER SHOT",
            Self::Trick(Style::Knuckle) => "KNUCKLEBALL!",
            Self::Trick(Style::Header) => "HEADER!",
            Self::Trick(Style::Curve) => "CURLER!",
            Self::Beaten => "WRONG WAY!",
            Self::Trick(_) => "VOLLEY!",
            Self::Saved => "SAVED!",
            Self::Held => "KEEPER'S BALL",
            Self::Post => "OFF THE POST!",
            Self::ShowOff => "SHOW-OFF!",
            Self::Caught => "SERVES YOU RIGHT!",
            Self::Cheek => "THE CHEEK!",
            Self::Revenge => "NOT SO FUNNY NOW!",
        };
        words.replace('%', &rival.to_uppercase())
    }

    /// Which of two calls at once is made.
    fn weight(self) -> u8 {
        match self {
            Self::Over => 4,
            Self::Goal | Self::Against => 3,
            Self::Post | Self::Caught | Self::Revenge => 2,
            Self::Saved | Self::Held | Self::Blocked | Self::Got(_) | Self::Given(_) => 1,
            Self::ShowOff
            | Self::Cheek
            | Self::Foul
            | Self::Advantage
            | Self::FreeKick
            | Self::TheirFreeKick => 1,
            Self::Won | Self::Trick(_) | Self::Beaten => 0,
        }
    }

    fn of(event: Event) -> Option<Self> {
        Some(match event {
            Event::Goal(HOME) => Self::Goal,
            Event::Goal(_) => Self::Against,
            Event::Over => Self::Over,
            Event::Power(HOME, power) => Self::Got(power),
            Event::Power(_, power) => Self::Given(power),
            Event::Beaten(HOME) => Self::Beaten,
            Event::Block => Self::Blocked,
            Event::Foul(who) if play::side(who) == HOME => Self::Foul,
            Event::Foul(_) => Self::Advantage,
            Event::FreeKick(HOME) => Self::FreeKick,
            Event::FreeKick(_) => Self::TheirFreeKick,
            Event::Steal(HOME) => Self::Won,
            Event::Save(false) => Self::Saved,
            Event::Save(true) => Self::Held,
            Event::Post => Self::Post,
            Event::ShowOff(HOME) => Self::ShowOff,
            Event::ShowOff(_) => Self::Cheek,
            Event::Caught(HOME) => Self::Caught,
            Event::Caught(_) => Self::Revenge,
            _ => return None,
        })
    }
}

fn word(timing: Timing) -> &'static str {
    match timing {
        Timing::Early => "Too early",
        Timing::Good => "Good",
        Timing::Gold => "Perfect",
        Timing::Late => "Too late",
    }
}

fn zone(timing: Timing) -> &'static str {
    match timing {
        Timing::Early => "early",
        Timing::Good => "good",
        Timing::Gold => "gold",
        Timing::Late => "late",
    }
}

/// What the page shows now.
#[derive(Resource, Default)]
pub(crate) struct Board {
    #[cfg(target_arch = "wasm32")]
    guide_cache: Option<(play::GuideKey, play::FlightGuide)>,
    call: Option<(Call, f32)>,
    word: Option<(Timing, f32)>,
    /// Who of the player's side shot last.
    shooter: usize,
    /// How full the bar was when the shot went, to leave it standing under the word.
    fill: f32,
    /// Who scored so far, and how many seconds in.
    goals: Vec<(usize, u32)>,
    /// Whether a match has been played to its end before, and the keys need no telling.
    knows: bool,
    /// What each part of the page was last told, so nothing is told twice.
    told: HashMap<(&'static str, &'static str), String>,
    /// What was clicked on the desktop's own card.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) asked: Option<Asked>,
}

impl Board {
    pub(crate) fn new() -> Self {
        Self {
            knows: kept(PLAYED).is_some(),
            ..default()
        }
    }

    /// `shot` is the last one there was, for the name of a trick.
    fn hear(&mut self, events: &[Event], shot: play::Shot, dt: f32) {
        let older = |age: f32| age + dt;
        self.call = self.call.map(|(call, age)| (call, older(age)));
        self.word = self.word.map(|(word, age)| (word, older(age)));
        self.call = self.call.filter(|(_, age)| *age < CALL);
        self.word = self.word.filter(|(_, age)| *age < WORD);
        for &event in events {
            if let Event::Shot(timing) = event {
                // A new shot is a new story.
                self.call = (shot.style != Style::Curl).then_some((Call::Trick(shot.style), 0.0));
                if play::side(shot.who) == HOME {
                    self.word = Some((timing, 0.0));
                }
            }
            if let Some(call) = Call::of(event)
                && self
                    .call
                    .is_none_or(|(old, _)| call.weight() >= old.weight())
            {
                self.call = Some((call, 0.0));
            }
        }
    }

    /// Notes who scored, the first time a goal is seen.
    fn book(&mut self, play: &play::Play) {
        let all = play.goals.iter().sum::<u32>() as usize;
        self.goals.truncate(all);
        if let Phase::Goal(who, _) = play.phase
            && self.goals.len() < all
        {
            let second = (play::MATCH - play.clock).max(0.0) as u32;
            self.goals.push((who, second));
        }
    }

    /// What a part of the page was last told, if anything.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn told(&self, id: &'static str, attribute: &'static str) -> Option<&str> {
        self.told.get(&(id, attribute)).map(String::as_str)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn says(&self, id: &'static str, attribute: &'static str) -> &str {
        self.told(id, attribute).unwrap_or_default()
    }

    pub(super) fn tell(&mut self, id: &'static str, attribute: &'static str, value: String) {
        if self.told.get(&(id, attribute)) != Some(&value) {
            write(id, attribute, &value);
            self.told.insert((id, attribute), value);
        }
    }

    fn hide_unless(&mut self, id: &'static str, shown: bool) {
        self.tell(id, HIDDEN, if shown { String::new() } else { "yes".into() });
    }
}

/// Not a real attribute's value: the page only asks whether it is there.
pub(super) const HIDDEN: &str = "hidden";
pub(super) const TEXT: &str = "text";

pub(crate) fn show(
    game: Res<Kickabout>,
    teams: Res<Teams>,
    controls: Res<Controls>,
    time: Res<Time>,
    cameras: Query<(&Camera, &Transform), With<YardCamera>>,
    mut board: ResMut<Board>,
) {
    board.hear(&game.happened, game.now.shot, time.delta_secs());
    if game.replay.is_some() {
        // The shot shown again is no news at the kick-off after it.
        board.word = None;
    }
    let play = &game.now;
    if let Some(aim) = play.aim {
        board.fill = aim.fill();
    }
    if play::side(play.shot.who) == HOME {
        board.shooter = play.shot.who;
    }
    let [ours, theirs] = play.goals;
    // A replay is of the match before its goal, and has nothing to add.
    if game.replay.is_none() {
        board.book(play);
    }
    board.tell("fb-ours", TEXT, ours.to_string());
    board.tell("fb-theirs", TEXT, theirs.to_string());
    let left = play.clock.ceil() as u32;
    board.tell("fb-clock", "data-urgent", (left <= 10).to_string());
    board.tell("fb-clock", TEXT, minutes(left));
    for (side, power, id) in [
        (HOME, Power::Fire, "fb-ours-fire"),
        (HOME, Power::Boots, "fb-ours-boots"),
        (HOME, Power::Frost, "fb-ours-frost"),
        (HOME, Power::Wall, "fb-ours-wall"),
        (AWAY, Power::Fire, "fb-theirs-fire"),
        (AWAY, Power::Boots, "fb-theirs-boots"),
        (AWAY, Power::Frost, "fb-theirs-frost"),
        (AWAY, Power::Wall, "fb-theirs-wall"),
    ] {
        let share = play.left(side, power) / power.lasts();
        board.hide_unless(id, share > 0.0);
        if power == Power::Frost {
            let frozen = if side == HOME {
                "Rivals slowed"
            } else {
                "Blaze slowed"
            };
            board.tell(id, TEXT, frozen.to_string());
        }
        if share > 0.0 {
            // In steps no finer than anybody sees.
            board.tell(id, "style", format!("--left:{:.2}", share));
        }
    }
    show_teams(&mut board, &teams);
    show_card(&mut board, &game, &teams);
    show_matchday(&mut board, &game, &teams, &controls);

    let hands = match controls.hands {
        Hands::Arrows => "arrows",
        Hands::Letters => "letters",
    };
    board.tell("football-ui", "data-hands", hands.into());
    let doing = match (play.phase, play.holder) {
        _ if game.replay.is_some() => "replay",
        (Phase::Goal(who, _), _) if play::side(who) == HOME => "scored",
        (Phase::Goal(..), _) => "goal",
        _ if play.is_cross() => "cross",
        _ if play.aim.is_some() => "aim",
        (_, Holder::Feet(who)) if who == play.lead => "ball",
        _ if play.asks_keeper() => "keeper",
        _ if play.is_ours() => "wait",
        _ => "chase",
    };
    board.tell("football-ui", "data-doing", doing.into());
    let ready = play.breath() >= 1.0;
    board.tell(
        "football-ui",
        "data-dash",
        if ready { "ready" } else { "" }.into(),
    );
    // On the buttons under the thumb: how far the breath is back, and how full the shot is.
    let wind = play.wind.map_or(0.0, |wind| wind.fill());
    let fill = play
        .aim
        .map_or(wind, |aim| (aim.fill() / play::GOOD.1).min(1.0));
    board.tell(
        "fb-buttons",
        "style",
        format!("--breath:{:.2};--power:{fill:.2}", play.breath().min(1.0)),
    );

    let novice = if board.knows { "" } else { "yes" };
    board.tell("football-ui", "data-novice", novice.into());
    // What the trick button does now, and how a ball in the air would be met.
    let (trick, icon) = match play.trick(controls.input().way) {
        Trick::Spin => ("Spin", "#fb-i-spin"),
        Trick::Scissors => ("Scissors", "#fb-i-scissors"),
        Trick::Feint => ("Feint", "#fb-i-feint"),
        Trick::Cut => ("Cut", "#fb-i-cut"),
    };
    board.tell("fb-trick", TEXT, trick.into());
    board.tell("fb-trick-key", TEXT, trick.into());
    board.tell("fb-trick-icon", "href", icon.into());
    let (air, icon) = if play.heads() {
        ("Header", "#fb-i-header")
    } else {
        ("Volley", "#fb-i-volley")
    };
    board.tell("fb-air", TEXT, air.into());
    board.tell("fb-air-key", TEXT, air.to_lowercase());
    board.tell("fb-air-icon", "href", icon.into());
    let chosen = match play.aim.map(|aim| aim.style()) {
        Some(Style::Curve) => "curve",
        Some(Style::Knuckle) => "knuckle",
        Some(Style::Drive) => "drive",
        _ => "",
    };
    board.tell("football-ui", "data-chosen", chosen.into());
    if game.happened.contains(&Event::Over) && !board.knows {
        board.knows = true;
        keep(PLAYED, "yes");
    }

    // The bar lies at the feet of whoever is shooting.
    let timing = match (play.aim, board.word) {
        (Some(aim), _) => Some(Timing::of(aim.fill())),
        (None, Some((timing, _))) => Some(timing),
        (None, None) => None,
    };
    let who = game.body(if play.aim.is_some() {
        play.lead
    } else {
        board.shooter
    });
    let over = |who: &play::Body, up: f32| {
        let (camera, eye) = cameras.single().ok()?;
        let head = Vec3::new(who.at.x, up, who.at.y);
        let seen = camera.world_to_ndc(&GlobalTransform::from(*eye), head)?;
        let across = (seen.x * 50.0 + 50.0).clamp(8.0, 92.0);
        Some((across, (50.0 - seen.y * 50.0).clamp(10.0, 90.0)))
    };
    let place = over(&who, 0.0);
    // Whoever is played, whoever a pass would reach, and whoever of the others has the ball.
    let playing = play.phase == Phase::Play && game.replay.is_none();
    let rival = match play.holder {
        Holder::Feet(who) if play::side(who) == AWAY => Some(who),
        _ => None,
    };
    let mate = matches!(doing, "ball" | "keeper")
        .then(|| play.mate())
        .filter(|&who| play.human_number(who).is_none());
    for (id, who, up) in [
        (
            "fb-lead",
            Some(play.lead).filter(|&who| mate != Some(who)),
            1.92,
        ),
        ("fb-mate", mate, 1.52),
        ("fb-rival", rival, 1.52),
        ("fb-partner", play.partner(), 1.92),
    ] {
        let named = who
            .filter(|_| playing)
            .and_then(|who| Some((who, over(&game.body(who), up)?)))
            // Clamped, they are out of the picture.
            .filter(|(_, (across, down))| {
                (8.5..91.5).contains(across) && (10.5..89.5).contains(down)
            });
        board.hide_unless(id, named.is_some());
        if let Some((who, (across, down))) = named {
            let name = teams.name(who);
            let name = play
                .human_number(who)
                .map_or_else(|| name.into(), |number| format!("P{number} · {name}"));
            board.tell(id, TEXT, name);
            board.tell(id, "style", format!("left:{across:.2}%;top:{down:.2}%"));
        }
    }
    let live = game.replay.is_none();
    board.hide_unless("fb-meter", (timing.is_some() || wind > 0.0) && live);
    if wind > 0.0 && play.aim.is_none() {
        // A pass has power and no gold.
        let from = if play.asks_keeper() {
            play::keeper_of(HOME)
        } else {
            play.lead
        };
        if let Some((across, down)) = over(&game.body(from), 0.0) {
            let style = format!(
                "--x:{across:.2}%;top:{down:.2}%;--fill:{:.2}%",
                wind * 100.0
            );
            board.tell("fb-meter", "style", style);
        }
        board.tell("fb-meter", "data-zone", "pass".into());
        board.tell("fb-word", TEXT, "".into());
    } else if let Some(timing) = timing {
        if let Some((across, down)) = place {
            let percent = |fill: f32| (fill / play::GOOD.1).min(1.0) * 100.0;
            let style = format!(
                "--x:{across:.2}%;top:{down:.2}%;--fill:{:.2}%;--good:{:.2}%;--gold-start:{:.2}%;--gold-end:{:.2}%",
                percent(board.fill),
                percent(play::GOOD.0),
                percent(play::GOLD.0),
                percent(play::GOLD.1),
            );
            board.tell("fb-meter", "style", style);
        }
        board.tell("fb-meter", "data-zone", zone(timing).into());
        let said = play.aim.is_none();
        board.tell("fb-meter", "data-said", said.to_string());
        let words = if said { word(timing) } else { "" };
        board.tell("fb-word", TEXT, words.into());
    }
    #[cfg(target_arch = "wasm32")]
    free_kick::show(&mut board, &game, cameras.single().ok(), place);
    show_goal(&mut board, &game, &teams);

    // Goals have a banner of their own, and nothing is called out while one is shown again.
    let call = board
        .call
        .filter(|(call, _)| live && !matches!(call, Call::Goal | Call::Against));
    board.hide_unless("fb-call", call.is_some());
    if let Some((call, _)) = call {
        let [_, rival, _] = villagers::club_names(teams.club);
        board.tell("fb-call", TEXT, call.words(rival));
        let kind = match call {
            Call::FreeKick => "ours",
            Call::TheirFreeKick => "against",
            Call::Given(_) | Call::Caught | Call::Cheek | Call::Foul => "against",
            Call::Trick(_)
            | Call::Beaten
            | Call::Got(_)
            | Call::ShowOff
            | Call::Revenge
            | Call::Advantage => "ours",
            _ => "",
        };
        board.tell("fb-call", "data-call", kind.into());
    }
}

fn minutes(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Who scored for a side and when, everybody once, as a match report has it.
fn report(goals: &[(usize, u32)], side: usize, teams: &Teams) -> String {
    let mut lines: Vec<(usize, String)> = Vec::new();
    for &(who, second) in goals.iter().filter(|(who, _)| play::side(*who) == side) {
        let at = minutes(second);
        if let Some((_, line)) = lines.iter_mut().find(|(known, _)| *known == who) {
            *line += &format!(", {at}");
        } else {
            lines.push((who, format!("{} {at}", teams.name(who))));
        }
    }
    let lines: Vec<_> = lines.into_iter().map(|(_, line)| line).collect();
    lines.join("\n")
}

/// The banner a goal is given, and the camera it is seen on again.
fn show_goal(board: &mut Board, game: &Kickabout, teams: &Teams) {
    let score = game.now.goals.map(|goals| goals.to_string());
    let scored = match game.now.phase {
        Phase::Goal(who, since) if game.replay.is_none() && BANNER.contains(&since) => {
            Some(play::side(who))
        }
        _ => None,
    };
    board.hide_unless("fb-banner", scored.is_some());
    if let Some(side) = scored {
        let name = if side == HOME { "ours" } else { "theirs" };
        board.tell("fb-banner", "data-side", name.into());
        if let Some(&(who, second)) = board.goals.last() {
            board.tell("fb-banner-face", "style", face(teams, who));
            // The portrait is of the first farmer, not of one the player made.
            let own = who == 0 && look::head().is_some();
            board.tell("fb-banner", "data-own", if own { "yes" } else { "" }.into());
            board.tell("fb-banner-who", TEXT, teams.name(who).into());
            board.tell("fb-banner-when", TEXT, minutes(second));
        }
        let [ours, theirs] = score;
        board.tell("fb-banner-ours", TEXT, ours);
        board.tell("fb-banner-theirs", TEXT, theirs);
    }
    let after = matches!(game.now.phase, Phase::Goal(_, since) if since > BANNER.start);
    board.hide_unless("fb-skip", after || game.replay.is_some());
    board.hide_unless("fb-cam", game.replay.is_some());
    let Some(replay) = &game.replay else { return };
    let rewinds = replay.rewinds();
    let says = if rewinds { "rewind" } else { "play" };
    board.tell("fb-cam", "data-tape", says.into());
    let pace = if rewinds {
        "2x"
    } else if replay.zoom() > 0.0 {
        "1/4x"
    } else {
        "1/2x"
    };
    board.tell("fb-cam-pace", TEXT, pace.into());
    let time = replay.time();
    let time = format!("{}:{:04.1}", time as u32 / 60, time % 60.0);
    board.tell("fb-cam-time", TEXT, time);
    if let Some(&(who, second)) = board.goals.last() {
        board.tell("fb-cam-who", TEXT, teams.name(who).into());
        board.tell("fb-cam-when", TEXT, minutes(second));
    }
    let shown = format!("--shown:{:.3}", replay.share());
    board.tell("fb-cam-bar", "style", shown);
}

/// Where on the sheet of portraits somebody's is. The row after it has them cheering.
fn face(teams: &Teams, who: usize) -> String {
    let at = teams.sides[who].portrait();
    format!("--who:{};--row:{}", at % SHEET, at / SHEET * 2)
}

/// How many portraits lie side by side.
pub(super) const SHEET: usize = 10;

/// The faces of the ten on the card, by the numbers the match knows them by.
pub(super) const FACES: [&str; play::ALL] = [
    "fb-face-0",
    "fb-face-1",
    "fb-face-2",
    "fb-face-3",
    "fb-face-4",
    "fb-face-5",
    "fb-face-6",
    "fb-face-7",
    "fb-face-8",
    "fb-face-9",
];

/// What the card has for each club there is to play, in the order of [`RIVALS`].
pub(super) const CLUBS: [&str; RIVALS.len()] = [
    "fb-club-town",
    "fb-club-harbour",
    "fb-club-foundry",
    "fb-club-summit",
];

/// The button, face, name and gift of each place in the line-up.
pub(super) const LINE_UP: [[&str; 4]; PLACES] = [
    [
        "fb-place-0",
        "fb-place-0-face",
        "fb-place-0-name",
        "fb-place-0-gift",
    ],
    [
        "fb-place-1",
        "fb-place-1-face",
        "fb-place-1-name",
        "fb-place-1-gift",
    ],
    [
        "fb-place-2",
        "fb-place-2-face",
        "fb-place-2-name",
        "fb-place-2-gift",
    ],
    [
        "fb-place-3",
        "fb-place-3-face",
        "fb-place-3-name",
        "fb-place-3-gift",
    ],
];

/// What a line of the table has: itself, the crest, the cup, the name, and then its numbers.
pub(super) struct Line {
    pub(super) row: &'static str,
    crest: &'static str,
    pub(super) cup: &'static str,
    pub(super) name: &'static str,
    pub(super) numbers: [&'static str; 6],
}

macro_rules! line {
    ($at:literal) => {
        Line {
            row: concat!("fb-row-", $at),
            crest: concat!("fb-row-", $at, "-crest"),
            cup: concat!("fb-row-", $at, "-cup"),
            name: concat!("fb-row-", $at, "-name"),
            numbers: [
                concat!("fb-row-", $at, "-played"),
                concat!("fb-row-", $at, "-won"),
                concat!("fb-row-", $at, "-drawn"),
                concat!("fb-row-", $at, "-lost"),
                concat!("fb-row-", $at, "-goals"),
                concat!("fb-row-", $at, "-points"),
            ],
        }
    };
}
pub(super) const TABLE: [Line; RIVALS.len() + 1] =
    [line!(0), line!(1), line!(2), line!(3), line!(4)];

/// The table, the first at the top.
fn show_table(board: &mut Board, teams: &Teams) {
    for (row, line) in teams.league.table().iter().zip(&TABLE) {
        let [_, short, _] = villagers::club_names(row.club);
        board.tell(line.row, "data-club", row.club.into());
        board.tell(line.crest, "href", format!("#fb-crest-{}", row.club));
        board.hide_unless(line.cup, row.cup);
        board.tell(line.name, TEXT, short.into());
        let goals = match row.difference() {
            0 => "0".into(),
            more => format!("{more:+}").replace('-', "\u{2013}"),
        };
        let numbers = [
            row.played().to_string(),
            row.won.to_string(),
            row.drawn.to_string(),
            row.lost.to_string(),
            goals,
            row.points().to_string(),
        ];
        for (id, number) in line.numbers.into_iter().zip(numbers) {
            board.tell(id, TEXT, number);
        }
    }
}

/// Who plays, and in which colours.
fn show_teams(board: &mut Board, teams: &Teams) {
    let [name, short, tag] = villagers::club_names(teams.club);
    let color = villagers::club_color(teams.club);
    board.tell("football-ui", "style", format!("--theirs:{color}"));
    board.tell("football-ui", "data-club", teams.club.into());
    for id in ["fb-crest-score", "fb-crest-banner", "fb-crest-card"] {
        board.tell(id, "href", format!("#fb-crest-{}", teams.club));
    }
    for id in ["fb-tag-score", "fb-tag-banner"] {
        board.tell(id, TEXT, tag.into());
        board.tell(id, "title", name.into());
    }
    board.tell("fb-their-powers", "aria-label", format!("{name} power-ups"));
    board.tell("fb-card-club", TEXT, short.into());
    for (who, id) in FACES.into_iter().enumerate() {
        board.tell(id, "style", face(teams, who));
    }
    for (club, id) in RIVALS.into_iter().zip(CLUBS) {
        let yes = |is: bool| is.to_string();
        board.tell(id, "aria-checked", yes(club == teams.club));
        board.tell(id, "aria-disabled", yes(!teams.league.meets(club)));
        board.tell(id, "data-beaten", yes(teams.league.has_beaten(club)));
    }
    for (place, [button, portrait, name, gift]) in LINE_UP.into_iter().enumerate() {
        let who = place + 1;
        let spare = teams.league.has_spare(place);
        board.tell(button, "aria-disabled", (!spare).to_string());
        board.tell(portrait, "style", face(teams, who));
        board.tell(name, TEXT, teams.name(who).into());
        let good = teams.sides[who].gift().map_or("", play::Gift::name);
        board.tell(gift, TEXT, good.into());
    }
}

/// What a first win over a club changes.
fn news(teams: &Teams) -> String {
    let all = league::list(&league::recruits(teams.club));
    let more = if teams.league.is_champion() {
        "\nThe cup stands at your clubhouse."
    } else if teams.league.next() == RIVALS[RIVALS.len() - 1] {
        "\nSummit United will play you now."
    } else {
        ""
    };
    format!("{all} would join Blaze. Go and ask them.{more}")
}

/// The card a match starts, waits and ends on, with how hard the other side plays.
fn show_card(board: &mut Board, game: &Kickabout, teams: &Teams) {
    board.hide_unless("fb-card", game.card.is_some());
    let Some(card) = game.card else { return };
    board.hide_unless("fb-table", game.panel == super::Panel::Table);
    show_table(board, teams);
    let [ours, theirs] = game.now.goals;
    let [_, rival, _] = villagers::club_names(teams.club);
    let (title, go) = match card {
        Card::Start => (format!("Blaze v {rival}"), "Kick off"),
        Card::Paused => ("Paused".into(), "Play on"),
        Card::Over if ours > theirs && teams.news && teams.league.is_champion() => {
            ("CHAMPIONS!".into(), "Rematch")
        }
        Card::Over if ours > theirs => ("BLAZE WIN!".into(), "Rematch"),
        Card::Over if ours < theirs => (format!("{} WIN!", rival.to_uppercase()), "Rematch"),
        Card::Over => ("A DRAW!".into(), "Rematch"),
    };
    let title = match card {
        Card::Start if game.mode.drill().is_some() => format!("{} practice", game.mode.name()),
        Card::Over if game.mode.drill().is_some() => {
            format!("{} / 5", game.now.training.map_or(0, |drill| drill.score))
        }
        _ => title,
    };
    board.tell("fb-card-title", TEXT, title);
    let go = if card == Card::Start && game.mode.drill().is_some() {
        "Start drill"
    } else if game.card == Some(Card::Over) && game.mode.drill().is_some() {
        "Try again"
    } else {
        go
    };
    board.tell("fb-go-words", TEXT, go.into());
    board.hide_unless(
        "fb-card-score",
        card != Card::Start && game.mode.drill().is_none(),
    );
    board.tell("fb-card-ours", TEXT, ours.to_string());
    board.tell("fb-card-theirs", TEXT, theirs.to_string());
    for (id, side) in [("fb-ours-by", HOME), ("fb-theirs-by", AWAY)] {
        let report = report(&board.goals, side, teams);
        board.tell(id, TEXT, report);
    }
    let practice = game.mode.drill().is_some();
    board.hide_unless("fb-card-by", !board.goals.is_empty() && !practice);
    let told = card == Card::Over && teams.news && !practice;
    board.hide_unless("fb-news", told);
    board.tell(
        "fb-news",
        TEXT,
        if told { news(teams) } else { String::new() },
    );
    board.hide_unless("fb-clubs", card != Card::Paused && !practice);
    // With nobody on the bench there is nothing to choose.
    let bench = (0..PLACES).any(|place| teams.league.has_spare(place));
    board.hide_unless("fb-line-up", card == Card::Start && bench && !practice);
    let own = if look::head().is_some() { "yes" } else { "" };
    board.tell("football-ui", "data-own", own.into());
    let kind = match card {
        Card::Start => "start",
        Card::Paused => "paused",
        Card::Over if ours > theirs => "won",
        Card::Over if ours < theirs => "lost",
        Card::Over => "drawn",
    };
    board.tell("fb-card", "data-card", kind.into());
    for (level, id) in Level::ALL
        .into_iter()
        .zip(["fb-easy", "fb-normal", "fb-hard", "fb-legend"])
    {
        let chosen = level == game.now.level;
        board.tell(id, "aria-checked", chosen.to_string());
    }
}

pub(super) const BIND_IDS: [&str; 12] = [
    "fb-bind-0",
    "fb-bind-1",
    "fb-bind-2",
    "fb-bind-3",
    "fb-bind-4",
    "fb-bind-5",
    "fb-bind-6",
    "fb-bind-7",
    "fb-bind-8",
    "fb-bind-9",
    "fb-bind-10",
    "fb-bind-11",
];
pub(super) const MODE_IDS: [&str; 6] = [
    "fb-mode-season",
    "fb-mode-shooting",
    "fb-mode-passing",
    "fb-mode-tackling",
    "fb-mode-coop",
    "fb-mode-free-kick",
];
fn show_matchday(board: &mut Board, game: &Kickabout, teams: &Teams, controls: &Controls) {
    if game.mode == Mode::FreeKick && game.card == Some(Card::Start) {
        board.tell("fb-card-title", TEXT, "Free-kick challenge".into());
    }
    use super::{Mode, Panel, settings::ACTIONS};
    let [_, rival, _] = villagers::club_names(teams.club);
    let panel = match game.panel {
        Panel::Match => "match",
        Panel::Table => "table",
        Panel::Controls => "controls",
        Panel::Modes => "modes",
    };
    board.tell("fb-card", "data-panel", panel.into());
    if game.panel != Panel::Match {
        board.tell(
            "fb-card-title",
            TEXT,
            match game.panel {
                Panel::Table => "Valley League",
                Panel::Controls => "Controls",
                Panel::Modes => "Match mode",
                Panel::Match => "",
            }
            .into(),
        );
    }
    board.tell("football-ui", "data-mode", game.mode.code().into());
    if game.mode != Mode::Season {
        board.tell(
            "football-ui",
            "data-novice",
            if game.profile.played_modes & (1 << game.mode as u8) == 0 {
                "yes"
            } else {
                ""
            }
            .into(),
        );
    }
    let history = game.profile.rivalry(teams.club);
    board.hide_unless(
        "fb-rivalry",
        history.played > 0 && game.card != Some(Card::Over) && game.mode.drill().is_none(),
    );
    board.tell(
        "fb-rivalry",
        TEXT,
        format!(
            "Last meeting: Blaze {}–{} {} · {} played",
            history.last[0], history.last[1], rival, history.played
        ),
    );
    board.tell("fb-mode-text", TEXT, game.mode.name().into());
    board.tell(
        "fb-session",
        TEXT,
        if game.now.training.is_some() {
            format!(
                "{} · {}",
                game.session_text(),
                minutes(game.now.clock.ceil() as u32)
            )
        } else {
            game.session_text()
        },
    );
    board.tell(
        "fb-progress",
        TEXT,
        if game.mode.drill().is_some() {
            format!(
                "Best {}/5",
                if game.mode == Mode::FreeKick {
                    game.profile.free_kick_best
                } else {
                    game.profile.best[game.mode.drill().unwrap_or(0)]
                }
            )
        } else {
            String::new()
        },
    );
    board.hide_unless("fb-progress", game.mode.drill().is_some());
    for (i, mode) in Mode::ALL.into_iter().enumerate() {
        board.tell(MODE_IDS[i], "aria-checked", (game.mode == mode).to_string());
    }
    for (i, action) in ACTIONS.into_iter().enumerate() {
        let key = controls.options.label(i);
        board.tell(BIND_IDS[i], TEXT, format!("{action} · {key}"));
    }
    board.tell(
        "fb-binding",
        TEXT,
        game.remapping.map_or(String::new(), |i| {
            format!("Press a key for {} · Esc cancels", ACTIONS[i])
        }),
    );
    board.hide_unless("fb-binding", game.remapping.is_some());
    board.tell(
        "fb-assist",
        TEXT,
        format!(
            "Aim assist {}",
            if controls.options.assist { "On" } else { "Off" }
        ),
    );
    board.tell(
        "fb-motion",
        TEXT,
        format!(
            "Motion {}",
            if wants_less_motion() {
                "System"
            } else if game.steady {
                "Reduced"
            } else {
                "Full"
            }
        ),
    );
    board.tell(
        "fb-motion",
        "disabled",
        if wants_less_motion() { "yes" } else { "" }.into(),
    );
    board.tell(
        "fb-flashes",
        TEXT,
        format!(
            "Effects {}",
            if controls.options.flashes {
                "Full"
            } else {
                "Reduced"
            }
        ),
    );
    board.tell("fb-problem", TEXT, game.problem.into());
    board.hide_unless("fb-problem", !game.problem.is_empty());
    let ours = game.now.stats[HOME];
    let theirs = game.now.stats[AWAY];
    board.tell(
        "fb-stats",
        TEXT,
        format!(
            "Shots {}–{} · Saves {}–{} · Ball wins {}–{}",
            ours.shots, theirs.shots, ours.saves, theirs.saves, ours.wins, theirs.wins
        ),
    );
    board.hide_unless(
        "fb-stats",
        game.card == Some(Card::Over) && game.mode.drill().is_none(),
    );
    let intro = game.card.is_none() && game.intro > 0.0 && game.now.training.is_none();
    board.hide_unless("fb-intro", intro);
    board.tell(
        "fb-intro",
        TEXT,
        format!(
            "Blaze v {}\n{} · {}\n{}",
            rival,
            rival,
            game.now.tactic.name(),
            (play::FIVE..play::ALL - 1)
                .map(|who| teams.name(who))
                .collect::<Vec<_>>()
                .join(" · ")
        ),
    );
    board.hide_unless(
        "fb-session",
        game.mode.drill().is_some() && game.card.is_none() && game.replay.is_none(),
    );
    board.tell(
        "fb-objective",
        TEXT,
        match game.mode {
            Mode::Shooting => "Finish in the marked corner".into(),
            Mode::Passing => "Find the marked teammate".into(),
            Mode::Tackling => "Win the ball first".into(),
            Mode::FreeKick => format!("Marked corner · {}", game.now.free_kick_description()),
            _ => String::new(),
        },
    );
    board.hide_unless(
        "fb-objective",
        game.mode.drill().is_some() && game.card.is_none(),
    );
    let custom = controls.options.custom
        || controls.gamepad
        || matches!(game.mode, Mode::Coop | Mode::FreeKick);
    board.tell(
        "football-ui",
        "data-custom",
        if custom { "yes" } else { "" }.into(),
    );
    let hint = if game.mode == Mode::FreeKick {
        free_kick_keys(controls)
    } else if controls.gamepad {
        "A Pass · B Shoot · X Through · Y Lob · LB Trick · RB Dash · Left stick click: run"
            .to_owned()
    } else if game.mode == Mode::Coop {
        format!(
            "P1: {}{}{}{} · {} pass · {} shoot · {} slide · {} switch · {} run | P2: Arrows · Num0 pass · Num1 shoot · Num2 slide · Num3 switch · Num5 dash",
            controls.options.label(0),
            controls.options.label(2),
            controls.options.label(1),
            controls.options.label(3),
            controls.options.label(4),
            controls.options.label(6),
            controls.options.label(5),
            controls.options.label(7),
            controls.options.label(11)
        )
    } else if controls.options.custom {
        ACTIONS
            .iter()
            .enumerate()
            .map(|(i, action)| format!("{} {action}", controls.options.label(i)))
            .collect::<Vec<_>>()
            .join(" · ")
    } else {
        String::new()
    };
    board.tell("fb-custom-keys", TEXT, hint);
    board.tell("fb-controls-help", TEXT, "Gamepad: A pass, B shoot, X through/slide, Y lob/switch, LB trick, RB dash, left stick click calls a run. P2 keyboard: arrows and Num0–7.".into());
}

/// Where the level last played is kept, and whether a match has been played at all.
const LEVEL: &str = "bevyhorde.football-level";
const PLAYED: &str = "bevyhorde.football-played";

fn free_kick_keys(controls: &Controls) -> String {
    use super::controls::Hands;
    let keys = if controls.gamepad {
        ["Stick up/down", "B", "Y", "LB", "X"].map(str::to_owned)
    } else if controls.options.custom {
        [
            format!(
                "{}/{}",
                controls.options.label(0),
                controls.options.label(1)
            ),
            controls.options.label(6),
            controls.options.label(7),
            controls.options.label(8),
            controls.options.label(5),
        ]
    } else if controls.hands == Hands::Letters {
        ["W/S", "K", "L", "I", "U"].map(str::to_owned)
    } else {
        ["Up/Down", "D", "A", "F", "W"].map(str::to_owned)
    };
    let [aim, shoot, curve, _knuckle, drive] = keys;
    format!(
        "{aim} Aim · Hold {shoot} Power · {curve} Curve · {drive} Low · Tap {shoot} at contact: Knuckle"
    )
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub(super) fn kept(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    return storage()?.get_item(name).ok()?;
    #[cfg(not(target_arch = "wasm32"))]
    crate::desktop_settings::kept(name)
}

pub(super) fn keep(name: &str, value: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(kept) = storage() {
        // Not kept, it is only asked or told again.
        let _ = kept.set_item(name, value);
    }
    #[cfg(not(target_arch = "wasm32"))]
    crate::desktop_settings::keep(name, value);
}

/// The level last played, or an even one.
pub(crate) fn last_level() -> Level {
    match kept(LEVEL).and_then(|name| Asked::named(&name)) {
        Some(Asked::Level(level)) => level,
        _ => Level::default(),
    }
}

pub(crate) fn keep_level(level: Level) {
    keep(LEVEL, &level.name().to_lowercase());
}

/// Whether whoever plays has asked their computer for less motion.
pub(crate) fn wants_less_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| {
                window
                    .match_media("(prefers-reduced-motion: reduce)")
                    .ok()?
            })
            .is_some_and(|query| query.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    crate::desktop_settings::calm()
}

#[cfg(target_arch = "wasm32")]
fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

#[cfg(target_arch = "wasm32")]
fn write(id: &str, attribute: &str, value: &str) {
    let Some(element) = element(id) else { return };
    match attribute {
        TEXT => element.set_text_content(Some(value)),
        HIDDEN | "disabled" if value.is_empty() => {
            let _ = element.remove_attribute(attribute);
        }
        _ => {
            let _ = element.set_attribute(attribute, value);
        }
    }
}

/// Without a page there is nowhere to write.
#[cfg(not(target_arch = "wasm32"))]
fn write(_: &str, _: &str, _: &str) {}

/// Takes all of it off the page.
pub(crate) fn hide() {
    write("football-ui", HIDDEN, "yes");
}

/// What was clicked on the page since this was last asked.
#[cfg(target_arch = "wasm32")]
pub(crate) fn asked(_: &mut Board) -> Option<Asked> {
    let page = element("football-ui")?;
    let name = page.get_attribute("data-command")?;
    let _ = page.remove_attribute("data-command");
    Asked::named(&name)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn asked(board: &mut Board) -> Option<Asked> {
    board.asked.take()
}

/// What the thumbs do on the page.
pub(super) fn touched() -> Touch {
    #[cfg(target_arch = "wasm32")]
    if let Some(page) = element("football-ui") {
        let said = |name| page.get_attribute(name).unwrap_or_default();
        let touch = Touch {
            stick: super::controls::stick(&said("data-stick")),
            held: said("data-held"),
            tapped: said("data-tapped"),
        };
        let _ = page.remove_attribute("data-tapped");
        return touch;
    }
    Touch::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_kick_guide_tracks_custom_bindings_and_gamepad() {
        let mut controls = Controls::default();
        controls.options.bind(6, "KeyH");
        assert!(free_kick_keys(&controls).contains("Hold H Power"));
        controls.gamepad = true;
        let guide = free_kick_keys(&controls);
        assert!(guide.contains("Hold B Power"));
        assert!(guide.contains("X Low"));
    }
    #[test]
    fn fouls_call_advantage_for_the_side_with_the_ball() {
        assert_eq!(Call::of(Event::Foul(0)), Some(Call::Foul));
        assert_eq!(Call::of(Event::Foul(5)), Some(Call::Advantage));
        assert!(Call::Goal.weight() > Call::Advantage.weight());
        assert!(Call::of(Event::SlideMiss(0)).is_none());
    }

    #[test]
    fn a_goal_is_booked_once_and_a_rematch_starts_afresh() {
        let mut board = Board::default();
        let mut play = play::Play::new(1, Level::Normal);
        for (goals, who) in [([1, 0], 1), ([1, 1], 5)] {
            (play.goals, play.phase) = (goals, Phase::Goal(who, 0.0));
            board.book(&play);
            board.book(&play);
        }
        assert_eq!(board.goals, [(1, 0), (5, 0)]);
        board.book(&play::Play::new(2, Level::Normal));
        assert!(board.goals.is_empty());
    }

    #[test]
    fn a_report_names_everybody_once() {
        let teams = Teams::new(default(), "town");
        let goals = [(0, 7), (5, 20), (1, 31), (0, 65)];
        assert_eq!(report(&goals, HOME, &teams), "Farmer 0:07, 1:05\nKaia 0:31");
        assert_eq!(report(&goals, AWAY, &teams), "Rafi 0:20");
        assert_eq!(report(&[], HOME, &teams), "");
    }

    #[test]
    fn the_other_side_is_called_by_its_name() {
        assert_eq!(Call::Against.words("Rovers"), "ROVERS SCORE");
        assert_eq!(Call::Got(Power::Frost).words("Town"), "TOWN FROZEN!");
        assert_eq!(Call::Goal.words("Town"), "GOAL!");
    }

    #[test]
    fn a_first_win_names_who_may_be_asked_to_join() {
        let mut teams = Teams::new(default(), "harbour");
        teams.league.beat("harbour");
        assert_eq!(
            news(&teams),
            "Marina, Finn and Boone would join Blaze. Go and ask them."
        );
        for club in ["town", "foundry"] {
            teams.league.beat(club);
        }
        assert!(news(&teams).ends_with("Summit United will play you now."));
        teams.league.beat("summit");
        assert!(news(&teams).ends_with("The cup stands at your clubhouse."));
    }

    #[test]
    fn a_goal_is_called_over_the_post_it_went_in_off() {
        let mut board = Board::default();
        let shot = play::Play::new(1, Level::Normal).shot;
        board.hear(&[Event::Shot(Timing::Gold)], shot, 0.02);
        assert_eq!(board.word.map(|(word, _)| word), Some(Timing::Gold));
        board.hear(&[Event::Post], shot, 0.02);
        board.hear(&[Event::Goal(HOME)], shot, 0.02);
        board.hear(&[Event::Post], shot, 0.02);
        assert_eq!(board.call.map(|(call, _)| call), Some(Call::Goal));
        for _ in 0..80 {
            board.hear(&[], shot, 0.02);
        }
        assert_eq!((board.call, board.word), (None, None));
    }
}
