//! The reef flat south of the marina: rocks that stand clear of the sea at low tide, to walk
//! out over and fish from, and go under again when the tide comes back in.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    Farm, rockshelf,
    shore::{GAIN, WATER_LEVEL, coast},
};
use crate::visual;

/// Where the rocks leave the beach. They run east from here.
const ROOT: Vec2 = Vec2::new(5.3 + GAIN, 28.0);
/// Each rock's middle, out from the root, and how far it reaches. Neighbours overlap, so
/// they make one path: a winding spine, a broad head and a branch round a tide pool.
const ROCKS: [(f32, f32, f32); 19] = [
    (0.0, 0.0, 1.0),
    (1.3, 0.3, 0.9),
    (2.6, 0.8, 1.0),
    (3.9, 0.6, 0.9),
    (5.2, 1.0, 1.1),
    (6.5, 1.8, 0.9),
    (7.8, 2.1, 1.0),
    (9.1, 1.6, 1.0),
    (10.6, 1.5, 1.6),
    (12.1, 2.4, 1.2),
    (13.4, 1.5, 1.0),
    (6.6, 3.1, 0.9),
    (6.4, 4.5, 1.0),
    (6.9, 5.9, 1.1),
    (8.2, 6.7, 1.2),
    (9.7, 6.6, 1.1),
    (10.7, 5.5, 0.9),
    (10.9, 4.2, 0.9),
    (3.0, 2.1, 0.8),
];
/// Open water ringed by the rocks, where fish are left behind by the ebb.
const POOL: Vec2 = Vec2::new(8.7, 4.3);
/// Past this far out a line reaches coastal fish.
const FAR: f32 = 6.0;
/// How far inside a rock's edge a walker is kept.
const MARGIN: f32 = 0.15;
/// How far the flat drops to be wholly under the sea.
const SUNK: f32 = 1.3;

/// Whether the tide is out at this minute of the day: the morning and the evening.
pub(super) fn low_at(minutes: u32) -> bool {
    (360..720).contains(&minutes) || (1020..1320).contains(&minutes)
}

/// The minute evening begins: six o'clock.
const EVENING: u32 = 1080;

/// Every seventh day the sun is eclipsed from noon to two, and the sea draws back.
pub(crate) fn eclipse(day: u32, minutes: u32) -> bool {
    day.is_multiple_of(7) && (720..840).contains(&minutes)
}

fn low(day: u32, minutes: u32) -> bool {
    low_at(minutes) || eclipse(day, minutes)
}

fn rocks() -> impl Iterator<Item = (Vec2, f32)> {
    ROCKS
        .into_iter()
        .map(|(x, z, reach)| (ROOT + Vec2::new(x, z), reach))
}

/// Whether `at` is on top of the rocks, whatever the tide.
pub(super) fn on_rock(at: Vec2) -> bool {
    super::SHOAL && rocks().any(|(middle, reach)| at.distance(middle) <= reach - MARGIN)
}

/// Out over deeper water.
pub(super) fn far_out(at: Vec2) -> bool {
    on_rock(at) && at.x > coast(at.y) + FAR
}

/// Whether a hull moving `from` there `to` here runs onto the dry rocks.
pub(super) fn grounds(from: Vec2, to: Vec2) -> bool {
    let hull = |at: Vec2| rocks().any(|(middle, reach)| at.distance(middle) < reach + 0.6);
    super::SHOAL && hull(to) && !hull(from)
}

/// The whole flat, which rises and sinks as one.
#[derive(Component)]
pub(crate) struct Flat;

pub(super) fn dress(
    commands: &mut Commands,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if !super::SHOAL {
        return;
    }
    let flat = commands
        .spawn((Flat, Transform::default(), Visibility::Inherited))
        .id();
    let footings: Vec<_> = rocks().collect();
    rockshelf::spawn(commands, assets, meshes, materials, flat, &footings);
    let mut model = |path: &str, at: Vec3, size: Vec3, turn: f32| {
        visual::scene(
            commands,
            assets,
            format!("farm/{path}.glb#Scene0"),
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(size),
            Some(flat),
        );
    };
    // The fish the ebb leaves in the pool, their backs just breaking the surface.
    let pool = ROOT + POOL;
    for (i, name) in ["snapper", "butterfly", "tang", "snapper", "damsel"]
        .into_iter()
        .enumerate()
    {
        let turn = i as f32 * TAU / 5.0;
        let at = pool + Vec2::from_angle(turn) * 0.65;
        model(
            &format!("reef/fish-{name}"),
            Vec3::new(at.x, WATER_LEVEL - 0.02, at.y),
            Vec3::splat(0.9),
            turn * 2.0,
        );
    }
}

/// Turns the tide with the clock: the rocks ease up out of the sea and back under it, and
/// anyone still on them when they go is washed back to the beach.
pub(crate) fn tide(
    time: Res<Time>,
    mut farm: ResMut<Farm>,
    mut morning: Local<Option<(u32, f32)>>,
    mut eclipsed: Local<bool>,
    mut flats: Query<(&mut Transform, &mut Visibility), With<Flat>>,
    mut players: Query<&mut Transform, (With<crate::character::Player>, Without<Flat>)>,
) {
    let now = time.elapsed_secs();
    let day = farm.day();
    let start = match *morning {
        Some((seen, start)) if seen == day => start,
        _ => {
            *morning = Some((day, now));
            now
        }
    };
    let minutes = crate::world::minutes(now - start);
    let late = minutes >= EVENING;
    if farm.late != late {
        farm.late = late;
    }
    let low = low(day, minutes);
    let dark = eclipse(day, minutes);
    if dark != *eclipsed {
        *eclipsed = dark;
        if dark {
            farm.message = "The sun goes dark. The sea draws back.";
        }
    }
    if farm.low_tide != low {
        farm.low_tide = low;
    }
    // A half hour's warning before the sea comes back.
    let turning = low && !self::low(day, minutes + 30);
    if !farm.sailing {
        for mut player in &mut players {
            let at = Vec2::new(player.translation.x, player.translation.z);
            if !(on_rock(at) && at.x > coast(at.y) - 0.2) {
                continue;
            }
            if turning && farm.message.is_empty() {
                farm.message = "The tide is turning.";
            }
            if !low {
                player.translation.x = coast(ROOT.y) - 0.6;
                player.translation.z = ROOT.y;
                farm.message = "The tide came in.";
            }
        }
    }
    let rest = if low { 0.0 } else { -SUNK };
    for (mut flat, mut visibility) in &mut flats {
        let step = time.delta_secs() * 0.25;
        let y = flat.translation.y + (rest - flat.translation.y).clamp(-step, step);
        if y != flat.translation.y {
            flat.translation.y = y;
        }
        visibility.set_if_neq(if y <= -SUNK {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_is_eclipsed_on_every_seventh_day_after_noon() {
        assert!(eclipse(7, 720) && eclipse(14, 830) && low(7, 800));
        assert!(!eclipse(6, 720) && !eclipse(7, 840) && !low(6, 800));
    }

    #[test]
    #[ignore = "the shoal is hidden"]
    fn the_reef_is_walked_and_fished_only_at_low_tide() {
        let mut farm = Farm::default();
        let shore = ROOT - Vec2::X;
        let head = ROOT + Vec2::new(12.1, 2.4);
        farm.low_tide = true;
        assert!(rocks().all(|(at, _)| farm.walkable(at)));
        assert!(farm.route(shore, head).is_some());
        assert!(farm.route(shore, ROOT + Vec2::new(8.2, 6.7)).is_some());
        assert!(!farm.walkable(ROOT + POOL));
        assert!(far_out(head) && !far_out(ROOT));
        farm.low_tide = false;
        assert!(!farm.walkable(head));
    }

    #[test]
    fn the_tide_ebbs_morning_and_evening() {
        assert!(low_at(360) && low_at(1100));
        assert!(!low_at(800) && !low_at(1380));
    }
}
