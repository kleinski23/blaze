//! The farmer's root remains the navigation point. Only the rider and rig follow the waves.
use super::{Farm, horizontal};
use bevy::prelude::*;

#[derive(Clone, Copy, Default)]
pub(crate) struct Helm {
    gear: i8,
    pilot: bool,
    rudder: f32,
    speed: f32,
    wind: Vec2,
    /// How fast the bow is swinging, which lags the rudder.
    yaw: f32,
    /// Where the hull is really going, which lags the bow.
    velocity: Vec2,
    anchored: bool,
    /// How hard the wheel on the native HUD is being turned, port positive.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) grip: f32,
}

/// The helm as the browser's and the native HUD both show it. Angles are in degrees, clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dial {
    pub(super) wheel: f32,
    /// Where the dock lies from the bow, for the marker circling the wheel.
    pub(super) home: f32,
    pub(super) gear: i8,
    pub(super) anchored: bool,
    pub(super) pilot: bool,
}

/// How hard the wheel on the page is being turned, port positive.
#[cfg(target_arch = "wasm32")]
fn web_steer() -> f32 {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("helm"))
        .and_then(|helm| helm.get_attribute("data-steer"))
        .and_then(|steer| steer.parse::<f32>().ok())
        .map_or(0.0, |steer| steer.clamp(-1.0, 1.0))
}

/// Whether the player asked their system for less motion.
pub(crate) fn calm() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("farm-ui"))
            .is_some_and(|root| root.get_attribute("data-calm").as_deref() == Some("true"))
    }
    #[cfg(not(target_arch = "wasm32"))]
    crate::desktop_settings::calm()
}

#[derive(Clone, Copy)]
pub(super) enum Order {
    Pilot,
    Shift(i8),
    Stop,
}

fn wind(time: f32) -> Vec2 {
    let angle = time * 0.055 + 0.27 * (time * 0.22).sin();
    let gust = 0.86 + 0.16 * (time * 0.61).sin() + 0.09 * (time * 1.21).cos();
    Vec2::from_angle(angle) * gust * crate::weather::at(time).wind
}

fn drive(alignment: f32) -> f32 {
    // No drive within 45 degrees of dead upwind. A broad reach is fastest.
    let fill = ((alignment + std::f32::consts::FRAC_1_SQRT_2) / 0.58).clamp(0.0, 1.0);
    fill * fill * (3.0 - 2.0 * fill) * (1.0 - 0.16 * (alignment - 0.45).powi(2))
}

impl Helm {
    pub(super) fn order(&mut self, order: Order, sail: bool) {
        if matches!(order, Order::Pilot) {
            self.pilot = !self.pilot;
            self.gear = 0;
            return;
        }
        if !matches!(order, Order::Shift(0)) {
            self.pilot = false;
        }
        match order {
            Order::Pilot => unreachable!(),
            Order::Shift(0) => (),
            Order::Shift(step) => {
                self.anchored = false;
                self.gear = (self.gear + step).clamp(-1, if sail { 3 } else { 1 });
            }
            // Stops the boat; pressed again once it has all but stopped, drops anchor.
            Order::Stop => {
                if self.gear == 0 && self.speed.abs() < 0.3 {
                    self.anchored = !self.anchored;
                }
                self.gear = 0;
                self.rudder = 0.0;
            }
        }
    }

    fn canvas(self) -> f32 {
        match self.gear {
            3 => 1.0,
            2 => 0.52,
            _ => 0.0,
        }
    }

    fn target(self, heading: Vec2) -> f32 {
        match self.gear {
            -1 => -0.85,
            0 => 0.0,
            1 => 1.32,
            _ => {
                3.75 * self.canvas()
                    * self.wind.length()
                    * drive(heading.dot(self.wind.normalize_or_zero()))
            }
        }
    }

    pub(crate) fn navigate(
        &mut self,
        rotation: &mut Quat,
        keys: &ButtonInput<KeyCode>,
        time: &Time,
        sail: bool,
        position: Vec3,
    ) -> Vec3 {
        let step =
            i8::from(keys.just_pressed(KeyCode::KeyW)) - i8::from(keys.just_pressed(KeyCode::KeyS));
        self.order(Order::Shift(step), sail);
        if keys.just_pressed(KeyCode::Space) {
            self.order(Order::Stop, sail);
        }
        let mut turn =
            f32::from(keys.pressed(KeyCode::KeyA)) - f32::from(keys.pressed(KeyCode::KeyD));
        #[cfg(target_arch = "wasm32")]
        if turn == 0.0 {
            turn = web_steer();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if turn == 0.0 {
            turn = self.grip;
        }
        if turn != 0.0 {
            self.pilot = false;
        }
        if self.pilot {
            turn = self.steer_home(*rotation, position, sail);
        }
        self.wind = wind(time.elapsed_secs());
        self.advance(rotation, turn, time.delta_secs())
    }

    /// How hard the autopilot turns the wheel to get home, setting the oars as it goes.
    fn steer_home(&mut self, rotation: Quat, position: Vec3, sail: bool) -> f32 {
        let at = horizontal(position);
        if at.distance(horizontal(super::moored())) < 0.65 {
            self.order(Order::Stop, sail);
            return 0.0;
        }
        let delta = super::course::homeward(at) - at;
        let forward = horizontal(rotation * Vec3::Z);
        let error = delta.perp_dot(forward).atan2(delta.dot(forward));
        self.gear = i8::from(error.abs() < 0.65);
        (error * 1.6).clamp(-1.0, 1.0)
    }

    #[cfg(test)]
    pub(super) fn piloted() -> Self {
        Self {
            pilot: true,
            ..default()
        }
    }

    /// One frame of [`Self::navigate`] with nobody at the keys.
    #[cfg(test)]
    pub(super) fn pilot_step(
        &mut self,
        rotation: &mut Quat,
        position: Vec3,
        now: f32,
        dt: f32,
    ) -> Vec3 {
        let turn = if self.pilot {
            self.steer_home(*rotation, position, true)
        } else {
            0.0
        };
        self.wind = wind(now);
        self.advance(rotation, turn, dt)
    }

    fn advance(&mut self, rotation: &mut Quat, turn: f32, dt: f32) -> Vec3 {
        // Limit the integration step so a long frame cannot swing past the dock.
        let steps = (dt * 60.0).ceil().max(1.0) as u32;
        let h = dt / steps as f32;
        let mut motion = Vec3::ZERO;
        if self.anchored {
            (self.speed, self.yaw, self.rudder) = (0.0, 0.0, 0.0);
            self.velocity = Vec2::ZERO;
            return motion;
        }
        for _ in 0..steps {
            let response = if turn == 0.0 { 3.8 } else { 6.5 };
            self.rudder += (turn - self.rudder) * (1.0 - (-response * h).exp());
            let rate = 1.75 / (1.0 + 0.22 * self.speed.abs());
            let reverse = if self.speed < -0.05 { -1.0 } else { 1.0 };
            // A hull takes a moment to start swinging, and swings on after the helm is eased.
            self.yaw += (self.rudder * rate * reverse - self.yaw) * (1.0 - (-2.4 * h).exp());
            *rotation = (*rotation * Quat::from_rotation_y(self.yaw * h)).normalize();
            let forward = *rotation * Vec3::Z;
            let mut target = self.target(horizontal(forward));
            // Use the boat's oars when the sails lose drive.
            if self.gear >= 2 {
                target = target.max(1.32);
            }
            // Weight: she gathers way slowly under sail and glides on when stopped.
            let drag = if self.gear == 0 {
                0.8
            } else if self.gear <= 1 {
                1.5
            } else {
                0.65
            };
            self.speed += (target - self.speed) * (1.0 - (-drag * h).exp());
            if target == 0.0 && self.speed.abs() < 0.03 {
                self.speed = 0.0;
            }
            // The keel catches a moment after the bow turns, so she drifts through it.
            let bow = horizontal(forward) * self.speed;
            self.velocity += (bow - self.velocity) * (1.0 - (-3.5 * h).exp());
            if self.speed == 0.0 && self.velocity.length() < 0.03 {
                self.velocity = Vec2::ZERO;
            }
            motion += Vec3::new(self.velocity.x, 0.0, self.velocity.y);
        }
        motion / steps as f32
    }

    pub(crate) fn contact(&mut self, actual: Vec3) {
        self.speed = self.speed.signum() * self.speed.abs().min(actual.length());
        self.velocity = self.velocity.clamp_length_max(actual.length());
    }

    pub(super) fn heel(self, rotation: Quat) -> f32 {
        let crosswind = horizontal(rotation * Vec3::X).dot(self.wind);
        self.yaw * self.speed * 0.022 - crosswind * self.canvas() * 0.105
    }

    pub(super) fn dial(self, at: &Transform, course: Quat) -> Dial {
        let to_port = horizontal(super::moored() - at.translation);
        let home = (-horizontal(course * Vec3::X).dot(to_port))
            .atan2(horizontal(course * Vec3::Z).dot(to_port));
        Dial {
            wheel: -self.rudder * 120.0,
            home: home.to_degrees(),
            gear: self.gear,
            anchored: self.anchored,
            pilot: self.pilot,
        }
    }

    pub(super) fn anchored(self) -> bool {
        self.anchored
    }

    pub(super) fn wake(self, rotation: Quat) -> Vec2 {
        horizontal(rotation * Vec3::Z) * self.speed
    }

    pub(super) fn readout(self, rotation: Quat) -> String {
        let heading = horizontal(rotation * Vec3::Z);
        let course = match self.gear {
            _ if self.anchored => "At anchor",
            -1 => "Reverse",
            0 => "Stop",
            1 => "Row",
            2 if self.target(heading) < 1.32 => "Half sail · Rowing",
            3 if self.target(heading) < 1.32 => "Full sail · Rowing",
            2 => "Half sail",
            _ => "Full sail",
        };
        format!(
            "{} · {} · {:.1} m/s\nWind to {} · {:.1} m/s",
            course,
            super::fishing::compass(heading),
            self.speed.abs(),
            super::fishing::compass(self.wind),
            self.wind.length() * 5.0
        )
    }
}

#[derive(Component)]
pub(crate) enum Rigging {
    Yard(f32),
    Pennant,
}

pub(crate) fn identify_rigging(
    mut commands: Commands,
    mut names: Query<(Entity, &Name, &mut Transform), Added<Name>>,
    parents: Query<&ChildOf>,
    hulls: Query<(), With<super::scenery::Hull>>,
    tied: Query<(), With<super::marina::Tied>>,
) {
    for (entity, name, mut transform) in &mut names {
        let part = match name.as_str().split('.').next() {
            Some("Yard") => Rigging::Yard(transform.translation.y),
            Some("Pennant") => Rigging::Pennant,
            _ => continue,
        };
        if parents.iter_ancestors(entity).any(|e| hulls.contains(e)) {
            commands.entity(entity).insert(part);
        } else if matches!(part, Rigging::Yard(_))
            && parents.iter_ancestors(entity).any(|e| tied.contains(e))
        {
            // Furled boats leave the next berth visible and need no cloth simulation.
            transform.scale.y = FURLED;
        }
    }
}

const FURLED: f32 = 0.065;

pub(crate) fn trim_sails(
    farm: Res<Farm>,
    time: Res<Time>,
    players: Query<(&Transform, &crate::character::Player)>,
    mut parts: Query<(&Rigging, &mut Transform), Without<crate::character::Player>>,
    #[cfg(target_arch = "wasm32")] mut shown: Local<Option<i32>>,
) {
    let Ok((at, player)) = players.single() else {
        return;
    };
    let course = if farm.sailing {
        farm.dive.map_or(at.rotation, |dive| dive.anchor.rotation)
    } else {
        Quat::IDENTITY
    };
    let breeze = wind(time.elapsed_secs());
    let across = horizontal(course * Vec3::X).dot(breeze);
    let along = horizontal(course * Vec3::Z).dot(breeze);
    #[cfg(target_arch = "wasm32")]
    if farm.sailing && !farm.is_diving() {
        // Bow up, port to the left. The arrow points downwind like the pennant.
        let angle = (-across).atan2(along).to_degrees().round() as i32;
        if let Some(helm) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| doc.get_element_by_id("helm"))
        {
            let dial = player.helm.dial(at, course);
            let _ = helm.set_attribute(
                "style",
                &format!("--wheel:{:.1}deg;--home:{:.0}deg", dial.wheel, dial.home),
            );
            let _ = helm.set_attribute("data-gear", &dial.gear.to_string());
            let _ = helm.set_attribute("data-sail", &farm.under_sail().to_string());
            let _ = helm.set_attribute("data-anchored", &dial.anchored.to_string());
            let _ = helm.set_attribute("data-pilot", &dial.pilot.to_string());
        }
        if *shown != Some(angle)
            && let Some(arrow) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|doc| doc.get_element_by_id("wind-arrow"))
            && arrow
                .set_attribute("transform", &format!("rotate({angle})"))
                .is_ok()
        {
            *shown = Some(angle);
        }
    }
    let blend = 1.0 - (-6.0 * time.delta_secs()).exp();
    for (part, mut transform) in &mut parts {
        let angle = match part {
            Rigging::Pennant => {
                let flap = if calm() {
                    0.0
                } else {
                    0.2 * (time.elapsed_secs() * 9.0).sin()
                };
                (-across).atan2(-along) + flap
            }
            Rigging::Yard(height) => {
                let lift = if farm.sailing {
                    player.helm.canvas().max(FURLED)
                } else {
                    1.0
                };
                let scale = transform.scale.y;
                transform.scale.y += (lift - scale) * blend;
                // Low booms lift above the rider. High booms stay clear of the cabin.
                transform.translation.y =
                    height + (1.58 - height).max(0.0) * (1.0 - transform.scale.y);
                if farm.sailing {
                    (-0.32 * across).clamp(-0.32, 0.19)
                } else {
                    0.0
                }
            }
        };
        transform.rotation = transform
            .rotation
            .slerp(Quat::from_rotation_y(angle), blend);
    }
}

/// A sail's cloth as it was modelled, to be waved from.
#[derive(Component)]
pub(crate) struct Sail {
    /// Foot length and height of the canvas.
    reach: f32,
    rise: f32,
    parts: Vec<(Handle<Mesh>, Vec<[f32; 3]>, Vec<[f32; 3]>)>,
    /// How far the wind has bellied it, signed for the side, and where the ripple has got to.
    belly: f32,
    phase: f32,
}

/// How far the cloth stands out of its modelled shape at `run` metres aft of the mast and `y`
/// above the boom. It is held along the mast, the boom and the gaff, and free in between.
fn cloth(run: f32, y: f32, reach: f32, rise: f32, belly: f32, ripple: f32, phase: f32) -> f32 {
    use std::f32::consts::PI;
    let rough = (y / rise).clamp(0.0, 1.0);
    let t = (run / (reach * (1.0 - 0.43 * rough))).clamp(0.0, 1.0);
    let h = ((y - 0.22 * t) / rise).clamp(0.0, 1.0);
    let held = (PI * h).sin();
    let free = held * ((PI * t).sin() + 0.7 * t * t);
    let waves = (7.0 * t + 3.0 * h - phase).sin() + 0.4 * (13.0 * t - 5.0 * h - 1.7 * phase).sin();
    belly * held * (PI * t).sin() + ripple * free * waves
}

/// Gives each sail its own copy of the cloth meshes once they have loaded.
pub(crate) fn rig_cloth(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    yards: Query<(Entity, &Rigging, &Children), Without<Sail>>,
    drawn: Query<&Mesh3d>,
) {
    'yards: for (yard, part, children) in &yards {
        if !matches!(part, Rigging::Yard(_)) {
            continue;
        }
        let mut found = Vec::new();
        for &child in children {
            let Ok(mesh) = drawn.get(child) else {
                continue;
            };
            let Some(mesh) = meshes.get(&mesh.0) else {
                continue 'yards;
            };
            let read = |id| {
                mesh.attribute(id)
                    .and_then(|values| values.as_float3())
                    .map(<[_]>::to_vec)
            };
            if let (Some(at), Some(facing)) =
                (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL))
            {
                found.push((child, mesh.clone(), at, facing));
            }
        }
        let (reach, rise) = found
            .iter()
            .flat_map(|(_, _, at, _)| at)
            .fold((0.0_f32, 0.0_f32), |(reach, rise), at| {
                (reach.max(-at[2]), rise.max(at[1]))
            });
        if found.is_empty() {
            continue;
        }
        let parts = found
            .into_iter()
            .map(|(child, mesh, at, facing)| {
                let own = meshes.add(mesh);
                commands.entity(child).insert(Mesh3d(own.clone()));
                (own, at, facing)
            })
            .collect();
        commands.entity(yard).insert(Sail {
            // The boom and gaff overrun the canvas a little.
            reach: reach / 1.035,
            rise: (rise - 0.25).max(0.5),
            parts,
            belly: 0.0,
            phase: 0.0,
        });
    }
}

/// Fills the sails with the wind and ripples them.
pub(crate) fn billow(
    farm: Res<Farm>,
    time: Res<Time>,
    players: Query<(&Transform, &crate::character::Player)>,
    mut sails: Query<&mut Sail>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok((at, player)) = players.single() else {
        return;
    };
    let still = calm();
    let course = if farm.sailing {
        farm.dive.map_or(at.rotation, |dive| dive.anchor.rotation)
    } else {
        Quat::IDENTITY
    };
    let breeze = wind(time.elapsed_secs()).normalize_or_zero();
    let across = horizontal(course * Vec3::X).dot(breeze);
    let set = if farm.sailing {
        player.helm.canvas()
    } else {
        0.0
    };
    let fill = set * drive(horizontal(course * Vec3::Z).dot(breeze));
    // Loose canvas flogs; a full sail only trembles.
    let (ripple, rate) = if still {
        (0.0, 0.0)
    } else if set > 0.0 && fill < 0.1 {
        (0.15, 11.0)
    } else if fill > 0.1 {
        (0.045, 7.0)
    } else {
        (0.085, 3.2)
    };
    let dt = time.delta_secs().min(0.1);
    for mut sail in &mut sails {
        let side = if across < 0.0 { -1.0 } else { 1.0 };
        let wanted = side * (0.06 + 0.26 * fill);
        sail.belly += (wanted - sail.belly) * (1.0 - (-2.5 * dt).exp());
        sail.phase = (sail.phase + rate * dt) % (20.0 * std::f32::consts::TAU);
        let Sail {
            reach,
            rise,
            belly,
            phase,
            ref parts,
        } = *sail;
        let out = |y: f32, z: f32| cloth(-z, y, reach, rise, belly, ripple, phase);
        for (handle, rest, facing) in parts {
            let Some(mut mesh) = meshes.get_mut(handle) else {
                continue;
            };
            let (moved, normals): (Vec<[f32; 3]>, Vec<[f32; 3]>) = rest
                .iter()
                .zip(facing)
                .map(|(&[x, y, z], &normal)| {
                    let d = out(y, z);
                    // The slope of the cloth turns the light with it.
                    let slope = Vec3::new(0.0, out(y + 0.02, z) - d, out(y, z + 0.02) - d) / 0.02;
                    let normal = Vec3::from(normal);
                    let normal = (normal - slope * normal.x).normalize_or(normal);
                    ([x + d, y, z], normal.to_array())
                })
                .unzip();
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, moved);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloth_is_held_at_its_edges_and_moves_between_them() {
        let at = |run: f32, y: f32, phase| cloth(run, y, 2.0, 3.0, 0.2, 0.1, phase);
        for held in [at(0.0, 1.5, 1.0), at(1.0, 0.0, 1.0), at(1.0, 3.3, 1.0)] {
            assert!(held.abs() < 1e-4, "{held}");
        }
        let ripples: Vec<f32> = (0..8).map(|i| at(1.0, 1.5, i as f32)).collect();
        let spread = ripples.iter().copied().fold(f32::MIN, f32::max)
            - ripples.iter().copied().fold(f32::MAX, f32::min);
        assert!(spread > 0.1, "{spread}");
    }

    #[test]
    fn boat_glides_and_turns_without_snapping_or_reversing() {
        let mut heading = Quat::IDENTITY;
        let mut helm = Helm {
            wind: Vec2::Y,
            ..default()
        };
        helm.order(Order::Shift(1), true);
        let first = helm.advance(&mut heading, 0.0, 0.1);
        assert!(first.z > 0.0 && first.z < 1.32);
        let turn = helm.advance(&mut heading, 1.0, 0.1);
        assert!(turn.x > 0.0 && turn.z > turn.x);
        helm.order(Order::Stop, true);
        let coast = helm.advance(&mut heading, 0.0, 0.1);
        assert!(coast.z > 0.0);
        helm.advance(&mut heading, 0.0, 8.0);
        assert_eq!((helm.speed, helm.velocity), (0.0, Vec2::ZERO));
        helm.order(Order::Shift(-1), true);
        assert!(helm.advance(&mut heading, 0.0, 0.1).z < 0.0);
        assert!(helm.wake(heading).y < 0.0);
    }

    #[test]
    fn wind_drives_only_open_canvas_and_rowing_works_upwind() {
        let mut helm = Helm {
            wind: Vec2::X,
            ..default()
        };
        for _ in 0..4 {
            helm.order(Order::Shift(1), false);
        }
        assert_eq!(helm.gear, 1);
        assert_eq!(helm.target(Vec2::NEG_X), 1.32);
        helm.order(Order::Shift(1), true);
        let half = helm.target(Vec2::X);
        assert!(half > 1.32);
        helm.order(Order::Shift(1), true);
        assert!(helm.target(Vec2::X) > half);
        assert_eq!(helm.target(Vec2::NEG_X), 0.0);
        assert_eq!(helm.target(Vec2::from_angle(2.6)), 0.0);
        assert!(helm.target(Vec2::Y) > 0.0);
        assert_ne!(wind(0.0), wind(10.0));
    }

    #[test]
    fn oars_keep_the_boat_moving_through_a_lull() {
        for wind in [Vec2::ZERO, Vec2::NEG_Y, Vec2::Y * 0.08] {
            let mut helm = Helm {
                wind,
                gear: 3,
                ..default()
            };
            let mut heading = Quat::IDENTITY;
            helm.advance(&mut heading, 0.0, 6.0);
            assert!(helm.speed > 1.2);
        }
    }

    #[test]
    fn she_drifts_through_a_turn_and_swings_on_after_it() {
        let mut heading = Quat::IDENTITY;
        let mut helm = Helm {
            wind: Vec2::Y,
            gear: 3,
            ..default()
        };
        helm.advance(&mut heading, 0.0, 4.0);
        let going = helm.advance(&mut heading, 1.0, 0.6);
        let bow = heading * Vec3::Z;
        assert!(going.x < going.length() * bow.x, "no drift: {going} {bow}");
        let before = heading;
        helm.advance(&mut heading, 0.0, 0.3);
        assert!(before.angle_between(heading) > 0.05);
    }

    #[test]
    fn anchor_holds_until_she_is_sailed_again() {
        let mut heading = Quat::IDENTITY;
        let mut helm = Helm {
            wind: Vec2::Y,
            ..default()
        };
        helm.order(Order::Stop, true);
        assert_eq!(helm.advance(&mut heading, 1.0, 1.0), Vec3::ZERO);
        assert_eq!(heading, Quat::IDENTITY);
        helm.order(Order::Shift(0), true);
        assert!(helm.anchored);
        helm.order(Order::Shift(1), true);
        assert!(helm.advance(&mut heading, 0.0, 0.5).z > 0.0);
    }

    #[test]
    fn low_frame_rate_preserves_turn_and_speed() {
        let simulate = |steps| {
            let mut heading = Quat::IDENTITY;
            let mut helm = Helm {
                wind: Vec2::Y,
                gear: 3,
                ..default()
            };
            let mut displacement = Vec3::ZERO;
            for _ in 0..steps {
                displacement += helm.advance(&mut heading, 1.0, 1.0 / steps as f32) / steps as f32;
            }
            (heading, displacement)
        };
        let (slow, a) = simulate(10);
        let (fast, b) = simulate(60);
        assert!(slow.abs_diff_eq(fast, 0.001));
        assert!(a.abs_diff_eq(b, 0.001));
    }
}
