//! The score, the clock, the shot bar, the calls, the keys and the card that starts a match, drawn
//! by the page over the game.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    Asked, Card, Kickabout,
    controls::{Controls, Hands},
    play::{self, AWAY, Event, HOME, Holder, Level, Phase, Power, Style, Timing},
    replay,
};
use crate::world::YardCamera;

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
    Trick(Style),
    Saved,
    Held,
    Post,
    Out,
    ShowOff,
    Caught,
    /// The town got away with it.
    Cheek,
    Revenge,
}

impl Call {
    fn words(self) -> &'static str {
        match self {
            Self::Goal => "GOAL!",
            Self::Against => "TOWN SCORE",
            Self::Over => "FULL TIME",
            Self::Got(power) => name(power),
            Self::Given(Power::Fire) => "TOWN: FIRE SHOT",
            Self::Given(Power::Boots) => "TOWN: QUICK BOOTS",
            Self::Given(Power::Frost) => "YOU'RE FROZEN!",
            Self::Given(Power::Wall) => "TOWN: GIANT KEEPER",
            Self::Blocked => "BLOCKED!",
            Self::Won => "BALL WON!",
            Self::Trick(Style::Bicycle) => "BICYCLE KICK!",
            Self::Trick(Style::Knuckle) => "KNUCKLEBALL!",
            Self::Trick(Style::Header) => "HEADER!",
            Self::Trick(_) => "VOLLEY!",
            Self::Saved => "SAVED!",
            Self::Held => "KEEPER'S BALL",
            Self::Post => "OFF THE POST!",
            Self::Out => "OUT!",
            Self::ShowOff => "SHOW-OFF!",
            Self::Caught => "SERVES YOU RIGHT!",
            Self::Cheek => "THE CHEEK!",
            Self::Revenge => "NOT SO FUNNY NOW!",
        }
    }

    /// Which of two calls at once is made.
    fn weight(self) -> u8 {
        match self {
            Self::Over => 4,
            Self::Goal | Self::Against => 3,
            Self::Post | Self::Caught | Self::Revenge => 2,
            Self::Saved | Self::Held | Self::Blocked | Self::Got(_) | Self::Given(_) => 1,
            Self::ShowOff | Self::Cheek => 1,
            Self::Out | Self::Won | Self::Trick(_) => 0,
        }
    }

    fn of(event: Event) -> Option<Self> {
        Some(match event {
            Event::Goal(HOME) => Self::Goal,
            Event::Goal(_) => Self::Against,
            Event::Over => Self::Over,
            Event::Power(HOME, power) => Self::Got(power),
            Event::Power(_, power) => Self::Given(power),
            Event::Block => Self::Blocked,
            Event::Steal(HOME) => Self::Won,
            Event::Save(false) => Self::Saved,
            Event::Save(true) => Self::Held,
            Event::Post => Self::Post,
            Event::Out => Self::Out,
            Event::ShowOff(HOME) => Self::ShowOff,
            Event::ShowOff(_) => Self::Cheek,
            Event::Caught(HOME) => Self::Caught,
            Event::Caught(_) => Self::Revenge,
            _ => return None,
        })
    }
}

fn name(power: Power) -> &'static str {
    match power {
        Power::Fire => "FIRE SHOT!",
        Power::Boots => "QUICK BOOTS!",
        Power::Frost => "TOWN FROZEN!",
        Power::Wall => "GIANT KEEPER!",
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
    call: Option<(Call, f32)>,
    word: Option<(Timing, f32)>,
    /// Who of the player's side shot last.
    shooter: usize,
    /// How full the bar was when the shot went, to leave it standing under the word.
    fill: f32,
    /// What each part of the page was last told, so nothing is told twice.
    told: HashMap<(&'static str, &'static str), String>,
}

impl Board {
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

    fn tell(&mut self, id: &'static str, attribute: &'static str, value: String) {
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
const HIDDEN: &str = "hidden";
const TEXT: &str = "text";

pub(crate) fn show(
    game: Res<Kickabout>,
    controls: Res<Controls>,
    time: Res<Time>,
    cameras: Query<(&Camera, &Transform), With<YardCamera>>,
    mut board: ResMut<Board>,
) {
    board.hear(&game.happened, game.now.shot, time.delta_secs());
    let play = &game.now;
    if let Some(aim) = play.aim {
        board.fill = aim.fill();
    }
    if play::side(play.shot.who) == HOME {
        board.shooter = play.shot.who;
    }
    let [ours, theirs] = play.goals;
    board.tell("fb-ours", TEXT, ours.to_string());
    board.tell("fb-theirs", TEXT, theirs.to_string());
    let left = play.clock.ceil() as u32;
    board.tell("fb-clock", "data-urgent", (left <= 10).to_string());
    board.tell("fb-clock", TEXT, format!("{}:{:02}", left / 60, left % 60));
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
        if share > 0.0 {
            // In steps no finer than anybody sees.
            board.tell(id, "style", format!("--left:{:.2}", share));
        }
    }
    show_card(&mut board, &game);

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

    // The bar hangs over whoever is shooting.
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
    let place = over(&who, 2.10);
    // Who a pass would reach.
    let mate = (doing == "ball")
        .then(|| over(&game.body(play.mate()), 1.55))
        .flatten()
        // Clamped, they are out of the picture.
        .filter(|(across, _)| (8.5..91.5).contains(across));
    board.hide_unless("fb-pass", mate.is_some());
    if let Some((across, down)) = mate {
        board.tell(
            "fb-pass",
            "style",
            format!("left:{across:.2}%;top:{down:.2}%"),
        );
    }
    // A call takes the place of whatever would lie under it.
    let foot = match board.call {
        Some(_) => 30.0,
        None => 0.0,
    };
    let clear = play.aim.is_some() || place.is_some_and(|(_, down)| down > foot);
    board.hide_unless("fb-meter", timing.is_some() && clear);
    if let Some(timing) = timing {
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
    let live = game.replay.is_none();
    show_goal(&mut board, &game);

    // Goals have a banner of their own, and nothing is called out while one is shown again.
    let call = board
        .call
        .filter(|(call, _)| live && !matches!(call, Call::Goal | Call::Against));
    board.hide_unless("fb-call", call.is_some());
    if let Some((call, _)) = call {
        board.tell("fb-call", TEXT, call.words().into());
        let kind = match call {
            Call::Given(_) | Call::Caught | Call::Cheek => "against",
            Call::Trick(_) | Call::Got(_) | Call::ShowOff | Call::Revenge => "ours",
            _ => "",
        };
        board.tell("fb-call", "data-call", kind.into());
    }
}

/// The banner a goal is given, and the camera it is seen on again.
fn show_goal(board: &mut Board, game: &Kickabout) {
    let score = game.now.goals.map(|goals| goals.to_string());
    let scored = match game.now.phase {
        Phase::Goal(who, since) if game.replay.is_none() && BANNER.contains(&since) => {
            Some(play::side(who))
        }
        _ => None,
    };
    board.hide_unless("fb-banner", scored.is_some());
    if let Some(side) = scored {
        let (words, name) = if side == HOME {
            ("GOAL!", "ours")
        } else {
            ("TOWN SCORE", "theirs")
        };
        board.tell("fb-banner", "data-side", name.into());
        board.tell("fb-banner-words", TEXT, words.into());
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
    let pace = if replay.pace() == replay::PACE.0 {
        "1/2x"
    } else {
        "1/4x"
    };
    board.tell("fb-cam-pace", TEXT, pace.into());
    board.tell("fb-cam-time", TEXT, format!("SP 0:{:04.1}", replay.time()));
    let shown = format!("--shown:{:.3}", replay.share());
    board.tell("fb-cam-bar", "style", shown);
}

/// The card a match starts, waits and ends on, with how hard the other side plays.
fn show_card(board: &mut Board, game: &Kickabout) {
    board.hide_unless("fb-card", game.card.is_some());
    let Some(card) = game.card else { return };
    let [ours, theirs] = game.now.goals;
    let (title, go) = match card {
        Card::Start => ("Blaze v Town", "Kick off"),
        Card::Paused => ("Paused", "Play on"),
        Card::Over if ours > theirs => ("BLAZE WIN!", "Rematch"),
        Card::Over if ours < theirs => ("TOWN WIN!", "Rematch"),
        Card::Over => ("A DRAW!", "Rematch"),
    };
    board.tell("fb-card-title", TEXT, title.into());
    board.tell("fb-go-words", TEXT, go.into());
    board.hide_unless("fb-card-score", card != Card::Start);
    board.tell("fb-card-ours", TEXT, ours.to_string());
    board.tell("fb-card-theirs", TEXT, theirs.to_string());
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

/// Where the level last played is kept.
#[cfg(target_arch = "wasm32")]
const KEPT: &str = "bevyhorde.football-level";

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// The level last played, or an even one.
pub(crate) fn last_level() -> Level {
    #[cfg(target_arch = "wasm32")]
    if let Some(name) = storage().and_then(|kept| kept.get_item(KEPT).ok()?)
        && let Some(Asked::Level(level)) = Asked::named(&name)
    {
        return level;
    }
    Level::default()
}

pub(crate) fn keep_level(level: Level) {
    #[cfg(target_arch = "wasm32")]
    if let Some(kept) = storage() {
        // Not kept, it only has to be chosen again.
        let _ = kept.set_item(KEPT, &level.name().to_lowercase());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = level;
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
    false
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
        HIDDEN if value.is_empty() => {
            let _ = element.remove_attribute(HIDDEN);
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
pub(crate) fn asked() -> Option<Asked> {
    let page = element("football-ui")?;
    let name = page.get_attribute("data-command")?;
    let _ = page.remove_attribute("data-command");
    Asked::named(&name)
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn asked() -> Option<Asked> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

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
