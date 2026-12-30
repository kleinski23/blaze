use super::Farm;
use crate::{character::Player, visual};
use bevy::{gltf::GltfMaterialName, prelude::*};
use serde::{Deserialize, Serialize};

// Save indices are stable. Append new choices to the end of each list.
const FRAMES: [(&str, &str); 3] = [
    ("Roadster", "bike"),
    ("Beach cruiser", "cruiser"),
    ("Mamachari", "mamachari"),
];
const PAINTS: [(&str, u32); 5] = [
    ("Cherry", 0xc54639),
    ("Seafoam", 0x58afa0),
    ("Midnight", 0x30445d),
    ("Buttercream", 0xffdf99),
    ("Rose", 0xd57e85),
];
const BASKETS: [(&str, Option<&str>); 3] = [
    ("None", None),
    ("Wicker", Some("wicker")),
    ("Wire", Some("wire")),
];
const GEARS: [(&str, f32, u32); 3] = [
    ("Single speed", 4.6, 0),
    ("3-speed", 5.4, 10),
    ("7-speed", 6.2, 25),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Bikes {
    frame: usize,
    paint: [usize; FRAMES.len()],
    basket: [usize; FRAMES.len()],
    gear: usize,
}

impl Default for Bikes {
    fn default() -> Self {
        Self {
            frame: 0,
            paint: [0, 1, 2],
            basket: [0, 1, 2],
            gear: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Frame,
    Paint,
    Basket,
    Upgrade,
}

impl Bikes {
    pub(super) fn valid(&self) -> bool {
        self.frame < FRAMES.len()
            && self.gear < GEARS.len()
            && self.paint.iter().all(|&i| i < PAINTS.len())
            && self.basket.iter().all(|&i| i < BASKETS.len())
    }

    fn parts(self) -> [Option<&'static str>; 2] {
        [
            Some(FRAMES[self.frame].1),
            BASKETS[self.basket[self.frame]].1,
        ]
    }

    /// What each part of the bike is now, what it changes, and whether it can be changed.
    pub(super) fn parts_on(self, coins: u32) -> [(&'static str, String, Change, bool); 4] {
        let next = GEARS.get(self.gear + 1);
        let upgrade = next.map_or_else(
            || "7-speed fitted".to_owned(),
            |(name, _, cost)| format!("Fit {name} · {cost} coins"),
        );
        let paint = PAINTS[self.paint[self.frame]].0;
        let basket = BASKETS[self.basket[self.frame]].0;
        let fits = next.is_some_and(|&(_, _, price)| coins >= price);
        [
            (
                "bike-frame",
                FRAMES[self.frame].0.into(),
                Change::Frame,
                true,
            ),
            ("bike-paint", paint.into(), Change::Paint, true),
            ("bike-basket", basket.into(), Change::Basket, true),
            ("bike-upgrade", upgrade, Change::Upgrade, fits),
        ]
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn display(self, doc: &web_sys::Document, coins: u32) {
        for (id, value, _, open) in self.parts_on(coins) {
            if let Some(element) = doc.get_element_by_id(id) {
                element.set_text_content(Some(&value));
                if id == "bike-upgrade" {
                    super::scenery::set_disabled(&element, !open);
                }
            }
        }
    }
}

impl Farm {
    pub(crate) fn bike_speed(&self) -> f32 {
        GEARS[self.bikes.gear].1
    }

    pub(super) fn customize(&mut self, change: Change) {
        let bikes = &mut self.bikes;
        let i = bikes.frame;
        self.message = match change {
            Change::Frame => {
                bikes.frame = (i + 1) % FRAMES.len();
                FRAMES[bikes.frame].0
            }
            Change::Paint => {
                bikes.paint[i] = (bikes.paint[i] + 1) % PAINTS.len();
                PAINTS[bikes.paint[i]].0
            }
            Change::Basket => {
                bikes.basket[i] = (bikes.basket[i] + 1) % BASKETS.len();
                BASKETS[bikes.basket[i]].0
            }
            Change::Upgrade => {
                let Some(&(name, _, price)) = GEARS.get(bikes.gear + 1) else {
                    return;
                };
                if self.market.coins < price {
                    self.message = "Earn more coins to upgrade the gears.";
                    return;
                }
                self.market.coins -= price;
                bikes.gear += 1;
                name
            }
        };
    }
}

#[derive(Component)]
pub(crate) struct BikePart(&'static str);

#[derive(Component)]
pub(crate) struct Enamel;

pub(crate) fn identify_enamel(
    mut commands: Commands,
    materials: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>,
) {
    for (entity, name) in &materials {
        if name.0 == "Bike enamel" {
            commands.entity(entity).insert(Enamel);
        }
    }
}

pub(crate) fn show_bike(
    mut commands: Commands,
    farm: Res<Farm>,
    assets: Res<AssetServer>,
    players: Query<(Entity, &Player)>,
    mut parts: Query<(&BikePart, &mut Visibility)>,
) {
    let Ok((player, state)) = players.single() else {
        return;
    };
    let bikes = farm.bikes;
    let mut wanted = if state.bike.is_some() {
        bikes.parts()
    } else {
        [None; 2]
    };
    for (part, mut visible) in &mut parts {
        if let Some(slot) = wanted.iter_mut().find(|entry| **entry == Some(part.0)) {
            *slot = None;
            visible.set_if_neq(Visibility::Inherited);
        } else {
            visible.set_if_neq(Visibility::Hidden);
        }
    }
    for name in wanted.into_iter().flatten() {
        let root = visual::scene(
            &mut commands,
            &assets,
            format!("farm/{name}.glb#Scene0"),
            Transform::IDENTITY,
            Some(player),
        );
        commands.entity(root).insert(BikePart(name));
    }
}

pub(crate) fn paint_bike(
    farm: Res<Farm>,
    enamel: Query<(&MeshMaterial3d<StandardMaterial>, Ref<Enamel>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_color: Local<Option<u32>>,
) {
    let bikes = farm.bikes;
    // Only the player's bicycle frames use this material. Keep trim and baskets unchanged.
    let color = PAINTS[bikes.paint[bikes.frame]].1;
    for (handle, marker) in &enamel {
        if (marker.is_added() || *last_color != Some(color))
            && let Some(mut material) = materials.get_mut(handle)
        {
            let [_, r, g, b] = color.to_be_bytes();
            material.base_color = Color::srgb_u8(r, g, b);
        }
    }
    *last_color = Some(color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishes_stay_with_each_frame_and_gears_are_shared() {
        let mut farm = Farm::default();
        farm.market.coins = 9;
        farm.customize(Change::Upgrade);
        assert_eq!((farm.market.coins, farm.bike_speed()), (9, 4.6));
        farm.market.coins = 40;
        farm.customize(Change::Paint);
        farm.customize(Change::Basket);
        farm.customize(Change::Upgrade);
        farm.customize(Change::Frame);
        assert_eq!(farm.bikes.parts(), [Some("cruiser"), Some("wicker")]);
        assert_eq!((farm.market.coins, farm.bike_speed()), (30, 5.4));
        farm.customize(Change::Upgrade);
        farm.customize(Change::Upgrade);
        farm.customize(Change::Frame);
        assert_eq!(farm.bikes.parts(), [Some("mamachari"), Some("wire")]);
        farm.customize(Change::Frame);
        assert_eq!(farm.bikes.parts(), [Some("bike"), Some("wicker")]);
        assert_eq!(farm.bikes.paint[0], 1);
        assert_eq!((farm.market.coins, farm.bike_speed()), (5, 6.2));
    }
}
