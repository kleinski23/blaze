use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Farm, fishing::by_water, horizontal};

/// The reef is built this far east of the shoal, where nothing of the farm can be seen.
pub(super) const AWAY: f32 = 300.0;
/// How high the diver swims, above the sand and below the surface.
pub(super) const DEPTH: f32 = -1.55;
pub(super) const FLOOR: f32 = DEPTH - 0.55;
pub(super) const SURFACE: f32 = FLOOR + 4.7;
pub(super) const DIVE_MIN: Vec3 = Vec3::new(AWAY + 10.0, DEPTH, -5.0);
pub(super) const DIVE_MAX: Vec3 = Vec3::new(AWAY + 22.0, DEPTH, 6.5);
const COLLECT_DISTANCE: f32 = 0.90;
const SURFACE_DISTANCE: f32 = 1.38;
/// Where every dive comes down, under the ladder.
pub(super) const ENTRY: Vec2 = Vec2::new(AWAY + 14.9, 0.72);

#[derive(Clone, Copy)]
pub(super) struct Dive {
    pub(super) anchor: Transform,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Finds {
    /// Which of today's finds are gone: shell, sea glass, kelp.
    pub(super) collected: [bool; 3],
    #[serde(default)]
    pub(super) shells: u32,
    #[serde(default)]
    pub(super) glass: u32,
    #[serde(default)]
    pub(super) kelp: u32,
}

/// Where each morning's shell, sea glass and kelp wash in, taking turns by day.
const SPOTS: [[Vec2; 3]; 3] = [
    [
        Vec2::new(AWAY + 13.83, -0.66),
        Vec2::new(AWAY + 17.63, -1.15),
        Vec2::new(AWAY + 17.80, 3.15),
    ],
    [
        Vec2::new(AWAY + 15.0, -2.2),
        Vec2::new(AWAY + 18.6, 0.9),
        Vec2::new(AWAY + 14.2, 3.4),
    ],
    [
        Vec2::new(AWAY + 16.6, -2.0),
        Vec2::new(AWAY + 13.6, 1.3),
        Vec2::new(AWAY + 16.2, 3.6),
    ],
];

pub(super) fn find_spots(day: u32) -> [Vec2; 3] {
    SPOTS[day.saturating_sub(1) as usize % SPOTS.len()]
}

impl Farm {
    pub(super) fn toggle_dive(&mut self, position: &mut Transform) -> bool {
        let location = horizontal(position.translation);
        if let Some(dive) = self.dive {
            if location.distance(ENTRY) > SURFACE_DISTANCE {
                self.message = "Swim back to the ladder to climb up.";
                return false;
            }
            *position = dive.anchor;
            self.dive = None;
            self.halt();
            self.message = if self.sailing {
                "Back aboard."
            } else {
                "Back ashore."
            };
            return true;
        }
        if !self.sailing && !by_water(location) {
            self.message = "Step up to the water or board your boat to dive.";
            return false;
        }
        self.cast = None;
        self.dive = Some(Dive { anchor: *position });
        position.translation = Vec3::new(ENTRY.x, DEPTH, ENTRY.y);
        self.halt();
        self.message = "Click to swim, or a find to collect it.";
        true
    }

    /// Where a click at `ray` would swim to: a find under the pointer, or the sand there.
    pub(super) fn swim_target(&self, ray: Ray3d) -> Option<Vec2> {
        let find = find_spots(self.day)
            .into_iter()
            .enumerate()
            .find(|(index, spot)| {
                let glint = Vec3::new(spot.x, FLOOR + 0.35, spot.y);
                let along = (glint - ray.origin).dot(*ray.direction);
                !self.finds.collected[*index] && ray.get_point(along).distance(glint) < 0.5
            });
        if let Some((_, spot)) = find {
            return Some(spot);
        }
        let distance = ray.intersect_plane(Vec3::Y * FLOOR, InfinitePlane3d::new(Vec3::Y))?;
        Some(horizontal(ray.get_point(distance)).clamp(horizontal(DIVE_MIN), horizontal(DIVE_MAX)))
    }

    /// Sets off swimming, to collect whatever is waiting there.
    pub(super) fn swim_to(&mut self, to: Vec2) {
        self.halt();
        self.path = vec![to];
        let waiting = find_spots(self.day)
            .into_iter()
            .enumerate()
            .any(|(index, spot)| {
                !self.finds.collected[index] && to.distance(spot) < COLLECT_DISTANCE
            });
        if waiting {
            self.errand = Some(super::Command::Forage);
        }
    }

    pub(super) fn collect_find(&mut self, position: Vec2) {
        if self.dive.is_none() {
            return;
        }
        let find = find_spots(self.day)
            .into_iter()
            .enumerate()
            .find(|(index, spot)| {
                !self.finds.collected[*index] && position.distance(*spot) < COLLECT_DISTANCE
            });
        let Some((index, _)) = find else {
            self.message = "Swim closer to an uncollected find.";
            return;
        };
        self.finds.collected[index] = true;
        let (stock, message) = match index {
            0 => (&mut self.finds.shells, "Fan shell collected."),
            1 => (&mut self.finds.glass, "Sea glass collected."),
            _ => (
                &mut self.finds.kelp,
                "Kelp gathered. Hold it with K to mulch a bed.",
            ),
        };
        *stock = stock.saturating_add(1);
        self.message = message;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dives_from_any_water_and_returns_to_where_it_began() {
        let mut farm = Farm::default();
        let mut inland = Transform::from_xyz(0.0, 0.0, 0.0);
        assert!(!farm.toggle_dive(&mut inland));
        for (sailing, start) in [
            (true, Vec2::new(20.0, -15.0)),
            (false, super::super::dock_at()),
        ] {
            farm.sailing = sailing;
            let anchor = Transform::from_xyz(start.x, 0.0, start.y);
            let mut player = anchor;
            assert!(farm.toggle_dive(&mut player));
            assert_eq!(player.translation.y, DEPTH);
            player.translation.x += 3.0;
            assert!(!farm.toggle_dive(&mut player));
            player.translation.x = ENTRY.x;
            assert!(farm.toggle_dive(&mut player));
            assert_eq!(player, anchor);
            assert!(farm.dive.is_none());
        }
    }

    #[test]
    fn finds_are_reachable_and_wash_in_again_each_morning() {
        let mut farm = Farm::default();
        farm.collect_find(find_spots(1)[0]);
        assert_eq!(farm.finds, Finds::default());
        farm.dive = Some(Dive {
            anchor: Transform::default(),
        });
        for day in 1..=3 {
            for spot in find_spots(day) {
                assert!(spot.cmpge(horizontal(DIVE_MIN)).all());
                assert!(spot.cmple(horizontal(DIVE_MAX)).all());
                farm.collect_find(spot);
                farm.collect_find(spot);
                assert_eq!(farm.message, "Swim closer to an uncollected find.");
            }
            assert_eq!(farm.finds.collected, [true; 3]);
            farm.sleep();
            assert_eq!(farm.finds.collected, [false; 3]);
        }
        let Finds {
            shells,
            glass,
            kelp,
            ..
        } = farm.finds;
        assert_eq!((shells, glass, kelp), (3, 3, 3));
    }
}
