//! The two on the team and the keeper: their looks, where they stand, and the clip that suits
//! what each of them is doing.

use bevy::{gltf::Gltf, prelude::*};

use super::{
    Kickabout,
    play::{self, Act, Body, Phase},
};
use crate::{
    character::{
        SIZE,
        villagers::{Costume, off_the_gpu},
    },
    startup::Session,
};

/// Their wardrobe, with every clip they play.
const KIT_BAG: &str = "farm/people/football.glb";

/// Looked up by name, so a better clip only has to take the place of an old one in the file.
pub(crate) const CLIPS: [&str; 15] = [
    "idle",
    "walk",
    "run",
    "pass",
    "shoot",
    "ready",
    "shuffle",
    "dive_left",
    "dive_right",
    "catch",
    "scoop",
    "hold",
    "throw",
    "cheer",
    "fly",
];

const IDLE: usize = 0;
const WALK: usize = 1;
const RUN: usize = 2;
const PASS: usize = 3;
const SHOOT: usize = 4;
const READY: usize = 5;
const SHUFFLE: usize = 6;
const DIVE_LEFT: usize = 7;
const DIVE_RIGHT: usize = 8;
const CATCH: usize = 9;
const SCOOP: usize = 10;
const HOLD: usize = 11;
const THROW: usize = 12;
const CHEER: usize = 13;
const FLY: usize = 14;

/// When in its clip each kick and throw meets the ball. The swing before that is longer than the
/// game waits, so the start of it is skipped.
const PASS_AT: f32 = 0.20;
const SHOT_AT: f32 = 0.30;
const THROW_AT: f32 = 0.45;
/// How many times a keeper's feet open and close in the time of one running stride.
const SIDESTEPS: f32 = 3.0;

/// Which of the three this is: the two on the team, then the keeper.
#[derive(Component)]
pub(crate) struct Footballer {
    who: usize,
    /// How much of each clip shows.
    shares: [f32; CLIPS.len()],
    clock: f32,
}

pub(crate) fn enter(mut commands: Commands, assets: Res<AssetServer>, game: Res<Kickabout>) {
    for who in 0..3 {
        commands.spawn((
            Footballer {
                who,
                shares: std::array::from_fn(|clip| f32::from(clip == IDLE)),
                clock: who as f32 * 0.9,
            },
            Costume::footballer(who),
            DespawnOnExit(Session::Pitch),
            standing(&game.body(who)),
            Visibility::Inherited,
            WorldAssetRoot(
                assets
                    .load_builder()
                    .with_settings(off_the_gpu)
                    .load(GltfAssetLabel::Scene(0).from_asset(KIT_BAG)),
            ),
        ));
    }
}

fn standing(body: &Body) -> Transform {
    Transform::from_xyz(body.at.x, lift(body), body.at.y)
        .with_rotation(Quat::from_rotation_y(body.heading.x.atan2(body.heading.y)))
        .with_scale(Vec3::splat(SIZE))
}

/// How far a dive is off the height it was posed at: up to a ball under the bar, down to one
/// along the ground.
fn lift(body: &Body) -> f32 {
    match body.act {
        Act::Dive(dive) => dive.lift(body.since),
        _ => 0.0,
    }
}

pub(crate) fn place(game: Res<Kickabout>, mut players: Query<(&Footballer, &mut Transform)>) {
    for (player, mut at) in &mut players {
        *at = standing(&game.body(player.who));
    }
}

/// How much of standing, walking and running shows at `speed`.
fn gait(speed: f32) -> [(usize, f32); 3] {
    let moving = (speed / 0.9).clamp(0.0, 1.0);
    let running = ((speed - 1.3) / 1.3).clamp(0.0, 1.0);
    [
        (IDLE, 1.0 - moving),
        (WALK, moving * (1.0 - running)),
        (RUN, moving * running),
    ]
}

/// The clips that show what `body` is doing, each with its share and, if the act sets it, the
/// time in it.
fn clips(who: usize, body: &Body, game: &Kickabout) -> Vec<(usize, f32, Option<f32>)> {
    let since = body.since;
    let whole = |clip, time: f32| vec![(clip, 1.0, Some(time.max(0.0)))];
    // A one-off gives way to the run again before it ends.
    let fading = |clip, time: f32, until: f32| {
        let left = ((until - since) / 0.12).clamp(0.0, 1.0);
        let mut mix: Vec<_> = gait(body.velocity.length())
            .map(|(clip, share)| (clip, share * (1.0 - left), None))
            .into();
        mix.push((clip, left, Some(time.max(0.0))));
        mix
    };
    match body.act {
        Act::Pass => fading(PASS, since - play::PASS_CONTACT + PASS_AT, play::PASS_TIME),
        Act::Shoot => fading(SHOOT, since - play::SHOT_CONTACT + SHOT_AT, play::SHOT_TIME),
        Act::Dive(dive) => whole(side(body, dive.gap), dive.pose(since)),
        // Up again out of whichever side they lie on.
        Act::Rise(dive) => whole(side(body, dive.gap), play::DOWN + since),
        Act::Gather { height } if height < 0.55 => whole(SCOOP, since),
        Act::Gather { .. } => whole(CATCH, since),
        Act::Hold => whole(HOLD, since),
        Act::Throw => whole(THROW, since - play::THROW_CONTACT + THROW_AT),
        Act::Cheer => {
            let running = (body.velocity.length() / 2.0).clamp(0.0, 1.0);
            vec![(FLY, running, None), (CHEER, 1.0 - running, None)]
        }
        Act::Move if who == 2 => {
            if matches!(game.now.phase, Phase::Goal(..)) {
                return vec![(IDLE, 1.0, None)];
            }
            let moving = (body.velocity.length() / 1.1).clamp(0.0, 1.0);
            vec![(READY, 1.0 - moving, None), (SHUFFLE, moving, None)]
        }
        Act::Move => gait(body.velocity.length())
            .map(|(clip, share)| (clip, share, None))
            .into(),
    }
}

/// The dive toward this side of the goal. A keeper faces out, so the camera's side is their left.
fn side(body: &Body, gap: f32) -> usize {
    if body.right().y * gap > 0.0 {
        DIVE_RIGHT
    } else {
        DIVE_LEFT
    }
}

/// Every clip as a node of one graph, shared by all three.
type Graph = (
    Handle<AnimationGraph>,
    Vec<(AnimationNodeIndex, Handle<AnimationClip>)>,
);

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animate(
    mut commands: Commands,
    game: Res<Kickabout>,
    time: Res<Time>,
    assets: Res<AssetServer>,
    files: Res<Assets<Gltf>>,
    lengths: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut file: Local<Option<Handle<Gltf>>>,
    mut graph: Local<Option<Graph>>,
    mut players: Query<&mut Footballer>,
    parents: Query<&ChildOf>,
    mut rigs: Query<(Entity, &mut AnimationPlayer, Has<AnimationGraphHandle>)>,
) {
    if graph.is_none() {
        let file = file.get_or_insert_with(|| {
            assets
                .load_builder()
                .with_settings(off_the_gpu)
                .load(KIT_BAG)
        });
        let Some(bag) = files.get(&*file) else {
            return;
        };
        let clips = CLIPS.map(|name| bag.named_animations.get(name).cloned());
        if let Some(missing) = clips.iter().position(Option::is_none) {
            warn!("The kit bag has no {}", CLIPS[missing]);
            return;
        }
        let clips: Vec<_> = clips.into_iter().flatten().collect();
        let (made, nodes) = AnimationGraph::from_clips(clips.clone());
        *graph = Some((graphs.add(made), nodes.into_iter().zip(clips).collect()));
    }
    let Some((graph, nodes)) = graph.as_ref() else {
        return;
    };
    let dt = time.delta_secs();
    for (entity, mut rig, begun) in &mut rigs {
        let Some(owner) = parents
            .iter_ancestors(entity)
            .find(|&up| players.contains(up))
        else {
            continue;
        };
        let Ok(mut player) = players.get_mut(owner) else {
            continue;
        };
        if !begun {
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(graph.clone()));
        }
        let body = game.body(player.who);
        let wanted = clips(player.who, &body, &game);
        player.clock += dt;
        // Quick into a kick or a dive, softer back into the run.
        let quick = matches!(body.act, Act::Pass | Act::Shoot | Act::Dive(_));
        let ease = 1.0 - (-dt / if quick { 0.03 } else { 0.07 }).exp();
        for (clip, (node, source)) in nodes.iter().enumerate() {
            let want = wanted.iter().find(|(wanted, ..)| *wanted == clip);
            let share = &mut player.shares[clip];
            *share += (want.map_or(0.0, |(_, share, _)| *share) - *share) * ease;
            if *share < 0.004 {
                *share = 0.0;
                rig.stop(*node);
                continue;
            }
            let share = *share;
            let length = lengths.get(source).map_or(1.0, AnimationClip::duration);
            let time = match want.and_then(|(_, _, time)| *time) {
                Some(time) => time.min(length - 0.001),
                // The feet keep step with the ground, and the ball with the feet.
                None if [WALK, RUN, FLY].contains(&clip) => body.strides.fract() * length,
                None if clip == SHUFFLE => (body.strides * SIDESTEPS).fract() * length,
                None if [IDLE, READY, CHEER].contains(&clip) => player.clock % length,
                // On its way out: it stays as it was.
                None => {
                    if let Some(playing) = rig.animation_mut(*node) {
                        playing.set_weight(share);
                    }
                    continue;
                }
            };
            rig.play(*node)
                .set_speed(0.0)
                .set_weight(share)
                .set_seek_time(time);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::play::{Input, STEP};

    #[test]
    fn whatever_happens_somebody_is_always_drawn_doing_something() {
        let mut game = Kickabout::new(5);
        for step in 0..60 * 180 {
            // Dribble about, pass, and shoot every other second.
            let beat = step % 120;
            let input = Input {
                way: Vec2::from_angle(step as f32 * 0.011) + Vec2::X * 0.7,
                sprint: step % 400 > 200,
                pass: beat == 20,
                shoot: (60..104).contains(&beat),
            };
            game.play(STEP, input);
            for who in 0..3 {
                let body = game.body(who);
                let mix = clips(who, &body, &game);
                let total: f32 = mix.iter().map(|(_, share, _)| share).sum();
                assert!((total - 1.0).abs() < 0.01, "{:?} {total}", body.act);
                let up = lift(&body);
                assert!((-0.35..0.8).contains(&up), "{up}");
            }
        }
        assert!(game.now.shots > 10, "{} shots", game.now.shots);
    }

    #[test]
    fn a_keeper_dives_to_the_side_the_ball_goes() {
        // Facing out of the goal, the camera's side (+Y) is on their left.
        let mut keeper = Kickabout::new(1).body(2);
        keeper.heading = Vec2::NEG_X;
        assert_eq!(side(&keeper, 1.0), DIVE_LEFT);
        assert_eq!(side(&keeper, -1.0), DIVE_RIGHT);
    }
}
