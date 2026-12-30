//! What grows beside what: the neighbour bonuses, living patches and the meadow they make.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Farm, Plot, Tool, neighbours, plot_center, raised};
use crate::visual;

/// Coins each.
pub(super) const FLOWER_PRICE: u32 = 8;
pub(super) const HEDGE_PRICE: u32 = 12;
/// Most of either the farm holds, placed or waiting.
pub(super) const MAX_COVER: u8 = 40;
/// Living hexes joined together before each kind of wildlife comes.
const BUTTERFLIES: usize = 6;
/// The Hedgerow Meadow: one patch this large, with this many of each among it.
const MEADOW: usize = 18;
const MEADOW_COVER: usize = 4;
/// Extra moisture a breeze takes from soil with no hedge beside it.
pub(super) const BREEZE: u8 = 20;

/// Something planted to stay, for what it does to its neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Cover {
    Flowers,
    Hedge,
}

impl Cover {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Flowers => "Wildflowers",
            Self::Hedge => "Hedge",
        }
    }

    pub(super) fn of(tool: Tool) -> Option<Self> {
        match tool {
            Tool::Flowers => Some(Self::Flowers),
            Tool::Hedge => Some(Self::Hedge),
            _ => None,
        }
    }

    fn price(self) -> u32 {
        match self {
            Self::Flowers => FLOWER_PRICE,
            Self::Hedge => HEDGE_PRICE,
        }
    }
}

/// Every third day is a breezy one.
pub(crate) fn breezy(day: u32) -> bool {
    day.is_multiple_of(3)
}

/// The joined runs of living hexes.
fn patches(plots: &[Plot]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; super::bed_count()];
    let mut found = Vec::new();
    for start in 0..super::bed_count() {
        if seen[start] || !plots[start].alive() {
            continue;
        }
        seen[start] = true;
        let mut patch = vec![start];
        let mut next = 0;
        while next < patch.len() {
            for beside in neighbours(patch[next]) {
                if !seen[beside] && plots[beside].alive() {
                    seen[beside] = true;
                    patch.push(beside);
                }
            }
            next += 1;
        }
        found.push(patch);
    }
    found
}

/// Where the wildlife that has come back is living.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Wildlife {
    pub(crate) butterflies: Vec<Vec2>,
    pub(crate) hares: Vec<Vec2>,
}

/// `count` beds spread through `patch`.
fn spread(patch: &[usize], count: usize) -> Vec<Vec2> {
    (0..count)
        .map(|i| plot_center(patch[i * patch.len() / count]))
        .collect()
}

impl Farm {
    fn stock(&mut self, cover: Cover) -> &mut u8 {
        match cover {
            Cover::Flowers => &mut self.flowers,
            Cover::Hedge => &mut self.hedges,
        }
    }

    pub(super) fn in_stock(&self, cover: Cover) -> u8 {
        match cover {
            Cover::Flowers => self.flowers,
            Cover::Hedge => self.hedges,
        }
    }

    pub(super) fn buy_cover(&mut self, cover: Cover) {
        let placed = self
            .plots
            .iter()
            .filter(|plot| plot.cover == Some(cover))
            .count();
        self.message = if placed + usize::from(self.in_stock(cover)) >= usize::from(MAX_COVER) {
            "You have as many of those as the farm can hold."
        } else if self.market.coins < cover.price() {
            "Not enough coins."
        } else {
            self.market.coins -= cover.price();
            *self.stock(cover) += 1;
            match cover {
                Cover::Flowers => "Wildflowers bought. Hold them with Y and plant a bed.",
                Cover::Hedge => "Hedge bought. Hold it with J and plant a bed.",
            }
        };
    }

    pub(super) fn plant_cover(&mut self, cover: Cover) {
        let plot = self.plots[self.target];
        self.message = if self.in_stock(cover) == 0 {
            "Buy more at the farm stand."
        } else if plot.crop.is_some() {
            "Harvest this bed first."
        } else if raised(self.target) {
            "Plant these in the ground, not in a planter."
        } else {
            self.plots[self.target] = Plot {
                cover: Some(cover),
                ..default()
            };
            *self.stock(cover) -= 1;
            if self.in_stock(cover) == 0 {
                self.tool = Tool::index(Tool::Hoe);
            }
            match cover {
                Cover::Flowers => "Wildflowers planted. Crops beside them yield one more.",
                Cover::Hedge => "Hedge planted. Soil beside it is sheltered from the breeze.",
            }
        };
    }

    pub(super) fn lift_cover(&mut self) {
        if let Some(cover) = self.plots[self.target].cover.take() {
            *self.stock(cover) = self.stock(cover).saturating_add(1);
            self.message = "Lifted.";
        }
    }

    pub(super) fn can_plant(&self, bed: usize, tool: Tool) -> Result<(), &'static str> {
        let Some(cover) = Cover::of(tool) else {
            return Ok(());
        };
        if self.in_stock(cover) == 0 {
            Err("Buy more at the farm stand.")
        } else if self.plots[bed].crop.is_some() {
            Err("Harvest this bed first.")
        } else if raised(bed) {
            Err("Plant these in the ground, not in a planter.")
        } else {
            Ok(())
        }
    }

    pub(super) fn flowers_beside(&self, bed: usize) -> bool {
        neighbours(bed).any(|beside| self.plots[beside].cover == Some(Cover::Flowers))
    }

    pub(super) fn hedge_beside(&self, bed: usize) -> bool {
        neighbours(bed).any(|beside| self.plots[beside].cover == Some(Cover::Hedge))
    }

    /// Whether `bed` is one of three of a strain that all touch each other.
    pub(super) fn in_triangle(&self, bed: usize) -> bool {
        let Some(crop) = self.plots[bed].crop else {
            return false;
        };
        let same = |other: usize| self.plots[other].crop == Some(crop);
        neighbours(bed)
            .filter(|a| same(*a))
            .any(|a| neighbours(a).any(|b| same(b) && b != bed && neighbours(bed).any(|c| c == b)))
    }

    /// How many living hexes are joined to `bed`.
    pub(super) fn patch_at(&self, bed: usize) -> usize {
        patches(&self.plots)
            .into_iter()
            .find(|patch| patch.contains(&bed))
            .map_or(0, |patch| patch.len())
    }

    pub(super) fn largest_patch(&self) -> usize {
        patches(&self.plots).iter().map(Vec::len).max().unwrap_or(0)
    }

    /// How far the land has come back: 1 for butterflies, 3 for the meadow.
    pub(super) fn habitat_stage(&self) -> u8 {
        if self.meadow.is_some() {
            return 3;
        }
        match self.largest_patch() {
            n if n >= BUTTERFLIES => 1,
            _ => 0,
        }
    }

    /// Restores the meadow once a patch is good enough, and says so when the land
    /// has come further than `before`.
    pub(super) fn notice_habitat(&mut self, before: u8) {
        if self.meadow.is_none() {
            let of = |patch: &[usize], cover| {
                patch
                    .iter()
                    .filter(|bed| self.plots[**bed].cover == Some(cover))
                    .count()
            };
            self.meadow = patches(&self.plots)
                .into_iter()
                .find(|patch| {
                    patch.len() >= MEADOW
                        && of(patch, Cover::Flowers) >= MEADOW_COVER
                        && of(patch, Cover::Hedge) >= MEADOW_COVER
                })
                .map(|patch| patch[0]);
        }
        let now = self.habitat_stage();
        if now > before {
            self.message = match now {
                1 => "Butterflies have come back.",
                _ => "Hedgerow Meadow restored. Hares are living in it.",
            };
        }
    }

    /// Uses what is in hand, then looks at what it did for the land.
    pub(super) fn tend(&mut self, tool: Tool) {
        let before = self.habitat_stage();
        self.apply(tool);
        self.notice_habitat(before);
    }

    pub(crate) fn wildlife(&self) -> Wildlife {
        let largest = patches(&self.plots)
            .into_iter()
            .max_by_key(Vec::len)
            .unwrap_or_default();
        let mut wildlife = Wildlife::default();
        if largest.len() >= BUTTERFLIES {
            wildlife.butterflies = spread(&largest, 4);
        }
        if let Some(bed) = self.meadow {
            // They stay where the meadow first took, whatever has been picked since.
            let at = plot_center(bed);
            wildlife.hares = vec![at + Vec2::new(0.3, 0.2), at - Vec2::new(0.45, 0.1)];
        }
        wildlife
    }
}

/// A flower or hedge model standing in a bed.
#[derive(Component)]
pub(crate) struct Planting;

/// Stands the flowers and hedges in their beds whenever they change.
pub(crate) fn covers(
    mut commands: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    models: Query<Entity, With<Planting>>,
    mut shown: Local<Vec<(usize, Cover)>>,
) {
    let covered = farm
        .plots
        .iter()
        .enumerate()
        .filter_map(|(bed, plot)| Some((bed, plot.cover?)));
    if covered.clone().eq(shown.iter().copied()) {
        return;
    }
    *shown = covered.collect();
    for entity in &models {
        commands.entity(entity).despawn();
    }
    for &(bed, cover) in shown.iter() {
        let at = plot_center(bed);
        let parts: &[(&str, f32, f32, f32)] = match cover {
            Cover::Flowers => &[
                ("daisy", -0.19, -0.13, 0.62),
                ("poppy", 0.2, -0.1, 0.62),
                ("lavender", -0.04, 0.22, 0.6),
                ("buttercup", 0.06, -0.01, 0.7),
            ],
            Cover::Hedge => &[("berry-bush", 0.0, 0.0, 0.95)],
        };
        for (turn, &(name, x, z, size)) in parts.iter().enumerate() {
            let entity = visual::scene(
                &mut commands,
                &assets,
                format!("farm/flora/{name}.glb#Scene0"),
                Transform::from_xyz(at.x + x, 0.0, at.y + z)
                    .with_rotation(Quat::from_rotation_y((bed + turn) as f32 * 1.9))
                    .with_scale(Vec3::splat(size)),
                None,
            );
            commands.entity(entity).insert(Planting);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::{Crop, SOAKED, plot_at};

    /// A run of hexes along one row of the field, from its west end.
    fn row(length: usize) -> Vec<usize> {
        let start = plot_center(crate::farm::FIRST_FIELD);
        (0..length)
            .map(|i| plot_at(start + Vec2::X * crate::farm::grid::WIDTH * i as f32).unwrap())
            .collect()
    }

    fn crop(crop: Crop) -> Plot {
        Plot {
            tilled: true,
            moisture: SOAKED,
            crop: Some(crop),
            ..default()
        }
    }

    fn cover(cover: Cover) -> Plot {
        Plot {
            cover: Some(cover),
            ..default()
        }
    }

    #[test]
    fn wildlife_returns_as_the_patch_grows_and_the_meadow_stays() {
        let mut farm = Farm {
            plots: vec![Plot::default(); super::super::BEDS],
            ..default()
        };
        // Eighteen field hexes, each touching one before it.
        let mut beds = vec![crate::farm::FIRST_FIELD];
        let mut next = 0;
        while beds.len() < MEADOW {
            for beside in neighbours(beds[next]) {
                if beds.len() < MEADOW && !beds.contains(&beside) {
                    beds.push(beside);
                }
            }
            next += 1;
        }
        for &bed in &beds[..BUTTERFLIES] {
            farm.plots[bed] = cover(Cover::Flowers);
        }
        assert_eq!(farm.habitat_stage(), 1);
        assert_eq!(farm.wildlife().butterflies.len(), 4);
        for (i, &bed) in beds.iter().enumerate() {
            farm.plots[bed] = cover(if i % 2 == 0 {
                Cover::Flowers
            } else {
                Cover::Hedge
            });
        }
        farm.notice_habitat(0);
        assert_eq!(farm.habitat_stage(), 3);
        for &bed in &beds {
            farm.plots[bed] = Plot::default();
        }
        assert_eq!(farm.habitat_stage(), 3);
        assert_eq!(farm.wildlife().hares.len(), 2);
        assert!(farm.wildlife().butterflies.is_empty());
    }

    #[test]
    fn three_of_a_strain_in_a_triangle_dry_half_as_fast() {
        let mut farm = Farm::default();
        let beds = row(2);
        let third = neighbours(beds[0])
            .find(|b| neighbours(beds[1]).any(|c| c == *b))
            .unwrap();
        for bed in [beds[0], beds[1]] {
            farm.plots[bed] = crop(Crop::ALL[0]);
        }
        assert!(!farm.in_triangle(beds[0]));
        farm.plots[third] = crop(Crop::ALL[0]);
        assert!(farm.in_triangle(beds[0]));
        farm.day = 3;
        farm.sleep();
        // Two neighbours shade it, and the triangle halves what is left to lose.
        assert_eq!(farm.plots[beds[0]].moisture, 75);
    }

    #[test]
    fn a_hedge_keeps_the_breeze_off_and_flowers_add_one() {
        let mut farm = Farm::default();
        let beds = row(6);
        farm.plots[beds[0]] = cover(Cover::Hedge);
        farm.plots[beds[1]] = crop(Crop::ALL[0]);
        farm.plots[beds[4]] = crop(Crop::ALL[0]);
        farm.day = 2;
        farm.sleep();
        assert!(breezy(farm.day));
        assert!(farm.plots[beds[1]].moisture > farm.plots[beds[4]].moisture);
        farm.flowers = 1;
        farm.target = beds[3];
        farm.plant_cover(Cover::Flowers);
        assert_eq!(farm.flowers, 0);
        farm.plots[beds[4]].growth = Crop::ALL[0].days();
        farm.target = beds[4];
        farm.apply(Tool::Harvest);
        assert_eq!(farm.harvest[0], 2);
        farm.target = beds[3];
        farm.apply(Tool::Hoe);
        assert_eq!(farm.flowers, 1);
    }
}
