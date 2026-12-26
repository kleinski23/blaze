//! Football on the village green: a kickabout for two against a keeper. It has its own state,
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
use play::{Body, Event, Input, Play, STEP, Timing};
#[cfg(test)]
pub(crate) use squad::CLIPS;

pub(crate) struct Football;

/// A shot struck on gold holds the picture still for this long, so it is felt.
const FREEZE: f32 = 0.055;
/// How many of the ball's last places are kept, one a step.
const TRAIL: usize = 14;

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
}

impl Kickabout {
    fn new(seed: u32) -> Self {
        let play = Play::new(seed);
        Self {
            before: play.clone(),
            now: play,
            owed: 0.0,
            freeze: 0.0,
            happened: Vec::new(),
            trail: Vec::new(),
        }
    }

    /// Plays on for `dt` seconds. Says whether that came to a step at all.
    fn play(&mut self, dt: f32, input: Input) -> bool {
        self.happened.clear();
        // A frame longer than this is a hitch, and is not made up for.
        let dt = dt.min(0.12);
        let still = self.freeze.min(dt);
        self.freeze -= still;
        self.owed += dt - still;
        let mut stepped = false;
        while self.owed >= STEP && self.freeze == 0.0 {
            self.owed -= STEP;
            self.before.clone_from(&self.now);
            self.now.step(input);
            stepped = true;
            self.happened.extend(&self.now.events);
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

    /// How far time has got from the last step toward the next.
    fn share(&self) -> f32 {
        (self.owed / STEP).clamp(0.0, 1.0)
    }

    /// One of the two on the team, or the keeper, as they should be drawn now.
    fn body(&self, who: usize) -> Body {
        let pick = |play: &Play| play.team.get(who).copied().unwrap_or(play.keeper);
        pick(&self.before).toward(&pick(&self.now), self.share())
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
                (stage::set, stage::hang, squad::enter, marks::lay),
            )
                .chain(),
        )
        .add_systems(OnExit(Session::Pitch), pack_up)
        .add_systems(
            Update,
            on_the_pitch(
                (
                    controls::read,
                    run.run_if(startup::playing),
                    (squad::place, stage::follow, stage::billow, stage::hush),
                    (squad::animate, marks::show, marks::streak),
                    hud::show,
                    leave.run_if(startup::playing),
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

fn kick_off(mut commands: Commands, time: Res<Time<Real>>) {
    // Another game every time, but one a test can play again.
    let seed = (time.elapsed_secs() * 1000.0) as u32 ^ 0x5eed;
    commands.insert_resource(Kickabout::new(seed));
    commands.init_resource::<Controls>();
    commands.init_resource::<hud::Board>();
}

fn run(time: Res<Time>, mut controls: ResMut<Controls>, mut game: ResMut<Kickabout>) {
    if game.play(time.delta_secs(), controls.input()) {
        controls.taken();
    }
}

fn leave(
    keys: Res<ButtonInput<KeyCode>>,
    farm: Option<Res<Aside>>,
    mut next: ResMut<NextState<Session>>,
) {
    if keys.just_pressed(KeyCode::Escape) || hud::asked_to_leave() {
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
            let mut game = Kickabout::new(2);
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
        let mut game = Kickabout::new(2);
        game.now.team[0].at = Vec2::new(6.0, 0.0);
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
}
