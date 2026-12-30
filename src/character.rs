use bevy::prelude::*;

mod animate;
mod attack;
pub(crate) mod creator;
mod equipment;
pub(crate) mod join;
mod locomotion;
pub(crate) mod look;
mod outfit;
pub(crate) mod ride;
pub(crate) mod fill;
pub(crate) mod villagers;
pub(crate) use animate::{CAST_RELEASE, animate, strike_pose};
use animate::rig;
use attack::Attack;
#[cfg(test)]
pub(crate) use equipment::equip;
use equipment::{Equipment, Slot};
use locomotion::{CYCLE_METERS, HIP_DROP, SHIN, STAND_HEIGHT, THIGH, walk_pose};
pub(crate) use outfit::dress;

use crate::visual::{self, Visuals};

/// How large people stand beside the size they are modelled at, which is a head taller than the
/// doors, benches and lamp posts were made for.
pub(crate) const SIZE: f32 = 0.78;
const WALK_SPEED: f32 = 1.8;
/// On the farm WASD walks; holding Shift runs while there is breath for it.
const RUN_SPEED: f32 = 2.9;
/// Seconds of running that empty a full stamina bar, and of rest that refill it.
const SPRINT_SECONDS: f32 = 6.0;
const REST_SECONDS: f32 = 4.0;
/// A winded farmer runs again once this much stamina is back.
const SECOND_WIND: f32 = 0.25;
/// The pace of the crawl and ladder clips, so hands and feet do not slide.
const CRAWL_SPEED: f32 = 0.5;
/// Lying down: how far from the middle of the bed the feet are, how deep the back is, and how
/// far back the farmer tips, short of flat so that the head is up on the pillows.
const LIE_FEET: f32 = 0.6;
const LIE_BACK: f32 = 0.09;
const LIE_TIP: f32 = 1.39;
const CLIMB_SPEED: f32 = 0.65;
const LADDER_TOP: f32 = 1.3 * crate::farm::BUILDING_SCALE;

fn model(commands: &mut Commands, assets: Option<&AssetServer>, joint: Entity, name: &str) {
    if let Some(assets) = assets {
        visual::scene(
            commands,
            assets,
            format!("swordsman/{name}.glb#Scene0"),
            Transform::IDENTITY,
            Some(joint),
        );
    }
}

#[derive(Component, Default)]
#[require(look::Wearer)]
pub(crate) struct Player {
    velocity: Vec3,
    pub(crate) helm: crate::farm::Helm,
    gait_phase: f32,
    gait_blend: f32,
    turn_lean: f32,
    attack: Attack,
    /// Stamina used up, from 0 rested to 1 empty.
    spent: f32,
    winded: bool,
    /// How much longer a sprint lasts and how much quicker the farmer goes than usual,
    /// each held as the extra over one.
    endurance: f32,
    haste: f32,
    pub(crate) bike: Option<f32>,
    sitting: bool,
    sit_blend: f32,
    /// How high what is being sat on stands.
    seat: f32,
    /// How high above the ground floor of a building the farmer stands: up a storey or stairs.
    storey: f32,
    /// Where to step to on getting up from it.
    off_seat: Option<Vec2>,
    /// The bed being lain on: its middle, and the way the feet point.
    bed: Option<(Vec2, f32)>,
    lie_blend: f32,
    crawling: bool,
    crawl_blend: f32,
    /// On the ladder, and whether headed up it.
    ladder: Option<bool>,
}

impl Player {
    pub(crate) fn speed(&self) -> f32 {
        self.velocity.length()
    }

    pub(crate) fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub(crate) fn stamina(&self) -> f32 {
        1.0 - self.spent
    }

    pub(crate) fn sitting(&self) -> bool {
        self.sitting
    }

    /// Sits on a bench or lies on a bed, with clear ground at `front`.
    pub(crate) fn take_seat(&mut self, rest: crate::visual::Rest, front: Vec2) {
        self.sitting = true;
        self.seat = rest.height;
        self.off_seat = Some(front);
        self.bed = rest.bed.then_some((rest.at, rest.yaw));
    }

    /// The middle of the bed being lain on.
    pub(crate) fn lying_at(&self) -> Option<Vec2> {
        self.bed.map(|(at, _)| at)
    }

    /// Lays the farmer along the bed, or sits them up on it, as far as `lie_blend` has gone.
    fn stretch_out(&self, at: &mut Transform) {
        let Some((middle, yaw)) = self.bed else {
            return;
        };
        let level = Quat::from_rotation_y(yaw);
        let feet = level * Vec3::Z * LIE_FEET * self.lie_blend;
        (at.translation.x, at.translation.z) = (middle.x + feet.x, middle.y + feet.z);
        at.translation.y += LIE_BACK * self.lie_blend;
        at.rotation = level * Quat::from_rotation_x(-LIE_TIP * self.lie_blend);
    }

    /// Steps off a seat. It stands in the way, so staying put would trap the farmer inside it.
    pub(crate) fn leave_seat(&mut self, at: &mut Transform) {
        if let Some(front) = self.off_seat.take() {
            (at.translation.x, at.translation.z) = (front.x, front.y);
        }
        if let Some((_, yaw)) = self.bed.take() {
            at.rotation = Quat::from_rotation_y(yaw);
            self.lie_blend = 0.0;
        }
    }

    /// How far onto the seat or bed the farmer has got.
    fn rested(&self) -> f32 {
        (self.sit_blend + self.lie_blend).min(1.0)
    }

    pub(crate) fn seated(&self) -> bool {
        self.sitting && self.seat > 0.0
    }

    pub(crate) fn sit(&mut self, down: bool) {
        self.sitting = down;
        if down {
            self.seat = 0.0;
        }
    }

    pub(crate) fn crawling(&self) -> bool {
        self.crawling
    }

    pub(crate) fn crawl(&mut self, down: bool) {
        self.crawling = down;
    }

    pub(crate) fn climbing(&self) -> Option<bool> {
        self.ladder
    }

    pub(crate) fn climb(&mut self, up: bool) {
        self.ladder = Some(up);
    }

    /// A rest that fills the stamina bar at once.
    pub(crate) fn rest(&mut self) {
        self.spent = 0.0;
        self.winded = false;
    }

    /// Multipliers on stamina and pace, from whatever the farmer has had.
    pub(crate) fn boost(&mut self, endurance: f32, haste: f32) {
        self.endurance = endurance - 1.0;
        self.haste = haste - 1.0;
    }

    fn breathe(&mut self, running: bool, dt: f32) {
        let endurance = 1.0 + self.endurance;
        let change = if running {
            dt / (SPRINT_SECONDS * endurance)
        } else {
            -dt * endurance / REST_SECONDS
        };
        self.spent = (self.spent + change).clamp(0.0, 1.0);
        self.winded = if self.winded {
            self.spent > 1.0 - SECOND_WIND
        } else {
            self.spent >= 1.0
        };
    }

    pub(crate) fn stop(&mut self) {
        self.helm = default();
        self.velocity = Vec3::ZERO;
        self.gait_blend = 0.0;
    }
}

#[derive(Component)]
pub(crate) enum Joint {
    Hips,
    Chest,
    Head,
    Shoulder { side: f32 },
    Elbow { side: f32 },
    Wrist { side: f32 },
    Hip { side: f32 },
    Knee { side: f32 },
    Ankle { side: f32 },
    Tabard,
}

fn joint(
    commands: &mut Commands,
    parent: Entity,
    name: &'static str,
    offset: Vec3,
    joint: Joint,
) -> Entity {
    commands
        .spawn((
            Name::new(name),
            joint,
            Transform::from_translation(offset),
            Visibility::Inherited,
            ChildOf(parent),
        ))
        .id()
}

pub(crate) fn spawn(
    mut commands: Commands,
    farm: Option<Res<crate::farm::Farm>>,
    assets: Option<Res<AssetServer>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let player = commands
        .spawn((
            Name::new(if farm.is_some() {
                "Farmer"
            } else {
                "Swordsman"
            }),
            Player::default(),
            Transform::IDENTITY,
            Visibility::Inherited,
        ))
        .id();
    let assets = assets.as_deref();
    if farm.is_some() {
        if let Some(assets) = assets {
            let rider = visual::scene(
                &mut commands,
                assets,
                format!("{}#Scene0", rig()),
                Transform::from_scale(Vec3::splat(SIZE)),
                Some(player),
            );
            commands.entity(rider).insert(crate::farm::Rider);
        }
        return;
    }
    let hips = joint(
        &mut commands,
        player,
        "Pelvis",
        Vec3::Y * STAND_HEIGHT,
        Joint::Hips,
    );
    let chest = joint(&mut commands, hips, "Chest", Vec3::Y * 0.15, Joint::Chest);
    let head = joint(&mut commands, chest, "Head", Vec3::Y * 0.56, Joint::Head);
    model(&mut commands, assets, hips, "pelvis");
    model(&mut commands, assets, chest, "chest");
    model(&mut commands, assets, head, "head");
    let tabard = joint(
        &mut commands,
        hips,
        "Tabard hem",
        Vec3::new(0.0, 0.022, 0.163),
        Joint::Tabard,
    );
    model(&mut commands, assets, tabard, "tabard");

    let mut hands = Vec::new();
    for (side, shoulder_name, elbow_name, hand_name, hip_name, knee_name) in [
        (
            -1.0,
            "Right shoulder",
            "Right elbow",
            "Right hand",
            "Right hip",
            "Right knee",
        ),
        (
            1.0,
            "Left shoulder",
            "Left elbow",
            "Left hand",
            "Left hip",
            "Left knee",
        ),
    ] {
        let shoulder = joint(
            &mut commands,
            chest,
            shoulder_name,
            Vec3::new(side * 0.295, 0.386, 0.0),
            Joint::Shoulder { side },
        );
        let elbow = joint(
            &mut commands,
            shoulder,
            elbow_name,
            Vec3::new(side * 0.028, -0.292, 0.0),
            Joint::Elbow { side },
        );
        let hand = joint(
            &mut commands,
            elbow,
            hand_name,
            Vec3::new(0.0, -0.26, 0.01),
            Joint::Wrist { side },
        );
        hands.push(hand);
        model(&mut commands, assets, shoulder, "upper-arm");
        model(&mut commands, assets, elbow, "forearm");
        model(&mut commands, assets, hand, "hand");

        let hip = joint(
            &mut commands,
            hips,
            hip_name,
            Vec3::new(side * 0.115, -HIP_DROP, 0.0),
            Joint::Hip { side },
        );
        let knee = joint(
            &mut commands,
            hip,
            knee_name,
            Vec3::NEG_Y * THIGH,
            Joint::Knee { side },
        );
        let ankle = joint(
            &mut commands,
            knee,
            if side < 0.0 {
                "Right ankle"
            } else {
                "Left ankle"
            },
            Vec3::NEG_Y * SHIN,
            Joint::Ankle { side },
        );
        model(&mut commands, assets, hip, "thigh");
        model(&mut commands, assets, knee, "boot");
        model(&mut commands, assets, ankle, "foot");
    }

    let sockets = [
        (Slot::Headgear, head, "Headgear socket", Vec3::Y * 0.18),
        (Slot::Armor, chest, "Armor socket", Vec3::Y * 0.23),
        (
            Slot::Shield,
            hands[1],
            "Shield socket",
            Vec3::new(0.12, 0.08, 0.02),
        ),
        (Slot::Weapon, hands[0], "Weapon socket", Vec3::Z * 0.035),
        (
            Slot::Eyewear,
            head,
            "Eyewear socket",
            Vec3::new(0.0, 0.165, 0.113),
        ),
        (
            Slot::Mouthpiece,
            head,
            "Mouthpiece socket",
            Vec3::new(0.0, 0.078, 0.088),
        ),
        (
            Slot::Wings,
            chest,
            "Wings socket",
            Vec3::new(0.0, 0.27, -0.26),
        ),
    ]
    .map(|(slot, parent, name, offset)| {
        let entity = equipment::socket(&mut commands, parent, name, offset);
        let transform = Transform::from_translation(offset);
        let fit = match slot {
            Slot::Weapon => transform.with_rotation(Quat::from_rotation_z(0.5)),
            Slot::Eyewear | Slot::Mouthpiece => transform.with_scale(Vec3::splat(0.70)),
            _ => transform,
        };
        commands.entity(entity).insert(fit);
        (slot, entity)
    });
    let mut visuals = Visuals::new(&mut meshes, &mut materials);
    let equipment = Equipment::spawn(&mut commands, &mut visuals, assets, sockets);
    commands.entity(player).insert(equipment);
}

fn movement_direction(keys: &ButtonInput<KeyCode>) -> Vec3 {
    let axis =
        |positive, negative| f32::from(keys.pressed(positive)) - f32::from(keys.pressed(negative));
    Vec3::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        0.0,
        axis(KeyCode::KeyS, KeyCode::KeyW),
    )
    .normalize_or_zero()
}

pub(crate) fn move_player(
    #[cfg(not(target_arch = "wasm32"))] hud: Option<Res<crate::farm::hud::Hud>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    farm: Option<Res<crate::farm::Farm>>,
    custom: Option<Res<crate::custom_world::Custom>>,
    mut snow: Option<ResMut<crate::world::Snowpack>>,
    mut players: Query<(&mut Transform, &mut Player)>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if hud.is_some_and(|hud| hud.captured) {
        return;
    }
    if farm
        .as_deref()
        .is_some_and(|farm| farm.boat_camera().is_some())
    {
        return;
    }
    let direction = movement_direction(&keys);
    let dt = time.delta_secs();
    let sailing = farm.as_deref().is_some_and(crate::farm::Farm::is_sailing);
    let diving = farm.as_deref().is_some_and(crate::farm::Farm::is_diving);
    let (lower, upper) = if let Some(custom) = custom.as_deref() {
        custom.bounds()
    } else if let Some(farm) = farm.as_deref() {
        farm.movement_bounds()
    } else {
        (Vec3::new(-3.1, 0.0, -2.45), Vec3::new(3.1, 0.0, 2.45))
    };
    for (mut transform, mut player) in &mut players {
        if sailing
            || diving
            || player.ladder.is_some()
            || player.sitting
            || player.crawling
            || farm
                .as_deref()
                .is_none_or(|f| f.is_indoors() || f.is_working())
        {
            player.bike = None;
        }
        if let Some(up) = player.ladder {
            let up = keys.pressed(KeyCode::KeyW) || (up && !keys.pressed(KeyCode::KeyS));
            climb(&mut transform, &mut player, up, dt);
            continue;
        }
        player
            .attack
            .advance(farm.is_none() && keys.just_pressed(KeyCode::Space), dt);
        let brace = player.attack.pose().brace;
        let old_position = transform.translation;
        let ashore = farm.is_some() && !sailing && !diving;
        // Bed work holds the farmer still; an ordered walk steers when no key does.
        let working = farm.as_deref().is_some_and(crate::farm::Farm::is_working);
        let goal = farm
            .as_deref()
            .and_then(crate::farm::Farm::walk_goal)
            .filter(|_| direction == Vec3::ZERO);
        let to_goal = goal.map(|goal| (goal - old_position).with_y(0.0));
        let passing = farm.as_deref().is_some_and(crate::farm::Farm::walks_on);
        let direction = if working {
            Vec3::ZERO
        } else {
            to_goal.map_or(direction, |to| to.normalize_or_zero())
        };
        if direction != Vec3::ZERO || working || sailing || diving {
            player.sitting = false;
            player.leave_seat(&mut transform);
        }
        if working || sailing || diving {
            player.crawling = false;
        }
        let low = f32::from(player.crawling);
        player.crawl_blend += (low - player.crawl_blend) * (1.0 - (-9.0 * dt).exp());
        // Passing the time in bed is done sitting up.
        let lie = player.sitting
            && player.bed.is_some()
            && farm.as_deref().is_none_or(|farm| farm.spell().is_none());
        let settle = 1.0 - (-9.0 * dt).exp();
        player.sit_blend += (f32::from(player.sitting && !lie) - player.sit_blend) * settle;
        player.lie_blend += (f32::from(lie) - player.lie_blend) * settle;
        let running = ashore
            && player.bike.is_none()
            && direction != Vec3::ZERO
            && !player.winded
            && !player.crawling
            && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        // God mode never tires.
        let god = farm.as_deref().is_some_and(|farm| farm.dev);
        player.breathe(running && !god, dt);
        let acceleration = if direction == Vec3::ZERO { 18.0 } else { 14.0 };
        let speed = if diving {
            1.78
        } else if ashore {
            let pace = if let (Some(_), Some(farm)) = (player.bike, farm.as_deref()) {
                farm.bike_speed()
            } else if player.crawling {
                CRAWL_SPEED
            } else if running {
                RUN_SPEED
            } else {
                WALK_SPEED
            };
            // Deep snow drags at the ankles until it has been trodden down.
            let ahead = (old_position + direction * 0.3).xz();
            let pace = pace * snow.as_ref().map_or(1.0, |snow| snow.pace(ahead));
            // Get up before setting off.
            let pace = pace * (1.0 + player.haste) * (1.0 - player.sit_blend);
            // Ease into an ordered spot so the farmer does not overshoot it.
            to_goal
                .filter(|_| !passing)
                .map_or(pace, |to| (to.length() * 7.0).max(0.3).min(pace))
        } else {
            WALK_SPEED * (1.0 - 0.42 * brace)
        };
        let aboard = sailing && !diving;
        let velocity = if aboard {
            player.helm.navigate(
                &mut transform.rotation,
                &keys,
                &time,
                farm.as_deref().is_some_and(crate::farm::Farm::under_sail),
                old_position,
            )
        } else {
            player.velocity
                + (direction * speed - player.velocity).clamp_length_max(acceleration * dt)
        };
        let desired = old_position + velocity * dt;
        let bounded = desired.clamp(lower, upper);
        transform.translation = match farm.as_deref() {
            Some(farm) if !diving => farm.keep_ashore(old_position, bounded, player.storey),
            _ => bounded,
        };
        // Over hills, down hollows and across the bridge.
        if !diving
            && !farm
                .as_deref()
                .is_some_and(|farm| farm.under_way() || farm.is_indoors())
        {
            let at = Vec2::new(transform.translation.x, transform.translation.z);
            player.storey = farm
                .as_deref()
                .map_or(0.0, |farm| farm.houses().height(at, player.storey, dt));
            transform.translation.y =
                crate::world::relief::footing(at) + player.storey + player.seat * player.rested();
        } else if let Some(floor) = farm
            .as_deref()
            .and_then(|farm| farm.indoor_floor(transform.translation.xz()))
        {
            transform.translation.y = floor + player.seat * player.rested();
        }
        player.stretch_out(&mut transform);
        let mut movement = transform.translation - old_position;
        if !diving {
            movement.y = 0.0;
        }
        if dt > 0.0 {
            player.velocity = if aboard {
                let actual = movement.with_y(0.0) / dt;
                if desired.x != bounded.x || desired.z != bounded.z {
                    player.helm.contact(actual);
                }
                actual
            } else {
                movement / dt
            };
            if let Some(angle) = &mut player.bike {
                *angle = ride::advance(*angle, movement.xz().length());
            }
            let speed_ratio = if player.bike.is_some() || sailing && !diving {
                0.0
            } else {
                (player.velocity.length() / WALK_SPEED).min(1.0)
            };
            let blend = 1.0 - (-12.0 * dt).exp();
            player.gait_blend += (speed_ratio - player.gait_blend) * blend;
            let stride_speed = player.velocity.length().max(player.gait_blend * 0.52);
            let before = player.gait_phase;
            player.gait_phase = (before + stride_speed * dt / CYCLE_METERS).fract();
            // A foot lies flat under the farmer a quarter of the way through each half turn.
            let (early, late) = ((before + 0.75).fract(), (player.gait_phase + 0.75).fract());
            let landed = (early * 2.0).floor() != (late * 2.0).floor();
            if let (Some(snow), Some(farm)) = (snow.as_deref_mut(), farm.as_deref()) {
                let at = transform.translation.xz();
                let grounded = ashore
                    && !farm.is_indoors()
                    && player.sit_blend < 0.1
                    && (transform.translation.y - crate::world::relief::footing(at)).abs() < 0.05;
                if grounded && landed && player.gait_blend > 0.3 {
                    let paved = farm.painted().at(at).is_some_and(|tile| !tile.is_turf())
                        || crate::world::town::laid().at(at).is_some();
                    snow.footfall(
                        at,
                        player.velocity.xz(),
                        late < 0.5,
                        paved,
                    );
                } else if !grounded {
                    snow.lift();
                }
            }
        }
        let steering = if direction == Vec3::ZERO {
            Vec3::ZERO
        } else {
            player.velocity.normalize_or_zero().lerp(direction, 0.35)
        };
        let steering = farm
            .as_deref()
            .and_then(crate::farm::Farm::work_focus)
            .map_or(steering, |focus| {
                (focus - transform.translation)
                    .with_y(0.0)
                    .normalize_or_zero()
            });
        let forward = transform.rotation * Vec3::Z;
        let lean = forward.cross(steering).y * player.gait_blend;
        player.turn_lean += (lean - player.turn_lean) * (1.0 - (-10.0 * dt).exp());
        if !aboard && steering != Vec3::ZERO {
            let facing = Quat::from_rotation_y(steering.x.atan2(steering.z));
            transform.rotation = transform.rotation.rotate_towards(facing, 8.5 * dt);
        }
    }
}

/// One frame on the water tower's ladder; reaching the bottom steps off it.
fn climb(transform: &mut Transform, player: &mut Player, up: bool, dt: f32) {
    let way = if up { 1.0 } else { -1.0 };
    let from = transform.translation.y;
    let height = (from + way * CLIMB_SPEED * dt).clamp(0.0, LADDER_TOP);
    let (target, facing) = crate::farm::ladder(height);
    // Ease into the rails over the first half rung instead of snapping from reach distance.
    let mount = if up && height < crate::farm::RUNG_RISE * 0.5 {
        (1.0 - (-18.0 * dt).exp()).max(crate::farm::ladder_grip(height))
    } else {
        1.0
    };
    transform.translation = transform.translation.lerp(target, mount).with_y(height);
    transform.rotation = transform.rotation.slerp(facing, mount);
    let off = height == 0.0 && !up;
    player.ladder = (!off).then_some(up);
    player.velocity = if off || dt <= 0.0 {
        Vec3::ZERO
    } else {
        Vec3::Y * (height - from) / dt
    };
    player.gait_blend = 0.0;
    player.turn_lean = 0.0;
    player.sitting = false;
    player.crawling = false;
    player.sit_blend = 0.0;
    player.crawl_blend = 0.0;
    player.breathe(false, dt);
}

pub(crate) fn pose(
    time: Res<Time>,
    players: Query<&Player>,
    mut joints: Query<(&Joint, &mut Transform)>,
) {
    let Ok(player) = players.single() else { return };
    let attack = player.attack.pose();
    let gait = walk_pose(player.gait_phase, player.gait_blend, attack.brace);
    let cycle = player.gait_phase * std::f32::consts::TAU;
    let step = (cycle - 0.26).cos() * player.gait_blend;
    let weight_shift = (cycle - 0.2).sin() * player.gait_blend;
    let breathing = 0.018 * (time.elapsed_secs() * 2.1).sin();
    for (joint, mut transform) in &mut joints {
        transform.rotation = match *joint {
            Joint::Hips => {
                transform.translation.x = gait.pelvis_shift;
                transform.translation.y = gait.pelvis_height;
                Quat::IDENTITY
            }
            Joint::Chest => Quat::from_euler(
                EulerRot::YXZ,
                -step * 0.14 + attack.chest.x,
                player.gait_blend * 0.072 + breathing + attack.chest.y,
                -weight_shift * 0.055 - player.turn_lean * 0.15 + attack.chest.z,
            ),
            Joint::Head => Quat::from_euler(
                EulerRot::YXZ,
                step * 0.11 - attack.chest.x * 0.40,
                -0.04 - breathing * 0.6,
                weight_shift * 0.042 + player.turn_lean * 0.09 - attack.chest.z * 0.4,
            ),
            Joint::Shoulder { side } => {
                let slash = if side < 0.0 {
                    attack.shoulder
                } else {
                    Vec3::new(
                        -attack.chest.x * 0.32,
                        -attack.brace * 0.14,
                        attack.brace * 0.09,
                    )
                };
                Quat::from_euler(
                    EulerRot::YXZ,
                    side * weight_shift * 0.061 + slash.x,
                    -side * step * if side < 0.0 { 0.34 } else { 0.22 }
                        - if side < 0.0 { 0.0 } else { 0.20 }
                        + slash.y,
                    side * (0.065 + step.abs() * 0.042) + slash.z,
                )
            }
            Joint::Elbow { side } => Quat::from_rotation_x(if side < 0.0 {
                -0.24 + attack.elbow + step * 0.10
            } else {
                -0.58 - step * 0.08 - attack.brace * 0.11
            }),
            Joint::Wrist { side } if side < 0.0 => Quat::from_euler(
                EulerRot::YXZ,
                attack.wrist.x,
                attack.wrist.y + step * 0.055,
                attack.wrist.z,
            ),
            Joint::Wrist { .. } => Quat::from_rotation_x(-step * 0.045),
            Joint::Hip { side } => {
                let leg = gait.leg(side);
                Quat::from_rotation_z(leg.roll) * Quat::from_rotation_x(leg.hip)
            }
            Joint::Knee { side } => Quat::from_rotation_x(gait.leg(side).knee),
            Joint::Ankle { side } => {
                let leg = gait.leg(side);
                Quat::from_rotation_x(-leg.hip - leg.knee)
                    * Quat::from_rotation_z(-leg.roll)
                    * Quat::from_rotation_x(leg.foot)
            }
            Joint::Tabard => Quat::from_euler(
                EulerRot::XYZ,
                -0.16 - ((cycle - 0.65) * 2.0).sin().abs() * 0.17 * player.gait_blend,
                0.0,
                (cycle - 0.75).sin() * 0.19 * player.gait_blend,
            ),
        };
    }
}

/// Puts the stamina bar and the sit button on the web HUD.
#[cfg(target_arch = "wasm32")]
pub(crate) fn show_farmer(
    players: Query<(&Transform, &Player)>,
    mut shown: Local<Option<FarmerHud>>,
) {
    let Ok((at, player)) = players.single() else {
        return;
    };
    let now = FarmerHud {
        stamina: (player.stamina() * 100.0).round() as u32,
        sitting: player.sitting(),
        on_bench: player.seated(),
        crawling: player.crawling(),
        climbing: player.climbing(),
        by_ladder: crate::farm::by_ladder(at.translation),
    };
    if *shown == Some(now) {
        return;
    }
    let Some(doc) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let (Some(bar), Some(climb)) = (
        doc.get_element_by_id("farm-stamina"),
        doc.get_element_by_id("farm-climb"),
    ) else {
        return;
    };
    if let Some(stat) = doc.get_element_by_id("stat-stamina") {
        stat.set_text_content(Some(&format!("{}%", now.stamina)));
        let _ = stat.set_attribute("style", &format!("--left: {}%", now.stamina));
    }
    let _ = bar.set_attribute("aria-valuenow", &now.stamina.to_string());
    let _ = bar.set_attribute("style", &format!("--left: {}%", now.stamina));
    let _ = if now.stamina == 100 {
        bar.set_attribute("hidden", "")
    } else {
        bar.remove_attribute("hidden")
    };
    if let Some(chill) = doc.get_element_by_id("farm-chill") {
        let _ = chill.remove_attribute("hidden");
        // On their feet, only music, joints and the bong are on the wheel.
        let _ = if now.sitting {
            chill.remove_attribute("data-standing")
        } else {
            chill.set_attribute("data-standing", "")
        };
        // The gravity bong's bucket has no room on a bench.
        if let Ok(Some(gravity)) = chill.query_selector("[data-action=gravity]") {
            let _ = if now.on_bench {
                gravity.set_attribute("disabled", "")
            } else {
                gravity.remove_attribute("disabled")
            };
        }
    }
    climb.set_text_content(Some(match now.climbing {
        Some(true) => "Climb down",
        Some(false) => "Climb up",
        None => "Climb",
    }));
    // Offered only where there is a ladder to take hold of.
    let _ = if now.by_ladder || now.climbing.is_some() {
        climb.remove_attribute("hidden")
    } else {
        climb.set_attribute("hidden", "")
    };
    *shown = Some(now);
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct FarmerHud {
    stamina: u32,
    sitting: bool,
    on_bench: bool,
    crawling: bool,
    climbing: Option<bool>,
    by_ladder: bool,
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn show_farmer() {}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::transform::TransformPlugin;
    use std::time::Duration;

    #[test]
    fn a_bed_lays_the_farmer_face_up_and_getting_up_stands_them_beside_it() {
        let mut player = Player::default();
        let mut at = Transform::from_xyz(3.0, 0.0, 2.0);
        let rest = crate::visual::Rest {
            at: Vec2::new(2.0, 2.0),
            yaw: 0.0,
            height: 0.5,
            bed: true,
        };
        player.take_seat(rest, Vec2::new(3.0, 2.0));
        player.lie_blend = 1.0;
        player.stretch_out(&mut at);
        assert!((at.rotation * Vec3::Z).abs_diff_eq(Vec3::Y, 0.25), "face up");
        assert!((at.rotation * Vec3::Y).abs_diff_eq(Vec3::NEG_Z, 0.25), "head at the head");
        player.leave_seat(&mut at);
        assert_eq!((at.translation.x, at.translation.z), (3.0, 2.0));
        assert!((at.rotation * Vec3::Y).abs_diff_eq(Vec3::Y, 0.001));
        assert_eq!(player.lying_at(), None);
    }

    #[test]
    fn movement_uses_world_axes_and_normalizes_diagonals() {
        for (key, world_axis) in [
            (KeyCode::KeyW, Vec3::NEG_Z),
            (KeyCode::KeyS, Vec3::Z),
            (KeyCode::KeyA, Vec3::NEG_X),
            (KeyCode::KeyD, Vec3::X),
        ] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            assert_eq!(movement_direction(&keys), world_axis);
        }
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyD);
        assert!(movement_direction(&keys).abs_diff_eq((Vec3::X - Vec3::Z).normalize(), 0.00001));
        keys.press(KeyCode::KeyA);
        assert_eq!(movement_direction(&keys), Vec3::NEG_Z);
    }

    #[test]
    fn the_ladder_is_climbed_and_stepped_off_at_the_bottom() {
        let mut farmer = Player::default();
        let mut at = Transform::IDENTITY;
        farmer.climb(true);
        climb(&mut at, &mut farmer, true, 1.0);
        assert!(at.translation.y > 0.0 && farmer.climbing() == Some(true));
        climb(&mut at, &mut farmer, true, 10.0);
        assert!(at.translation.y == LADDER_TOP && farmer.climbing().is_some());
        climb(&mut at, &mut farmer, false, 10.0);
        assert!(at.translation.y == 0.0 && farmer.climbing().is_none());
        assert!(crate::farm::by_ladder(at.translation));
    }

    #[test]
    fn running_tires_and_rest_restores() {
        let mut farmer = Player::default();
        farmer.breathe(true, SPRINT_SECONDS);
        assert!(farmer.winded && farmer.stamina() == 0.0);
        farmer.breathe(false, REST_SECONDS * SECOND_WIND * 0.5);
        assert!(farmer.winded);
        farmer.breathe(false, REST_SECONDS * SECOND_WIND);
        assert!(!farmer.winded);
        farmer.breathe(false, REST_SECONDS);
        assert_eq!(farmer.stamina(), 1.0);
    }

    fn named(world: &mut World, label: &str) -> Entity {
        world
            .query::<(Entity, &Name)>()
            .iter(world)
            .find(|(_, name)| name.as_str() == label)
            .unwrap()
            .0
    }

    #[test]
    fn equipment_cycles_and_follows_the_animated_rig() {
        let mut app = App::new();
        app.add_plugins(TransformPlugin)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time>()
            .add_systems(Startup, spawn)
            .add_systems(Update, (move_player, pose, equip).chain());
        app.update();

        for (item, socket, anchor, key, initial) in [
            (
                "Iron helm",
                "Headgear socket",
                "Head",
                KeyCode::Digit1,
                Visibility::Inherited,
            ),
            (
                "Iron cuirass",
                "Armor socket",
                "Chest",
                KeyCode::Digit2,
                Visibility::Inherited,
            ),
            (
                "Guild shield",
                "Shield socket",
                "Left hand",
                KeyCode::Digit3,
                Visibility::Inherited,
            ),
            (
                "Iron sword",
                "Weapon socket",
                "Right hand",
                KeyCode::Digit4,
                Visibility::Inherited,
            ),
            (
                "Brass spectacles",
                "Eyewear socket",
                "Head",
                KeyCode::Digit5,
                Visibility::Hidden,
            ),
            (
                "Red face wrap",
                "Mouthpiece socket",
                "Head",
                KeyCode::Digit6,
                Visibility::Hidden,
            ),
            (
                "Ivory pinions",
                "Wings socket",
                "Chest",
                KeyCode::Digit7,
                Visibility::Hidden,
            ),
        ] {
            let world = app.world_mut();
            let item = named(world, item);
            let socket = named(world, socket);
            let anchor = named(world, anchor);
            assert_eq!(world.get::<ChildOf>(item).unwrap().parent(), socket);
            assert_eq!(world.get::<ChildOf>(socket).unwrap().parent(), anchor);
            assert_eq!(world.get::<Visibility>(item), Some(&initial));
            if initial == Visibility::Hidden {
                tap(&mut app, key);
                assert_eq!(
                    app.world().get::<Visibility>(item),
                    Some(&Visibility::Inherited)
                );
                tap(&mut app, key);
                assert_eq!(
                    app.world().get::<Visibility>(item),
                    Some(&Visibility::Hidden)
                );
            }
        }

        let sword = named(app.world_mut(), "Iron sword");
        let axe = named(app.world_mut(), "Wood axe");
        let helm = named(app.world_mut(), "Iron helm");
        let rest = *app.world().get::<GlobalTransform>(sword).unwrap();
        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(key);
        }
        tap(&mut app, KeyCode::Space);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(150));
        app.update();
        let swinging = *app.world().get::<GlobalTransform>(sword).unwrap();
        assert!(swinging.translation().distance(rest.translation()) > 0.1);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(210));
        app.update();
        let follow_through = *app.world().get::<GlobalTransform>(sword).unwrap();
        assert!(swinging.translation().x < 0.0 && follow_through.translation().x > 0.0);
        assert!(
            swinging
                .transform_point(Vec3::Y * 0.85)
                .distance(follow_through.transform_point(Vec3::Y * 0.85))
                > 0.65
        );

        for (sword_visibility, axe_visibility) in [
            (Visibility::Hidden, Visibility::Inherited),
            (Visibility::Hidden, Visibility::Hidden),
            (Visibility::Inherited, Visibility::Hidden),
        ] {
            tap(&mut app, KeyCode::Digit4);
            assert_eq!(
                app.world().get::<Visibility>(sword),
                Some(&sword_visibility)
            );
            assert_eq!(app.world().get::<Visibility>(axe), Some(&axe_visibility));
            assert_eq!(
                app.world().get::<Visibility>(helm),
                Some(&Visibility::Inherited)
            );
        }

        let player = named(app.world_mut(), "Swordsman");
        tap(&mut app, KeyCode::KeyD);
        assert!(app.world().get::<Transform>(player).unwrap().translation.x > 0.0);
    }
}
