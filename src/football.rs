//! Football on the village green: five a side against the town. It has its own state,
//! opened by asking at the town's court (`court.rs`), and the farm waits out of sight meanwhile.
//!
//! The rules (`play.rs`, `ball.rs`, `field.rs`) know nothing of Bevy and step sixty times a
//! second. The rest only shows where they have got to.

mod ball;
mod controls;
pub(crate) mod court;
mod field;
mod hud;
mod marks;
mod paint;
mod pitch;
mod play;
mod sparks;
mod squad;
mod stage;
mod turf;

use bevy::{
    camera::visibility::VisibilitySystems, ecs::schedule::ScheduleConfigs,
    ecs::system::BoxedSystem, prelude::*, transform::TransformSystems,
};

use crate::{
    aside::Aside,
    character::join,
    grain,
    startup::{self, Session},
    still,
};
use controls::Controls;
use play::{Act, BICYCLE_CONTACT, Body, Event, Input, Level, Phase, Play, STEP, Timing};
#[cfg(test)]
pub(crate) use {play::ALL, squad::CLIPS};

pub(crate) struct Football;

/// A shot struck on gold holds the picture still for this long, so it is felt.
const FREEZE: f32 = 0.055;
/// How many of the ball's last places are kept, one a step.
const TRAIL: usize = 14;
/// How slowly time goes while somebody hangs in the air for a bicycle kick.
const SLOW: f32 = 0.42;
/// How long the end of a match is looked at before the card comes up.
const LINGER: f32 = 1.8;

/// The card in the middle, which stops play for as long as it is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Card {
    Start,
    Paused,
    Over,
}

/// The kickabout as it stands, with the step before, to draw what lies between them.
#[derive(Resource)]
pub(crate) struct Kickabout {
    before: Play,
    now: Play,
    /// Time gone by that has not been played yet.
    owed: f32,
    freeze: f32,
    /// What happened since the last frame.
    happened: Vec<Event>,
    /// Where the ball has been, the newest last.
    trail: Vec<Vec3>,
    card: Option<Card>,
    /// How hard the picture is being knocked about, and whether it may be.
    jolt: f32,
    steady: bool,
    /// Where a power was last picked up.
    collected: Vec2,
}

impl Kickabout {
    fn new(seed: u32, level: Level) -> Self {
        let play = Play::new(seed, level);
        Self {
            before: play.clone(),
            now: play,
            owed: 0.0,
            freeze: 0.0,
            happened: Vec::new(),
            trail: Vec::new(),
            card: None,
            jolt: 0.0,
            steady: false,
            collected: Vec2::ZERO,
        }
    }

    /// Plays on for `dt` seconds. Says whether that came to a step at all.
    fn play(&mut self, dt: f32, input: Input) -> bool {
        self.happened.clear();
        // A frame longer than this is a hitch, and is not made up for.
        let dt = dt.min(0.12);
        let still = self.freeze.min(dt);
        self.freeze -= still;
        self.jolt = (self.jolt - dt * 2.4).max(0.0);
        let hangs = |body: &Body| {
            body.act == Act::Bicycle && (0.10..BICYCLE_CONTACT + 0.06).contains(&body.since)
        };
        let pace = if self.now.bodies.iter().any(hangs) {
            SLOW
        } else {
            1.0
        };
        self.owed += (dt - still) * pace;
        let mut stepped = false;
        while self.owed >= STEP && self.freeze == 0.0 {
            self.owed -= STEP;
            self.before.clone_from(&self.now);
            self.now.step(input);
            stepped = true;
            self.happened.extend(&self.now.events);
            self.feel();
            if self.now.events.contains(&Event::Shot(Timing::Gold)) {
                self.freeze = FREEZE;
            }
            if self.trail.len() == TRAIL {
                self.trail.remove(0);
            }
            self.trail.push(self.now.ball.at);
        }
        stepped
    }

    /// What the last step does to the picture.
    fn feel(&mut self) {
        for event in &self.now.events {
            let jolt: f32 = match event {
                Event::Shot(_) if self.now.shot.fire => 0.9,
                Event::Shot(Timing::Gold) => 0.4,
                Event::Goal(_) => 0.8,
                Event::Post => 0.5,
                _ => 0.0,
            };
            if !self.steady {
                self.jolt = self.jolt.max(jolt);
            }
            if let Event::Power(..) = event {
                // It has gone from this step, but was still there in the one before.
                let gone = |pad: &&play::Pad| !self.now.pads.iter().any(|now| now.at == pad.at);
                if let Some(pad) = self.before.pads.iter().find(gone) {
                    self.collected = pad.at;
                }
            }
        }
    }

    /// How far time has got from the last step toward the next.
    fn share(&self) -> f32 {
        (self.owed / STEP).clamp(0.0, 1.0)
    }

    /// One of the players, as they should be drawn now.
    fn body(&self, who: usize) -> Body {
        self.before.bodies[who].toward(&self.now.bodies[who], self.share())
    }

    /// Where the ball should be drawn now.
    fn ball_at(&self) -> Vec3 {
        let (before, now) = (self.before.ball.at, self.now.ball.at);
        // Set down somewhere else, it does not fly there.
        if before.distance(now) > 1.0 {
            now
        } else {
            before.lerp(now, self.share())
        }
    }

    /// The same over the ground.
    fn ball(&self) -> Vec2 {
        self.ball_at().xz()
    }
}

/// Everything that runs on the pitch, and only there.
fn on_the_pitch<M>(
    systems: impl IntoScheduleConfigs<BoxedSystem, M>,
) -> ScheduleConfigs<BoxedSystem> {
    systems.run_if(in_state(Session::Pitch))
}

impl Plugin for Football {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<turf::Turf>::default(),
            MaterialPlugin::<turf::Blades>::default(),
            MaterialPlugin::<paint::Paint>::default(),
        ));
        app.add_systems(
            OnEnter(Session::Pitch),
            (
                kick_off,
                (
                    stage::set,
                    stage::hang,
                    squad::enter,
                    marks::lay,
                    sparks::lay,
                ),
            )
                .chain(),
        )
        .add_systems(OnExit(Session::Pitch), pack_up)
        .add_systems(
            Update,
            on_the_pitch(
                (
                    controls::read,
                    choose.run_if(startup::playing),
                    run.run_if(startup::playing),
                    (squad::place, stage::follow, stage::billow, stage::hush),
                    (squad::animate, marks::show, marks::streak, sparks::show),
                    hud::show,
                )
                    .chain(),
            ),
        )
        .add_systems(
            PostUpdate,
            on_the_pitch(paint::repaint)
                .after(still::join)
                .after(join::villagers)
                .before(grain::paint),
        )
        // Once the camera stands where it will be drawn from.
        .add_systems(
            PostUpdate,
            on_the_pitch(marks::face.after(TransformSystems::Propagate))
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Another game every time, but one a test can play again.
fn seed(time: &Time<Real>) -> u32 {
    (time.elapsed_secs() * 1000.0) as u32 ^ 0x5eed
}

fn kick_off(mut commands: Commands, time: Res<Time<Real>>) {
    let mut game = Kickabout::new(seed(&time), hud::last_level());
    game.card = Some(Card::Start);
    game.steady = hud::wants_less_motion();
    commands.insert_resource(game);
    commands.init_resource::<Controls>();
    commands.init_resource::<hud::Board>();
}

fn run(
    time: Res<Time>,
    mut controls: ResMut<Controls>,
    mut game: ResMut<Kickabout>,
    mut over: Local<f32>,
) {
    if game.card.is_some() {
        // Nothing new happens under it, and what is pressed is meant for the card.
        game.happened.clear();
        controls.taken();
        return;
    }
    *over = if game.now.phase == Phase::Over {
        *over + time.delta_secs()
    } else {
        0.0
    };
    if *over > LINGER {
        game.card = Some(Card::Over);
    }
    if game.play(time.delta_secs(), controls.input()) {
        controls.taken();
    }
}

/// Something asked for on the card, by key or by click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Kick off, play on, or play again.
    Go,
    Pause,
    Leave,
    Level(Level),
}

impl Asked {
    /// What the page calls it.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    fn named(name: &str) -> Option<Self> {
        let level = |level: &Level| level.name().eq_ignore_ascii_case(name);
        match name {
            "go" => Some(Self::Go),
            "pause" => Some(Self::Pause),
            "leave" => Some(Self::Leave),
            _ => Level::ALL.into_iter().find(level).map(Self::Level),
        }
    }

    fn pressed(keys: &ButtonInput<KeyCode>, card: Option<Card>, level: Level) -> Option<Self> {
        use KeyCode::{ArrowLeft, ArrowRight, Enter, Escape, NumpadEnter, Space};
        if keys.just_pressed(Escape) {
            return Some(match card {
                None => Self::Pause,
                Some(Card::Paused) => Self::Go,
                Some(Card::Start | Card::Over) => Self::Leave,
            });
        }
        card?;
        if keys.any_just_pressed([Enter, NumpadEnter, Space]) {
            return Some(Self::Go);
        }
        let now = level as usize;
        // Not A and D, which are still being tapped to lob and shoot when the whistle goes.
        let next = if keys.just_pressed(ArrowRight) {
            (now + 1).min(Level::ALL.len() - 1)
        } else if keys.just_pressed(ArrowLeft) {
            now.saturating_sub(1)
        } else {
            return None;
        };
        Some(Self::Level(Level::ALL[next]))
    }
}

impl Kickabout {
    /// Does what was asked of the card. Says whether that was to leave.
    fn answer(&mut self, asked: Asked, seed: u32) -> bool {
        match asked {
            Asked::Leave => return true,
            Asked::Pause if self.card.is_none() && self.now.phase != Phase::Over => {
                self.card = Some(Card::Paused);
            }
            Asked::Pause => {}
            Asked::Go if self.card == Some(Card::Over) => {
                *self = Self {
                    steady: self.steady,
                    ..Self::new(seed, self.now.level)
                };
            }
            Asked::Go => self.card = None,
            Asked::Level(level) => {
                self.now.level = level;
                hud::keep_level(level);
            }
        }
        false
    }
}

fn choose(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    farm: Option<Res<Aside>>,
    mut game: ResMut<Kickabout>,
    mut next: ResMut<NextState<Session>>,
) {
    let asked = hud::asked().or_else(|| Asked::pressed(&keys, game.card, game.now.level));
    let Some(asked) = asked else { return };
    if game.answer(asked, seed(&time)) {
        // Back to the court, unless the address led straight here.
        next.set(if farm.is_some() {
            Session::Yard
        } else {
            Session::SignIn
        });
    }
}

fn pack_up(mut commands: Commands) {
    hud::hide();
    commands.remove_resource::<Kickabout>();
    commands.remove_resource::<Controls>();
    commands.remove_resource::<hud::Board>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_plays_at_the_same_speed_however_often_it_is_drawn() {
        let input = Input {
            way: Vec2::X,
            ..default()
        };
        let place = |frames: u32| {
            let mut game = Kickabout::new(2, Level::Normal);
            for _ in 0..frames {
                game.play(1.5 / frames as f32, input);
            }
            game.body(0).at.x
        };
        let smooth = place(216);
        for frames in [15, 31, 45, 90] {
            assert!((place(frames) - smooth).abs() < 0.09, "{frames}");
        }
    }

    #[test]
    fn a_perfect_shot_holds_the_picture_for_a_moment() {
        let mut game = Kickabout::new(2, Level::Normal);
        game.now.bodies[0].at = Vec2::new(6.0, 0.0);
        game.now.ball = ball::Ball::resting(Vec2::new(6.5, 0.0));
        let mut held = 0.0;
        let mut struck = false;
        for _ in 0..240 {
            let shoot = held / play::FILL < 0.75;
            held += STEP;
            game.play(STEP, Input { shoot, ..default() });
            if game.happened.contains(&Event::Shot(Timing::Gold)) {
                struck = true;
                let at = game.ball_at();
                game.play(STEP, Input::default());
                assert_eq!(game.ball_at(), at);
            }
        }
        assert!(struck);
    }

    #[test]
    fn the_card_starts_stops_and_plays_again() {
        let mut game = Kickabout::new(2, Level::Easy);
        game.card = Some(Card::Start);
        assert!(!game.answer(Asked::Level(Level::Hard), 1));
        assert_eq!(game.card, Some(Card::Start));
        assert!(!game.answer(Asked::Go, 1));
        assert_eq!((game.card, game.now.level), (None, Level::Hard));
        game.answer(Asked::Pause, 1);
        assert_eq!(game.card, Some(Card::Paused));
        // Changed in the middle, the match goes on as it stood.
        game.now.goals = [2, 1];
        game.answer(Asked::Level(Level::Easy), 1);
        game.answer(Asked::Go, 1);
        assert_eq!((game.card, game.now.goals), (None, [2, 1]));
        game.card = Some(Card::Over);
        game.answer(Asked::Go, 1);
        assert_eq!((game.card, game.now.goals), (None, [0, 0]));
        assert_eq!(game.now.level, Level::Easy);
        assert!(game.answer(Asked::Leave, 1));
    }

    #[test]
    fn escape_never_throws_a_match_away_at_once() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Escape);
        let pressed = |card| Asked::pressed(&keys, card, Level::Normal);
        assert_eq!(pressed(None), Some(Asked::Pause));
        assert_eq!(pressed(Some(Card::Paused)), Some(Asked::Go));
        assert_eq!(pressed(Some(Card::Over)), Some(Asked::Leave));
        assert_eq!(Asked::named("legend"), Some(Asked::Level(Level::Legend)));
        assert_eq!(Asked::named("nothing"), None);
    }

    #[test]
    fn only_the_arrows_change_the_level() {
        let pressed = |key, level| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            Asked::pressed(&keys, Some(Card::Over), level)
        };
        let level = |level| Some(Asked::Level(level));
        assert_eq!(
            pressed(KeyCode::ArrowRight, Level::Normal),
            level(Level::Hard)
        );
        assert_eq!(pressed(KeyCode::ArrowLeft, Level::Easy), level(Level::Easy));
        for key in [KeyCode::KeyA, KeyCode::KeyD] {
            assert_eq!(pressed(key, Level::Normal), None);
        }
    }
}
