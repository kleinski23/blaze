//! Both sides and their keepers: their looks, where they stand, and the clip that suits
//! what each of them is doing.

use bevy::{gltf::Gltf, prelude::*};

use super::{
    Kickabout, Teams,
    play::{self, ALL, Act, Body, Mime, Phase, Power, keeps},
};
use crate::{
    character::{
        SIZE,
        look::{self, Shape},
        villagers::{Costume, off_the_gpu},
    },
    startup::Session,
};

/// Their wardrobe, with every clip they play.
const KIT_BAG: &str = "farm/people/football.glb";

/// Looked up by name, so a better clip only has to take the place of an old one in the file.
pub(crate) const CLIPS: [&str; 43] = [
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
    "volley",
    "header",
    "bicycle",
    "slide",
    "tumble",
    "knees",
    "robot",
    "chicken",
    "row",
    "flip",
    "baby",
    "floss",
    "nap",
    "bow",
    "laugh",
    "beckon",
    "kiss",
    "wiggle",
    "despair",
    "stomp",
    "pound",
    "scissors",
    "feint_left",
    "feint_right",
    "cut",
    "fooled",
    "place",
    "punt",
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
const VOLLEY: usize = 15;
const HEADER: usize = 16;
const BICYCLE: usize = 17;
const SLIDE: usize = 18;
const TUMBLE: usize = 19;
/// The first of what is acted out, in the order of [`Mime`].
const MIMES: usize = 20;
const SCISSORS: usize = 36;
const FEINT_LEFT: usize = 37;
const FEINT_RIGHT: usize = 38;
const CUT: usize = 39;
const FOOLED: usize = 40;
const PLACE: usize = 41;
const PUNT: usize = 42;

/// When in its clip each kick and throw meets the ball. The swing before that is longer than the
/// game waits, so the start of it is skipped.
const PASS_AT: f32 = 0.20;
const SHOT_AT: f32 = 0.30;
const THROW_AT: f32 = 0.45;
/// How many times a keeper's feet open and close in the time of one running stride.
const SIDESTEPS: f32 = 3.0;

/// Which of the ten this is, by the number the rules know them by.
#[derive(Component)]
pub(crate) struct Footballer {
    who: usize,
    /// How much of each clip shows.
    shares: [f32; CLIPS.len()],
    clock: f32,
    /// How much of a giant they are, from none to one.
    grown: f32,
    lean: Vec2,
}

/// How much taller a keeper with the wall stands.
const GIANT: f32 = 0.3;

/// Brings on both sides, in place of any that were there.
pub(crate) fn change(
    mut commands: Commands,
    assets: Res<AssetServer>,
    game: Res<Kickabout>,
    teams: Res<Teams>,
    gone: Query<Entity, With<Footballer>>,
) {
    for player in &gone {
        commands.entity(player).despawn();
    }
    for who in 0..ALL {
        // The player's own is the farmer they made.
        let made = (who == 0).then(look::head).flatten();
        let shape = made.as_ref().map(|head| Shape(head.bones.clone()));
        let costume = {
            let player = &teams.sides[who];
            Costume::footballer(&player.id, player.club, &player.number)
        };
        let mut player = commands.spawn((
            Footballer {
                who,
                shares: std::array::from_fn(|clip| f32::from(clip == IDLE)),
                clock: who as f32 * 0.9,
                grown: 0.0,
                lean: Vec2::ZERO,
            },
            match made {
                Some(head) => costume.with_head(head),
                None => costume,
            },
            DespawnOnExit(Session::Pitch),
            standing(&game.body(who), 0.0, Vec2::ZERO),
            Visibility::Inherited,
            WorldAssetRoot(
                assets
                    .load_builder()
                    .with_settings(off_the_gpu)
                    .load(GltfAssetLabel::Scene(0).from_asset(KIT_BAG)),
            ),
        ));
        if let Some(shape) = shape {
            player.insert(shape);
        }
    }
}

// Pitch into acceleration and bank toward the inside foot when cutting across a run.
fn running_lean(body: &Body, before: &Body) -> Vec2 {
    if body.act != Act::Move || body.at.distance_squared(before.at) > 0.25 {
        return Vec2::ZERO;
    }
    let change = (body.velocity - before.velocity) / play::STEP;
    let forward = body.velocity.dot(body.heading);
    let pitch = forward * 0.022 + change.dot(body.heading) * 0.006;
    let bank = body.heading.perp_dot(change) * 0.009;
    Vec2::new(pitch.clamp(-0.15, 0.24), bank.clamp(-0.24, 0.24))
}

fn standing(body: &Body, grown: f32, lean: Vec2) -> Transform {
    let turn = body.heading.x.atan2(body.heading.y) + spun(body);
    let rush = rushed(body);
    // Leaning into a dash, and drawn out by it.
    Transform::from_xyz(body.at.x, lift(body), body.at.y)
        .with_rotation(
            Quat::from_rotation_y(turn)
                * Quat::from_rotation_z(lean.y)
                * Quat::from_rotation_x(0.42 * rush + lean.x),
        )
        .with_scale(
            Vec3::new(1.0 - 0.06 * rush, 1.0 - 0.10 * rush, 1.0 + 0.22 * rush)
                * SIZE
                * (1.0 + GIANT * grown),
        )
}

/// How much of a dash shows: at once, and gone softly by the end of it.
fn rushed(body: &Body) -> f32 {
    if body.act != Act::Dash {
        return 0.0;
    }
    let share = (body.since / play::DASH_TIME).clamp(0.0, 1.0);
    (share * 6.0).min(1.0) * (1.0 - share * share)
}

/// How far round a turn on the ball has taken them.
fn spun(body: &Body) -> f32 {
    if body.act != Act::Spin {
        return 0.0;
    }
    let share = (body.since / play::SPIN_TIME).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share) * std::f32::consts::TAU
}

/// How far a dive is off the height it was posed at: up to a ball under the bar, down to one
/// along the ground.
fn lift(body: &Body) -> f32 {
    match body.act {
        Act::Dive(dive) => dive.lift(body.since),
        _ => 0.0,
    }
}

pub(crate) fn place(
    game: Res<Kickabout>,
    time: Res<Time>,
    mut players: Query<(&mut Footballer, &mut Transform)>,
) {
    let ease = 1.0 - (-time.delta_secs() / 0.12).exp();
    for (mut player, mut at) in &mut players {
        let giant = keeps(player.who) && game.now.has(play::side(player.who), Power::Wall);
        player.grown += (f32::from(giant) - player.grown) * ease;
        let who = player.who;
        let lean = running_lean(&game.now.bodies[who], &game.before.bodies[who]);
        player.lean = player
            .lean
            .lerp(lean, 1.0 - (-time.delta_secs() / 0.065).exp());
        *at = standing(&game.body(who), player.grown, player.lean);
        at.translation.y += game.now.wall_height(who);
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
    let since = if body.act == Act::Shoot && game.now.is_free_kick() {
        game.now.free_shot_clock(body.since)
    } else {
        body.since
    };
    let whole = |clip, time: f32| vec![(clip, 1.0, Some(time.max(0.0)))];
    // A one-off gives way to the run again before it ends.
    let fading = |clip, time: f32, until: f32| {
        let left = ((until - since) / 0.12).clamp(0.0, 1.0);
        let left = left * left * (3.0 - 2.0 * left);
        let mut mix: Vec<_> = gait(body.velocity.length())
            .map(|(clip, share)| (clip, share * (1.0 - left), None))
            .into();
        mix.push((clip, left, Some(time.max(0.0))));
        mix
    };
    match body.act {
        Act::Pass => fading(PASS, since - play::PASS_CONTACT + PASS_AT, play::PASS_TIME),
        Act::Shoot => fading(SHOOT, since - play::SHOT_CONTACT + SHOT_AT, play::SHOT_TIME),
        // Dug out from under with the same foot, but without the follow through.
        Act::Lob => fading(
            PASS,
            since - play::SHOT_CONTACT + PASS_AT,
            play::PASS_TIME + 0.04,
        ),
        Act::Volley => fading(VOLLEY, since, body.act.lasts()),
        Act::Header => fading(HEADER, since, body.act.lasts()),
        Act::Bicycle => fading(BICYCLE, since, body.act.lasts()),
        // The foot is out from the start.
        Act::Poke => fading(PASS, since + PASS_AT - 0.10, body.act.lasts()),
        Act::Slide => fading(SLIDE, since, body.act.lasts()),
        Act::Tumble => fading(TUMBLE, since, body.act.lasts()),
        Act::Dash => vec![(RUN, 1.0, None)],
        Act::Mime(mime) => vec![(MIMES + mime as usize, 1.0, None)],
        Act::Spin => gait(body.velocity.length())
            .map(|(clip, share)| (clip, share, None))
            .into(),
        Act::Scissors => fading(SCISSORS, since, body.act.lasts()),
        Act::Feint { right: true, .. } => fading(FEINT_RIGHT, since, body.act.lasts()),
        Act::Feint { .. } => fading(FEINT_LEFT, since, body.act.lasts()),
        Act::Cut(_) => fading(CUT, since, body.act.lasts()),
        Act::Fooled(_) => fading(FOOLED, since, body.act.lasts()),
        Act::Dive(dive) => whole(side(body, dive.gap), dive.pose(since)),
        // Up again out of whichever side they lie on.
        Act::Rise(dive) => whole(side(body, dive.gap), play::DOWN + since),
        Act::Gather { height } if height < 0.55 => whole(SCOOP, since),
        Act::Gather { .. } => whole(CATCH, since),
        Act::Hold => whole(HOLD, since),
        Act::Throw => whole(THROW, since - play::THROW_CONTACT + THROW_AT),
        // These two are as long as the game waits.
        Act::Place => whole(PLACE, since),
        Act::Punt => whole(PUNT, since),
        Act::Cheer => {
            let running = (body.velocity.length() / 2.0).clamp(0.0, 1.0);
            vec![(FLY, running, None), (CHEER, 1.0 - running, None)]
        }
        Act::Move if keeps(who) => {
            let glad = match game.now.phase {
                Phase::Goal(scorer, _) => Some(play::side(scorer) == play::side(who)),
                _ => None,
            };
            if let Some(glad) = glad {
                let despair = MIMES + Mime::Despair as usize;
                return vec![(if glad { CHEER } else { despair }, 1.0, None)];
            }
            let moving = (body.velocity.length() / 1.1).clamp(0.0, 1.0);
            vec![(READY, 1.0 - moving, None), (SHUFFLE, moving, None)]
        }
        Act::Move => {
            let [(_, still), walk, run] = gait(body.velocity.length());
            // On their toes while the ball is in play, some lower than others.
            let crouch = 0.40 + 0.16 * (who * 5 % 4) as f32;
            vec![
                (IDLE, still * (1.0 - crouch), None),
                (READY, still * crouch, None),
                (walk.0, walk.1, None),
                (run.0, run.1, None),
            ]
        }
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

/// Every clip as a node of one graph, shared by them all.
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
        let quick = matches!(
            body.act,
            Act::Pass
                | Act::Shoot
                | Act::Lob
                | Act::Volley
                | Act::Header
                | Act::Bicycle
                | Act::Slide
                | Act::Tumble
                | Act::Dash
                | Act::Poke
                | Act::Scissors
                | Act::Feint { .. }
                | Act::Cut(_)
                | Act::Dive(_)
        );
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
                // Everybody who acts it out keeps the same time.
                None if want.is_some() && matches!(body.act, Act::Mime(_)) => body.since % length,
                None if [IDLE, READY, CHEER].contains(&clip) || want.is_some() => {
                    player.clock % length
                }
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
    use crate::football::play::{Input, Level, STEP};

    #[test]
    fn cuts_bank_opposite_ways_and_stop_at_kick_contact() {
        let before = Kickabout::new(1, Level::Normal).body(0);
        let mut body = before;
        body.velocity = Vec2::Y * 0.5;
        let left = running_lean(&body, &before).y;
        body.velocity = -body.velocity;
        let up = standing(&body, 0.0, Vec2::new(0.0, left)).rotation * Vec3::Y;
        assert!(up.z > 0.0, "the torso must lean into the cut");
        assert_eq!(left, -running_lean(&body, &before).y);
        body.act = Act::Shoot;
        assert_eq!(running_lean(&body, &before), Vec2::ZERO);
    }

    #[test]
    fn whatever_happens_somebody_is_always_drawn_doing_something() {
        let (mut seen, mut shots) = (std::collections::HashSet::new(), 0);
        for seed in 5..=8 {
            let mut game = Kickabout::new(seed, Level::Hard);
            (game.now.first_to, game.now.clock) = (u32::MAX, 180.0);
            for step in 0..60 * 180 {
                // Dribble about, pass, and shoot every other second.
                let beat = step % 120;
                let input = Input {
                    way: Vec2::from_angle(step as f32 * 0.011) + Vec2::X * 0.7,
                    through: step % 90 == 11,
                    pass: beat == 20,
                    shoot: (60..104).contains(&beat),
                    lob: step % 360 == 50,
                    trick: step % 240 > 200,
                    dash: beat == 40,
                    taunt: step % 900 == 10,
                    run: false,
                };
                game.play(STEP, input);
                for who in 0..ALL {
                    let body = game.body(who);
                    seen.insert(std::mem::discriminant(&body.act));
                    let mix = clips(who, &body, &game);
                    let total: f32 = mix.iter().map(|(_, share, _)| share).sum();
                    assert!((total - 1.0).abs() < 0.01, "{:?} {total}", body.act);
                    let up = lift(&body);
                    assert!((-0.35..0.8).contains(&up), "{up}");
                }
            }
            shots += game.now.shots;
        }
        assert!(shots > 20, "{shots} shots");
        for act in [
            Act::Slide,
            Act::Tumble,
            Act::Lob,
            Act::Spin,
            Act::Scissors,
            Act::Fooled(Vec2::X),
            Act::Hold,
            Act::Place,
            Act::Punt,
            Act::Dash,
            Act::Mime(Mime::Bow),
        ] {
            assert!(
                seen.contains(&std::mem::discriminant(&act)),
                "never {act:?}"
            );
        }
    }

    #[test]
    fn every_act_has_its_clip() {
        for (clip, name) in [
            (SCISSORS, "scissors"),
            (FEINT_LEFT, "feint_left"),
            (FEINT_RIGHT, "feint_right"),
            (CUT, "cut"),
            (FOOLED, "fooled"),
            (PLACE, "place"),
            (PUNT, "punt"),
        ] {
            assert_eq!(CLIPS[clip], name);
        }
        for (index, mime) in Mime::ALL.into_iter().enumerate() {
            assert_eq!(mime as usize, index);
            let name = format!("{mime:?}").to_lowercase();
            assert_eq!(CLIPS[MIMES + index], name);
        }
    }

    #[test]
    fn a_keeper_dives_to_the_side_the_ball_goes() {
        // Facing out of the goal, the camera's side (+Y) is on their left.
        let mut keeper = Kickabout::new(1, Level::Normal).body(9);
        keeper.heading = Vec2::NEG_X;
        assert_eq!(side(&keeper, 1.0), DIVE_LEFT);
        assert_eq!(side(&keeper, -1.0), DIVE_RIGHT);
    }
}
