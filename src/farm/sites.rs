//! The buildings that can be moved in Arrange mode: where each stands, what it covers,
//! and how one is picked up and set down.

use bevy::{prelude::*, window::PrimaryWindow};
use serde::{Deserialize, Serialize};

use super::{
    BUILDING_SCALE, Farm, LAND_MAX, LAND_MIN, POND, Unpainted, coop, dock_at, horizontal, house_at,
    in_field, ladder, pointer, solid, stand_at, turf_line,
};
use crate::{
    character::Player,
    world::{YardCamera, campfire_at, town::Structures},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Site {
    Greenhouse,
    Nursery,
    Shed,
    Terrace,
}

impl Site {
    pub(crate) const ALL: [Self; 4] = [Self::Greenhouse, Self::Nursery, Self::Shed, Self::Terrace];

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Greenhouse => "Greenhouse",
            Self::Nursery => "Nursery",
            Self::Shed => "Drying station",
            Self::Terrace => "Stone Terrace",
        }
    }

    /// The ground it needs: from its anchor, the middle of the area and half its size.
    fn area(self) -> (Vec2, Vec2) {
        match self {
            Self::Greenhouse => (Vec2::ZERO, Vec2::new(2.45, 1.82)),
            Self::Nursery => (Vec2::ZERO, Vec2::new(2.45, 1.75)),
            Self::Shed => (Vec2::ZERO, Vec2::new(1.65, 1.1)),
            // The growing steps run behind the potting shed.
            Self::Terrace => (Vec2::new(0.0, -1.0), Vec2::new(3.1, 2.7)),
        }
    }

    /// Its walls, and the circle walkers round: the terrace's steps can be walked on.
    fn walls(self) -> (Option<Vec2>, f32) {
        match self {
            Self::Greenhouse => (Some(Vec2::new(2.08, 1.95)), 2.6),
            Self::Nursery => (Some(Vec2::new(2.34, 1.62)), 2.1),
            Self::Shed => (
                Some(Vec2::new(1.43, 0.95) * BUILDING_SCALE),
                1.3 * BUILDING_SCALE,
            ),
            Self::Terrace => (Some(Vec2::new(1.25, 0.85) * BUILDING_SCALE), BUILDING_SCALE),
        }
    }

    /// From the anchor to the spot in front, where its path ends.
    fn door(self) -> Vec2 {
        Vec2::Y
            * match self {
                // Clear of the greenhouse's wider walls.
                Self::Greenhouse => 2.85,
                Self::Nursery => 2.4,
                Self::Shed => 1.85,
                Self::Terrace => 2.2,
            }
    }

    /// The bare earth about it.
    fn apron(self) -> Option<(Vec2, f32)> {
        match self {
            Self::Greenhouse => Some((Vec2::new(0.9, 0.5), 3.1)),
            Self::Nursery => Some((Vec2::new(0.0, 0.5), 2.7)),
            Self::Shed => Some((Vec2::new(0.0, 0.8), 2.05)),
            Self::Terrace => None,
        }
    }
}

/// Where each movable building's anchor is, in tenths of a metre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub(crate) struct Sites([[i16; 2]; 4]);

/// Where the four stood before the town file placed them.
const FIRST: [[i16; 2]; 4] = [[-114, -24], [-174, -74], [-104, -98], [-212, 14]];

impl Default for Sites {
    fn default() -> Self {
        Self::of(&crate::world::town::layout().structures)
    }
}

impl Sites {
    pub(super) fn of(structures: &Structures) -> Self {
        let tenths = |name| {
            let at = (structures.spot(name) * 10.0).round();
            [at.x as i16, at.y as i16]
        };
        Self([
            tenths("greenhouse"),
            tenths("nursery"),
            tenths("shed"),
            tenths("terrace"),
        ])
    }
}

impl Sites {
    pub(super) fn tree_clear(&self, at: Vec2) -> bool {
        Site::ALL.into_iter().all(|site| {
            let (offset, half) = site.area();
            let delta = at - self.at(site) - offset;
            // The open terrace has no facade to obscure.
            if site == Site::Terrace {
                return !delta.abs().cmplt(half).all();
            }
            !delta.abs().cmplt(half + 1.25).all() && crate::world::town::crown_clear(delta, half.x)
        })
    }

    pub(crate) fn at(&self, site: Site) -> Vec2 {
        let [x, z] = self.0[site as usize];
        Vec2::new(f32::from(x), f32::from(z)) / 10.0
    }

    /// Where an aim lands: on the building's own or first spot when close, else on a half metre.
    pub(super) fn snap(&self, site: Site, at: Vec2) -> Vec2 {
        [self.at(site), Self::default().at(site)]
            .into_iter()
            .find(|spot| at.distance(*spot) < 0.6)
            .unwrap_or_else(|| snap(at))
    }

    /// Takes buildings still on their old first spots to the new ones.
    pub(super) fn resettle(&mut self) {
        for (site, old) in [
            (Site::Greenhouse, [-112, -24]),
            (Site::Nursery, [-159, -22]),
        ] {
            if self.0[site as usize] == old {
                self.0[site as usize] = Self::default().0[site as usize];
            }
        }
        // A building left where the town first put it goes where the town now puts it.
        for site in Site::ALL {
            if self.0[site as usize] == FIRST[site as usize] {
                self.0[site as usize] = Self::default().0[site as usize];
            }
        }
    }

    /// Takes the buildings the player left where the town `was` had them to where it has them `now`.
    pub(super) fn follow(&mut self, was: &Structures, now: &Structures) {
        let (was, now) = (Self::of(was), Self::of(now));
        for site in 0..self.0.len() {
            if self.0[site] == was.0[site] {
                self.0[site] = now.0[site];
            }
        }
    }

    fn set(&mut self, site: Site, at: Vec2) {
        let tenths = (at * 10.0).round();
        self.0[site as usize] = [tenths.x as i16, tenths.y as i16];
    }

    /// A loaded layout keeps only what is on the farm.
    pub(super) fn clamped(mut self) -> Self {
        for site in Site::ALL {
            let at = self.at(site).clamp(
                Vec2::new(LAND_MIN.x, LAND_MIN.z),
                Vec2::new(LAND_MAX.x, LAND_MAX.z),
            );
            self.set(site, at);
        }
        self
    }

    pub(crate) fn door(&self, site: Site) -> Vec2 {
        self.at(site) + site.door()
    }

    pub(crate) fn aprons(&self) -> impl Iterator<Item = (Vec2, f32)> + '_ {
        Site::ALL.into_iter().filter_map(|site| {
            let (offset, size) = site.apron()?;
            Some((self.at(site) + offset, size))
        })
    }

    /// Bounds of the building footprint and the hexes that can belong to its apron.
    pub(crate) fn grass_bounds(&self, site: Site) -> (Vec2, Vec2) {
        let anchor = self.at(site);
        let (offset, half) = site.area();
        let mut min = anchor + offset - half - 0.05;
        let mut max = anchor + offset + half + 0.05;
        if let Some((offset, size)) = site.apron() {
            let radius = size + super::grid::WIDTH / 3f32.sqrt();
            min = min.min(anchor + offset - radius);
            max = max.max(anchor + offset + radius);
        }
        (min, max)
    }

    /// Whether any building's ground reaches within `by` of `at`.
    pub(crate) fn covers_ground(&self, at: Vec2, by: f32) -> bool {
        Site::ALL.into_iter().any(|site| {
            let (offset, half) = site.area();
            (at - self.at(site) - offset).abs().cmplt(half + by).all()
        })
    }

    /// How far outside a building's walls `at` is; below zero once inside.
    fn gap(&self, site: Site, at: Vec2) -> f32 {
        let (half, radius) = site.walls();
        let out = at - self.at(site);
        let round = out.length() - radius;
        half.map_or(round, |half| {
            let past = out.abs() - (half + solid::BODY);
            let slab = past.max(Vec2::ZERO).length() + past.max_element().min(0.0);
            slab.min(round)
        })
    }

    pub(super) fn covers(&self, at: Vec2) -> bool {
        Site::ALL.into_iter().any(|site| self.gap(site, at) < 0.0)
    }

    /// Whether a step goes further into a building. Stepping back out is always allowed.
    pub(super) fn stops(&self, from: Vec2, to: Vec2) -> bool {
        Site::ALL.into_iter().any(|site| {
            let gap = self.gap(site, to);
            gap < 0.0 && gap < self.gap(site, from)
        })
    }
}

/// The spots the farmer stands to use what cannot be moved.
fn fixed_doors() -> [(Vec2, f32); 8] {
    [
        (house_at(), 2.0),
        (stand_at(), 1.9),
        (super::lounge::middle(), super::lounge::REACH),
        (coop::gate(), 1.5),
        (dock_at(), 1.7),
        (horizontal(ladder(0.0).0), 1.4),
        (campfire_at(), 2.9),
        (POND, super::pond::REACH + 0.5),
    ]
}

impl Farm {
    pub(crate) fn sites(&self) -> &Sites {
        &self.sites
    }

    /// Whether the building in hand could stand at `at`, with the farmer at `farmer`.
    pub(super) fn site_fits(&self, site: Site, at: Vec2, farmer: Vec2) -> bool {
        // Where it already stands is always good.
        if at == self.sites.at(site) {
            return true;
        }
        let (offset, half) = site.area();
        let (middle, mut others) = (at + offset, self.sites);
        let mut proposed = self.sites;
        proposed.set(site, at);
        if !self.yard.trees_clear(&proposed) {
            return false;
        }
        // Out of the way, so it cannot be crowded by itself.
        others.0[site as usize] = [i16::MAX, i16::MAX];
        let inside = |point: Vec2, by: f32| (point - middle).abs().cmplt(half + by).all();
        let steps = (half / 0.2).ceil().as_ivec2();
        let ground = (-steps.y..=steps.y)
            .flat_map(|z| (-steps.x..=steps.x).map(move |x| IVec2::new(x, z)))
            .map(|step| middle + half * step.as_vec2() / steps.as_vec2());
        // The ground a building starts on is its own, though it grazes what stands by it.
        let home = at == Sites::default().at(site);
        let clear = ground.into_iter().all(|point| {
            let open = point.x >= LAND_MIN.x
                && point.x <= turf_line(point.y) - 0.6
                && point.y >= LAND_MIN.z + 0.5
                && point.y <= 28.0
                && !in_field(point)
                && !solid::taken(point)
                && !crate::world::relief::rugged(point)
                && crate::world::path_distance(point) > 0.4;
            (home || open) && !others.covers_ground(point, 0.0) && !self.yard.blocks(point)
        });
        let door = at + site.door();
        clear
            && !inside(farmer, 0.3)
            && fixed_doors()
                .iter()
                .all(|(spot, size)| !inside(*spot, *size * 0.5))
            && !solid::taken(door)
            && !others.covers(door)
    }

    /// Sets the building in hand down at `aim`, if it fits and can still be walked to.
    pub(super) fn set_site_down(&mut self, aim: Vec2, farmer: Vec2) {
        let Some((site, _)) = self.site_held else {
            return;
        };
        let before = self.sites;
        if self.site_fits(site, aim, farmer) {
            self.remember();
            self.sites.set(site, aim);
            if self.route(house_at(), self.sites.door(site)).is_some() {
                self.site_held = None;
                self.message = "";
                self.resume_select();
                return;
            }
            self.sites = before;
            self.past.pop();
        }
        self.message = "It does not fit there.";
    }

    pub(super) fn pick_up_site(&mut self, site: Site, tapped: bool) {
        self.site_held = Some((site, tapped.then(|| self.sites.at(site))));
        self.message = "Tap where it should go.";
    }

    /// The movable building a pointer along `ray` is on, nearest first.
    pub(super) fn site_under(&self, ray: Ray3d) -> Option<Site> {
        self.site_under_at(ray).map(|(_, site)| site)
    }

    pub(super) fn site_under_at(&self, ray: Ray3d) -> Option<(f32, Site)> {
        Site::ALL
            .into_iter()
            .filter_map(|site| {
                let (offset, half) = site.area();
                let near = pointer::entry(ray, self.sites.at(site) + offset, half, 2.2)?;
                Some((near, site))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

/// How far the patch shows past the ground a building needs, so its walls do not hide it.
const RIM: f32 = 0.5;

/// Half metres, so buildings line up.
fn snap(at: Vec2) -> Vec2 {
    (at * 2.0).round() / 2.0
}

/// A model that stands wherever its building does.
#[derive(Component)]
pub(crate) struct Movable(pub(crate) Site);

/// The patch under the building in hand: green where it fits, red where it does not.
#[derive(Component)]
pub(crate) struct Footprint;

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn place_buildings(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
    players: Query<&Transform, (With<Player>, Without<Movable>, Without<Footprint>)>,
    mut models: Query<(&Movable, &mut Transform), Without<Footprint>>,
    mut patches: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        With<Footprint>,
    >,
    mut paint: Local<Option<[Handle<StandardMaterial>; 2]>>,
) {
    let paint = paint.get_or_insert_with(|| {
        let patch = [
            Color::srgba(0.86, 0.36, 0.26, 0.45),
            Color::srgba(0.45, 0.86, 0.36, 0.4),
        ]
        .map(|base_color| {
            materials.add(StandardMaterial {
                base_color,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })
        });
        commands.spawn((
            Footprint,
            // Its colour is swapped as it moves, so the grain leaves it alone.
            Unpainted,
            Mesh3d(meshes.add(Cuboid::new(2.0, 0.004, 2.0))),
            MeshMaterial3d(patch[0].clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
        patch
    });
    let outdoors = !farm.is_indoors() && !farm.sailing && !farm.is_diving();
    let held = farm.site_held.filter(|_| outdoors).and_then(|(site, aim)| {
        let aim = aim.or_else(|| {
            let (camera, at) = cameras.single().ok()?;
            let ray = pointer::ray(windows.single().ok()?, camera, at, None)?;
            let far = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y))?;
            Some(farm.sites.snap(site, horizontal(ray.get_point(far))))
        })?;
        Some((site, aim))
    });
    for (movable, mut transform) in &mut models {
        let at = held
            .filter(|(site, _)| *site == movable.0)
            .map_or_else(|| farm.sites.at(movable.0), |(_, aim)| aim);
        let mut next = *transform;
        next.translation.x = at.x;
        next.translation.z = at.y;
        transform.set_if_neq(next);
    }
    let Ok((mut transform, mut visibility, mut material)) = patches.single_mut() else {
        return;
    };
    let Some(((site, aim), farmer)) = held.zip(players.single().ok()) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let (offset, half) = site.area();
    let middle = aim + offset;
    transform.set_if_neq(
        Transform::from_xyz(middle.x, 0.03, middle.y).with_scale(Vec3::new(
            half.x + RIM,
            1.0,
            half.y + RIM,
        )),
    );
    let fits = farm.site_fits(site, aim, horizontal(farmer.translation));
    material.set_if_neq(MeshMaterial3d(paint[usize::from(fits)].clone()));
    visibility.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;

    const AWAY: Vec2 = Vec2::new(30.0, 30.0);

    /// Somewhere the building fits that is not where it stands, and can be walked to.
    fn open_spot(farm: &mut Farm, site: Site) -> Vec2 {
        let home = farm.sites;
        let spot = (-58..0)
            .flat_map(|x| (-60..50).map(move |z| Vec2::new(x as f32, z as f32) / 2.0))
            .find(|at| {
                if *at == home.at(site) || !farm.site_fits(site, *at, AWAY) {
                    return false;
                }
                farm.sites.set(site, *at);
                let walked = farm.route(house_at(), farm.sites.door(site)).is_some();
                farm.sites = home;
                walked
            });
        spot.unwrap_or_else(|| panic!("nowhere for {site:?}"))
    }

    #[test]
    fn every_building_can_be_moved_somewhere_and_walked_to() {
        for site in Site::ALL {
            let mut farm = Farm::default();
            let to = open_spot(&mut farm, site);
            farm.pick_up_site(site, false);
            farm.set_site_down(to, AWAY);
            assert_eq!(
                (farm.sites.at(site), farm.site_held),
                (to, None),
                "{site:?}"
            );
            assert!(farm.walkable(farm.sites.door(site)), "{site:?}");
            assert!(!farm.walkable(to), "{site:?} can be walked into");
        }
    }

    #[test]
    fn a_moved_building_can_go_back_where_it_started() {
        for site in Site::ALL {
            let mut farm = Farm::default();
            let home = farm.sites.at(site);
            let away = open_spot(&mut farm, site);
            farm.sites.set(site, away);
            assert!(farm.site_fits(site, home, AWAY), "{site:?}");
        }
    }

    #[test]
    fn an_aim_near_the_first_spot_lands_on_it() {
        let mut sites = Sites::default();
        let home = sites.at(Site::Greenhouse);
        sites.set(Site::Greenhouse, home + Vec2::X * 5.0);
        assert_eq!(sites.snap(Site::Greenhouse, home + Vec2::splat(0.3)), home);
        assert_eq!(
            sites.snap(Site::Greenhouse, Vec2::new(-2.9, 4.2)),
            Vec2::new(-3.0, 4.0)
        );
    }

    #[test]
    fn a_building_will_not_go_on_another_or_on_the_farmer() {
        let mut farm = Farm::default();
        farm.pick_up_site(Site::Nursery, false);
        let greenhouse = farm.sites.at(Site::Greenhouse);
        farm.set_site_down(greenhouse, AWAY);
        assert_eq!(farm.message, "It does not fit there.");
        assert_eq!(farm.sites, Sites::default());
        let spot = open_spot(&mut farm, Site::Nursery);
        assert!(!farm.site_fits(Site::Nursery, spot, spot));
    }
}
