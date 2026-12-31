//! What the mouse or a finger is over: a bed, something standing on the farm, or open ground.

use bevy::{prelude::*, window::PrimaryWindow};

use super::diving::FLOOR;
use super::{
    Command, FIELD_BEDS, Farm, Obstacle, PLOT_ORIGIN, Site, bed_top, cape_at, coop, dock_at,
    farmhouse_at, grid, horizontal, house_at, lighthouse_at, marina, moored, plot_at, plot_center,
    plots, raised, shop, stand_at, tower_at, work,
};
use crate::{
    character::{Player, villagers},
    visual::Seat,
    world::YardCamera,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Place {
    Tree(usize),
    Shop,
    Greenhouse,
    House,
    Tower,
    Coop,
    Shed,
    Nursery,
    Terrace,
    Cape,
    Boat,
    /// A boat at either waterfront, by its slip.
    Slip(usize),
    Fire,
    /// Whoever gets a football match going.
    Captain,
}

impl Place {
    const ALL: [Self; 14 + marina::SLIP_COUNT] = [
        Self::Tree(0),
        Self::Tree(1),
        Self::Shop,
        Self::Greenhouse,
        Self::House,
        Self::Tower,
        Self::Coop,
        Self::Shed,
        Self::Nursery,
        Self::Terrace,
        Self::Cape,
        Self::Boat,
        Self::Slip(0),
        Self::Slip(1),
        Self::Slip(2),
        Self::Slip(3),
        Self::Slip(4),
        Self::Slip(5),
        Self::Fire,
        Self::Captain,
    ];

    /// Middle of its footprint, half its width and depth, and its height.
    fn shape(self, farm: &Farm) -> Option<(Vec2, Vec2, f32)> {
        let sites = &farm.sites;
        Some(match self {
            Self::Tree(tree) => (farm.yard.fruit_tree(tree)?, Vec2::splat(0.75), 3.4),
            Self::Shop => (shop::site() + Vec2::Y * 1.05, Vec2::new(1.4, 1.5), 2.1),
            Self::Greenhouse => (sites.at(Site::Greenhouse), Vec2::splat(2.05), 4.1),
            Self::House => (farmhouse_at() + Vec2::Y * 0.2, Vec2::new(1.5, 1.4), 2.65),
            Self::Tower => (tower_at(), Vec2::splat(0.85), 3.2),
            Self::Coop => {
                let (at, half) = coop::grounds();
                (at, half, 2.2)
            }
            Self::Shed => (sites.at(Site::Shed), Vec2::new(1.7, 1.15), 3.2),
            Self::Nursery => (sites.at(Site::Nursery), Vec2::new(2.34, 1.62), 3.9),
            Self::Terrace => (sites.at(Site::Terrace), Vec2::splat(1.15), 1.5),
            Self::Cape => (lighthouse_at(), Vec2::splat(2.2), 16.0),
            Self::Boat => (horizontal(moored()), Vec2::new(1.25, 0.65), 0.7),
            Self::Slip(slip) => (marina::berth(slip), Vec2::new(1.6, 0.75), 0.7),
            Self::Fire => (crate::world::campfire_at(), Vec2::new(1.35, 0.68), 0.6),
            Self::Captain => (villagers::captain(), Vec2::splat(0.4), 1.7),
        })
    }

    /// Spots to walk to before using it, best first for someone at `from`.
    pub(super) fn approaches(self, farm: &Farm, from: Vec2) -> Vec<Vec2> {
        let sites = &farm.sites;
        let (center, ring) = match self {
            Self::Shop => return vec![stand_at()],
            Self::House => return vec![house_at()],
            Self::Coop => return vec![coop::gate()],
            Self::Shed => return vec![sites.door(Site::Shed)],
            Self::Nursery => return vec![sites.door(Site::Nursery)],
            Self::Greenhouse => return vec![sites.door(Site::Greenhouse)],
            Self::Cape => return vec![cape_at()],
            Self::Boat => return vec![dock_at()],
            Self::Slip(slip) => return vec![marina::boarding(slip)],
            // A tree that has been taken down leads nowhere.
            Self::Tree(tree) => match farm.yard.fruit_tree(tree) {
                Some(at) => (at, 1.0),
                None => return Vec::new(),
            },
            Self::Tower => (tower_at(), 2.0),
            Self::Terrace => (sites.at(Site::Terrace), 1.6),
            Self::Fire => (crate::world::campfire_at(), 1.9),
            Self::Captain => (villagers::captain(), 1.0),
        };
        let toward = (from - center).normalize_or(Vec2::Y).to_angle();
        [0.0_f32, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, 3.1]
            .into_iter()
            .map(|turn| center + Vec2::from_angle(toward + turn) * ring)
            .collect()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Pick {
    Bed(usize),
    Place(Place),
    /// A bench or bed: the middle of its seat, the way it faces, half its length and how far
    /// a bed reaches to its foot.
    Bench {
        at: Vec2,
        front: Vec2,
        half: f32,
        long: f32,
    },
    /// The middle of the tile of open ground under the pointer.
    Ground(Vec2),
}

/// How far along the ray it enters the box standing on the ground at `center`.
pub(super) fn entry(ray: Ray3d, center: Vec2, half: Vec2, height: f32) -> Option<f32> {
    let low = Vec3::new(center.x - half.x, 0.0, center.y - half.y);
    let high = Vec3::new(center.x + half.x, height, center.y + half.y);
    let inverse = ray.direction.as_vec3().recip();
    let a = (low - ray.origin) * inverse;
    let b = (high - ray.origin) * inverse;
    let near = a.min(b).max_element();
    (near <= a.max(b).min_element() && near > 0.0).then_some(near)
}

/// `ray` as something standing `floor` high sees it, for whatever is in a sunken floor.
pub(super) fn sunk(mut ray: Ray3d, floor: f32) -> Ray3d {
    ray.origin.y -= floor.min(0.0);
    ray
}

/// Ground hexes continue the garden's grid across the farm.
fn tile(at: Vec2) -> Vec2 {
    PLOT_ORIGIN + grid::center(grid::cell_at(at - PLOT_ORIGIN))
}

/// The nearest bench under the pointer, and how far along the ray it is.
pub(super) fn bench<'a>(
    ray: Ray3d,
    seats: impl Iterator<Item = (Transform, &'a Seat)>,
) -> Option<(f32, Pick)> {
    seats
        .filter_map(|(place, seat)| {
            let at = horizontal(place.translation);
            let front = horizontal(place.rotation * Vec3::Z);
            let half = seat.half * place.scale.x;
            let long = seat.bed.unwrap_or(0.0) * place.scale.z;
            // The box about the whole bench, back and arms included.
            let across = half + if seat.bed.is_some() { 0.4 } else { 0.2 };
            let reach = front.perp().abs() * across + front.abs() * long.max(0.3);
            let floor = place.translation.y;
            let ray = sunk(ray, floor);
            let top = floor.max(0.0) + seat.height * place.scale.y;
            let distance = entry(ray, at, reach, top + 0.5)?;
            // The benches of a sunken floor run on side by side, so a cushion there comes before
            // the room above the next one.
            let above = floor < 0.0 && entry(ray, at, reach, top + 0.02).is_none();
            let distance = distance + if above { 1.0 } else { 0.0 };
            let bench = Pick::Bench {
                at,
                front,
                half,
                long,
            };
            Some((distance, bench))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

pub(super) fn pick<'a>(
    farm: &Farm,
    ray: Ray3d,
    seats: impl Iterator<Item = (Transform, &'a Seat)>,
) -> Option<Pick> {
    let level = |height: f32| {
        let distance = ray.intersect_plane(Vec3::Y * height, InfinitePlane3d::new(Vec3::Y))?;
        Some((distance, horizontal(ray.get_point(distance))))
    };
    let places = Place::ALL.into_iter().filter_map(|place| {
        let (center, half, height) = place.shape(farm)?;
        Some((entry(ray, center, half, height)?, Pick::Place(place)))
    });
    // What stands tall in a bed can be clicked anywhere on it.
    let standing = (0..farm.plots.len()).filter_map(|bed| {
        let height = match farm.plots[bed].obstacle? {
            Obstacle::Tree => 1.55,
            Obstacle::Thicket => 0.55,
            Obstacle::TallGrass => 0.4,
            _ => return None,
        };
        let distance = entry(ray, plot_center(bed), Vec2::splat(0.38), height)?;
        Some((distance, Pick::Bed(bed)))
    });
    let soil = [bed_top(FIELD_BEDS), bed_top(0)]
        .into_iter()
        .filter_map(|height| {
            let (distance, at) = level(height)?;
            let bed = if height > bed_top(0) {
                plot_at(at)?
            } else {
                plots::bed_under(at)?
            };
            (farm.has_bed(bed) && raised(bed) == (height > bed_top(0)))
                .then_some((distance, Pick::Bed(bed)))
        });
    places
        .chain(standing)
        .chain(soil)
        .chain(bench(ray, seats))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, pick)| pick)
        .or_else(|| {
            let at = strike(ray).or_else(|| level(0.0).map(|(_, at)| at))?;
            Some(Pick::Ground(tile(at)))
        })
}

/// Where the ray first meets the hills, hollows or bridge.
fn strike(ray: Ray3d) -> Option<Vec2> {
    let down = -ray.direction.y;
    if down <= 0.0 {
        return None;
    }
    // Only the stretch between the highest and lowest ground can hit anything.
    let (mut t, end) = ((ray.origin.y - 3.0) / down, (ray.origin.y + 2.0) / down);
    while t <= end {
        let point = ray.get_point(t);
        if point.y <= crate::world::relief::footing(horizontal(point)) {
            return Some(horizontal(point));
        }
        t += 0.05;
    }
    None
}

/// The ray under the mouse, or under a finger that has just touched down.
pub(super) fn ray(
    window: &Window,
    camera: &Camera,
    at: &GlobalTransform,
    touch: Option<Vec2>,
) -> Option<Ray3d> {
    let point = touch.or_else(|| window.cursor_position())?;
    camera.viewport_to_world(at, point).ok()
}

#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Marker {
    Hover,
    Goal,
}

#[derive(Resource)]
pub(crate) struct Paint {
    go: Handle<StandardMaterial>,
    stop: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct Edge;

pub(crate) fn spawn_markers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut tint = |color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })
    };
    let paint = Paint {
        go: tint(Color::srgb(0.45, 0.86, 0.36)),
        stop: tint(Color::srgb(0.86, 0.36, 0.26)),
    };
    let wash = tint(Color::srgba(0.45, 0.86, 0.36, 0.25));
    let bar = meshes.add(Cuboid::new(0.57, 0.012, 0.055));
    let square = meshes.add(Cuboid::new(0.82, 0.006, 0.74));
    for marker in [Marker::Hover, Marker::Goal] {
        commands
            .spawn((marker, Transform::IDENTITY, Visibility::Hidden))
            .with_children(|root| {
                for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                    let turn = Quat::from_rotation_y(side.x.atan2(side.y));
                    root.spawn((
                        Edge,
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(paint.go.clone()),
                        Transform::from_translation(turn * Vec3::Z * 0.42).with_rotation(turn),
                    ));
                }
                if marker == Marker::Goal {
                    root.spawn((
                        Mesh3d(square.clone()),
                        MeshMaterial3d(wash.clone()),
                        Transform::IDENTITY,
                    ));
                }
            });
    }
    commands.insert_resource(paint);
}

/// Middle and size of the square that marks `pick`.
fn frame(farm: &Farm, pick: Pick) -> (Vec3, Vec2) {
    let (at, height, size) = match pick {
        Pick::Bed(bed) => (
            plots::spot(bed),
            bed_top(bed) + if raised(bed) { 0.11 } else { 0.035 },
            Vec2::splat(0.86),
        ),
        Pick::Place(place) => {
            let (center, half, _) = place.shape(farm).unwrap_or_default();
            (center, 0.05, (half * 2.0).min(Vec2::splat(2.0)))
        }
        Pick::Bench { at, half, .. } => (at, 0.05, Vec2::splat((half * 2.0 + 0.4).min(2.0))),
        Pick::Ground(at) => (
            at,
            crate::world::relief::footing(at) + 0.035,
            Vec2::splat(0.86),
        ),
    };
    (Vec3::new(at.x, height, at.y), size)
}

type Markers<'w, 's> = Query<
    'w,
    's,
    (
        &'static Marker,
        &'static mut Transform,
        &'static mut Visibility,
        &'static Children,
    ),
>;

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn point(
    farm: Res<Farm>,
    paint: Res<Paint>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    players: Query<&Player>,
    seats: Query<(&GlobalTransform, &Seat)>,
    mut markers: Markers,
    mut edges: Query<&mut MeshMaterial3d<StandardMaterial>, With<Edge>>,
) {
    let afoot = !farm.sailing
        && !farm.shopping
        && !farm.designing()
        && !farm.is_diving()
        && !farm.is_indoors()
        && !farm.arranging_yard()
        && farm.building.is_none()
        && players
            .single()
            .is_ok_and(|player| player.climbing().is_none());
    let hover = windows
        .single()
        .ok()
        .zip(cameras.single().ok())
        .and_then(|(window, (camera, at))| ray(window, camera, at, None))
        .filter(|_| afoot)
        .and_then(|ray| {
            let seats = seats
                .iter()
                .map(|(place, seat)| (place.compute_transform(), seat));
            pick(&farm, ray, seats)
        });
    let goal = farm.destination().filter(|_| afoot);
    // Under water the squares lie on the sand and mark where a click would swim to.
    let dive = windows
        .single()
        .ok()
        .zip(cameras.single().ok())
        .filter(|_| farm.is_diving())
        .and_then(|(window, (camera, at))| ray(window, camera, at, None))
        .and_then(|ray| farm.swim_target(ray));
    let sand = |at: Vec2| (Vec3::new(at.x, FLOOR + 0.05, at.y), Vec2::splat(0.7));
    for (marker, mut transform, mut visibility, children) in &mut markers {
        let (shown, swim) = match marker {
            Marker::Hover => (hover, dive),
            Marker::Goal => (
                goal,
                farm.path.first().copied().filter(|_| farm.is_diving()),
            ),
        };
        let Some((at, size)) = swim
            .map(sand)
            .or_else(|| shown.map(|pick| frame(&farm, pick)))
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation = at;
        transform.scale = Vec3::new(size.x, 1.0, size.y);
        let color = if swim.is_some() || shown.is_some_and(|shown| farm.can(shown)) {
            &paint.go
        } else {
            &paint.stop
        };
        for child in children {
            if let Ok(mut material) = edges.get_mut(*child)
                && material.0 != *color
            {
                material.0 = color.clone();
            }
        }
    }
}

impl Farm {
    /// Whether clicking `pick` would get anything done.
    fn can(&self, pick: Pick) -> bool {
        match pick {
            Pick::Bed(bed) => {
                self.use_of(bed).is_ok()
                    && (0..8).any(|way| {
                        let off = grid::run(way).normalize() * work::REACH;
                        self.walkable(plot_center(bed) + off)
                    })
            }
            Pick::Place(_) | Pick::Bench { .. } => true,
            Pick::Ground(at) => self.walkable(at),
        }
    }

    /// What the farmer is on the way to.
    fn destination(&self) -> Option<Pick> {
        self.walk_goal()?;
        if let Some(bed) = self.job_bed() {
            return Some(Pick::Bed(bed));
        }
        self.path.first().map(|at| Pick::Ground(*at))
    }

    /// Sets off for `to`, returning whether there is a way.
    pub(super) fn walk(&mut self, from: Vec2, to: Vec2) -> bool {
        let path = if self.is_indoors() {
            self.floor_path(from, to)
        } else {
            self.route(from, to)
        };
        match path {
            Some(path) => {
                self.path = path;
                self.message = "";
                true
            }
            None => false,
        }
    }

    /// Drops whatever was ordered before.
    pub(super) fn halt(&mut self) {
        self.path.clear();
        self.errand = None;
        self.job = None;
    }

    /// Ticks off waypoints and returns what was to be done on arrival, once there.
    pub(super) fn follow(&mut self, position: Vec2) -> Option<Command> {
        if self
            .path
            .last()
            .is_some_and(|next| position.distance(*next) <= work::ARRIVED)
        {
            self.path.pop();
        }
        if self.path.is_empty() {
            self.errand.take()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> std::iter::Empty<(Transform, &'static Seat)> {
        std::iter::empty()
    }

    fn down(at: Vec2) -> Ray3d {
        Ray3d::new(Vec3::new(at.x, 10.0, at.y), Dir3::NEG_Y)
    }

    #[test]
    fn the_pointer_tells_beds_assets_and_ground_apart() {
        let farm = Farm::default();
        assert_eq!(
            pick(&farm, down(plot_center(4)), none()),
            Some(Pick::Bed(4))
        );
        assert_eq!(
            pick(&farm, down(farm.yard.fruit_tree(1).unwrap()), none()),
            Some(Pick::Place(Place::Tree(1)))
        );
        let bow = horizontal(moored()) + Vec2::X * 1.1;
        assert_eq!(
            pick(&farm, down(bow), none()),
            Some(Pick::Place(Place::Boat))
        );
        let open = tile(Vec2::new(1.3, -0.6));
        assert_eq!(pick(&farm, down(open), none()), Some(Pick::Ground(open)));
    }

    #[test]
    fn every_asset_can_be_walked_up_to() {
        let farm = Farm::default();
        for place in Place::ALL {
            let from = Vec2::new(0.0, -0.9);
            assert!(
                place
                    .approaches(&farm, from)
                    .into_iter()
                    .any(|to| farm.route(from, to).is_some()),
                "{place:?}"
            );
        }
    }

    #[test]
    fn a_click_on_each_boat_leads_to_its_boarding_point() {
        let farm = Farm::default();
        let ashore = marina::boarding(1) - Vec2::X * 9.0;
        for slip in 0..marina::SLIP_COUNT {
            let place = Place::Slip(slip);
            assert_eq!(
                pick(&farm, down(marina::berth(slip)), none()),
                Some(Pick::Place(place))
            );
            let to = place.approaches(&farm, ashore)[0];
            assert!(farm.walkable(to), "blocked boarding point for slip {slip}");
            assert!(farm.route(ashore, to).is_some(), "unreachable slip {slip}");
            assert_eq!(marina::slip_near(to, marina::boarding), Some(slip));
        }
    }

    #[test]
    fn a_click_on_the_greenhouse_ends_at_its_door_and_supplies() {
        let farm = Farm::default();
        let door = Place::Greenhouse.approaches(&farm, Vec2::ZERO)[0];
        for turn in 0..8 {
            // The walk stops this far short.
            let stop = door + Vec2::from_angle(turn as f32 * 0.785) * work::ARRIVED;
            assert!(farm.at_door(stop) && super::super::near_greenhouse(&farm.sites, stop));
        }
    }
}
