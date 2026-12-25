//! The score, the shot bar, the calls and the keys, drawn by the page over the game.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    Kickabout,
    controls::{Controls, Hands},
    play::{self, Event, Holder, Phase, Timing},
};
use crate::world::YardCamera;

/// How long a call stays up, and the word on how a shot was timed.
const CALL: f32 = 1.25;
const WORD: f32 = 0.75;
/// Shots after which nobody needs telling how to aim.
const LEARNT: u32 = 4;

/// Something called out over the pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Call {
    Goal,
    Saved,
    Held,
    Post,
    Out,
}

impl Call {
    fn words(self) -> &'static str {
        match self {
            Self::Goal => "GOAL!",
            Self::Saved => "SAVED!",
            Self::Held => "KEEPER'S BALL",
            Self::Post => "OFF THE POST!",
            Self::Out => "OUT!",
        }
    }

    /// Which of two calls at once is made.
    fn weight(self) -> u8 {
        match self {
            Self::Goal => 3,
            Self::Post => 2,
            Self::Saved | Self::Held => 1,
            Self::Out => 0,
        }
    }

    fn of(event: Event) -> Option<Self> {
        Some(match event {
            Event::Goal => Self::Goal,
            Event::Save(false) => Self::Saved,
            Event::Save(true) => Self::Held,
            Event::Post => Self::Post,
            Event::Out => Self::Out,
            Event::Pass | Event::Shot(_) | Event::Control | Event::Throw => return None,
        })
    }
}

fn word(timing: Timing) -> &'static str {
    match timing {
        Timing::Early => "Too early",
        Timing::Good => "Good",
        Timing::Gold => "Perfect!",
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
    /// How full the bar was when the shot went, to leave it standing under the word.
    fill: f32,
    /// What each part of the page was last told, so nothing is told twice.
    told: HashMap<(&'static str, &'static str), String>,
}

impl Board {
    fn hear(&mut self, events: &[Event], dt: f32) {
        let older = |age: f32| age + dt;
        self.call = self.call.map(|(call, age)| (call, older(age)));
        self.word = self.word.map(|(word, age)| (word, older(age)));
        self.call = self.call.filter(|(_, age)| *age < CALL);
        self.word = self.word.filter(|(_, age)| *age < WORD);
        for &event in events {
            if let Event::Shot(timing) = event {
                self.word = Some((timing, 0.0));
                // A new shot is a new story.
                self.call = None;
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
    board.hear(&game.happened, time.delta_secs());
    let play = &game.now;
    if let Some(aim) = play.aim {
        board.fill = aim.fill();
    }
    let goals = play.goals;
    board.tell("fb-goals", TEXT, goals.to_string());
    let shots = play.shots;
    let plural = |count: u32| if count == 1 { "" } else { "s" };
    let label = format!("goal{} from {shots} shot{}", plural(goals), plural(shots));
    board.tell("fb-shots", TEXT, label);

    let hands = match controls.hands {
        Hands::Arrows => "arrows",
        Hands::Letters => "letters",
    };
    board.tell("football-ui", "data-hands", hands.into());
    let doing = match (play.phase, play.holder) {
        (Phase::Goal(..), _) => "goal",
        _ if play.aim.is_some() => "aim",
        (_, Holder::Feet(who)) if who == play.lead => "ball",
        _ => "chase",
    };
    board.tell("football-ui", "data-doing", doing.into());

    // The bar hangs over whoever is shooting.
    let timing = match (play.aim, board.word) {
        (Some(aim), _) => Some(Timing::of(aim.fill())),
        (None, Some((timing, _))) => Some(timing),
        (None, None) => None,
    };
    let who = game.body(if play.aim.is_some() {
        play.lead
    } else {
        play.shooter()
    });
    let head = Vec3::new(who.at.x, 1.95, who.at.y);
    let place = cameras.single().ok().and_then(|(camera, eye)| {
        let seen = camera.world_to_ndc(&GlobalTransform::from(*eye), head)?;
        let across = (seen.x * 50.0 + 50.0).clamp(8.0, 92.0);
        Some((across, (50.0 - seen.y * 50.0).clamp(10.0, 90.0)))
    });
    // A call takes the place of whatever would lie under it.
    let foot = match board.call {
        Some((Call::Goal, _)) => 40.0,
        Some(_) => 30.0,
        None => 0.0,
    };
    let clear = play.aim.is_some() || place.is_some_and(|(_, down)| down > foot);
    board.hide_unless("fb-meter", timing.is_some() && clear);
    if let Some(timing) = timing {
        if let Some((across, down)) = place {
            let fill = (board.fill / play::GOOD.1).min(1.0);
            let style = format!("left:{across:.2}%;top:{down:.2}%;--fill:{fill:.3}");
            board.tell("fb-meter", "style", style);
        }
        board.tell("fb-meter", "data-zone", zone(timing).into());
        let said = play.aim.is_none();
        board.tell("fb-meter", "data-said", said.to_string());
        let words = if said { word(timing) } else { "" };
        board.tell("fb-word", TEXT, words.into());
    }
    board.hide_unless("fb-tip", play.aim.is_some() && play.shots < LEARNT);

    let call = board.call;
    board.hide_unless("fb-call", call.is_some());
    if let Some((call, _)) = call {
        board.tell("fb-call", TEXT, call.words().into());
        let big = if call == Call::Goal { "goal" } else { "" };
        board.tell("fb-call", "data-call", big.into());
    }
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

/// Whether the button to leave was pressed since this was last asked.
#[cfg(target_arch = "wasm32")]
pub(crate) fn asked_to_leave() -> bool {
    let Some(page) = element("football-ui") else {
        return false;
    };
    let asked = page.get_attribute("data-command").is_some();
    if asked {
        let _ = page.remove_attribute("data-command");
    }
    asked
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn asked_to_leave() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_goal_is_called_over_the_post_it_went_in_off() {
        let mut board = Board::default();
        board.hear(&[Event::Shot(Timing::Gold)], 0.02);
        assert_eq!(board.word.map(|(word, _)| word), Some(Timing::Gold));
        board.hear(&[Event::Post], 0.02);
        board.hear(&[Event::Goal], 0.02);
        board.hear(&[Event::Post], 0.02);
        assert_eq!(board.call.map(|(call, _)| call), Some(Call::Goal));
        for _ in 0..80 {
            board.hear(&[], 0.02);
        }
        assert_eq!((board.call, board.word), (None, None));
    }
}
