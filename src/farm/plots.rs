//! The fields are worked as plots of 4 by 4 beds, each upgraded on its own.
//!
//! The soil and crops of a plot draw in from its edges, which leaves a path between
//! plots.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    CORNER, Farm, LEGACY_BEDS, MEADOW_CORNER, MEADOW_ROWS, PLOT_ORIGIN, SIDE, bed_at, grid,
    plot_cell, plot_center, raised, soil,
};

/// Beds along each side of a plot.
const BEDS_ACROSS: usize = 4;
const ACROSS: usize = SIDE / BEDS_ACROSS;
const HOME: usize = ACROSS * ACROSS;
pub(super) const COUNT: usize = HOME + ACROSS * (MEADOW_ROWS / BEDS_ACROSS);
/// Half the width and depth of a plot's soil; what is left over is the path between plots.
pub(super) const HALF: Vec2 = Vec2::new(1.70, 1.47);
/// How far the beds draw in toward the middle of their plot.
const CLOSE: f32 = 0.9;

/// The coins each upgrade costs, and what it gives every bed of the plot.
const UPGRADES: [(u32, &str); 3] = [
    (40, "Wooden frame built. This plot dries half as fast."),
    (120, "Plot piped. It waters itself each morning."),
    (240, "Rich soil laid. Crops here ripen with one more plant."),
];

/// Two bits of upgrade for each plot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Tiers([u64; 2]);

impl Tiers {
    pub(super) fn get(self, plot: usize) -> u8 {
        ((self.0[plot / 32] >> (plot % 32 * 2)) & 3) as u8
    }

    fn set(&mut self, plot: usize, tier: u8) {
        let shift = plot % 32 * 2;
        let word = &mut self.0[plot / 32];
        *word = *word & !(3 << shift) | u64::from(tier & 3) << shift;
    }

    /// The coins spent reaching these upgrades.
    pub(super) fn value(self) -> u32 {
        (0..COUNT)
            .flat_map(|plot| UPGRADES.iter().take(self.get(plot).into()))
            .map(|(price, _)| price)
            .sum()
    }
}

/// The plot a bed belongs to; raised planters belong to none.
pub(super) fn of(bed: usize) -> Option<usize> {
    if raised(bed) || bed >= super::BEDS {
        return None;
    }
    let cell = plot_cell(bed);
    let (at, first) = if cell.y >= MEADOW_CORNER.y {
        (cell - MEADOW_CORNER, HOME)
    } else {
        (cell - CORNER, 0)
    };
    Some(first + at.y as usize / BEDS_ACROSS * ACROSS + at.x as usize / BEDS_ACROSS)
}

/// The cell at a plot's north-west corner.
fn corner(plot: usize) -> IVec2 {
    let (from, n) = if plot < HOME {
        (CORNER, plot)
    } else {
        (MEADOW_CORNER, plot - HOME)
    };
    from + IVec2::new((n % ACROSS) as i32, (n / ACROSS) as i32) * BEDS_ACROSS as i32
}

pub(super) fn beds(plot: usize) -> impl Iterator<Item = usize> {
    let from = corner(plot);
    let across = BEDS_ACROSS as i32;
    (0..across * across).filter_map(move |n| bed_at(from + IVec2::new(n % across, n / across)))
}

pub(super) fn middle(plot: usize) -> Vec2 {
    let half = (BEDS_ACROSS - 1) as f32 / 2.0;
    PLOT_ORIGIN + grid::center(corner(plot)) + grid::SIZE * half
}

/// Where a bed's soil and crop are drawn.
pub(super) fn spot(bed: usize) -> Vec2 {
    match of(bed) {
        Some(plot) => middle(plot).lerp(plot_center(bed), CLOSE),
        None => plot_center(bed),
    }
}

/// The field bed drawn under `point`.
pub(super) fn bed_under(point: Vec2) -> Option<usize> {
    let cell = grid::cell_at(point - PLOT_ORIGIN);
    std::iter::once(cell)
        .chain(grid::around(cell))
        .filter_map(bed_at)
        .map(|bed| (bed, (point - spot(bed)).abs()))
        .filter(|(_, off)| off.x <= grid::WIDTH * CLOSE / 2.0 && off.y <= grid::ROW * CLOSE / 2.0)
        .min_by(|a, b| a.1.length_squared().total_cmp(&b.1.length_squared()))
        .map(|(bed, _)| bed)
}

impl Farm {
    /// Why the plot on `cell` cannot be upgraded, or the plot, its next tier and price.
    pub(super) fn plot_offer(&self, cell: IVec2) -> Result<(usize, u8, u32), &'static str> {
        let plot = bed_at(cell).and_then(of).ok_or("Choose a field plot.")?;
        if beds(plot).any(|bed| self.plots[bed].obstacle.is_some()) {
            return Err("Clear this whole plot first.");
        }
        let tier = self.tiers.get(plot);
        let (price, _) = UPGRADES
            .get(usize::from(tier))
            .ok_or("This plot is fully upgraded.")?;
        Ok((plot, tier + 1, *price))
    }

    pub(super) fn upgrade_plot(&mut self, cell: IVec2) {
        match self.plot_offer(cell) {
            Ok((plot, tier, price)) => match self.market.coins.checked_sub(price) {
                Some(coins) => {
                    self.remember();
                    self.market.coins = coins;
                    self.tiers.set(plot, tier);
                    self.message = UPGRADES[usize::from(tier - 1)].1;
                }
                None => self.message = "Sell produce to earn more coins.",
            },
            Err(why) => self.message = why,
        }
    }
}

/// Whether a bed shows turned or dug-over soil.
pub(super) fn soiled(farm: &Farm, bed: usize) -> bool {
    let plot = &farm.plots[bed];
    farm.has_bed(bed)
        && plot.obstacle.is_none()
        && (plot.tilled || (bed < LEGACY_BEDS && !plot.bare))
}

/// The soil and frame of each plot in use.
#[derive(Component)]
pub(crate) struct Ground;

#[derive(Default)]
pub(crate) struct Kit {
    cube: Handle<Mesh>,
    soil: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Field {
    tier: u8,
    beds: [soil::Earth; BEDS_ACROSS * BEDS_ACROSS],
}

pub(crate) fn show(
    mut commands: Commands,
    farm: Res<Farm>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut kit: Local<Option<Kit>>,
    mut shown: Local<Vec<Option<(Entity, Field)>>>,
) {
    if !farm.is_changed() {
        return;
    }
    let kit = kit.get_or_insert_with(|| {
        let mut matte = |r, g, b| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: 1.0,
                ..default()
            })
        };
        Kit {
            cube: meshes.add(Cuboid::from_length(1.0)),
            soil: matte(1., 1., 1.),
            wood: matte(0.55, 0.37, 0.22),
            stone: matte(0.58, 0.55, 0.50),
            water: matte(0.22, 0.48, 0.52),
        }
    });
    shown.resize(COUNT, None);
    for (plot, shown) in shown.iter_mut().enumerate() {
        let tier = farm.tiers.get(plot);
        let mut field = Field {
            tier,
            beds: [soil::Earth::Grass; 16],
        };
        for bed in beds(plot) {
            let relative = plot_cell(bed) - corner(plot);
            let slot = relative.y as usize * BEDS_ACROSS + relative.x as usize;
            if !raised(bed) && soiled(&farm, bed) {
                let state = &farm.plots[bed];
                field.beds[slot] = if state.watered() {
                    soil::Earth::Wet
                } else if state.tilled {
                    soil::Earth::Dug
                } else {
                    soil::Earth::Dry
                };
            }
        }
        let wanted =
            (tier > 0 || field.beds.iter().any(|&bed| bed != soil::Earth::Grass)).then_some(field);
        if shown.map(|(_, tier)| tier) == wanted {
            continue;
        }
        if let Some((entity, _)) = shown.take() {
            commands.entity(entity).despawn();
        }
        let Some(field) = wanted else { continue };
        let at = middle(plot);
        let root = commands
            .spawn((
                Ground,
                Mesh3d(meshes.add(soil::field(
                    plot as u32,
                    &field.beds,
                    grid::SIZE * CLOSE,
                    tier,
                ))),
                MeshMaterial3d(kit.soil.clone()),
                Transform::from_xyz(at.x, 0.0, at.y),
                Visibility::default(),
            ))
            .id();
        let mut part = |material: &Handle<StandardMaterial>, at: Vec3, size: Vec3| {
            commands.spawn((
                ChildOf(root),
                Mesh3d(kit.cube.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(at).with_scale(size),
            ));
        };
        *shown = Some((root, field));
        if tier == 0 {
            continue;
        }
        let height = if tier == 3 { 0.18 } else { 0.11 };
        for side in [-1.0, 1.0] {
            part(
                &kit.wood,
                Vec3::new(0.0, height / 2.0, side * HALF.y),
                Vec3::new(HALF.x * 2.0, height, 0.08),
            );
            part(
                &kit.wood,
                Vec3::new(side * HALF.x, height / 2.0, 0.0),
                Vec3::new(0.08, height, HALF.y * 2.0),
            );
            for end in [-1.0, 1.0] {
                let corner = Vec3::new(side * HALF.x, 0.0, end * HALF.y);
                let post = if tier == 3 { &kit.stone } else { &kit.wood };
                let top = height + 0.07;
                part(
                    post,
                    corner + Vec3::Y * top / 2.0,
                    Vec3::new(0.15, top, 0.15),
                );
                if tier >= 2 {
                    part(
                        &kit.water,
                        corner + Vec3::Y * (top + 0.04),
                        Vec3::new(0.09, 0.08, 0.09),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{BEDS, FIELD_BEDS, Obstacle, PLANTERS, Plot};
    use super::*;

    #[test]
    fn every_field_bed_is_in_one_plot_of_sixteen_and_is_picked_where_drawn() {
        let mut seen = [0; COUNT];
        for bed in (0..BEDS).filter(|bed| !raised(*bed)) {
            let plot = of(bed).unwrap();
            seen[plot] += 1;
            assert!(beds(plot).any(|other| other == bed));
            assert_eq!(bed_under(spot(bed)), Some(bed));
            assert!((spot(bed) - middle(plot)).abs().cmplt(HALF).all());
        }
        // The planters stand on three of the cells.
        assert_eq!(seen.iter().sum::<usize>(), BEDS - usize::from(PLANTERS));
        assert_eq!(of(FIELD_BEDS), None);
    }

    #[test]
    fn a_plot_is_cleared_then_upgraded_a_step_at_a_time_and_undone() {
        let mut farm = Farm::default();
        farm.market.coins = 500;
        let plot = of(0).unwrap();
        for bed in beds(plot) {
            farm.plots[bed] = Plot::default();
        }
        farm.plots[0].obstacle = Some(Obstacle::Tree);
        farm.upgrade_plot(plot_cell(0));
        assert_eq!((farm.tiers.get(plot), farm.market.coins), (0, 500));
        farm.plots[0].obstacle = None;
        for tier in 1..=3 {
            farm.upgrade_plot(plot_cell(0));
            assert_eq!(farm.tiers.get(plot), tier);
        }
        farm.upgrade_plot(plot_cell(0));
        assert_eq!(farm.market.coins, 100);
        assert_eq!(farm.tiers.value(), 400);
        farm.undo();
        assert_eq!((farm.tiers.get(plot), farm.market.coins), (2, 340));
    }
}
