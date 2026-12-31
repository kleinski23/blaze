use bevy::{animation::AnimationTargetId, gltf::Gltf, prelude::*};

use super::Player;

/// The farmer's model: the modular one in `people/`. The old one is a switch away, for comparing.
pub(super) fn rig() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    let old = web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|query| query.contains("farmer=old"));
    #[cfg(not(target_arch = "wasm32"))]
    let old = std::env::var("ORCHARD_FARMER").is_ok_and(|value| value == "old");
    if old {
        "farm/supplier-rig.glb"
    } else {
        "farm/people/player.glb"
    }
}
/// Looked up by name: a clip added to the GLB must not change what the others play.
const CLIPS: [&str; 25] = [
    "bong",
    "bong_stand",
    "cast",
    "chop",
    "climb",
    "crawl",
    "fish",
    "gravity",
    "harvest",
    "idle",
    "joint",
    "joint_stand",
    "music",
    "music_stand",
    "plant",
    "pull",
    "relax",
    "roll",
    "roll_stand",
    "run",
    "sit",
    "swim",
    "till",
    "walk",
    "water",
];
/// Clip times of the cast: rod held forward, fully drawn back, letting go, settled.
const READY: f32 = 0.4;
const BACK: f32 = 1.5;
const LET_GO: f32 = 1.95;
const SETTLED: f32 = 3.0;
/// Seconds after the button is released: the end of the back swing, the moment the float
/// leaves, and the end of the follow through.
const DRAWN: f32 = 0.2;
pub(crate) const CAST_RELEASE: f32 = 0.38;
const CAST_END: f32 = 1.2;
/// Ground speeds the clips were made for, so planted feet do not slide.
const WALK_CLIP_SPEED: f32 = 1.74 * super::SIZE;
const RUN_CLIP_SPEED: f32 = 1.93 * super::SIZE;
/// Legs that went any faster would blur, so a sprint slides a little instead.
const QUICKEST: f32 = 1.7;

/// The graph, a node for each of [`CLIPS`], and the smoking arm laid over walking and running.
type Clips = (
    Handle<AnimationGraph>,
    Vec<AnimationNodeIndex>,
    AnimationNodeIndex,
);

/// Mask groups: the right arm, which smokes on the move, and everything else.
const BODY: u32 = 0;
const ARM: u32 = 1;

/// Whether the bone is part of the arm that holds the joint.
fn smoking_arm(name: &str) -> bool {
    ["RightShoulder", "RightArm", "RightForeArm", "RightHand"]
        .iter()
        .any(|bone| name.contains(bone))
}

/// How much of the run shows at `pace`. None of it at a walk: the two clips step out of time with
/// each other, and mixed they read as a stumble.
fn running_share(pace: f32) -> f32 {
    let gap = super::RUN_SPEED - super::WALK_SPEED;
    ((pace - super::WALK_SPEED) / gap * 1.5 - 0.25).clamp(0.0, 1.0)
}

// The 18-frame loop covers one left and one right step. Stop on a planted pose.
fn climb_time(height: f32) -> f32 {
    let cycles = (height - super::LADDER_TOP) / (2.0 * crate::farm::RUNG_RISE);
    (cycles + 3.0 / 18.0).rem_euclid(1.0) * 0.75
}

/// Back swing, snap forward, follow through; holding the button draws the rod back.
fn cast_time(tackle: crate::farm::Tackle) -> f32 {
    let drawn = READY.lerp(BACK, tackle.power);
    let part = |from: f32, to: f32| ((tackle.out - from) / (to - from)).clamp(0.0, 1.0);
    if tackle.charging {
        drawn
    } else if tackle.out < DRAWN {
        drawn.lerp(BACK, part(0.0, DRAWN))
    } else if tackle.out < CAST_RELEASE {
        BACK.lerp(LET_GO, part(DRAWN, CAST_RELEASE))
    } else {
        let eased = 1.0 - (1.0 - part(CAST_RELEASE, CAST_END)).powi(2);
        LET_GO.lerp(SETTLED, eased)
    }
}

/// Blends the imported clips; the rig's player appears once its scene loads.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animate(
    mut commands: Commands,
    farm: Option<Res<crate::farm::Farm>>,
    assets: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut clips: Local<Option<Clips>>,
    mut file: Local<Option<Handle<Gltf>>>,
    files: Res<Assets<Gltf>>,
    time: Res<Time>,
    farmers: Query<(&Player, &Transform)>,
    mut rigs: Query<(Entity, &mut AnimationPlayer, Has<AnimationGraphHandle>)>,
    bones: Query<(&AnimationTargetId, &Name)>,
    mut masked: Local<bool>,
    parents: Query<&ChildOf>,
    villagers: Query<(), With<super::villagers::Villager>>,
) {
    let Ok((farmer, pose)) = farmers.single() else {
        return;
    };
    let diving = farm.as_deref().is_some_and(crate::farm::Farm::is_diving);
    let acting = farm.as_deref().and_then(crate::farm::Farm::acting);
    let action = acting.map_or(0.0, crate::farm::Acting::weight);
    // Time off takes over from sitting.
    let spell = farm.as_deref().and_then(crate::farm::Farm::spell);
    // A joint carried about leaves the body to walk, and only the arm plays the clip.
    let carried = spell.filter(|spell| spell.strolled);
    // Work takes both arms.
    let carrying = carried.map_or(0.0, crate::farm::Spell::weight) * (1.0 - action);
    let spell = spell.filter(|spell| !spell.strolled);
    let unwinding = spell.map_or(0.0, crate::farm::Spell::weight);
    let pace = farmer.velocity.length();
    let moving = if diving || farmer.bike.is_some() {
        0.0
    } else {
        farmer.gait_blend
    };
    let running = running_share(pace);
    let swim = f32::from(diving);
    let aboard = farm.as_deref().is_some_and(crate::farm::Farm::is_sailing) && !diving;
    // Rod in hand: throw, then wait. Walking off puts the walk back.
    let line = farm
        .as_deref()
        .and_then(|farm| farm.tackle(time.elapsed_secs()))
        .filter(|_| action == 0.0 && moving < 0.1);
    let fishing = f32::from(line.is_some());
    let casting = line.is_some_and(|tackle| tackle.charging || tackle.out < CAST_END);
    let throw = line.map_or(SETTLED, cast_time);
    let sit = if fishing > 0.0 {
        0.0
    } else if aboard {
        1.0
    } else {
        farmer.sit_blend
    };
    let crawl = farmer.crawl_blend;
    let climb = f32::from(farmer.ladder.is_some()) * crate::farm::ladder_grip(pose.translation.y);
    let upright = (1.0 - sit) * (1.0 - crawl) * (1.0 - climb) * (1.0 - fishing);
    if clips.is_none() {
        let file = file.get_or_insert_with(|| assets.load(rig()));
        let Some(gltf) = files.get(&*file) else {
            return;
        };
        let clip = |name: &str| {
            gltf.named_animations.get(name).cloned().unwrap_or_else(|| {
                error!("{} has no \"{name}\" clip", rig());
                Handle::default()
            })
        };
        let (mut graph, nodes) = AnimationGraph::from_clips(CLIPS.map(clip));
        let root = graph.root;
        let arm = graph.add_clip_with_mask(clip("joint_stand"), 1 << BODY, 0.0, root);
        *clips = Some((graphs.add(graph), nodes, arm));
    }
    let Some((graph, nodes, arm)) = clips.as_ref() else {
        return;
    };
    // The bones arrive with the scene, so they are sorted once there are some.
    if !*masked
        && !bones.is_empty()
        && let Some(mut graph) = graphs.get_mut(graph)
    {
        for (&bone, name) in &bones {
            graph.add_target_to_mask_group(bone, if smoking_arm(name) { ARM } else { BODY });
        }
        *masked = true;
    }
    for (entity, mut rig, ready) in &mut rigs {
        // Villagers look after their own clips.
        if parents
            .iter_ancestors(entity)
            .any(|up| villagers.contains(up))
        {
            continue;
        }
        if !ready {
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(graph.clone()));
        }
        // Weighted against whatever else moves the arm, so it takes `carrying` of it.
        let over = rig.play(*arm).repeat();
        over.set_weight(carrying / (1.001 - carrying))
            .set_speed(0.0);
        if let Some(spell) = carried {
            over.set_seek_time(spell.clip_time());
        }
        for (&node, name) in nodes.iter().zip(CLIPS) {
            let (weight, speed) = match name {
                "idle" => ((1.0 - moving - swim) * upright, 1.0),
                "sit" => (sit, 1.0),
                "cast" => (fishing * f32::from(casting), 0.0),
                "fish" => (fishing * f32::from(!casting), 1.0),
                "climb" => (climb, 0.0),
                "crawl" => (crawl, pace / (super::CRAWL_SPEED * super::SIZE)),
                "walk" => (
                    moving * (1.0 - running) * upright,
                    (pace / WALK_CLIP_SPEED).max(0.5),
                ),
                "run" => (
                    moving * running * upright,
                    (pace / RUN_CLIP_SPEED).clamp(0.7, QUICKEST),
                ),
                "swim" => (swim, 0.6 + farmer.gait_blend * 0.6),
                _ => (0.0, 0.0),
            };
            let clip = rig.play(node).repeat();
            if let Some(spell) = spell.filter(|spell| spell.clip() == name) {
                clip.set_weight(unwinding)
                    .set_speed(0.0)
                    .set_seek_time(spell.clip_time());
                continue;
            }
            let weight = weight * (1.0 - unwinding);
            match acting.map(|acting| (acting.clip_time(), acting.motion())) {
                // Bed work scrubs its own stretch of a clip over everything else.
                Some((at, motion)) if motion.clip == name => {
                    clip.set_weight(action).set_speed(0.0).set_seek_time(at);
                }
                _ => {
                    clip.set_weight(weight * (1.0 - action)).set_speed(speed);
                    if name == "cast" {
                        clip.set_seek_time(throw);
                    } else if name == "climb" && climb > 0.0 {
                        clip.set_seek_time(climb_time(pose.translation.y));
                    }
                }
            }
        }
    }
}

/// The leg bones a bench bends, each with the bone it points at and the way it should point,
/// seen from the farmer: thighs out along the seat, shins down to the ground. Thighs come
/// before shins, so each is aimed after its parent.
const BENCH_LEGS: [(&str, &str, Vec3); 6] = [
    ("LeftUpLeg", "LeftLeg", Vec3::new(0.14, -0.06, 1.0)),
    ("RightUpLeg", "RightLeg", Vec3::new(-0.14, -0.06, 1.0)),
    ("LeftLeg", "LeftFoot", Vec3::new(0.02, -1.0, 0.1)),
    ("RightLeg", "RightFoot", Vec3::new(-0.02, -1.0, 0.1)),
    ("LeftFoot", "LeftToeBase", Vec3::new(0.08, -0.45, 1.0)),
    ("RightFoot", "RightToeBase", Vec3::new(-0.08, -0.45, 1.0)),
];

/// The local turn that points a bone, whose child lies at `child`, along `target` in the world.
pub(super) fn aim(parent: Quat, local: Quat, child: Vec3, target: Vec3) -> Quat {
    let turned = parent * local;
    let swing = Quat::from_rotation_arc((turned * child).normalize(), target.normalize());
    parent.inverse() * swing * turned
}

/// How far the angler tips back (x) and lifts the arms (y), in radians; negative is back and up.
fn angler_pose(farm: &crate::farm::Farm, now: f32) -> Vec2 {
    use crate::farm::Move;
    if farm.showing_catch_for(now).is_some_and(|age| age < 1.5) {
        // Both arms up with the fish.
        return Vec2::new(-0.14, -2.1);
    }
    let Some(tackle) = farm.tackle(now) else {
        return Vec2::ZERO;
    };
    let Some(tension) = tackle.tension else {
        return Vec2::ZERO;
    };
    if tackle.reeling {
        // Haul, then wind down to take in line.
        let pump = (now * 5.5).sin();
        Vec2::new(
            -0.16 - 0.2 * tension - 0.08 * pump,
            -0.3 - 0.25 * tension - 0.16 * pump,
        )
    } else {
        match tackle.act {
            Move::Calm => Vec2::new(-0.05, -0.1),
            Move::Tell => Vec2::splat(0.04 * (now * 34.0).sin()),
            // Pulled forward as it runs; the rod is dropped to a jumping fish.
            Move::Run => Vec2::new(0.2, 0.08),
            Move::Leap => Vec2::new(0.12, 0.3),
        }
    }
}

pub(super) type Joints<'w, 's> = Query<'w, 's, &'static mut Transform, Without<Player>>;

/// On a bench the knees bend, at the fire the arms cook and eat, and a hooked fish is fought
/// with the whole body. No clip does any of it, so those bones are turned over whatever is playing.
pub(crate) fn strike_pose(
    farm: Option<Res<crate::farm::Farm>>,
    time: Res<Time>,
    farmers: Query<(Entity, &Player, &Transform)>,
    named: Query<(Entity, &Name)>,
    parents: Query<&ChildOf>,
    mut joints: Joints,
    mut found: Local<std::collections::HashMap<&'static str, Entity>>,
    // The angler's pose and how fast it is changing, sprung so that a strike snaps.
    mut haul: Local<(Vec2, Vec2)>,
) {
    let Ok((farmer, player, stance)) = farmers.single() else {
        return;
    };
    // On a bed the legs stay crossed.
    let bench = if player.seat > 0.0 && player.bed.is_none() {
        player.sit_blend
    } else {
        0.0
    };
    let at_fire = farm
        .as_deref()
        .map(|farm| farm.fire_pose(time.elapsed_secs()))
        .unwrap_or_default();
    let wanted = farm
        .as_deref()
        .filter(|farm| farm.acting().is_none() && player.gait_blend < 0.1)
        .map_or(Vec2::ZERO, |farm| angler_pose(farm, time.elapsed_secs()));
    let dt = time.delta_secs().min(0.03);
    let (pose, speed) = *haul;
    let speed = speed + ((wanted - pose) * 140.0 - speed * 15.0) * dt;
    *haul = (pose + speed * dt, speed);
    let pose = haul.0;
    let hauling = pose.length() > 0.005;
    let legs = BENCH_LEGS.iter().filter(|_| bench >= 0.001);
    let aims: Vec<_> = legs
        .map(|&aim| (aim, bench))
        .chain(at_fire.into_iter().map(|aim| (aim, 1.0)))
        .collect();
    if player.bike.is_none() && aims.is_empty() && !hauling {
        return;
    }
    // Suppliers share the rig, so only the farmer's own bones count.
    let mut bone = |suffix: &'static str| {
        if let Some(&held) = found.get(suffix)
            && named.contains(held)
        {
            return Some(held);
        }
        let entity = named.iter().find_map(|(entity, name)| {
            (name.as_str().strip_prefix("mixamorig:") == Some(suffix)
                && parents.iter_ancestors(entity).any(|up| up == farmer))
            .then_some(entity)
        })?;
        found.insert(suffix, entity);
        Some(entity)
    };
    if let Some(angle) = player.bike {
        super::ride::pose(angle, farmer, bone, &parents, &mut joints);
        return;
    }
    // The back first, so the arms turn from where it has carried them.
    let turns: Vec<_> = [("Spine", pose.x), ("RightArm", pose.y), ("LeftArm", pose.y)]
        .into_iter()
        .filter(|_| hauling)
        .filter_map(|(name, angle)| Some((bone(name)?, angle)))
        .collect();
    let aims: Vec<_> = aims
        .into_iter()
        .filter_map(|((name, child, way), weight)| Some((bone(name)?, bone(child)?, way, weight)))
        .collect();
    for (bone, angle) in turns {
        let mut parent = Quat::IDENTITY;
        for up in parents.iter_ancestors(bone) {
            if up == farmer {
                break;
            }
            if let Ok(joint) = joints.get(up) {
                parent = joint.rotation * parent;
            }
        }
        // About the farmer's own sideways axis.
        let turn = Quat::from_rotation_x(angle);
        if let Ok(mut joint) = joints.get_mut(bone) {
            joint.rotation = parent.inverse() * turn * parent * joint.rotation;
        }
    }
    for (bone, child, way, weight) in aims {
        // The bone's parents as this frame's clip left them, up to the farmer.
        let mut parent = Quat::IDENTITY;
        for up in parents.iter_ancestors(bone) {
            if up == farmer {
                break;
            }
            if let Ok(joint) = joints.get(up) {
                parent = joint.rotation * parent;
            }
        }
        let parent = stance.rotation * parent;
        let Ok(toward) = joints.get(child).map(|joint| joint.translation) else {
            continue;
        };
        if let Ok(mut joint) = joints.get_mut(bone) {
            let bent = aim(parent, joint.rotation, toward, stance.rotation * way);
            joint.rotation = joint.rotation.slerp(bent, weight);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rig_has_every_clip_by_name() {
        let glb = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/farm/supplier-rig.glb"
        ))
        .unwrap();
        let length = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&glb[20..20 + length]).unwrap();
        let named: Vec<_> = json["animations"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|clip| clip["name"].as_str())
            .collect();
        for clip in CLIPS {
            assert!(named.contains(&clip), "missing {clip}");
        }
    }

    #[test]
    fn a_bone_is_aimed_where_asked_whatever_its_parent_is_doing() {
        let parent = Quat::from_euler(EulerRot::XYZ, 0.4, -1.2, 2.0);
        let local = Quat::from_rotation_x(2.9);
        for target in [Vec3::Z, Vec3::NEG_Y, Vec3::new(0.1, -0.5, 1.0)] {
            let bent = aim(parent, local, Vec3::Y * 0.23, target);
            let points = (parent * bent * Vec3::Y).dot(target.normalize());
            assert!(points > 0.999, "{target}: {points}");
        }
    }

    #[test]
    fn a_walk_plays_only_the_walk_and_a_run_only_the_run() {
        assert_eq!(running_share(crate::character::WALK_SPEED), 0.0);
        assert_eq!(running_share(crate::character::RUN_SPEED), 1.0);
    }

    #[test]
    fn climbing_alternates_feet_each_rung_and_stops_on_support() {
        let top = super::super::LADDER_TOP;
        let rise = crate::farm::RUNG_RISE;
        assert!((climb_time(top) - 0.125).abs() < 0.001);
        assert!((climb_time(top - rise) - 0.5).abs() < 0.001);
        assert!((climb_time(top - 2.0 * rise) - climb_time(top)).abs() < 0.001);
    }

    #[test]
    fn a_throw_draws_back_snaps_forward_and_settles() {
        let at = |charging, out, power| {
            cast_time(crate::farm::Tackle {
                charging,
                out,
                power,
                nibble: 0.0,
                biting: false,
                tension: None,
                act: Default::default(),
                through: 0.0,
                species: 0,
                reeling: false,
            })
        };
        assert_eq!(at(true, 0.0, 0.0), READY);
        assert_eq!(at(true, 0.0, 1.0), BACK);
        assert_eq!(at(false, DRAWN, 0.3), BACK);
        assert_eq!(at(false, CAST_RELEASE, 0.3), LET_GO);
        assert_eq!(at(false, CAST_END, 0.3), SETTLED);
    }

    #[test]
    fn both_farmers_have_the_clips_and_wear_a_head() {
        farmer_wears("farm/people/player.glb", "body.head", true);
        farmer_wears("farm/people/player.glb", "top.shirt", true);
        farmer_wears("farm/supplier-rig.glb", "Head_Male_Swept", true);
        farmer_wears("farm/supplier-rig.glb", "Head_Female_Swept", false);
    }

    fn farmer_wears(model: &str, part: &str, expected: bool) {
        let bytes = std::fs::read(format!("assets/{model}")).unwrap();
        let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let glb: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
        let names: Vec<_> = glb["animations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|clip| clip["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, CLIPS);
        let worn = glb["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|node| node["name"] == part)
            .unwrap_or_else(|| panic!("missing part {part}"))["extras"]["worn"]
            .as_bool();
        assert_eq!(worn, Some(expected), "{part}");
    }
}
