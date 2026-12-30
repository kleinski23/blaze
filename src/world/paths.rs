//! The dirt paths that join the yard to each building and landing.

use bevy::prelude::*;

use crate::farm::{Site, Sites};

const LANE_RADIUS: f32 = 0.70;

/// The fixed paths, from `assets/farm/town.json`.
pub(super) fn fixed() -> &'static [Vec<(f32, f32)>] {
    super::town::paths()
}

/// The nearest point to `at` along one straight leg.
fn along(at: Vec2, leg: &[(f32, f32)]) -> Vec2 {
    let (from, to) = (Vec2::from(leg[0]), Vec2::from(leg[1]));
    let length = (to - from).length_squared().max(f32::EPSILON);
    from.lerp(to, ((at - from).dot(to - from) / length).clamp(0.0, 1.0))
}

fn nearest(at: Vec2) -> Vec2 {
    fixed()
        .iter()
        .flat_map(|path| path.windows(2))
        .map(|leg| along(at, leg))
        .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)))
        .unwrap_or(at)
}

/// Metres from `at` to the middle of the nearest fixed path.
pub(super) fn distance(at: Vec2) -> f32 {
    if fixed().is_empty() {
        return f32::MAX;
    }
    nearest(at).distance(at)
}

/// A short path from each movable building's door to the nearest fixed one.
pub(super) fn spurs(sites: &Sites) -> Vec<[(f32, f32); 2]> {
    Site::ALL
        .into_iter()
        .map(|site| spur(sites, site))
        .collect()
}

pub(super) fn spur(sites: &Sites, site: Site) -> [(f32, f32); 2] {
    let door = sites.door(site);
    [door.into(), nearest(door).into()]
}

pub(super) fn wear_bounds(leg: [(f32, f32); 2]) -> (Vec2, Vec2) {
    let [a, b] = leg.map(Vec2::from);
    (a.min(b) - LANE_RADIUS, a.max(b) + LANE_RADIUS)
}

pub(super) fn changed_spur_bounds(old: &Sites, new: &Sites) -> impl Iterator<Item = (Vec2, Vec2)> {
    Site::ALL
        .into_iter()
        .filter(|&site| old.at(site) != new.at(site))
        .flat_map(|site| [wear_bounds(spur(old, site)), wear_bounds(spur(new, site))])
}

/// Sample the lane across terrain triangles, independently of the plot centres.
pub(super) fn wear(at: Vec2, spurs: &[[(f32, f32); 2]]) -> f32 {
    let fixed = fixed().iter().flat_map(|path| path.windows(2));
    let legs = spurs
        .iter()
        .copied()
        .chain(fixed.map(|leg| [leg[0], leg[1]]));
    lane_wear(at, lane_distance(at, legs))
}

/// Only segments that can affect a grass sample anywhere in this chunk.
pub(super) fn chunk_legs(min: Vec2, max: Vec2, spurs: &[[(f32, f32); 2]]) -> Vec<[(f32, f32); 2]> {
    let padded_min = min - (LANE_RADIUS + 0.01);
    let padded_max = max + (LANE_RADIUS + 0.01);
    fixed()
        .iter()
        .flat_map(|path| path.windows(2))
        .chain(spurs.iter().map(|leg| leg.as_slice()))
        .filter_map(|leg| {
            let a = Vec2::from(leg[0]);
            let b = Vec2::from(leg[1]);
            (a.min(b).cmple(padded_max).all() && a.max(b).cmpge(padded_min).all())
                .then_some([leg[0], leg[1]])
        })
        .collect()
}

pub(super) fn chunk_wear(at: Vec2, legs: &[[(f32, f32); 2]]) -> f32 {
    lane_wear(at, lane_distance(at, legs.iter().copied()))
}

/// Metres to the middle of the nearest leg. Paths stop flat at their ends, and are rounded
/// where legs meet, so no bend is notched.
fn lane_distance(at: Vec2, legs: impl Iterator<Item = [(f32, f32); 2]> + Clone) -> f32 {
    let near = legs
        .clone()
        .map(|leg| flat_distance(at, &leg))
        .fold(f32::MAX, f32::min);
    let ends = legs.clone().filter(|leg| leg[0] != leg[1]).flatten();
    ends.clone()
        .filter(|&end| {
            let far = Vec2::from(end).distance(at);
            far < near.min(LANE_RADIUS) && ends.clone().filter(|&other| other == end).count() > 1
        })
        .map(|end| Vec2::from(end).distance(at))
        .fold(near, f32::min)
}

fn flat_distance(at: Vec2, leg: &[(f32, f32); 2]) -> f32 {
    let start = Vec2::from(leg[0]);
    let delta = Vec2::from(leg[1]) - start;
    let length = delta.length();
    if length <= f32::EPSILON {
        return f32::MAX;
    }
    let way = delta / length;
    let along = (at - start).dot(way);
    if along < -0.0001 || along > length + 0.0001 {
        return f32::MAX;
    }
    (at - start).dot(way.perp()).abs()
}

fn lane_wear(at: Vec2, near: f32) -> f32 {
    let lane = ((LANE_RADIUS - near) / 0.31).clamp(0.0, 1.0);
    let lane = lane * lane * (3.0 - 2.0 * lane);
    if super::town::near(at) {
        lane.max(super::town::wear(at))
    } else {
        lane
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_path_wear_matches_full_paths_at_centers_and_edges() {
        let spurs = spurs(&Sites::default());
        for row in -16..20 {
            for col in -22..3 {
                let min = Vec2::new(col as f32, row as f32) * 3.0;
                let legs = chunk_legs(min, min + 3.0, &spurs);
                for y in [0.0, 1.5, 3.0] {
                    for x in [0.0, 1.5, 3.0] {
                        let at = min + Vec2::new(x, y);
                        assert_eq!(chunk_wear(at, &legs), wear(at, &spurs), "{at}");
                    }
                }
            }
        }
    }

    #[test]
    fn works_lane_keeps_its_width_through_both_axes() {
        for i in 0..=30 {
            let step = i as f32 * 0.1;
            for (at, across) in [
                (Vec2::new(-8.5, -1.2 - step), Vec2::X),
                (Vec2::new(-9.6 - step, -5.1), Vec2::Y),
            ] {
                assert_eq!(wear(at, &[]), 1.0);
                for side in [-1., 1.] {
                    assert_eq!(wear(at + across * side * 0.35, &[]), 1.0);
                    assert!((0.0..0.5).contains(&wear(at + across * side * 0.6, &[])));
                    assert_eq!(wear(at + across * side * 0.75, &[]), 0.0);
                }
            }
        }
    }

    #[test]
    fn lanterns_line_the_paths_without_blocking_them_or_the_beds() {
        for &(x, z) in super::super::town::lanterns() {
            let at = Vec2::new(x, z);
            assert!(
                (0.35..1.2).contains(&distance(at)),
                "{at}: {}",
                distance(at)
            );
            assert!(!crate::farm::on_beds(at), "{at}");
        }
    }
}

#[test]
fn a_bend_is_filled_on_its_outer_side() {
    let legs = [[(0.0, 0.0), (4.0, 0.0)], [(4.0, 0.0), (4.0, 4.0)]];
    let outer = Vec2::new(4.2, -0.2);
    assert!(lane_distance(outer, legs.into_iter()) < 0.3);
    assert!(lane_distance(Vec2::new(-0.2, 0.0), legs.into_iter()) > LANE_RADIUS);
}

#[test]
fn flat_paths_fill_the_join_without_extending_their_ends() {
    let leg = [(0.0, 0.0), (4.0, 0.0)];
    assert_eq!(flat_distance(Vec2::ZERO, &leg), 0.0);
    assert_eq!(flat_distance(Vec2::new(4.0, 0.0), &leg), 0.0);
    assert_eq!(flat_distance(Vec2::new(-0.01, 0.0), &leg), f32::MAX);
    assert_eq!(flat_distance(Vec2::new(4.01, 0.0), &leg), f32::MAX);
}
