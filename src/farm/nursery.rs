//! The nursery: each seed sown in a tray is three by the next morning. It can be built
//! bigger for more trays, painted, and dressed with add-ons.

use bevy::{gltf::GltfMaterialName, prelude::*};
use serde::{Deserialize, Serialize};

use super::{Crop, Farm, Movable, Site};

/// Seeds a tray gives back for the one sown in it.
const YIELD: u32 = 3;
/// Trays at each size.
const TRAYS: [usize; 3] = [1, 2, 4];
/// Coins and farm level to build up from the first and second sizes.
const BIGGER: [(u32, u8); 2] = [(40, 2), (120, 3)];
/// Paint for the roof and for the frame; the first of each is as modelled.
pub(super) const ROOFS: [(&str, [u8; 3]); 4] = [
    ("Teal", [63, 122, 114]),
    ("Terracotta", [176, 90, 62]),
    ("Plum", [112, 72, 104]),
    ("Ochre", [190, 142, 62]),
];
pub(super) const TRIMS: [(&str, [u8; 3]); 4] = [
    ("Cream", [232, 218, 186]),
    ("Timber", [122, 84, 56]),
    ("Sage", [124, 146, 108]),
    ("Slate", [92, 104, 116]),
];
/// Name, price and the start of its materials' names in the models.
pub(super) const ADDONS: [(&str, u32, &str); 3] = [
    ("Flower boxes", 10, "Addon flowers"),
    ("Lanterns", 14, "Addon lamps"),
    ("Weathervane", 18, "Addon vane"),
];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Nursery {
    /// The first tray.
    pub(super) sown: Option<Crop>,
    /// Whether what is sown has had its night.
    pub(super) ready: bool,
    /// The trays a bigger nursery adds.
    #[serde(default)]
    pub(super) extra: [Option<Crop>; 3],
    /// 0 to 2.
    #[serde(default)]
    pub(super) size: u8,
    #[serde(default)]
    pub(super) roof: u8,
    #[serde(default)]
    pub(super) trim: u8,
    /// One bit for each of `ADDONS` bought.
    #[serde(default)]
    pub(super) addons: u8,
}

impl Nursery {
    pub(super) fn next_day(&mut self) {
        self.ready = self.sown_count() > 0;
    }

    pub(super) fn trays(self) -> usize {
        TRAYS[usize::from(self.size).min(2)]
    }

    pub(super) fn sown_count(self) -> usize {
        std::iter::once(self.sown)
            .chain(self.extra)
            .flatten()
            .count()
    }

    pub(super) fn has(self, addon: usize) -> bool {
        self.addons & (1 << addon) != 0
    }

    /// Keeps a loaded nursery within what can be drawn.
    pub(super) fn clamped(mut self) -> Self {
        self.size = self.size.min(2);
        self.roof = self.roof.min(ROOFS.len() as u8 - 1);
        self.trim = self.trim.min(TRIMS.len() as u8 - 1);
        self
    }
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Upgrade,
    Roof,
    Trim,
    Addon(usize),
    /// The next add-on not yet bought, for the keyboard.
    NextAddon,
}

impl Farm {
    /// What pressing F at the nursery would do now.
    pub(super) fn nursery_label(&self) -> &'static str {
        let nursery = self.nursery;
        if nursery.ready {
            "Collect seeds"
        } else if nursery.sown_count() < nursery.trays() {
            "Sow seed"
        } else {
            "Sprouting overnight"
        }
    }

    /// Takes up every ready tray, or sows the seed in hand in an empty one.
    pub(super) fn tend_nursery(&mut self) {
        if self.nursery.ready {
            self.collect_seeds();
            return;
        }
        let trays = self.nursery.trays();
        let Nursery { sown, extra, .. } = &mut self.nursery;
        let free = std::iter::once(sown)
            .chain(extra)
            .take(trays)
            .find(|tray| tray.is_none());
        let pouch = &mut self.market.seeds[self.seed as usize];
        self.message = match free {
            None => "Sprouting. Come back tomorrow.",
            Some(_) if *pouch == 0 => "Buy more seeds at the farm stand.",
            Some(tray) => {
                *pouch -= 1;
                *tray = Some(self.seed);
                "Seed sown. Three will be ready tomorrow."
            }
        };
    }

    fn collect_seeds(&mut self) {
        let Nursery { sown, extra, .. } = &mut self.nursery;
        for tray in std::iter::once(sown).chain(extra) {
            let Some(crop) = *tray else {
                continue;
            };
            let pouch = &mut self.market.seeds[crop as usize];
            // A full pouch leaves the tray as it is rather than losing seeds.
            if let Some(total) = pouch.checked_add(YIELD) {
                *pouch = total;
                *tray = None;
            }
        }
        self.nursery.ready = self.nursery.sown_count() > 0;
        self.message = if self.nursery.ready {
            "Seed pouch full. Plant a seed first."
        } else {
            "Seeds added to your pouch."
        };
    }

    /// The label for building bigger, and whether it can be done now.
    pub(super) fn bigger_offer(&self) -> (String, bool) {
        match BIGGER.get(usize::from(self.nursery.size)) {
            None => ("Full size".into(), false),
            Some(&(_, level)) if self.level() < level => (
                format!("Bigger at farm level {level} · {}", self.level_progress()),
                false,
            ),
            Some(&(price, _)) => (
                format!("Build bigger · {price} coins"),
                self.market.coins >= price,
            ),
        }
    }

    pub(super) fn nursery_action(&mut self, action: Action) {
        match action {
            Action::Upgrade => self.build_bigger(),
            Action::Roof => {
                self.nursery.roof = (self.nursery.roof + 1) % ROOFS.len() as u8;
                self.message = ROOFS[usize::from(self.nursery.roof)].0;
            }
            Action::Trim => {
                self.nursery.trim = (self.nursery.trim + 1) % TRIMS.len() as u8;
                self.message = TRIMS[usize::from(self.nursery.trim)].0;
            }
            Action::Addon(addon) => self.buy_addon(addon),
            Action::NextAddon => match (0..ADDONS.len()).find(|addon| !self.nursery.has(*addon)) {
                Some(addon) => self.buy_addon(addon),
                None => self.message = "Every add-on is in place.",
            },
        }
    }

    fn build_bigger(&mut self) {
        let Some(&(price, level)) = BIGGER.get(usize::from(self.nursery.size)) else {
            self.message = "The nursery is at its full size.";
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
        self.nursery.size += 1;
        self.message = "Nursery built bigger.";
    }

    fn buy_addon(&mut self, addon: usize) {
        let Some(&(_, price, _)) = ADDONS.get(addon) else {
            return;
        };
        if self.nursery.has(addon) {
            return;
        }
        let Some(coins) = self.market.coins.checked_sub(price) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        self.market.coins = coins;
        self.nursery.addons |= 1 << addon;
        self.message = "Added to the nursery.";
    }
}

/// The nursery's model, swapped when it is built bigger.
#[derive(Component)]
pub(crate) struct NurseryModel;

/// A part of the model that follows the player's choices.
#[derive(Component)]
pub(crate) enum NurseryPart {
    Paint {
        trim: bool,
        original: Handle<StandardMaterial>,
        shown: u8,
    },
    Addon(usize),
}

pub(crate) fn build_nursery(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut shown: Local<Option<(u8, Entity)>>,
) {
    let size = farm.nursery.size;
    if shown.is_some_and(|(built, _)| built == size) {
        return;
    }
    if let Some((_, old)) = shown.take() {
        commands.entity(old).despawn();
    }
    let model = crate::visual::scene(
        &mut commands,
        &assets,
        format!("farm/world/nursery-{}.glb#Scene0", size + 1),
        Transform::from_xyz(
            farm.sites.at(Site::Nursery).x,
            0.0,
            farm.sites.at(Site::Nursery).y,
        )
        .with_scale(Vec3::splat([1.78, 1.6, 1.46][usize::from(size)])),
        None,
    );
    commands
        .entity(model)
        .insert((NurseryModel, Movable(Site::Nursery)));
    *shown = Some((size, model));
}

pub(crate) fn identify_nursery(
    mut commands: Commands,
    parts: Query<
        (Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>),
        Added<GltfMaterialName>,
    >,
    parents: Query<&ChildOf>,
    nurseries: Query<(), With<NurseryModel>>,
) {
    for (entity, name, material) in &parts {
        if !parents
            .iter_ancestors(entity)
            .any(|node| nurseries.contains(node))
        {
            continue;
        }
        if let trim @ ("Nursery roof" | "Nursery trim") = name.0.as_str() {
            commands.entity(entity).insert(NurseryPart::Paint {
                trim: trim == "Nursery trim",
                original: material.0.clone(),
                shown: 0,
            });
        } else if let Some(addon) = ADDONS
            .iter()
            .position(|(.., prefix)| name.0.starts_with(prefix))
        {
            commands
                .entity(entity)
                .insert((NurseryPart::Addon(addon), Visibility::Hidden));
        }
    }
}

pub(crate) fn dress_nursery(
    farm: Res<Farm>,
    mut commands: Commands,
    mut parts: Query<(Entity, &mut NurseryPart, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let nursery = farm.nursery;
    for (entity, mut part, mut visibility) in &mut parts {
        match &mut *part {
            NurseryPart::Addon(addon) => {
                visibility.set_if_neq(if nursery.has(*addon) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            NurseryPart::Paint {
                trim,
                original,
                shown,
            } => {
                let (choice, colors) = if *trim {
                    (nursery.trim, TRIMS)
                } else {
                    (nursery.roof, ROOFS)
                };
                if *shown == choice {
                    continue;
                }
                let material = if choice == 0 {
                    original.clone()
                } else {
                    let Some(mut paint) = materials.get(original).cloned() else {
                        continue;
                    };
                    let [r, g, b] = colors[usize::from(choice)].1;
                    paint.base_color = Color::srgb_u8(r, g, b);
                    materials.add(paint)
                };
                // Let grain::paint convert the new finish just as it did the original.
                commands
                    .entity(entity)
                    .remove::<MeshMaterial3d<crate::grain::Painted>>()
                    .insert(MeshMaterial3d(material));
                *shown = choice;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repainting_the_roof_keeps_the_player_cutout() {
        use crate::grain::{self, Painted};
        let mut app = App::new();
        app.init_resource::<Farm>()
            .init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Painted>>()
            .add_systems(
                Update,
                (dress_nursery, grain::paint, grain::see_through).chain(),
            );
        let at = Vec3::new(-3.5, 0.0, 1.0);
        app.world_mut()
            .spawn((crate::world::YardCamera, GlobalTransform::default()));
        app.world_mut().spawn((
            crate::character::Player::default(),
            GlobalTransform::from_translation(at),
        ));
        let original = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let roof = app
            .world_mut()
            .spawn((
                Visibility::Inherited,
                GlobalTransform::default(),
                MeshMaterial3d(original.clone()),
                NurseryPart::Paint {
                    trim: false,
                    original,
                    shown: 0,
                },
            ))
            .id();
        for choice in [0, 1, 0] {
            app.world_mut().resource_mut::<Farm>().nursery.roof = choice;
            app.update();
            let handle = app.world().get::<MeshMaterial3d<Painted>>(roof).unwrap();
            let paint = app
                .world()
                .resource::<Assets<Painted>>()
                .get(&handle.0)
                .unwrap();
            assert_eq!(paint.extension.wet.yzw(), at);
            assert_eq!(paint.base.base_color == Color::WHITE, choice == 0);
        }
    }

    #[test]
    fn one_seed_sown_is_three_the_next_day() {
        let mut farm = Farm::default();
        let i = farm.seed as usize;
        let start = farm.market.seeds[i];
        farm.tend_nursery();
        // The one tray is taken.
        farm.tend_nursery();
        assert_eq!(farm.market.seeds[i], start - 1);
        farm.sleep();
        farm.tend_nursery();
        assert_eq!(farm.market.seeds[i], start + 2);
        assert_eq!(farm.nursery, Nursery::default());
    }

    #[test]
    fn an_empty_pouch_sows_nothing() {
        let mut farm = Farm::default();
        farm.market.seeds[farm.seed as usize] = 0;
        farm.tend_nursery();
        assert_eq!(farm.nursery.sown, None);
    }

    #[test]
    fn building_bigger_needs_the_level_and_coins_and_adds_trays() {
        let mut farm = Farm::default();
        farm.market.coins = 200;
        farm.nursery_action(Action::Upgrade);
        assert_eq!((farm.nursery.size, farm.market.coins), (0, 200));
        farm.earn(60);
        farm.nursery_action(Action::Upgrade);
        farm.nursery_action(Action::Upgrade);
        farm.nursery_action(Action::Upgrade);
        assert_eq!((farm.nursery.size, farm.market.coins), (2, 40));
        let i = farm.seed as usize;
        farm.market.seeds[i] = 5;
        for _ in 0..5 {
            farm.tend_nursery();
        }
        assert_eq!((farm.nursery.sown_count(), farm.market.seeds[i]), (4, 1));
        farm.sleep();
        farm.tend_nursery();
        assert_eq!((farm.nursery.sown_count(), farm.market.seeds[i]), (0, 13));
    }

    #[test]
    fn an_add_on_is_bought_once_and_paint_cycles() {
        let mut farm = Farm::default();
        farm.market.coins = 30;
        farm.nursery_action(Action::Addon(0));
        farm.nursery_action(Action::Addon(0));
        assert_eq!((farm.nursery.has(0), farm.market.coins), (true, 20));
        for _ in 0..ROOFS.len() {
            farm.nursery_action(Action::Roof);
        }
        assert_eq!(farm.nursery.roof, 0);
    }
}
