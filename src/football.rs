//! Football on the village green: five a side against one of the clubs of the valley. It has its own state,
//! opened by asking at the town's court (`court.rs`), and the farm waits out of sight meanwhile.
//!
//! The rules (`play.rs`, `ball.rs`, `field.rs`) know nothing of Bevy and step sixty times a
//! second. The rest only shows where they have got to.

mod ball;
#[cfg(not(target_arch = "wasm32"))]
mod caption;
mod controls;
pub(crate) mod court;
mod crowd;
mod field;
pub(crate) mod hud;
mod league;
mod marks;
mod matchday;
mod paint;
mod pitch;
mod play;
mod replay;
#[cfg(not(target_arch = "wasm32"))]
mod screen;
mod settings;
mod setup;
mod sound;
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
pub(crate) use league::{League, RIVALS, Terms};
use league::{PLACES, Starter};
use matchday::{Mode, Profile, Tactic};
use play::ALL;
use play::{Act, BICYCLE_CONTACT, Body, Event, Input, Level, Phase, Play, STEP, Timing};
use replay::{Reel, Replay};
use setup::Panel;
#[cfg(test)]
pub(crate) use squad::CLIPS;

pub(crate) struct Football;

/// A shot struck on gold holds the picture still for this long, so it is felt.
const FREEZE: f32 = 0.055;
/// How many of the ball's last places are kept, one a step.
const TRAIL: usize = 14;
/// How slowly time goes while somebody hangs in the air for a bicycle kick.
const SLOW: f32 = 0.42;
/// How long the end of a match is looked at before the card comes up.
const LINGER: f32 = 1.2;

/// The card in the middle, which stops play for as long as it is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Card {
    Start,
    Paused,
    Over,
}

/// Who plays whom, and how the valley stands. The farm gets its league back with every change.
#[derive(Resource, Clone)]
pub(crate) struct Teams {
    pub(crate) league: League,
    /// Who it is against.
    pub(crate) club: &'static str,
    pub(crate) sides: [Starter; ALL],
    /// Whether the last match was the first win over them.
    pub(crate) news: bool,
}

impl Teams {
    fn new(league: League, club: &'static str) -> Self {
        Self {
            sides: league.sides(club),
            league,
            club,
            news: false,
        }
    }

    /// Against somebody else, or with others.
    fn change(&mut self, club: &'static str) {
        *self = Self::new(self.league.clone(), club);
    }

    pub(crate) fn name(&self, who: usize) -> &'static str {
        self.sides[who].name()
    }

    /// Lets the match know how they play and what each of them is good at.
    fn brief(&self, play: &mut Play) {
        play.tactic = Tactic::of(self.club);
        play.gifts = league::gifts(&self.sides);
    }
}

/// The kickabout as it stands, with the step before, to draw what lies between them.
#[derive(Resource)]
pub(crate) struct Kickabout {
    before: Play,
    mode: Mode,
    panel: Panel,
    profile: Profile,
    original_profile: Option<String>,
    dirty_profile: bool,
    profile_blocked: bool,
    problem: &'static str,
    recorded: bool,
    remapping: Option<usize>,
    intro: f32,
    flashes: bool,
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
    /// The last of what was played, and the goal on it while that is shown again.
    reel: Reel,
    replay: Option<Replay>,
    /// Whether the page asked to get on with it.
    skip: bool,
}

impl Kickabout {
    fn new(seed: u32, level: Level) -> Self {
        let play = Play::new(seed, level);
        Self {
            mode: Mode::Season,
            panel: Panel::Match,
            profile: Profile::default(),
            original_profile: None,
            dirty_profile: false,
            profile_blocked: false,
            problem: "",
            recorded: false,
            remapping: None,
            intro: 1.4,
            flashes: true,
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
            reel: Reel::default(),
            replay: None,
            skip: false,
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
        let skips = std::mem::take(&mut self.skip);
        if self.replay.is_some() {
            self.roll(dt, skips, input);
            return true;
        }
        // The one with the ball at kick-off starts when they like.
        if self.now.awaits() && input == Input::default() && !self.now.second_active() {
            return false;
        }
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
            self.reel.keep(&self.now);
            self.happened.extend(&self.now.events);
            self.feel();
            if self.flashes && self.now.events.contains(&Event::Shot(Timing::Gold)) {
                self.freeze = FREEZE;
            }
            if self.trail.len() == TRAIL {
                self.trail.remove(0);
            }
            self.trail.push(self.now.ball.at);
            let celebrated = |play: &Play| matches!(play.phase, Phase::Goal(..));
            if celebrated(&self.before) && (skips || !celebrated(&self.now)) {
                self.show_again(input);
                break;
            }
        }
        stepped
    }

    /// Winds back to the goal that has just been celebrated.
    fn show_again(&mut self, input: Input) {
        while matches!(self.now.phase, Phase::Goal(..)) {
            self.now.resume();
        }
        self.now.release(input);
        self.replay = Replay::of(&mut self.reel, &self.now);
        self.trail.clear();
        self.happened.clear();
        self.owed = 0.0;
    }

    /// Shows a little more of the goal, or goes on with the match.
    fn roll(&mut self, dt: f32, skips: bool, input: Input) {
        let Some(replay) = &mut self.replay else {
            return;
        };
        // Whatever was held when it began has to be let go first.
        let skips = skips || replay.live.taps(input);
        replay.live.release(input);
        let Some(steps) = replay.run(dt).filter(|_| !skips) else {
            self.now.clone_from(&replay.live);
            if self.now.phase == Phase::Over {
                self.happened.push(Event::Over);
            }
            self.before.clone_from(&self.now);
            self.trail.clear();
            self.replay = None;
            self.owed = 0.0;
            return;
        };
        for index in steps {
            let step = replay.step(index);
            self.happened.extend(&step.events);
            if self.trail.len() == TRAIL {
                self.trail.remove(0);
            }
            self.trail.push(step.ball.at);
        }
        let (before, now, share) = replay.between();
        self.before.clone_from(before);
        self.now.clone_from(now);
        self.owed = share * STEP;
    }

    /// How fast time goes for what flies about.
    fn pace(&self) -> f32 {
        self.replay.as_ref().map_or(1.0, Replay::pace)
    }

    /// What the last step does to the picture.
    fn feel(&mut self) {
        for event in &self.now.events {
            let jolt: f32 = match event {
                Event::Shot(_) if self.now.shot.fire => 0.9,
                Event::Shot(Timing::Gold) => 0.4,
                Event::Shot(_) if self.now.shot.style == play::Style::Header => 0.32,
                Event::SlideHit => 0.28,
                Event::Goal(_) => 0.8,
                Event::Post => 0.5,
                Event::Caught(_) => 0.45,
                Event::Dash(who) if *who == self.now.lead => 0.18,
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
            MaterialPlugin::<turf::Backdrop>::default(),
            MaterialPlugin::<crowd::Crowd>::default(),
            MaterialPlugin::<paint::Paint>::default(),
        ));
        #[cfg(not(target_arch = "wasm32"))]
        {
            app.add_plugins(screen::ScreenPlugin)
                .init_resource::<caption::Faces>()
                .add_systems(OnEnter(Session::Pitch), screen::load)
                .add_systems(OnExit(Session::Pitch), screen::put_away);
        }
        app.add_systems(
            OnEnter(Session::Pitch),
            (
                kick_off,
                (
                    stage::set,
                    stage::hang,
                    marks::lay,
                    sparks::lay,
                    sound::load,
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
                    #[cfg(not(target_arch = "wasm32"))]
                    caption::click.run_if(startup::playing.and_then(at_hand)),
                    choose.run_if(startup::playing.and_then(at_hand)),
                    squad::change.run_if(resource_exists_and_changed::<Teams>),
                    crowd::flag.run_if(resource_exists_and_changed::<Teams>),
                    run.run_if(startup::playing),
                    sound::play.run_if(startup::playing),
                    (
                        squad::place,
                        stage::follow,
                        stage::open,
                        stage::billow,
                        crowd::cheer,
                    )
                        .chain(),
                    (squad::animate, marks::show, marks::streak, sparks::show),
                    hud::show,
                    #[cfg(not(target_arch = "wasm32"))]
                    (screen::show, caption::draw).chain(),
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

/// Whether the card is to be had, and not under the settings.
#[cfg(not(target_arch = "wasm32"))]
fn at_hand(hud: Option<Res<crate::farm::hud::Hud>>) -> bool {
    hud.is_none_or(|hud| !hud.adjusts())
}

#[cfg(target_arch = "wasm32")]
fn at_hand() -> bool {
    true
}

/// Another game every time, but one a test can play again.
fn seed(time: &Time<Real>) -> u32 {
    (time.elapsed_secs() * 1000.0) as u32 ^ 0x5eed
}

fn kick_off(mut commands: Commands, time: Res<Time<Real>>, farm: Option<Res<crate::farm::Farm>>) {
    let league = farm.as_ref().map(|farm| farm.league.clone());
    let league = league.unwrap_or_default();
    let club = farm.and_then(|farm| farm.rival);
    let club = club.unwrap_or_else(|| league.next());
    let teams = Teams::new(league, club);
    let mut game = Kickabout::new(seed(&time), hud::last_level());
    teams.brief(&mut game.now);
    commands.insert_resource(teams);
    game.card = Some(Card::Start);
    game.load_profile();
    let controls = Controls::load();
    game.steady = hud::wants_less_motion() || controls.options.calm;
    game.flashes = controls.options.flashes;
    game.now.assist = controls.options.assist;
    commands.insert_resource(game);
    commands.insert_resource(controls);
    commands.insert_resource(hud::Board::new());
}

fn run(
    time: Res<Time>,
    mut controls: ResMut<Controls>,
    mut game: ResMut<Kickabout>,
    mut teams: ResMut<Teams>,
    mut farm: Option<ResMut<crate::farm::Farm>>,
    mut over: Local<f32>,
    mut retry_save: Local<f32>,
) {
    game.result(teams.club);
    *retry_save -= time.delta_secs();
    if *retry_save <= 0.0 {
        game.save_profile();
        if controls.dirty_options && controls.options.save() {
            controls.dirty_options = false;
            if game.problem == settings::SAVE_FAILED {
                game.problem = "";
            }
        }
        *retry_save = 2.0;
    }
    controls.coop = game.mode == Mode::Coop;
    game.now.assist = controls.options.assist;
    game.steady = controls.options.calm || hud::wants_less_motion();
    game.flashes = controls.options.flashes;
    if game.card.is_some() {
        // Nothing new happens under it, and what is pressed is meant for the card.
        game.happened.clear();
        controls.taken();
        return;
    }
    *over = if game.now.phase == Phase::Over && game.replay.is_none() {
        *over + time.delta_secs()
    } else {
        0.0
    };
    if *over > LINGER {
        game.card = Some(Card::Over);
        if game.mode.drill().is_some() {
            return;
        }
        let [ours, theirs] = game.now.goals;
        // Nobody has to be drawn again for it.
        let teams = teams.bypass_change_detection();
        teams.news = teams.league.record(teams.club, [ours, theirs]);
        if let Some(farm) = &mut farm {
            farm.league = teams.league.clone();
            if ours > theirs {
                farm.won_match();
            }
        }
    }
    let input = controls.input();
    let second = controls.second();
    game.now.second_input(second);
    if input != Input::default() || second != Input::default() {
        game.intro = 0.0;
    } else {
        game.intro = (game.intro - time.delta_secs()).max(0.0);
    }
    if game.play(time.delta_secs(), input) {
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
    /// Get on with it, after a goal.
    Skip,
    Level(Level),
    /// Play this one of [`RIVALS`] instead.
    Meet(usize),
    /// Put somebody else in this place beside the farmer.
    Swap(usize),
    Mode(Mode),
    Technique(play::Style),
    Modes,
    Table,
    Controls,
    Back,
    Bind(usize),
    Assist,
    Motion,
    Flashes,
    /// The farm's settings, over the card.
    #[cfg(not(target_arch = "wasm32"))]
    Settings,
    DefaultKeys,
    Navigate,
}

impl Asked {
    /// What the page calls it.
    fn named(name: &str) -> Option<Self> {
        let level = |level: &Level| level.name().eq_ignore_ascii_case(name);
        match name {
            "go" => Some(Self::Go),
            "pause" => Some(Self::Pause),
            "leave" => Some(Self::Leave),
            "skip" => Some(Self::Skip),
            _ if RIVALS.contains(&name) => {
                RIVALS.iter().position(|club| *club == name).map(Self::Meet)
            }
            _ if name.starts_with("place-") => name["place-".len()..]
                .parse()
                .ok()
                .filter(|place| *place < PLACES)
                .map(Self::Swap),
            "free-normal" => Some(Self::Technique(play::Style::Curl)),
            "free-curve" => Some(Self::Technique(play::Style::Curve)),
            "free-low" => Some(Self::Technique(play::Style::Drive)),
            "modes" => Some(Self::Modes),
            "table" => Some(Self::Table),
            "controls" => Some(Self::Controls),
            "back" => Some(Self::Back),
            "assist" => Some(Self::Assist),
            "motion" => Some(Self::Motion),
            "flashes" => Some(Self::Flashes),
            #[cfg(not(target_arch = "wasm32"))]
            "settings" => Some(Self::Settings),
            "default-keys" => Some(Self::DefaultKeys),
            _ if name.starts_with("mode-") => Mode::named(&name[5..]).map(Self::Mode),
            _ if name.starts_with("bind-") => name[5..]
                .parse::<usize>()
                .ok()
                .filter(|&i| i < settings::ACTIONS.len())
                .map(Self::Bind),
            _ => Level::ALL.into_iter().find(level).map(Self::Level),
        }
    }

    fn pressed(keys: &ButtonInput<KeyCode>, card: Option<Card>, level: Level) -> Option<Self> {
        use KeyCode::{ArrowLeft, ArrowRight, Enter, Escape, NumpadEnter};
        if keys.just_pressed(Escape) {
            return Some(match card {
                None => Self::Pause,
                Some(Card::Paused) => Self::Go,
                Some(Card::Start | Card::Over) => Self::Leave,
            });
        }
        let enter = keys.any_just_pressed([Enter, NumpadEnter]);
        let Some(_) = card else {
            return enter.then_some(Self::Skip);
        };
        if enter {
            return Some(Self::Go);
        }
        let now = level as usize;
        // Neither A and D nor Space, which are still being tapped in play when the whistle goes.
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
            Asked::Technique(style) => {
                self.now.select_free_technique(style);
            }
            Asked::Leave => return true,
            Asked::Pause if self.card.is_none() && self.now.phase != Phase::Over => {
                self.card = Some(Card::Paused);
            }
            Asked::Pause => {}
            Asked::Skip => self.skip = true,
            Asked::Go if self.panel != Panel::Match => {
                self.panel = Panel::Match;
                self.remapping = None;
            }
            Asked::Go if self.card == Some(Card::Over) => {
                self.prepare(seed);
                self.card = None;
            }
            // Of the sides, and not of the match.
            Asked::Meet(_) | Asked::Swap(_) => {}
            Asked::Go => self.card = None,
            Asked::Level(level) => {
                self.now.level = level;
                hud::keep_level(level);
            }
            other => return self.extended_answer(other, seed),
        }
        false
    }
}

fn choose(
    #[cfg(not(target_arch = "wasm32"))] mut commands: Commands,
    input: (Res<ButtonInput<KeyCode>>, Res<Time<Real>>),
    farm: Option<Res<Aside>>,
    mut home: Option<ResMut<crate::farm::Farm>>,
    mut teams: ResMut<Teams>,
    mut game: ResMut<Kickabout>,
    mut board: ResMut<hud::Board>,
    mut controls: ResMut<Controls>,
    mut next: ResMut<NextState<Session>>,
) {
    let (keys, time) = input;
    if let Some(action) = game.remapping {
        if keys.just_pressed(KeyCode::Escape) {
            game.remapping = None;
            return;
        }
        if let Some(name) = keys.get_just_pressed().find_map(|&key| settings::code(key)) {
            controls.options.bind(action, &name);
            game.remapping = None;
            controls.dirty_options = !controls.options.save();
            if controls.dirty_options {
                game.problem = settings::SAVE_FAILED;
            } else if game.problem == settings::SAVE_FAILED {
                game.problem = "";
            }
        }
        return;
    }
    let asked = hud::asked(&mut board);
    #[cfg(not(target_arch = "wasm32"))]
    if asked == Some(Asked::Settings) {
        commands.insert_resource(crate::farm::hud::Adjusting);
        return;
    }
    let asked = asked.or_else(|| {
        if game.panel != Panel::Match && keys.just_pressed(KeyCode::Escape) {
            Some(Asked::Back)
        } else if controls.pause {
            Some(if game.card.is_some() {
                Asked::Go
            } else {
                Asked::Pause
            })
        } else {
            Asked::pressed(&keys, game.card, game.now.level)
        }
    });
    let Some(asked) = asked else { return };
    let changed = match asked {
        Asked::Assist => {
            controls.options.assist = !controls.options.assist;
            true
        }
        Asked::Motion => {
            controls.options.calm = !controls.options.calm;
            true
        }
        Asked::Flashes => {
            controls.options.flashes = !controls.options.flashes;
            true
        }
        Asked::DefaultKeys => {
            controls.options = settings::Options::default();
            true
        }
        _ => false,
    };
    if changed {
        controls.dirty_options = !controls.options.save();
        if controls.dirty_options {
            game.problem = settings::SAVE_FAILED;
        } else if game.problem == settings::SAVE_FAILED {
            game.problem = "";
        }
        return;
    }
    if asked == Asked::Go
        && game.mode == Mode::Coop
        && controls.options.custom
        && controls
            .options
            .keys
            .iter()
            .any(|name| name.starts_with("Arrow"))
    {
        game.problem = "Arrow keys belong to Player 2. Change Player 1's bindings in Controls.";
        return;
    }
    if game.problem.starts_with("Arrow keys belong") {
        game.problem = "";
    }
    // Only between matches.
    if matches!(game.card, Some(Card::Start | Card::Over)) {
        let other = match asked {
            Asked::Meet(rival) if teams.league.meets(RIVALS[rival]) => Some(RIVALS[rival]),
            Asked::Swap(place) if teams.league.has_spare(place) => {
                teams.league.swap(place);
                Some(teams.club)
            }
            _ => None,
        };
        if let Some(club) = other {
            teams.change(club);
            if let Some(home) = &mut home {
                home.league = teams.league.clone();
            }
            // What was played is over and done with.
            game.prepare(seed(&time));
        }
    }
    let again = game.answer(asked, seed(&time));
    teams.brief(&mut game.now);
    if again {
        // Back to the court, unless the address led straight here.
        next.set(if farm.is_some() {
            Session::Yard
        } else {
            Session::SignIn
        });
    }
}

/// What `native_tour.rs` asks for on the pitch: a goal, or whatever a button there does.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn told(what: &str, game: &mut Kickabout, board: &mut hud::Board) -> bool {
    if what != "goal" {
        board.asked = Asked::named(what);
        return board.asked.is_some();
    }
    // Everybody else out of the way of a hard one from close by.
    for who in play::FIVE..play::ALL {
        game.now.bodies[who].at = Vec2::new(-4.0, who as f32 - 7.0);
    }
    game.now.bodies[0].at = Vec2::new(8.0, 1.0);
    game.now.ball = ball::Ball::resting(Vec2::new(8.5, 0.5));
    game.now.ball.velocity = Vec3::new(20.0, 3.0, 0.0);
    game.now.holder = play::Holder::Nobody;
    for _ in 0..120 {
        game.play(STEP, Input::default());
        if matches!(game.now.phase, Phase::Goal(..)) {
            return true;
        }
    }
    false
}

fn pack_up(mut commands: Commands) {
    hud::hide();
    commands.remove_resource::<Kickabout>();
    commands.remove_resource::<Teams>();
    commands.remove_resource::<sound::Sounds>();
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
        assert_eq!(Asked::named("summit"), Some(Asked::Meet(3)));
        assert_eq!(Asked::named("place-3"), Some(Asked::Swap(3)));
        assert_eq!(Asked::named("place-4"), None);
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
        for key in [KeyCode::KeyA, KeyCode::KeyD, KeyCode::Space] {
            assert_eq!(pressed(key, Level::Normal), None);
        }
    }

    /// Played on until the ball is in the net.
    fn scored(goals: [u32; 2]) -> Kickabout {
        for seed in 1..60 {
            let mut game = Kickabout::new(seed, Level::Easy);
            game.now.goals = goals;
            game.now.bodies[0].at = Vec2::new(9.0, 1.0);
            game.now.ball = ball::Ball::resting(Vec2::new(9.3, 1.0));
            let shoot = Input {
                shoot: true,
                ..default()
            };
            for step in 0..90 {
                game.play(STEP, if step < 36 { shoot } else { default() });
                if matches!(game.now.phase, Phase::Goal(..)) {
                    return game;
                }
            }
        }
        panic!("never a goal");
    }

    /// Plays on until `done`, for no longer than `limit` seconds. How long that took.
    fn until(game: &mut Kickabout, limit: f32, done: fn(&Kickabout) -> bool) -> f32 {
        let mut time = 0.0;
        while !done(game) {
            game.play(STEP, Input::default());
            time += STEP;
            assert!(time < limit, "{:?}", game.now.phase);
        }
        time
    }

    #[test]
    fn a_goal_is_celebrated_then_shown_again_then_play_goes_on() {
        let mut game = scored([0, 0]);
        until(&mut game, 6.0, |game| game.replay.is_some());
        let (mut struck, mut netted, mut time) = (false, false, 0.0);
        while game.replay.is_some() {
            game.play(STEP, Input::default());
            time += STEP;
            struck |= game.happened.iter().any(|e| matches!(e, Event::Shot(_)));
            netted |= game.happened.contains(&Event::Goal(play::HOME));
            assert!(time < 12.0);
        }
        assert!(struck && netted, "the shot and the goal are on it");
        assert!(time > 2.5, "{time}");
        // The match is just where it was left, and the goal counts once.
        assert_eq!((game.now.phase, game.now.goals), (Phase::Play, [1, 0]));
        assert!(game.now.fresh);
    }

    #[test]
    fn a_replay_can_be_skipped() {
        let mut game = scored([0, 0]);
        until(&mut game, 6.0, |game| game.replay.is_some());
        game.answer(Asked::Skip, 1);
        game.play(STEP, Input::default());
        assert!(game.replay.is_none());
        assert_eq!(game.now.phase, Phase::Play);
    }

    #[test]
    fn the_last_goal_is_shown_again_before_the_result() {
        let mut game = scored([2, 0]);
        until(&mut game, 6.0, |game| game.replay.is_some());
        until(&mut game, 12.0, |game| game.replay.is_none());
        assert_eq!((game.now.phase, game.now.goals), (Phase::Over, [3, 0]));
        assert!(game.happened.contains(&Event::Over));
    }

    #[test]
    fn kick_off_waits_for_the_player() {
        let mut game = Kickabout::new(4, Level::Hard);
        let clock = game.now.clock;
        for _ in 0..200 {
            game.play(STEP, Input::default());
        }
        assert_eq!(game.now.clock, clock);
        let run = Input {
            way: Vec2::X,
            ..default()
        };
        game.play(STEP * 3.0, run);
        assert!(game.now.clock < clock);
    }
}
