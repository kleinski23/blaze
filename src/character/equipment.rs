use bevy::prelude::*;

use crate::visual::{Piece, Shape::*, Visuals};

pub(super) fn socket(
    commands: &mut Commands,
    parent: Entity,
    name: &'static str,
    offset: Vec3,
) -> Entity {
    commands
        .spawn((
            Name::new(name),
            Transform::from_translation(offset),
            Visibility::Inherited,
            ChildOf(parent),
        ))
        .id()
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum Slot {
    Headgear,
    Armor,
    Shield,
    Weapon,
    Eyewear,
    Mouthpiece,
    Wings,
}

impl Slot {
    pub(super) const COUNT: usize = Self::Wings as usize + 1;

    fn starts_equipped(self) -> bool {
        matches!(
            self,
            Self::Headgear | Self::Armor | Self::Shield | Self::Weapon
        )
    }
}

struct Item {
    name: &'static str,
    slot: Slot,
    visual: ItemVisual,
}

enum ItemVisual {
    Model(&'static str),
    Parts(&'static [Piece]),
}

const EDGE: Color = Color::srgb(0.78, 0.85, 0.83);
const DARK_STEEL: Color = Color::srgb(0.22, 0.31, 0.38);
const BRASS: Color = Color::srgb(0.82, 0.60, 0.28);
const OXBLOOD: Color = Color::srgb(0.52, 0.19, 0.16);
const GRIP: Color = Color::srgb(0.27, 0.16, 0.11);
const LINEN: Color = Color::srgb(0.92, 0.86, 0.69);

const ITEMS: &[Item] = &[
    Item {
        name: "Iron helm",
        slot: Slot::Headgear,
        visual: ItemVisual::Model("helmet"),
    },
    Item {
        name: "Iron cuirass",
        slot: Slot::Armor,
        visual: ItemVisual::Model("cuirass"),
    },
    Item {
        name: "Guild shield",
        slot: Slot::Shield,
        visual: ItemVisual::Model("shield"),
    },
    Item {
        name: "Iron sword",
        slot: Slot::Weapon,
        visual: ItemVisual::Model("sword"),
    },
    Item {
        name: "Wood axe",
        slot: Slot::Weapon,
        visual: ItemVisual::Parts(&[
            Piece::new(Cylinder, (0.0, 0.22, 0.0), (0.080, 0.72, 0.081), GRIP),
            Piece::new(Bevel, (-0.09, 0.53, 0.0), (0.29, 0.15, 0.10), DARK_STEEL),
            Piece::new(Shield, (-0.235, 0.49, 0.0), (0.24, 0.28, 0.072), EDGE).rolled(-0.93),
            Piece::new(Round, (-0.08, 0.53, 0.055), (0.069, 0.073, 0.03), BRASS),
        ]),
    },
    Item {
        name: "Brass spectacles",
        slot: Slot::Eyewear,
        visual: ItemVisual::Parts(&[
            Piece::new(Bevel, (0.0, 0.011, 0.012), (0.065, 0.014, 0.025), BRASS),
            Piece::new(Ring, (-0.072, 0.0, 0.005), (0.111, 0.090, 0.15), BRASS),
            Piece::new(Ring, (0.072, 0.0, 0.005), (0.111, 0.090, 0.15), BRASS),
        ]),
    },
    Item {
        name: "Red face wrap",
        slot: Slot::Mouthpiece,
        visual: ItemVisual::Parts(&[
            Piece::new(Bevel, (0.0, 0.0, -0.032), (0.30, 0.126, 0.18), OXBLOOD),
            Piece::new(Shield, (0.0, -0.026, 0.063), (0.22, 0.094, 0.025), OXBLOOD),
            Piece::new(Round, (0.0, -0.028, 0.079), (0.043, 0.042, 0.021), BRASS),
        ]),
    },
    Item {
        name: "Ivory pinions",
        slot: Slot::Wings,
        visual: ItemVisual::Parts(&[
            Piece::new(Bevel, (0.0, 0.0, 0.0), (0.23, 0.24, 0.12), GRIP),
            Piece::new(Round, (-0.25, 0.14, -0.03), (0.46, 0.22, 0.17), BRASS).rolled(-0.41),
            Piece::new(Round, (0.25, 0.14, -0.03), (0.46, 0.22, 0.17), BRASS).rolled(0.41),
            Piece::new(Round, (-0.52, 0.37, -0.10), (0.75, 0.17, 0.10), LINEN).rolled(-0.62),
            Piece::new(Round, (0.52, 0.37, -0.10), (0.75, 0.17, 0.10), LINEN).rolled(0.62),
            Piece::new(Round, (-0.55, 0.25, -0.095), (0.65, 0.16, 0.11), EDGE).rolled(-0.40),
            Piece::new(Round, (0.55, 0.25, -0.095), (0.65, 0.16, 0.11), EDGE).rolled(0.40),
            Piece::new(Round, (-0.52, 0.13, -0.08), (0.56, 0.15, 0.11), LINEN).rolled(-0.22),
            Piece::new(Round, (0.52, 0.13, -0.08), (0.56, 0.15, 0.11), LINEN).rolled(0.22),
            Piece::new(Round, (-0.44, 0.005, -0.065), (0.49, 0.16, 0.11), EDGE).rolled(0.02),
            Piece::new(Round, (0.44, 0.005, -0.065), (0.49, 0.16, 0.11), EDGE).rolled(-0.02),
        ]),
    },
];

#[derive(Default)]
struct SlotItems {
    items: Vec<Entity>,
    active: Option<usize>,
}

impl SlotItems {
    #[cfg(test)]
    fn cycle(&mut self, visibility: &mut Query<&mut Visibility>) {
        if let Some(current) = self.active
            && let Ok(mut item) = visibility.get_mut(self.items[current])
        {
            *item = Visibility::Hidden;
        }
        let next = self.active.map_or(0, |current| current + 1);
        self.active = self.items.get(next).map(|item| {
            if let Ok(mut visibility) = visibility.get_mut(*item) {
                *visibility = Visibility::Inherited;
            }
            next
        });
    }
}

#[derive(Component, Default)]
pub(crate) struct Equipment([SlotItems; Slot::COUNT]);

impl Equipment {
    pub(super) fn spawn(
        commands: &mut Commands,
        visuals: &mut Visuals,
        assets: Option<&AssetServer>,
        sockets: [(Slot, Entity); Slot::COUNT],
    ) -> Self {
        let mut equipment = Self::default();
        for (kind, parent) in sockets {
            let slot = &mut equipment.0[kind as usize];
            for item in ITEMS.iter().filter(|item| item.slot == kind) {
                let entity = socket(commands, parent, item.name, Vec3::ZERO);
                if slot.items.is_empty() && kind.starts_equipped() {
                    slot.active = Some(0);
                } else {
                    commands.entity(entity).insert(Visibility::Hidden);
                }
                slot.items.push(entity);
                match item.visual {
                    ItemVisual::Model(name) => super::model(commands, assets, entity, name),
                    ItemVisual::Parts(parts) => {
                        for &piece in parts {
                            visuals.spawn(commands, Some(entity), piece);
                        }
                    }
                }
            }
        }
        equipment
    }
}

#[cfg(test)]
pub(crate) fn equip(
    keys: Res<ButtonInput<KeyCode>>,
    mut equipment: Query<&mut Equipment>,
    mut visibility: Query<&mut Visibility>,
) {
    for (key, slot) in [
        (KeyCode::Digit1, Slot::Headgear),
        (KeyCode::Digit2, Slot::Armor),
        (KeyCode::Digit3, Slot::Shield),
        (KeyCode::Digit4, Slot::Weapon),
        (KeyCode::Digit5, Slot::Eyewear),
        (KeyCode::Digit6, Slot::Mouthpiece),
        (KeyCode::Digit7, Slot::Wings),
    ] {
        if keys.just_pressed(key) {
            for mut equipment in &mut equipment {
                equipment.0[slot as usize].cycle(&mut visibility);
            }
        }
    }
}
