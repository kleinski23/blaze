//! Stone Terrace: a seed sown on a step is buds two nights later, with no watering.
//! Each level builds another step behind the potting shed.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{BUILDING_SCALE, Crop, Farm, Movable, Site};
use crate::visual;

/// Buds a step gives for the one seed sown on it.
const YIELD: u32 = 4;
/// Nights a sown step takes.
const NIGHTS: u8 = 2;
/// Coins and farm level for the second and third steps.
const STEPS: [(u32, u8); 2] = [(40, 2), (120, 3)];
/// Plants in a step's row.
const ROW: usize = 9;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct Terrace {
    sown: [Option<Crop>; 3],
    /// Nights each sown step has had.
    nights: [u8; 3],
    /// Steps built beyond the first.
    level: u8,
}

impl Terrace {
    pub(super) fn steps(self) -> usize {
        usize::from(self.level.min(2)) + 1
    }

    pub(super) fn sown_count(self) -> usize {
        self.sown.iter().flatten().count()
    }

    fn ripe(self, step: usize) -> bool {
        self.sown[step].is_some() && self.nights[step] >= NIGHTS
    }

    pub(super) fn ready(self) -> bool {
        (0..3).any(|step| self.ripe(step))
    }

    fn free(self) -> Option<usize> {
        (0..self.steps()).find(|step| self.sown[*step].is_none())
    }

    pub(super) fn next_day(&mut self) {
        for (sown, nights) in self.sown.iter().zip(&mut self.nights) {
            if sown.is_some() {
                *nights = (*nights + 1).min(NIGHTS);
            }
        }
    }

    /// Keeps a loaded terrace within what can be drawn.
    pub(super) fn clamped(mut self) -> Self {
        self.level = self.level.min(2);
        self
    }
}

impl Farm {
    /// What pressing F at the terrace would do now. The day's free seed waits behind a harvest.
    pub(super) fn terrace_label(&self) -> &'static str {
        if self.terrace.ready() {
            "Harvest buds"
        } else if !self.collected_seeds[0] {
            "Collect seed"
        } else if self.terrace.free().is_some() {
            "Sow step"
        } else {
            "Growing"
        }
    }

    /// Harvests every ripe step, or sows the seed in hand on an empty one.
    pub(super) fn tend_terrace(&mut self) {
        if self.terrace.ready() {
            self.harvest_terrace();
            return;
        }
        let pouch = &mut self.market.seeds[self.seed as usize];
        self.message = match self.terrace.free() {
            None => "Growing. Buds take two nights.",
            Some(_) if *pouch == 0 => "Buy more seeds at the farm stand.",
            Some(step) => {
                *pouch -= 1;
                self.terrace.sown[step] = Some(self.seed);
                self.terrace.nights[step] = 0;
                "Step sown. No watering needed."
            }
        };
    }

    fn harvest_terrace(&mut self) {
        let mut buds = 0;
        for step in 0..3 {
            if !self.terrace.ripe(step) {
                continue;
            }
            let Some(crop) = self.terrace.sown[step].take() else {
                continue;
            };
            let basket = &mut self.harvest[crop as usize];
            *basket = basket.saturating_add(YIELD);
            buds += YIELD;
        }
        self.errands.grown += buds;
        self.message = "Buds added to the basket.";
        self.earn(u64::from(buds));
    }

    /// The label for adding a step, and whether it can be done now.
    pub(super) fn step_offer(&self) -> (String, bool) {
        match STEPS.get(usize::from(self.terrace.level)) {
            None => ("All steps built".into(), false),
            Some(&(_, level)) if self.level() < level => (
                format!(
                    "Add a step at farm level {level} · {}",
                    self.level_progress()
                ),
                false,
            ),
            Some(&(price, _)) => (
                format!("Add a step · {price} coins"),
                self.market.coins >= price,
            ),
        }
    }

    pub(super) fn add_step(&mut self) {
        let Some(&(price, level)) = STEPS.get(usize::from(self.terrace.level)) else {
            self.message = "Every step is built.";
            return;
        };
        if self.level() < level {
            self.message = "Harvest and sell more to raise your farm level.";
            return;
        }
        let Some(coins) = self.market.coins.checked_sub(price) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        self.market.coins = coins;
        self.terrace.level += 1;
        self.message = "A new step is built.";
    }
}

/// The terrace's model and crops, rebuilt when either changes.
pub(crate) fn build_terrace(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut shown: Local<Option<(Terrace, Entity, Entity)>>,
) {
    let terrace = farm.terrace;
    if shown.is_some_and(|(built, ..)| built == terrace) {
        return;
    }
    let at = farm.sites.at(Site::Terrace);
    let stand = Transform::from_xyz(at.x, 0.0, at.y).with_scale(Vec3::splat(BUILDING_SCALE));
    let model = match *shown {
        Some((built, model, crops)) => {
            commands.entity(crops).despawn();
            if built.level == terrace.level {
                model
            } else {
                commands.entity(model).despawn();
                steps_model(&mut commands, &assets, terrace, stand)
            }
        }
        None => steps_model(&mut commands, &assets, terrace, stand),
    };
    let crops = commands
        .spawn((Movable(Site::Terrace), stand, Visibility::default()))
        .id();
    for (step, crop) in terrace.sown.iter().enumerate() {
        let Some(crop) = *crop else { continue };
        let (stage, size) = match terrace.nights[step] {
            0 => ("seedling", 3.0),
            1 => ("young", 1.2),
            _ => ("flowering", 1.35),
        };
        // The rows sit on the steps as `terrace` in `model-buildings.py` draws them.
        let (top, back) = (0.24 * (step + 1) as f32, -1.39 - step as f32 * 0.97);
        let width = 5.4 - step as f32 * 0.45;
        for i in 0..ROW {
            let along = (i as f32 + 0.5) / ROW as f32 - 0.5;
            visual::scene(
                &mut commands,
                &assets,
                crop.strain().scene(stage),
                Transform::from_xyz(along * (width - 0.4), top, back)
                    .with_rotation(Quat::from_rotation_y((step * 3 + i) as f32 * 2.4))
                    .with_scale(Vec3::splat(size)),
                Some(crops),
            );
        }
    }
    *shown = Some((terrace, model, crops));
}

fn steps_model(
    commands: &mut Commands,
    assets: &AssetServer,
    terrace: Terrace,
    stand: Transform,
) -> Entity {
    let model = visual::scene(
        commands,
        assets,
        format!("farm/world/terrace-{}.glb#Scene0", terrace.steps()),
        stand,
        None,
    );
    commands.entity(model).insert(Movable(Site::Terrace));
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn potting_shed_exports_have_valid_texture_coordinates() {
        fn check(value: &serde_json::Value) {
            match value {
                serde_json::Value::Object(fields) => {
                    if let Some(uv) = fields.get("texCoord") {
                        assert!(uv.as_u64().is_some(), "invalid texture coordinate: {uv}");
                    }
                    for value in fields.values() {
                        check(value);
                    }
                }
                serde_json::Value::Array(values) => values.iter().for_each(check),
                _ => {}
            }
        }
        for tier in 1..=3 {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("assets/farm/world/terrace-{tier}.glb"));
            let bytes = std::fs::read(path).unwrap();
            assert_eq!(&bytes[..4], b"glTF");
            let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let model: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap();
            check(&model);
        }
    }

    #[test]
    fn a_sown_step_is_buds_after_two_nights() {
        let mut farm = Farm::default();
        farm.collected_seeds[0] = true;
        let i = farm.seed as usize;
        let start = farm.market.seeds[i];
        farm.tend_terrace();
        // The one step is taken.
        farm.tend_terrace();
        assert_eq!(farm.market.seeds[i], start - 1);
        farm.sleep();
        assert!(!farm.terrace.ready());
        farm.sleep();
        assert_eq!(farm.terrace_label(), "Harvest buds");
        farm.tend_terrace();
        assert_eq!(farm.harvest[i], YIELD);
        assert_eq!(farm.terrace.sown_count(), 0);
    }

    #[test]
    fn a_step_needs_the_level_and_coins() {
        let mut farm = Farm::default();
        farm.market.coins = 200;
        farm.add_step();
        assert_eq!((farm.terrace.steps(), farm.market.coins), (1, 200));
        farm.earn(60);
        farm.add_step();
        farm.add_step();
        farm.add_step();
        assert_eq!((farm.terrace.steps(), farm.market.coins), (3, 40));
    }
}
