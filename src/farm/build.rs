use super::builder::{Arm, arm_shown};
use super::*;
use crate::visual;
use crate::world::relief::footing;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Kit {
    Fence,
    Lantern,
    Battery,
    Led,
    Greenhouse,
}

impl Kit {
    /// What the build bar sells. Greenhouses bought before still stand.
    pub(super) const ALL: [Self; 4] = [Self::Fence, Self::Lantern, Self::Battery, Self::Led];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Fence => "Cedar fence",
            Self::Lantern => "Solar lantern",
            Self::Battery => "Solar battery",
            Self::Led => "LED grow light",
            Self::Greenhouse => "Greenhouse",
        }
    }

    pub(super) fn price(self) -> u32 {
        match self {
            Self::Fence => 2,
            Self::Lantern => 6,
            Self::Battery => 18,
            Self::Led => 16,
            Self::Greenhouse => 36,
        }
    }

    pub(super) fn label(self) -> String {
        format!("{} · {} coins", self.name(), self.price())
    }
}

impl Plot {
    pub(super) fn vacant(self) -> bool {
        self.fixture.is_none()
            && self.obstacle.is_none()
            && self.cover.is_none()
            && !self.irrigator
            && self.crop.is_none()
            && !self.mulched
    }
}

// A single ground mesh marks the buildable lots, including the two outer rings.
/// The hexes of the two lanes round the fields, where fences, lights and structures go.
pub(super) fn lanes() -> Vec<IVec2> {
    let mut seen: std::collections::HashSet<IVec2> = (0..super::bed_count())
        .filter(|&i| super::FIELD.active[i])
        .map(plot_cell)
        .collect();
    let mut edge: Vec<IVec2> = seen.iter().copied().collect();
    let mut lanes = Vec::new();
    for _ in 0..2 {
        edge = edge
            .into_iter()
            .flat_map(|cell| grid::around(cell).into_iter())
            .filter(|cell| seen.insert(*cell))
            .collect();
        lanes.extend(&edge);
    }
    lanes.retain(|cell| yard::open_lane(PLOT_ORIGIN + grid::center(*cell)));
    lanes
}

/// A tint over rectangles of ground, which tells build mode's two kinds apart.
pub(super) fn slabs(middles: impl Iterator<Item = Vec2>, half: Vec2, y: f32) -> Mesh {
    let mut positions = Vec::new();
    for at in middles {
        let corner = |x: f32, z: f32| {
            let point = at + half * Vec2::new(x, z);
            [point.x, footing(point) + y, point.y]
        };
        positions.extend([corner(-1., -1.), corner(-1., 1.), corner(1., 1.)]);
        positions.extend([corner(-1., -1.), corner(1., 1.), corner(1., -1.)]);
    }
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
}

impl Farm {
    pub(super) fn build(&mut self, bed: usize, kit: Kit, player: Vec2) {
        self.target = bed;
        self.message = if !self.has_bed(bed) || raised(bed) {
            "Choose a ground tile."
        } else if self
            .sculpt
            .level(plot_cell(bed))
            .is_some_and(|level| level != 0)
        {
            "Level this bed back to the ground first."
        } else if !self.plots[bed].vacant() {
            "Harvest or clear this tile first."
        } else if player.distance(plot_center(bed)) < 0.54 {
            "Step off this tile first."
        } else if let Some(coins) = self.market.coins.checked_sub(kit.price()) {
            self.market.coins = coins;
            self.plots[bed].fixture = Some(kit);
            match kit {
                Kit::Battery => "Battery powers adjacent LEDs overnight.",
                Kit::Led if !self.powered(bed) => {
                    "Connect a charged solar kit nearby, or place a standalone solar battery beside this LED."
                }
                Kit::Led => "Powered LED. Nearby premium crops earn 2 extra coins.",
                Kit::Greenhouse => "Adjacent crops yield one extra plant at maturity.",
                _ => "Built. Lift with the hoe for a full refund.",
            }
        } else {
            "Sell produce to earn more coins."
        };
    }

    pub(super) fn powered(&self, bed: usize) -> bool {
        neighbours(bed).any(|n| self.plots[n].fixture == Some(Kit::Battery))
            || self.solar_load_powered(&[plot_cell(bed)])
    }

    pub(super) fn lift_fixture(&mut self, kit: Kit) {
        if let Some(coins) = self.market.coins.checked_add(kit.price()) {
            self.market.coins = coins;
            self.plots[self.target].fixture = None;
            self.message = "Removed and refunded.";
        } else {
            self.message = "Spend coins before collecting the refund.";
        }
    }

    pub(super) fn finish_crop(&mut self, bed: usize, boon: u8) {
        let greenhouse = neighbours(bed).any(|n| self.plots[n].fixture == Some(Kit::Greenhouse));
        let lit =
            neighbours(bed).any(|n| self.plots[n].fixture == Some(Kit::Led) && self.powered(n));
        let plot = &mut self.plots[bed];
        if greenhouse || boon & boons::YIELD != 0 {
            plot.plants = (plot.count() + 1).min(4);
        }
        plot.premium = lit || boon & boons::PREMIUM != 0;
    }
}

#[derive(Component)]
pub(crate) struct Fixture(usize, Kit, bool, u16);

impl Farm {
    /// A hex save ran upright cedar fences every other row; the rows between join them.
    pub(super) fn join_upright_fences(&mut self) {
        let fenced = |farm: &Self, bed: usize| farm.plots[bed].fixture == Some(Kit::Fence);
        let gaps: Vec<usize> = (0..super::bed_count())
            .filter(|&bed| fenced(self, bed))
            .filter_map(|bed| {
                let [middle, far] = [1, 2].map(|row| bed_at(plot_cell(bed) + IVec2::Y * row));
                let middle = middle.filter(|&middle| self.plots[middle].vacant())?;
                fenced(self, far?).then_some(middle)
            })
            .collect();
        for bed in gaps {
            self.plots[bed].fixture = Some(Kit::Fence);
        }
    }

    /// The directions the cedar fence on `cell` shows rails in, counting those `planned`.
    pub(super) fn fence_arms(&self, cell: IVec2, planned: &[IVec2]) -> u16 {
        let fenced = |cell| {
            planned.contains(&cell)
                || bed_at(cell).is_some_and(|bed| self.plots[bed].fixture == Some(Kit::Fence))
        };
        grid::arms(grid::links(cell, fenced), 0)
    }

    /// The middles of the hexes a cedar fence leaps, which block like the fence itself.
    pub(super) fn fence_spans(&self) -> Vec<(Vec2, f32)> {
        let fenced =
            |cell| bed_at(cell).is_some_and(|bed| self.plots[bed].fixture == Some(Kit::Fence));
        (0..super::bed_count())
            .filter(|bed| self.plots[*bed].fixture == Some(Kit::Fence))
            .flat_map(|bed| {
                let links = grid::links(plot_cell(bed), fenced);
                // Each leap once, from its southern or western end.
                [1, 3]
                    .into_iter()
                    .filter(move |direction| links & 1 << direction != 0)
                    .map(move |direction| (plot_center(bed) + grid::run(direction) / 2.0, 0.35))
            })
            .collect()
    }
}

/// A structure's model about its own middle. A fence gets rails for every direction and
/// shows those in `arms`; a light is lit when `powered`.
pub(super) fn model(
    commands: &mut Commands,
    assets: &AssetServer,
    kit: Kit,
    powered: bool,
    arms: u16,
) -> Entity {
    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Inherited))
        .id();
    let stand = |commands: &mut Commands, parent, name: &str, transform| {
        let path = format!("farm/fixtures/{name}.glb#Scene0");
        visual::scene(commands, assets, path, transform, Some(parent));
    };
    match kit {
        Kit::Greenhouse => {
            visual::scene(
                commands,
                assets,
                "farm/world/greenhouse.glb#Scene0",
                Transform::from_scale(Vec3::splat(0.23)),
                Some(root),
            );
        }
        Kit::Fence => {
            stand(commands, root, "cedar-post", Transform::IDENTITY);
            for direction in 0..8u8 {
                // Each rail runs halfway to the next fence that way.
                let length = grid::run(direction.into()).length() / 2.;
                let turn = -grid::run(direction.into()).to_angle();
                let arm = commands
                    .spawn((
                        Arm(direction),
                        ChildOf(root),
                        Transform::from_rotation(Quat::from_rotation_y(turn)),
                        arm_shown(arms, direction),
                    ))
                    .id();
                let stretched = Transform::from_scale(Vec3::new(length, 1., 1.));
                stand(commands, arm, "cedar-rail", stretched);
            }
        }
        Kit::Battery => stand(commands, root, "solar-battery", Transform::IDENTITY),
        Kit::Led | Kit::Lantern => {
            let led = kit == Kit::Led;
            let (name, height) = match (led, powered) {
                (false, _) => ("solar-lantern", 0.71),
                (true, true) => ("led-light", 1.13),
                (true, false) => ("led-light-off", 1.13),
            };
            stand(commands, root, name, Transform::IDENTITY);
            if !led || powered {
                let tint = if led {
                    Color::srgb(0.84, 0.92, 1.)
                } else {
                    Color::srgb(1., 0.66, 0.31)
                };
                commands.spawn((
                    ChildOf(root),
                    PointLight {
                        color: tint,
                        intensity: if led { 6400. } else { 10500. },
                        range: 2.35,
                        radius: 0.12,
                        ..default()
                    },
                    Transform::from_xyz(0., height, 0.),
                ));
            }
        }
    }
    root
}

pub(crate) fn fixtures(
    mut commands: Commands,
    farm: Res<Farm>,
    assets: Res<AssetServer>,
    existing: Query<(Entity, &Fixture)>,
    mut shown: Local<bool>,
) {
    if !farm.is_changed() {
        return;
    }
    let solar = if farm.plots.iter().any(|p| p.fixture == Some(Kit::Led)) {
        farm.solar_cells()
    } else {
        std::collections::HashSet::new()
    };
    let supplied = |bed| {
        neighbours(bed).any(|n| farm.plots[n].fixture == Some(Kit::Battery))
            || solar.contains(&plot_cell(bed))
    };
    let loading = !std::mem::replace(&mut *shown, true);
    let mut present = vec![false; super::bed_count()];
    // Beds whose structure is only being redrawn, as when a fence gains a rail.
    let mut stood = vec![None; super::bed_count()];
    for (entity, &Fixture(i, kit, powered, arms)) in &existing {
        stood[i] = Some(kit);
        if farm.has_bed(i)
            && farm.plots[i].fixture == Some(kit)
            && (kit != Kit::Led || supplied(i) == powered)
            && (kit != Kit::Fence || farm.fence_arms(plot_cell(i), &[]) == arms)
        {
            present[i] = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let new = |i: usize| !loading && farm.plots[i].fixture != stood[i];
    let crowd = (0..super::bed_count())
        .filter(|&i| farm.plots[i].fixture.is_some() && new(i))
        .count();
    let mut order = 0;
    for (i, plot) in farm.plots.iter().enumerate() {
        if !farm.has_bed(i) {
            continue;
        }
        let Some(kit) = plot.fixture else { continue };
        if present[i] {
            continue;
        }
        let at = plot_center(i);
        let powered = kit == Kit::Led && supplied(i);
        let arms = if kit == Kit::Fence {
            farm.fence_arms(plot_cell(i), &[])
        } else {
            0
        };
        let root = model(&mut commands, &assets, kit, powered, arms);
        commands.entity(root).insert((
            Fixture(i, kit, powered, arms),
            Transform::from_xyz(at.x, 0., at.y),
        ));
        if new(i) && crowd <= super::assembly::CROWD {
            let under = Vec3::new(at.x, footing(at) + 0.09, at.y);
            commands.entity(root).insert((
                super::assembly::Assembling::new(order, vec![under], false),
                Visibility::Hidden,
            ));
            order += 1;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_has_two_clear_buildable_rings() {
        let mut farm = Farm::default();
        let coins = farm.market.coins;
        let mut count = 0;
        for i in 0..HOME_BEDS {
            let cell = plot_cell(i) - CORNER;
            if cell.min_element() < 2 || cell.max_element() >= SIDE as i32 - 2 {
                count += 1;
                assert!(farm.walkable(plot_center(i)));
                farm.build(i, Kit::Fence, Vec2::ZERO);
                assert!(!farm.walkable(plot_center(i)));
                farm.apply(Tool::Hoe);
                assert_eq!(farm.market.coins, coins);
                assert_eq!(farm.plots[i], Plot::default());
            }
        }
        assert_eq!(count, 176);
        assert!(!farm.walkable(POND));
    }

    #[test]
    fn fences_join_along_the_rows() {
        let mut farm = Farm::default();
        farm.market.coins = 100;
        let start = IVec2::new(-9, 16);
        let next = grid::beside(start, 0);
        let [a, b] = [start, next].map(|cell| bed_at(cell).unwrap());
        for bed in [a, b] {
            farm.plots[bed] = Plot::default();
        }
        farm.build(a, Kit::Fence, Vec2::ZERO);
        assert_eq!(farm.fence_arms(start, &[]), 1 | 1 << 4);
        farm.build(b, Kit::Fence, Vec2::ZERO);
        assert_eq!(farm.fence_arms(start, &[]), 1 | 1 << 4);
        assert_eq!(farm.fence_arms(next, &[]), 1 | 1 << 4);
    }

    #[test]
    fn structures_cannot_overwrite_beds_or_spend_missing_coins() {
        let mut farm = Farm::default();
        let before = farm.plots.clone();
        let coins = farm.market.coins;
        farm.build(0, Kit::Fence, Vec2::ZERO);
        farm.plots[4].tilled = true;
        farm.plots[4].crop = Some(Crop::Radish);
        farm.build(4, Kit::Fence, Vec2::ZERO);
        assert_eq!(farm.plots[4].crop, Some(Crop::Radish));
        assert_eq!(farm.plots[4].fixture, None);
        farm.plots[4] = before[4];
        farm.build(4, Kit::Greenhouse, Vec2::ZERO);
        farm.build(4, Kit::Fence, plot_center(4));
        assert_eq!(farm.plots, before);
        assert_eq!(farm.market.coins, coins);
    }

    #[test]
    fn powered_light_and_greenhouse_apply_once_at_maturity() {
        for powered in [false, true] {
            let mut farm = Farm::default();
            farm.market.coins = 100;
            let bed = |x| bed_at(IVec2::new(x, 16)).unwrap();
            for x in -9..=-6 {
                farm.plots[bed(x)] = Plot::default();
            }
            if powered {
                farm.build(bed(-9), Kit::Battery, Vec2::ZERO);
            }
            farm.build(bed(-8), Kit::Led, Vec2::ZERO);
            farm.build(bed(-6), Kit::Greenhouse, Vec2::ZERO);
            let i = bed(-7);
            farm.plots[i] = Plot {
                tilled: true,
                crop: Some(Crop::Radish),
                growth: 1,
                moisture: SOAKED,
                plants: 1,
                ..default()
            };
            farm.sleep();
            farm.sleep();
            assert_eq!(farm.plots[i].premium, powered);
            assert_eq!(farm.plots[i].plants, 2);
            let coins = farm.market.coins;
            farm.target = i;
            farm.apply(Tool::Harvest);
            assert_eq!(farm.market.coins, coins + u32::from(powered) * 2);
            assert!(!farm.plots[i].premium);
        }
    }
}
