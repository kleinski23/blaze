//! Where the farmer can stand, and the way there around whatever is in it.

use std::{cmp::Reverse, collections::BinaryHeap};

use bevy::prelude::*;

use super::{
    BUILDING_SCALE, Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, Sites, bed_at, coast, farmhouse_at,
    grid, harbour, lighthouse_at, plot_center, shop, solid,
};
use crate::{
    character::villagers,
    world::{campfire_at, relief},
};

/// Buildings and the fire, as circles on the ground.
pub(super) fn built() -> [(Vec2, f32); 8] {
    [
        (lighthouse_at(), 2.45),
        (super::coop::run(), 1.35 * BUILDING_SCALE),
        (shop::site(), 1.45 * BUILDING_SCALE),
        (campfire_at(), 0.9),
        harbour()[0],
        harbour()[1],
        harbour()[2],
        (farmhouse_at(), 1.35 * BUILDING_SCALE),
    ]
}
/// Half the width of the cell a thicket fills. Neighbours overlap, so a patch is a wall.
pub(super) const THICKET: f32 = 0.47;
const STEP: f32 = 0.2;
/// How near the middle of a villager can be passed.
pub(super) const ELBOW_ROOM: f32 = villagers::GIRTH + solid::BODY;

/// What stands in the field just now: filled cells, and trunks and rocks within them.
#[derive(Clone, Default)]
struct Walls {
    hexes: Vec<Vec2>,
    /// By bed: how near its trunk or rock can be passed, nothing where it has none.
    girths: Vec<f32>,
    /// Outdoor decorations, as circles a walker must keep out of.
    decor: Vec<(Vec2, f32)>,
    /// Where the movable buildings stand.
    sites: Sites,
    houses: super::house::Houses,
    low_tide: bool,
}

impl Farm {
    fn walls(&self) -> Walls {
        let mut walls = Walls {
            girths: vec![0.0; self.plots.len()],
            decor: self.yard.blockers_with_roads(self.paint.roads()),
            sites: self.sites,
            houses: self.houses.clone(),
            low_tide: self.low_tide,
            ..default()
        };
        walls.decor.extend(self.fence_spans());
        for (bed, plot) in self.plots.iter().enumerate() {
            if !self.has_bed(bed) {
                continue;
            }
            if plot.blocks() {
                walls.hexes.push(plot_center(bed));
            } else if let Some(girth) = plot.obstacle.and_then(|it| it.girth()) {
                walls.girths[bed] = girth;
            }
        }
        walls
    }

    pub(super) fn walkable(&self, at: Vec2) -> bool {
        open(&self.walls_and_folk(), at)
    }

    fn walls_and_folk(&self) -> Walls {
        let mut walls = self.walls();
        walls
            .decor
            .extend(self.folk.iter().map(|&at| (at, ELBOW_ROOM)));
        walls
    }

    /// Whether a villager can walk straight from `from` to `to`, off the beds.
    pub(crate) fn strollable(&self, from: Vec2, to: Vec2) -> bool {
        let steps = (from.distance(to) / 0.4).ceil().max(1.0) as u32;
        (0..=steps).all(|step| !super::in_field(from.lerp(to, step as f32 / steps as f32)))
            && clear(&self.walls(), from, to)
    }

    /// Waypoints from `from` to `to`, the next one last, or `None` if something is in the way.
    pub(super) fn route(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        self.route_past(self.walls_and_folk(), from, to)
    }

    /// The way a villager takes, who is not held up by the others.
    pub(crate) fn stroll_route(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        self.route_past(self.walls(), from, to)
    }

    fn route_past(&self, walls: Walls, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        if !open(&walls, to) {
            return None;
        }
        if clear(&walls, from, to) {
            return Some(vec![to]);
        }
        let low = Vec2::new(LAND_MIN.x, LAND_MIN.z);
        let size = ((Vec2::new(LAND_MAX.x, LAND_MAX.z) - low) / STEP).as_ivec2() + IVec2::ONE;
        let index = |cell: IVec2| (cell.y * size.x + cell.x) as usize;
        let place = |cell: IVec2| low + cell.as_vec2() * STEP;
        let start = ((from - low) / STEP)
            .round()
            .as_ivec2()
            .clamp(IVec2::ZERO, size - IVec2::ONE);
        let guess = |cell: IVec2| (place(cell).distance(to) / STEP * 10.0) as u32;
        let mut cost = vec![u32::MAX; (size.x * size.y) as usize];
        let mut came = vec![start; cost.len()];
        // Each point used to repeat the same collision checks for up to eight neighbours.
        let mut passable = vec![None; cost.len()];
        // A town has hundreds of circles to keep out of, so they are marked on the grid once.
        for &(middle, radius) in &walls.decor {
            let within = |at: Vec2| {
                ((at - low) / STEP)
                    .ceil()
                    .as_ivec2()
                    .clamp(IVec2::ZERO, size)
            };
            let (first, last) = (within(middle - radius), within(middle + radius));
            for y in first.y..last.y {
                for x in first.x..last.x {
                    let cell = IVec2::new(x, y);
                    if place(cell).distance(middle) < radius {
                        passable[index(cell)] = Some(false);
                    }
                }
            }
        }
        let bare = Walls {
            decor: Vec::new(),
            ..walls.clone()
        };
        let mut free =
            |cell| *passable[index(cell)].get_or_insert_with(|| open(&bare, place(cell)));
        let mut queue = BinaryHeap::new();
        cost[index(start)] = 0;
        queue.push((Reverse(guess(start)), start.x, start.y));
        while let Some((Reverse(priority), x, y)) = queue.pop() {
            let cell = IVec2::new(x, y);
            if priority > cost[index(cell)] + guess(cell) {
                continue;
            }
            if place(cell).distance(to) <= STEP * 1.5 && clear(&walls, place(cell), to) {
                let (mut at, mut points) = (cell, vec![to]);
                while at != start {
                    points.push(place(at));
                    at = came[index(at)];
                }
                points.reverse();
                return Some(straighten(&walls, from, &points));
            }
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let next = cell + IVec2::new(dx, dy);
                if next.min_element() < 0 || next.x >= size.x || next.y >= size.y {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                let total = cost[index(cell)] + if diagonal { 14 } else { 10 };
                // No squeezing through the corner between two walls.
                if total < cost[index(next)]
                    && free(next)
                    && (!diagonal
                        || (free(cell + IVec2::new(dx, 0)) && free(cell + IVec2::new(0, dy))))
                {
                    cost[index(next)] = total;
                    came[index(next)] = cell;
                    queue.push((Reverse(total + guess(next)), next.x, next.y));
                }
            }
        }
        None
    }
}

fn open(walls: &Walls, at: Vec2) -> bool {
    at.x >= LAND_MIN.x
        && at.x <= LAND_MAX.x
        && at.y >= LAND_MIN.z
        && at.y <= LAND_MAX.z
        && (at.x <= coast(at.y) - 0.2
            || super::port::on_deck(at)
            || super::marina::on_deck(at)
            || walls.low_tide && super::tideflat::on_rock(at)
            || super::on_quay(at)
            || crate::world::sculpt::rock(at)
            || crate::world::sculpt::dry(at) > 0.6)
        && (!crate::world::sculpt::wet(at) || crate::world::crossing::on_deck(at) || crate::world::sculpt::rock(at))
        && built()
            .iter()
            .all(|(center, radius)| at.distance(*center) >= *radius)
        && walls
            .decor
            .iter()
            .all(|(center, radius)| at.distance(*center) >= *radius)
        && !solid::LAND.covers(at)
        && !super::pond::water(at)
        && !relief::steep(at)
        && !walls.sites.covers(at)
        && !walls.houses.walls_cover(at)
        && walls
            .hexes
            .iter()
            .all(|wall| at.distance_squared(*wall) > 0.39 || grid::reach(at - *wall) >= THICKET)
        // A trunk never reaches out of its own cell, so only the one underfoot can be in the way.
        && bed_at(grid::cell_at(at - PLOT_ORIGIN)).is_none_or(|bed| {
            let girth = walls.girths.get(bed).copied().unwrap_or_default();
            at.distance_squared(plot_center(bed)) >= girth * girth
        })
}

fn clear(walls: &Walls, from: Vec2, to: Vec2) -> bool {
    let steps = (from.distance(to) / 0.1).ceil().max(1.0) as u32;
    (1..=steps).all(|step| open(walls, from.lerp(to, step as f32 / steps as f32)))
}

/// Drops the waypoints that can be walked past in a straight line; the next one ends up last.
fn straighten(walls: &Walls, from: Vec2, points: &[Vec2]) -> Vec<Vec2> {
    let mut kept = Vec::new();
    let (mut at, mut first) = (from, 0);
    while first < points.len() {
        let far = (first..points.len())
            .rev()
            .find(|i| clear(walls, at, points[*i]))
            .unwrap_or(first);
        at = points[far];
        kept.push(at);
        first = far + 1;
    }
    kept.reverse();
    kept
}

#[cfg(test)]
mod tests {
    use super::super::Site;
    use super::*;

    #[test]
    fn southern_town_has_clear_approaches_and_solid_walls() {
        use crate::world::town;
        let farm = Farm::default();
        let square = town::fountain() - Vec2::Y * 2.0;
        assert!(farm.route(super::super::house_at(), square).is_some());
        assert!(!farm.walkable(town::fountain()));
        for building in town::buildings() {
            assert!(!super::super::in_field(building.at));
            assert!(!farm.walkable(building.at));
            assert!(
                farm.route(square, building.doorstep()).is_some(),
                "{}",
                building.at
            );
        }
    }

    #[test]
    fn a_route_walks_round_a_building() {
        let farm = Farm::default();
        let greenhouse = farm.sites.at(Site::Greenhouse);
        let (from, to) = (greenhouse - Vec2::X * 2.6, greenhouse + Vec2::X * 2.6);
        let path = farm.route(from, to).unwrap();
        assert!(path.len() > 1 && path[0] == to);
        let mut at = from;
        for next in path.into_iter().rev() {
            assert!(clear(&farm.walls(), at, next));
            at = next;
        }
        assert!(farm.route(from, greenhouse).is_none());
    }

    #[test]
    fn the_town_is_spread_out_and_every_door_can_be_walked_to() {
        use super::super::{cape_at, coop, horizontal, house_at, ladder, stand_at};
        for (i, (a, ra)) in built().iter().enumerate() {
            for (b, rb) in &built()[i + 1..] {
                assert!(a.distance(*b) - ra - rb > 1.2, "{a} crowds {b}");
            }
        }
        let farm = Farm::default();
        let yard = Vec2::new(0.0, -0.9);
        let sites = Sites::default();
        let doors = [
            house_at(),
            stand_at(),
            cape_at(),
            super::super::dock_at(),
            coop::gate(),
            sites.at(Site::Greenhouse) + Vec2::X * 3.0,
            sites.door(Site::Shed),
            sites.at(Site::Terrace) + Vec2::X * 1.6,
            sites.door(Site::Nursery),
            horizontal(ladder(0.0).0),
        ];
        for door in doors {
            assert!(farm.route(yard, door).is_some(), "no way to {door}");
        }
    }

    #[test]
    fn the_high_ground_is_reached_over_the_bridge_and_up_the_ramp() {
        let farm = Farm::default();
        let yard = Vec2::new(0.0, -0.9);
        let top = Vec2::new(-24.6, -24.6);
        let path = farm.route(yard, top).expect("no way up");
        let (bridge, _) = relief::bridges().next().unwrap();
        let mut at = yard;
        let mut crossed = false;
        for next in path.into_iter().rev() {
            crossed |= (0..=100).any(|i| at.lerp(next, i as f32 / 100.0).distance(bridge) < 1.0);
            at = next;
        }
        assert!(crossed);
        assert!(farm.walkable(Vec2::new(-26.2, -8.6)), "hollow");
        assert!(!farm.walkable(Vec2::new(-28.0, -15.6)), "ravine");
    }

    #[test]
    fn a_thicket_blocks_until_it_is_cleared() {
        let mut farm = Farm::default();
        let bed = (0..farm.plots.len())
            .find(|bed| farm.plots[*bed].obstacle == Some(super::super::Obstacle::Thicket))
            .unwrap();
        assert!(!farm.walkable(plot_center(bed)));
        farm.plots[bed].obstacle = None;
        assert!(farm.walkable(plot_center(bed)));
    }
}

#[cfg(test)]
mod walking {
    use std::time::Duration;

    use super::*;
    use crate::character::{Player, move_player};

    /// Orders a bed from `from` and runs the real movement until the work lands.
    fn reaches(bed: usize, from: Vec2) -> bool {
        let mut app = App::new();
        let mut farm = Farm::default();
        farm.order(bed, from);
        app.insert_resource(farm)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time>()
            .add_systems(Update, move_player);
        let farmer = app
            .world_mut()
            .spawn((Player::default(), Transform::from_xyz(from.x, 0.0, from.y)))
            .id();
        (0..5000).any(|_| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
            let at = app.world().get::<Transform>(farmer).unwrap().translation;
            let mut farm = app.world_mut().resource_mut::<Farm>();
            farm.follow(Vec2::new(at.x, at.z));
            farm.advance_job(Vec2::new(at.x, at.z), 0.016).is_some()
        })
    }

    #[test]
    fn an_ordered_walk_arrives_at_every_bed_that_can_be_reached() {
        let farm = Farm::default();
        let from = Vec2::new(0.0, -0.9);
        let mut reached = 0;
        for bed in (0..farm.plots.len()).filter(|bed| farm.has_bed(*bed)) {
            let mut probe = Farm::default();
            probe.order(bed, from);
            if probe.job_bed().is_some() {
                assert!(reaches(bed, from), "stuck on the way to bed {bed}");
                reached += 1;
            }
        }
        // Most of the field is open from the start; the rest waits behind thickets.
        let added = super::super::BEDS - super::super::LEGACY_BEDS;
        assert!((90 + added..149 + added).contains(&reached), "{reached}");
    }
}
