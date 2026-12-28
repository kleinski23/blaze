//! Borrowable boats at the southern marina and Lantern Harbour.

use std::{f32::consts::FRAC_PI_2, sync::LazyLock};

use bevy::prelude::*;

use super::{
    port,
    shore::{self, GAIN, WATER_LEVEL},
};
use crate::visual::{self, Piece, Shape, Visuals};
use crate::world::{lantern, small_lantern};

/// Where the walkway leaves the land. Lengths run east from here, widths from the middle.
pub(super) const ROOT: Vec2 = Vec2::new(5.0 + GAIN, 12.0);
/// The walkway, the stage across its end and the fingers off that: middle and half size.
const WALK: (Vec2, Vec2) = (Vec2::new(2.6, 0.0), Vec2::new(2.6, 0.9));
const STAGE: (Vec2, Vec2) = (Vec2::new(6.0, 0.0), Vec2::new(0.9, 4.6));
const FINGERS: [f32; 4] = [-4.2, -1.4, 1.4, 4.2];
const FINGER: (f32, Vec2) = (8.55, Vec2::new(1.65, 0.36));
struct Slip {
    hull: usize,
    paint: Paint,
    berth: Vec2,
    boarding: Vec2,
}

/// A boat's hull, trim and sail, as `boats::COLORS` counts them.
pub(super) type Paint = [u8; 3];

pub(super) const SLIP_COUNT: usize = 6;
static SLIPS: LazyLock<[Slip; SLIP_COUNT]> = LazyLock::new(|| {
    let marina = |hull, paint, z| Slip {
        hull,
        paint,
        berth: ROOT + Vec2::new(8.7, z),
        boarding: ROOT + Vec2::new(STAGE.0.x + 0.4, z),
    };
    // Stand behind the cargo and crane on the walkable strip of the quay.
    let harbour = |hull, paint, x, z, landing| Slip {
        hull,
        paint,
        berth: super::dock_at() + Vec2::new(x, z),
        boarding: super::dock_at() + Vec2::new(-1.0, landing),
    };
    [
        marina(2, [3, 1, 3], -2.8),
        marina(0, [3, 2, 6], 0.0),
        marina(3, [1, 6, 2], 2.8),
        harbour(2, [2, 3, 3], 2.2, -4.85, -4.85),
        // Alone along the far side of the long pier, clear of the harbour's masts.
        Slip {
            hull: 8,
            paint: [1, 2, 1],
            berth: port::ROOT + Vec2::new(13.4, -3.75),
            boarding: port::ROOT + Vec2::new(12.4, -1.9),
        },
        harbour(3, [3, 5, 5], 2.3, 7.2, 5.65),
    ]
});
const LAMPS: [Vec2; 3] = [
    Vec2::new(2.6, -0.62),
    Vec2::new(5.45, -4.3),
    Vec2::new(5.45, 4.3),
];
const BENCHES: [Vec2; 2] = [Vec2::new(5.45, -2.6), Vec2::new(5.45, 2.6)];

/// The decks as boxes, middle and half size.
pub(super) fn slabs() -> impl Iterator<Item = (Vec2, Vec2)> {
    [WALK, STAGE]
        .into_iter()
        .chain(FINGERS.map(|z| (Vec2::new(FINGER.0, z), FINGER.1)))
        .map(|(middle, half)| (ROOT + middle, half))
}

pub(super) fn on_deck(at: Vec2) -> bool {
    const MARGIN: f32 = 0.18;
    slabs().any(|(middle, half)| {
        // The joints between decks are walked across.
        let off = (at - middle).abs();
        off.cmple(half - MARGIN).all()
    }) || {
        let out = at - ROOT;
        // Where the walkway meets the stage, and each finger the stage.
        (4.9..5.4).contains(&out.x) && out.y.abs() <= WALK.1.y - MARGIN
            || (6.6..7.2).contains(&out.x)
                && FINGERS
                    .iter()
                    .any(|z| (out.y - z).abs() <= FINGER.1.y - MARGIN)
    }
}

/// Where a boat floats in slip `slip`.
pub(super) fn berth(slip: usize) -> Vec2 {
    SLIPS[slip].berth
}

/// How the boat in slip `slip` is painted.
pub(super) fn paint(slip: usize) -> Paint {
    SLIPS[slip].paint
}

/// Where the farmer stands to board it, and steps off onto.
pub(super) fn boarding(slip: usize) -> Vec2 {
    SLIPS[slip].boarding
}

/// The slip whose spot, as `spot` gives it, is nearest within reach of `at`.
pub(super) fn slip_near(at: Vec2, spot: fn(usize) -> Vec2) -> Option<usize> {
    (0..SLIPS.len())
        .filter(|&slip| at.distance(spot(slip)) < 1.3)
        .min_by(|&a, &b| at.distance(spot(a)).total_cmp(&at.distance(spot(b))))
}

impl super::Farm {
    /// Takes the boat in `slip` out, remembering which one the dock held.
    pub(super) fn take_slip(&mut self, slip: usize) {
        self.slip = Some((slip, self.fleet.selected));
        self.fleet.selected = SLIPS[slip].hull;
    }

    /// Puts a slip boat back and gives the dock its own again.
    pub(super) fn leave_slip(&mut self) {
        if let Some((_, hull)) = self.slip.take() {
            self.fleet.selected = hull;
        }
    }

    /// The fleet as it is saved: a slip boat out at sea is home again on loading.
    pub(super) fn home_fleet(&self) -> super::boats::Fleet {
        let mut fleet = self.fleet;
        if let Some((_, hull)) = self.slip {
            fleet.selected = hull;
        }
        fleet
    }
}

/// Lamp posts and benches, as circles that stop a walker.
pub(super) fn solids() -> impl Iterator<Item = (Vec2, f32)> {
    LAMPS
        .map(|at| (ROOT + at, 0.18))
        .into_iter()
        .chain(BENCHES.map(|at| (ROOT + at, 0.34)))
}

fn post_lamp(at: Vec2) -> Vec3 {
    Vec3::new(ROOT.x + at.x, 1.91, ROOT.y + at.y + 0.36)
}

/// The harbour's lanterns, from the walkway at `dock_at()`: three at the jetties' ends, then the
/// posts along the quay. Keep in step with `lamp` in `pier` of `model-buildings.py`.
fn harbour_lamps() -> impl Iterator<Item = Vec3> {
    let dock = super::dock_at();
    [
        (3.45, -3.75),
        (3.15, 1.75),
        (2.55, 5.2),
        (-2.9, -3.4),
        (-2.9, -1.05),
        (-2.9, 1.05),
        (-2.9, 4.6),
    ]
    .into_iter()
    .map(move |(x, z)| Vec3::new(dock.x + x, 1.48, dock.y + z + 0.3))
}

/// Those over the sea come first, for the water to mirror.
pub(super) fn lamp_heads() -> impl Iterator<Item = (Vec3, f32)> {
    LAMPS
        .map(|at| (post_lamp(at), 1.8))
        .into_iter()
        .chain(harbour_lamps().map(|at| (at, 1.5)))
}

/// A boat lying in its slip, put away while the farmer is out in it.
#[derive(Component)]
pub(crate) struct Tied(usize);

impl Tied {
    pub(super) fn slip(&self) -> usize {
        self.0
    }
}

pub(crate) fn untie(farm: Res<super::Farm>, mut tied: Query<(&Tied, &mut Visibility)>) {
    for (tied, mut visibility) in &mut tied {
        let out = farm.is_sailing() && farm.slip.is_some_and(|(slip, _)| slip == tied.0);
        visibility.set_if_neq(if out {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

pub(super) fn dress(art: &mut Visuals, commands: &mut Commands, assets: &AssetServer) {
    deck(art, commands);
    // Piles along the north of the walkway, round the stage and at each finger's end.
    let north = [1.6, 3.4, 5.1].map(|x| Vec2::new(x, -WALK.1.y - 0.08));
    let west = [-4.55, -3.0, -1.5, 1.5, 3.0, 4.55].map(|z| Vec2::new(5.02, z));
    let ends = FINGERS.map(|z| Vec2::new(FINGER.0 + FINGER.1.x + 0.08, z));
    for at in north.into_iter().chain(west).chain(ends) {
        port::pile(art, commands, ROOT + at, 0.5);
    }
    port::rope(art, commands, &north.map(|at| ROOT + at));
    for side in [&west[..3], &west[3..]] {
        let side: Vec<Vec2> = side.iter().map(|&at| ROOT + at).collect();
        port::rope(art, commands, &side);
    }
    for at in [ends[0], ends[3]] {
        port::ring_buoy(art, commands, ROOT + at);
    }

    let mut model = |commands: &mut Commands, path: &'static str, at: Vec2, size, turn| {
        let at = ROOT + at;
        let place = Transform::from_xyz(at.x, 0.01, at.y)
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::splat(size));
        visual::scene(commands, assets, path, place, None);
    };
    for at in BENCHES {
        model(
            commands,
            "farm/yard/park-bench.glb#Scene0",
            at,
            0.8,
            FRAC_PI_2,
        );
    }
    for at in LAMPS {
        model(commands, "farm/yard/lamp-post.glb#Scene0", at, 1.0, 0.0);
    }
    for at in LAMPS {
        commands.spawn((lantern(), Transform::from_translation(post_lamp(at))));
    }
    for at in harbour_lamps() {
        // Clear of its post, which it would bleach.
        let at = at + Vec3::new(0.0, 0.1, 0.25);
        commands.spawn((small_lantern(), Transform::from_translation(at)));
    }

    for (i, slip) in SLIPS.iter().enumerate() {
        let hull = format!("farm/upgrades/boat-a{}.glb#Scene0", slip.hull + 1);
        let at = slip.berth;
        let float = commands
            .spawn((
                Tied(i),
                shore::Floating,
                Transform::from_xyz(at.x, 0.0, at.y),
                Visibility::Inherited,
            ))
            .id();
        visual::scene(
            commands,
            assets,
            hull,
            // Lying along the slip, bows out to sea and ready to leave.
            Transform::from_xyz(0.0, WATER_LEVEL + 0.18, 0.0)
                .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            Some(float),
        );
    }
}

/// Planks on dark beams with a raised kerb, built as the fishing port is.
fn deck(art: &mut Visuals, commands: &mut Commands) {
    let planks = [
        Color::srgb(0.56, 0.37, 0.21),
        Color::srgb(0.45, 0.28, 0.16),
        Color::srgb(0.63, 0.44, 0.26),
        Color::srgb(0.50, 0.32, 0.19),
    ];
    let timber = Color::srgb(0.27, 0.16, 0.10);
    let trim = Color::srgb(0.36, 0.22, 0.12);
    let shadow = Color::srgb(0.09, 0.06, 0.04);
    let mut piece = |at: Vec2, y: f32, size: (f32, f32, f32), color| {
        let at = ROOT + at;
        art.spawn(
            commands,
            None,
            Piece::new(Shape::Bevel, (at.x, y, at.y), size, color),
        );
    };
    for (which, (middle, half)) in slabs().enumerate() {
        let middle = middle - ROOT;
        // Boards lie across the way walked: down the stage, over everything else.
        let down = half.y > half.x;
        let (long, wide) = if down {
            (half.y, half.x)
        } else {
            (half.x, half.y)
        };
        let along = if down { Vec2::Y } else { Vec2::X };
        let across = along.perp();
        let size = |run: f32, tall: f32, over: f32| {
            if down {
                (over, tall, run)
            } else {
                (run, tall, over)
            }
        };
        let boards = (long * 2.0 / 0.27).round() as usize;
        for i in 0..boards {
            let at = middle + along * (-long + (i as f32 + 0.5) * long * 2.0 / boards as f32);
            piece(
                at,
                -0.035,
                size(0.232, 0.085, wide * 2.0),
                planks[(i * 7 + which) % 4],
            );
        }
        piece(
            middle,
            -0.105,
            size(long * 2.0, 0.05, wide * 2.0 - 0.1),
            shadow,
        );
        for side in [-1.0, 1.0] {
            let edge = middle + across * side * wide;
            piece(edge, -0.13, size(long * 2.0 + 0.1, 0.2, 0.18), timber);
            piece(
                edge - across * side * 0.07,
                0.035,
                size(long * 2.0, 0.05, 0.11),
                trim,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Farm;
    use super::*;

    #[test]
    fn the_marina_is_walked_out_to_the_boat_and_it_can_sail_away() {
        let farm = Farm::default();
        assert!(farm.walkable(boarding(1)));
        assert!(farm.route(ROOT - Vec2::X * 1.5, boarding(1)).is_some());
        assert!(FINGERS.iter().all(|&z| {
            farm.route(boarding(1), ROOT + Vec2::new(FINGER.0 + 1.0, z))
                .is_some()
        }));
        assert!(!farm.walkable(berth(1)));
        assert!(super::super::shore::coast(ROOT.y) < berth(1).x - 3.0);
        let mut at = berth(1);
        for _ in 0..40 {
            assert!(
                !super::super::solid::hull_stops(at, at + Vec2::X * 0.2, Some(1)),
                "{at}"
            );
            at += Vec2::X * 0.2;
        }
    }
}
