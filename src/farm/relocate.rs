//! Moving the farm's own buildings from build mode. Their spots live in the town file, so
//! setting one down writes it there and loads the game again.

use bevy::prelude::*;

use super::{Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, coast, grid, in_field, pond, shop};
use crate::football::court;
use crate::world::{camp_oak, relief, town};

/// Where a farmer starts after loading, which nothing may stand on.
pub(super) const START: Vec2 = Vec2::new(0.0, -0.9);

/// Half the ground `place` needs.
fn half(place: &town::Place) -> Vec2 {
    match place.key {
        // The fire brings its benches and swept earth.
        Some("campfire") => Vec2::splat(2.6),
        // The pier runs out over the water; only its foot has to find room.
        Some("dock") => Vec2::new(1.5, 1.5),
        _ => place.half,
    }
}

/// Where `place` would stand if set down on `cell`. The dock keeps to the shore.
pub(super) fn landing(place: &town::Place, cell: IVec2) -> Vec2 {
    let at = PLOT_ORIGIN + grid::center(cell);
    let at = (at * 10.0).round() / 10.0;
    if place.key == Some("dock") {
        Vec2::new(coast(at.y) + place.at.x - coast(place.at.y), at.y)
    } else {
        at
    }
}

/// The hexes under `place` when set down on `cell`.
pub(super) fn footprint(place: &town::Place, cell: IVec2) -> Vec<IVec2> {
    let (middle, half) = (landing(place, cell), half(place));
    let anchor = grid::cell_at(middle - PLOT_ORIGIN);
    (-12..=12)
        .flat_map(|y| (-8..=8).map(move |x| anchor + IVec2::new(x, y)))
        .filter(|cell| {
            let off = (PLOT_ORIGIN + grid::center(*cell) - middle).abs();
            off.cmple(half).all()
        })
        .collect()
}

impl Farm {
    /// Whether `places[index]` could be set down on `cell` with the farmer at `farmer`.
    pub(super) fn can_stand(
        &self,
        places: &[town::Place],
        index: usize,
        cell: IVec2,
        farmer: Vec2,
    ) -> bool {
        let place = &places[index];
        let at = landing(place, cell);
        let apart =
            |other: &town::Place| (at - other.at).abs().cmpgt(half(place) + half(other)).any();
        let others = places
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index);
        if place.key == Some("dock") {
            return at.y >= LAND_MIN.z + 5.0
                && at.y <= LAND_MAX.z - 5.0
                && others.into_iter().all(|(_, other)| apart(other));
        }
        let shop = (at - shop::site())
            .abs()
            .cmpgt(half(place) + Vec2::new(1.35, 1.1))
            .any();
        shop && others.into_iter().all(|(_, other)| apart(other))
            && (place.key == Some("campfire") || (at - camp_oak()).abs().cmpgt(half(place)).any())
            && footprint(place, cell).into_iter().all(|cell| {
                let point = PLOT_ORIGIN + grid::center(cell);
                point.x >= LAND_MIN.x + 0.5
                    && point.x <= coast(point.y) - 0.2
                    && point.y >= LAND_MIN.z + 0.5
                    && point.y <= LAND_MAX.z - 0.5
                    && !in_field(point)
                    && !pond::water(point)
                    && !relief::rugged(point)
                    && self.yard.on(cell).is_none()
                    && !self.sites.covers_ground(point, 0.0)
                    && point.distance(farmer) > 0.6
                    && point.distance(START) > 1.0
                    && court::gap(point) > 0.3
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_farm_building_has_somewhere_else_to_go() {
        let farm = Farm::default();
        let places = town::places();
        let away = Vec2::new(30.0, 30.0);
        for (index, place) in places.iter().enumerate().filter(|(_, p)| p.key.is_some()) {
            let found = (-60..60)
                .flat_map(|y| (-60..40).map(move |x| IVec2::new(x, y)))
                .any(|cell| {
                    landing(place, cell).distance(place.at) > 3.0
                        && farm.can_stand(&places, index, cell, away)
                });
            assert!(found, "{}", place.name);
        }
    }
}
