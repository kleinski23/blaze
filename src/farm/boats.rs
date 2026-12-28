//! Per-hull finishes. Only the applied fleet is serialized.
use super::{
    Farm,
    marina::{self, Tied},
    moored,
    scenery::Boat,
    shop::Action,
};
use crate::visual;
use bevy::{gltf::GltfMaterialName, prelude::*};
use serde::{Deserialize, Serialize};

const COLORS: [(&str, [u8; 3]); 8] = [
    ("Original", [0, 0, 0]),
    ("Lagoon", [35, 135, 143]),
    ("Paprika", [184, 66, 38]),
    ("Buttercream", [248, 223, 168]),
    ("Pine", [48, 101, 72]),
    ("Indigo", [48, 61, 105]),
    ("Marigold", [230, 157, 55]),
    ("Rose", [197, 95, 110]),
];
const NAMES: [&str; 5] = ["Hull", "Trim", "Sailcloth", "Bow", "Garland"];
const BOW: [&str; 3] = ["None", "Brass lantern", "Hibiscus"];
const GARLAND: [&str; 3] = ["None", "String lights", "Signal flags"];
type Style = [u8; 5];

fn count(slot: usize) -> usize {
    match slot {
        3 => BOW.len(),
        4 => GARLAND.len(),
        _ => COLORS.len(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Fleet {
    pub(super) selected: usize,
    styles: [Style; 9],
}

impl Default for Fleet {
    fn default() -> Self {
        Self {
            selected: 1,
            styles: default(),
        }
    }
}

impl Fleet {
    pub(super) fn valid(&self) -> bool {
        self.selected < self.styles.len()
            && self.styles.iter().all(|style| {
                style
                    .iter()
                    .enumerate()
                    .all(|(slot, &item)| usize::from(item) < count(slot))
            })
    }

    pub(super) fn next(&mut self) {
        self.selected = (self.selected + 1) % self.styles.len();
    }
}

#[derive(Clone, Copy)]
pub(super) struct Preview {
    slot: usize,
    style: Style,
}

impl Preview {
    pub(super) fn category(self) -> &'static str {
        NAMES[self.slot]
    }

    pub(super) fn label(self) -> &'static str {
        let i = usize::from(self.style[self.slot]);
        match self.slot {
            3 => BOW[i],
            4 => GARLAND[i],
            _ => COLORS[i].0,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn original(self) -> bool {
        self.style[self.slot] == 0
    }
}

impl Farm {
    pub(crate) fn under_sail(&self) -> bool {
        self.sailing && !self.is_diving()
    }

    pub(crate) fn boat_camera(&self) -> Option<Vec3> {
        self.boat_preview.map(|_| moored())
    }

    fn boat_style(&self) -> Style {
        self.boat_preview
            .map_or(self.fleet.styles[self.fleet.selected], |p| p.style)
    }

    pub(super) fn edit_boat(&mut self, action: Action) {
        self.message = "";
        let Some(mut p) = self.boat_preview else {
            self.boat_preview = Some(Preview {
                slot: 0,
                style: self.boat_style(),
            });
            return;
        };
        match action {
            Action::Toggle => self.boat_preview = None,
            Action::Install => {
                self.fleet.styles[self.fleet.selected] = p.style;
                self.boat_preview = None;
            }
            Action::Category(delta) => {
                p.slot = (p.slot as i8 + delta).rem_euclid(NAMES.len() as i8) as usize;
                self.boat_preview = Some(p);
            }
            Action::Item(delta) => {
                let item = &mut p.style[p.slot];
                *item = (*item as i8 + delta).rem_euclid(count(p.slot) as i8) as u8;
                self.boat_preview = Some(p);
            }
            Action::Store => {
                p.style[p.slot] = 0;
                self.boat_preview = Some(p);
            }
            // Reef finds only buy shop decorations.
            Action::Trade => (),
        }
    }
}

#[derive(Component)]
pub(crate) struct Finish {
    slot: usize,
    /// The slip this boat lies in, unless it is the farmer's own.
    slip: Option<usize>,
    original: Handle<StandardMaterial>,
    shown: u8,
}

pub(crate) fn identify_finishes(
    mut commands: Commands,
    parts: Query<
        (Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>),
        Added<GltfMaterialName>,
    >,
    parents: Query<&ChildOf>,
    hulls: Query<(), With<super::scenery::Hull>>,
    tied: Query<&Tied>,
) {
    for (entity, name, material) in &parts {
        let slot = match name.0.as_str() {
            "Hull" => 0,
            "Boat trim" => 1,
            "Boat sail" => 2,
            _ => continue,
        };
        let slip = parents
            .iter_ancestors(entity)
            .find_map(|e| tied.get(e).ok())
            .map(Tied::slip);
        if slip.is_some() || parents.iter_ancestors(entity).any(|e| hulls.contains(e)) {
            commands.entity(entity).insert(Finish {
                slot,
                slip,
                original: material.0.clone(),
                shown: 0,
            });
        }
    }
}

pub(crate) fn paint_boat(
    farm: Res<Farm>,
    mut parts: Query<(&mut Finish, &mut MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let style = farm.boat_style();
    for (mut finish, mut material) in &mut parts {
        // A borrowed boat keeps its colours out at sea.
        let slip = finish.slip.or(farm.slip.map(|(slip, _)| slip));
        let choice = slip.map_or(style[finish.slot], |slip| marina::paint(slip)[finish.slot]);
        if finish.shown == choice {
            continue;
        }
        material.0 = if choice == 0 {
            finish.original.clone()
        } else {
            let Some(mut paint) = materials.get(&finish.original).cloned() else {
                continue;
            };
            let [r, g, b] = COLORS[usize::from(choice)].1;
            paint.base_color = Color::srgb_u8(r, g, b);
            materials.add(paint)
        };
        finish.shown = choice;
    }
}

pub(crate) fn decorate_boat(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    boats: Query<Entity, With<Boat>>,
    mut displayed: Local<[Option<(u8, Entity)>; 2]>,
) {
    let Ok(boat) = boats.single() else {
        return;
    };
    let style = farm.boat_style();
    for (i, names) in [["lantern", "flowers"], ["lights", "flags"]]
        .iter()
        .enumerate()
    {
        let choice = style[3 + i];
        if displayed[i].map_or(0, |(item, _)| item) == choice {
            continue;
        }
        if let Some((_, entity)) = displayed[i].take() {
            commands.entity(entity).despawn();
        }
        if choice > 0 {
            let name = names[usize::from(choice - 1)];
            let entity = visual::scene(
                &mut commands,
                &assets,
                format!("farm/upgrades/bow-{name}.glb#Scene0"),
                Transform::IDENTITY,
                Some(boat),
            );
            displayed[i] = Some((choice, entity));
        }
    }
}
