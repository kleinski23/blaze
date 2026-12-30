//! Derived timber crossings. The same plank edges drive the mesh and walking.
use super::sculpt::Sculpt;
use crate::farm::road::{HALF, Road};
use bevy::prelude::*;
use std::sync::{LazyLock, RwLock};

pub(super) const HEIGHT: f32 = 0.08;
const WIDTH: f32 = HALF + 0.12;

struct Plank {
    ends: [Vec2; 2],
    sides: [Vec2; 2],
    index: usize,
}

static DECK: LazyLock<RwLock<Vec<Plank>>> = LazyLock::new(Default::default);

fn planks(land: &Sculpt, roads: &[Road]) -> Vec<Plank> {
    let mut deck = Vec::new();
    if land.is_empty() {
        return deck;
    }
    for &road in roads {
        let count = (road.length() / 0.24).ceil() as usize;
        let edge = |i: usize| {
            let t = i as f32 / count as f32;
            let tangent = road.along(t + 0.001) - road.along(t - 0.001);
            (road.along(t), tangent.normalize_or_zero().perp())
        };
        for i in 0..count {
            let [(a, u), (b, v)] = [edge(i), edge(i + 1)];
            if [a, b].into_iter().any(|p| {
                [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                    .into_iter()
                    .any(|d| land.dug(p + d * 0.46))
            }) {
                deck.push(Plank {
                    ends: [a, b],
                    sides: [u, v],
                    index: i,
                });
            }
        }
    }
    deck
}

pub(super) fn show(land: &Sculpt, roads: &[Road]) {
    let deck = planks(land, roads);
    *DECK.write().expect("bridge update") = deck;
}

impl Plank {
    fn covers(&self, at: Vec2) -> bool {
        let [a, b] = self.ends;
        let along = (b - a).normalize_or_zero();
        let d = at - a;
        d.dot(along).abs() <= a.distance(b) + 0.02
            && d.dot(along) >= -0.02
            && d.dot(along.perp()).abs() <= HALF
    }
}

pub(crate) fn on_deck(at: Vec2) -> bool {
    super::sculpt::near(at)
        && DECK
            .read()
            .expect("bridge lookup")
            .iter()
            .any(|p| p.covers(at))
}

pub(super) fn draw(
    positions: &mut Vec<[f32; 3]>,
    colors: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
) {
    let mut timber = |corners: [Vec2; 4], top: f32, bottom: f32, shade: f32| {
        let mut face = |points: [(Vec2, f32); 4], light: f32| {
            let start = positions.len() as u32;
            for (p, y) in points {
                positions.push([p.x, y, p.y]);
                colors.push([0.42 * light, 0.21 * light, 0.085 * light, 1.0]);
            }
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
        };
        face(corners.map(|p| (p, top)), shade);
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            face([(b, top), (a, top), (a, bottom), (b, bottom)], shade * 0.6);
        }
    };
    for plank in DECK.read().expect("bridge mesh").iter() {
        let [a, b] = plank.ends;
        let [u, v] = plank.sides;
        let gap = (b - a).normalize_or_zero() * 0.005;
        let shade = [1.0, 0.83, 0.94, 0.88, 1.06][plank.index % 5];
        timber(
            [
                a + gap + u * WIDTH,
                b - gap + v * WIDTH,
                b - gap - v * WIDTH,
                a + gap - u * WIDTH,
            ],
            HEIGHT,
            -0.045,
            shade,
        );
        if plank.index.is_multiple_of(6) {
            for side in [-1.0, 1.0] {
                let p = a + u * WIDTH * side;
                let x = u * 0.065;
                let z = x.perp();
                timber(
                    [p + x + z, p + x - z, p - x - z, p - x + z],
                    0.32,
                    -0.85,
                    0.76,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::{PLOT_ORIGIN, Tile, road};
    #[test]
    fn crossing_follows_the_curve_and_disappears_with_either_input() {
        let mut land = Sculpt::default();
        let path = Road {
            from: road::stored(PLOT_ORIGIN - Vec2::X * 2.0),
            to: road::stored(PLOT_ORIGIN + Vec2::X * 2.0),
            sweep: 45,
            tile: Tile::Brick,
        };
        let middle = path.along(0.5);
        let cell = crate::farm::grid::cell_at(middle - PLOT_ORIGIN);
        land.set(cell, Some(super::super::sculpt::WATER));
        let deck = planks(&land, &[path]);
        assert!(deck.iter().any(|p| p.covers(middle)));
        assert!(!deck.iter().any(|p| p.covers(middle + Vec2::Y)));
        assert!(planks(&land, &[]).is_empty());
        land.set(cell, None);
        assert!(planks(&land, &[path]).is_empty());
    }
}
