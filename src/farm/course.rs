//! The way home by water, round the piers and islands, for the autopilot.

use std::{cmp::Reverse, collections::BinaryHeap, sync::LazyLock};

use bevy::prelude::*;

use super::{
    fishing::{BOAT_MAX, BOAT_MIN},
    horizontal, moored, solid,
};

/// The side of one square of the chart. The marina's slips are the tightest water.
const STEP: f32 = 0.4;
/// Room a hull likes to have around it, to turn in.
const ROOM: f32 = 1.2;
/// How much longer a way in open water may be than one through a tight spot.
const TIGHT: u32 = 4;
/// How far ahead along the way the boat steers for.
const AHEAD: usize = 24;

struct Chart {
    size: IVec2,
    /// By square: how far the dock is by water, and the next square on the way there.
    way: Vec<(u32, IVec2)>,
}

static HOME: LazyLock<Chart> = LazyLock::new(Chart::new);

fn middle(square: IVec2) -> Vec2 {
    horizontal(BOAT_MIN) + square.as_vec2() * STEP
}

fn around(square: IVec2) -> [(IVec2, u32); 8] {
    [
        (1, 0, 10),
        (-1, 0, 10),
        (0, 1, 10),
        (0, -1, 10),
        (1, 1, 14),
        (1, -1, 14),
        (-1, 1, 14),
        (-1, -1, 14),
    ]
    .map(|(x, y, cost)| (square + IVec2::new(x, y), cost))
}

/// Whether there is room for a hull at `at` whichever way it points.
fn roomy(at: Vec2) -> bool {
    (0..8).all(|turn| {
        !solid::blocks_hull(at + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * ROOM)
    })
}

impl Chart {
    /// Measured outwards from the dock, so every square knows its way there.
    fn new() -> Self {
        let size = ((horizontal(BOAT_MAX) - horizontal(BOAT_MIN)) / STEP).as_ivec2() + IVec2::ONE;
        let mut chart = Self {
            size,
            way: vec![(u32::MAX, IVec2::ZERO); (size.x * size.y) as usize],
        };
        let toll: Vec<Option<u32>> = (0..size.x * size.y)
            .map(|index| {
                let at = middle(IVec2::new(index % size.x, index / size.x));
                (!solid::blocks_hull(at)).then(|| if roomy(at) { 1 } else { TIGHT })
            })
            .collect();
        let dock = chart.square(horizontal(moored()));
        let mut queue = BinaryHeap::from([(Reverse(0), dock.x, dock.y)]);
        if let Some(index) = chart.index(dock) {
            chart.way[index] = (0, dock);
        }
        while let Some((Reverse(far), x, y)) = queue.pop() {
            let square = IVec2::new(x, y);
            if chart.far(square) < far {
                continue;
            }
            for (next, cost) in around(square) {
                let Some((index, toll)) = chart.index(next).and_then(|i| Some((i, toll[i]?)))
                else {
                    continue;
                };
                let total = far + cost * toll;
                if total < chart.way[index].0 {
                    chart.way[index] = (total, square);
                    queue.push((Reverse(total), next.x, next.y));
                }
            }
        }
        chart
    }

    fn square(&self, at: Vec2) -> IVec2 {
        ((at - horizontal(BOAT_MIN)) / STEP)
            .round()
            .as_ivec2()
            .clamp(IVec2::ZERO, self.size - IVec2::ONE)
    }

    fn index(&self, square: IVec2) -> Option<usize> {
        (square.min_element() >= 0 && square.x < self.size.x && square.y < self.size.y)
            .then(|| (square.y * self.size.x + square.x) as usize)
    }

    /// The square at `at`, or the nearest with a way home where a hull is pressed against something.
    fn afloat(&self, at: Vec2) -> Option<IVec2> {
        let square = self.square(at);
        (-4..=4)
            .flat_map(|x| (-4..=4).map(move |y| IVec2::new(x, y)))
            .filter(|by| self.far(square + *by) < u32::MAX)
            .min_by_key(|by| by.length_squared())
            .map(|by| square + by)
    }

    fn far(&self, square: IVec2) -> u32 {
        self.index(square)
            .map_or(u32::MAX, |index| self.way[index].0)
    }
}

/// Whether a hull can go straight from `from` to `to` with room to spare.
fn clear(from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / STEP).ceil().max(1.0) as u32;
    (1..=steps).all(|step| roomy(from.lerp(to, step as f32 / steps as f32)))
}

/// Where to steer for now, from `at`, to end up at the dock.
pub(super) fn homeward(at: Vec2) -> Vec2 {
    let dock = horizontal(moored());
    let chart = &*HOME;
    let Some(mut square) = chart.afloat(at) else {
        return dock;
    };
    let mut to = middle(square);
    for ahead in 0..AHEAD {
        let Some(index) = chart.index(square) else {
            break;
        };
        let next = chart.way[index].1;
        if next == square {
            return dock;
        }
        square = next;
        // A few squares are followed as they lie; past those only a clear run is cut short.
        if ahead >= 4 {
            if ahead % 4 != 0 {
                continue;
            }
            if !clear(at, middle(square)) {
                break;
            }
        }
        to = middle(square);
    }
    to
}

#[cfg(test)]
mod tests {
    use super::super::{Farm, marina, port};
    use super::*;

    #[test]
    fn the_way_home_is_known_from_all_open_water() {
        for x in 0..12 {
            for z in 0..19 {
                let at = horizontal(BOAT_MIN) + Vec2::new(x as f32, z as f32) * 5.0;
                if !solid::blocks_hull(at) {
                    assert!(HOME.afloat(at).is_some(), "no way from {at}");
                }
            }
        }
        assert!(port::slabs().all(|(middle, _)| solid::blocks_hull(middle)));
    }

    #[test]
    fn the_autopilot_brings_the_boat_in_from_anywhere() {
        let mut starts: Vec<Vec2> = (0..marina::SLIP_COUNT).map(marina::berth).collect();
        starts.extend([
            // Between the marina and the pier.
            Vec2::new(20.0, 6.3),
            Vec2::new(73.5, 1.0),
            Vec2::new(60.0, 44.0),
            Vec2::new(72.0, -50.0),
            Vec2::new(40.0, 0.0),
        ]);
        for start in starts {
            let mut farm = Farm::default();
            farm.sailing = true;
            if let Some(slip) = marina::slip_near(start, marina::berth) {
                farm.take_slip(slip);
            }
            let mut helm = super::super::sailing::Helm::piloted();
            let mut at = moored().with_x(start.x).with_z(start.y);
            let mut rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
            let mut home = false;
            for frame in 0..30 * 240 {
                let going = helm.pilot_step(&mut rotation, at, frame as f32 / 30.0, 1.0 / 30.0);
                let to = (at + going / 30.0).clamp(BOAT_MIN, BOAT_MAX);
                at = farm.keep_ashore(at, to, 0.0);
                home = horizontal(at).distance(horizontal(moored())) < 0.92;
                if home && going.length() < 0.05 {
                    break;
                }
            }
            assert!(home, "from {start} the boat ended up at {at}");
        }
    }
}
