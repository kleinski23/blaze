//! Campfire cooking. Turn or stir once, then serve. Missed steps finish automatically.

use bevy::{gltf::GltfAssetLabel, light::NotShadowCaster, prelude::*};

use super::{Farm, dining::Dish, species::SPECIES};
use crate::{
    character::Player,
    world::{GRILL_AT, POT_AT, campfire_at},
};

/// How near the fire pit the farmer has to stand to cook.
const REACH: f32 = 2.6;
/// Where the cook stands, behind the pit so the grill and pot stay in view.
pub(super) const COOK_AT: Vec2 = Vec2::new(0.65, -1.2);
const WARM_UP: f32 = 1.5;
const STEP_TIMEOUT: f32 = WARM_UP + 5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub(crate) enum Method {
    Grill,
    Soup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Pick(usize),
    Start(Method),
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Tend,
    Close,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Cook {
    pub(super) method: Method,
    pub(super) species: usize,
    pub(super) done: f32,
    stage: u8,
    elapsed: f32,
    held: bool,
    quality: u8,
}

/// The dish just finished, for its card.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Copy, Debug)]
pub(super) struct Meal {
    pub(super) method: Method,
    pub(super) species: usize,
    /// 0 poor, 1 tasty, 2 perfect.
    pub(super) quality: u8,
    pub(super) coins: u32,
    pub(super) at: f32,
}

impl Cook {
    fn new(method: Method, species: usize) -> Self {
        Self {
            method,
            species,
            done: 0.0,
            stage: 0,
            elapsed: 0.0,
            held: false,
            quality: 0,
        }
    }

    fn ready(&self) -> bool {
        self.elapsed >= WARM_UP
    }

    pub(super) fn prompt(&self) -> &'static str {
        match (self.stage, self.method, self.ready()) {
            (_, Method::Grill, false) => "Grilling",
            (_, Method::Soup, false) => "Simmering",
            (0, Method::Grill, true) => "Flip",
            (0, Method::Soup, true) => "Stir",
            _ => "Serve",
        }
    }

    fn step(&mut self, dt: f32, pressed: bool) {
        self.elapsed += dt;
        let tended = self.ready() && pressed && !self.held;
        self.held = pressed;
        if tended || self.elapsed >= STEP_TIMEOUT {
            self.quality += u8::from(tended);
            self.stage += 1;
            self.elapsed = 0.;
        }
        // Start the fish turn exactly when the first step ends.
        self.done = (f32::from(self.stage) + (self.elapsed / WARM_UP).min(1.)) * 0.5;
    }
}

/// What a dish sells for, from what the raw fish would have fetched.
fn worth(method: Method, quality: u8, raw: u32) -> u32 {
    // In tenths. Soup costs a can of water, so it pays a little more.
    let tenths = match method {
        Method::Grill => [6, 15, 20],
        Method::Soup => [8, 18, 24],
    }[usize::from(quality.min(2))];
    ((u64::from(raw) * tenths + 5) / 10).clamp(1, u64::from(u32::MAX)) as u32
}

impl Farm {
    pub(super) fn near_fire(position: Vec2) -> bool {
        position.distance(campfire_at()) < REACH
    }

    /// Fish of a species in the basket, those landed before fish had weights included.
    pub(super) fn fish_held(&self, species: usize) -> u32 {
        let unweighed = [self.fish, self.waters.mackerel, self.waters.snapper];
        self.waters.basket[species].saturating_add(unweighed.get(species).copied().unwrap_or(0))
    }

    /// Takes one fish from the basket and says what it would have sold for.
    fn take_fish(&mut self, species: usize) -> Option<u32> {
        let price = |species: usize| u64::from(SPECIES[species].price);
        if self.waters.basket[species] > 0 {
            // The basket only keeps its total, so this fish takes its share by kind.
            let shares: u64 = (0..SPECIES.len())
                .map(|kind| price(kind) * u64::from(self.waters.basket[kind]))
                .sum();
            let raw = (u64::from(self.waters.basket_value) * price(species) / shares.max(1)) as u32;
            self.waters.basket[species] -= 1;
            self.waters.basket_value -= raw;
            return Some(raw);
        }
        let unweighed = match species {
            0 => &mut self.fish,
            1 => &mut self.waters.mackerel,
            2 => &mut self.waters.snapper,
            _ => return None,
        };
        *unweighed = unweighed.checked_sub(1)?;
        Some(SPECIES[species].price)
    }

    pub(super) fn open_kitchen(&mut self) {
        let Some(first) = (0..SPECIES.len()).find(|&kind| self.fish_held(kind) > 0) else {
            self.message = "Catch a fish first, then cook it here.";
            return;
        };
        if self.fish_held(self.pantry) == 0 {
            self.pantry = first;
        }
        self.kitchen = true;
        self.meal = None;
        self.message = "";
    }

    pub(super) fn close_kitchen(&mut self) {
        self.kitchen = false;
        self.fanning = false;
        self.message = "";
        self.cooking = None;
    }

    /// The next fish in the basket, one way or the other round.
    pub(super) fn step_fish(&mut self, way: isize) {
        let count = SPECIES.len() as isize;
        if let Some(next) = (1..=count)
            .map(|step| (self.pantry as isize + way * step).rem_euclid(count) as usize)
            .find(|&kind| self.fish_held(kind) > 0)
        {
            self.pantry = next;
        }
    }

    pub(super) fn kitchen_order(&mut self, order: Order) {
        if self.cooking.is_some() {
            if order == Order::Close {
                self.close_kitchen();
                self.message = "Took it off the fire.";
            }
            return;
        }
        match order {
            Order::Pick(species) if species < SPECIES.len() && self.fish_held(species) > 0 => {
                self.pantry = species;
                self.message = "";
            }
            Order::Pick(_) | Order::Tend => (),
            Order::Start(method) => {
                if self.fish_held(self.pantry) == 0 {
                    self.message = "Catch a fish first, then cook it here.";
                } else if method == Method::Soup && self.can == 0 {
                    self.message = "Soup needs water. Fill your can first.";
                } else {
                    self.cooking = Some(Cook::new(method, self.pantry));
                    self.message = "";
                }
            }
            Order::Close => self.close_kitchen(),
        }
    }

    /// Cooks on. The fish and water are only used once the dish comes off the fire, so
    /// nothing is lost by walking away or closing the game.
    pub(super) fn update_cooking(&mut self, dt: f32, pressed: bool, now: f32) -> Option<u8> {
        let mut cook = self.cooking?;
        cook.step(dt.min(0.1), pressed);
        self.fanning = cook.stage == 1 && cook.elapsed < 0.45 && cook.quality == 1;
        if cook.stage < 2 {
            #[cfg(not(target_arch = "wasm32"))]
            {
                self.message = match cook.prompt() {
                    "Flip" => "Space to flip",
                    "Stir" => "Space to stir",
                    "Serve" => "Space to serve",
                    status => status,
                };
            }
            self.cooking = Some(cook);
            return None;
        }
        self.close_kitchen();
        if cook.method == Method::Soup {
            self.can = self.can.checked_sub(1)?;
        }
        let raw = self.take_fish(cook.species)?;
        let quality = cook.quality;
        let coins = worth(cook.method, quality, raw);
        self.waters.meals = self.waters.meals.saturating_add(1);
        self.waters.meals_value = self.waters.meals_value.saturating_add(coins);
        // Into the backpack, to eat whenever.
        self.dishes.push(Dish {
            method: cook.method,
            species: cook.species,
            coins,
        });
        self.meal = Some(Meal {
            method: cook.method,
            species: cook.species,
            quality,
            coins,
            at: now,
        });
        Some(quality)
    }

    /// Where the cook stands for what is on the fire: before the grill or the pot.
    pub(crate) fn cook_spot(&self) -> Option<Vec2> {
        let cook = self.cooking?;
        Some(
            campfire_at()
                + match cook.method {
                    Method::Grill => COOK_AT,
                    Method::Soup => Vec2::new(POT_AT.x, COOK_AT.y),
                },
        )
    }

    /// For the fire's shader: 0 idle, 1 grilling, 2 making soup.
    pub(crate) fn on_the_fire(&self) -> f32 {
        match self.cooking.map(|cook| cook.method) {
            None => 0.0,
            Some(Method::Grill) => 1.0,
            Some(Method::Soup) => 2.0,
        }
    }
}

/// The fish model on the grill: its entity, its skin and a mesh for each species.
type Plate = (Entity, Handle<StandardMaterial>, Vec<Handle<Mesh>>);

/// The fish lying on the grill, browning as it cooks and turned half way.
pub(crate) fn serve(
    mut commands: Commands,
    farm: Res<Farm>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut plate: Local<Option<Plate>>,
    mut shown: Query<(&mut Transform, &mut Visibility, &mut Mesh3d), Without<Player>>,
) {
    let (entity, material, meshes) = plate.get_or_insert_with(|| {
        let meshes: Vec<Handle<Mesh>> = SPECIES
            .iter()
            .map(|species| {
                server.load(
                    GltfAssetLabel::Primitive {
                        mesh: 0,
                        primitive: 0,
                    }
                    .from_asset(format!("farm/catch/{}.glb", species.model)),
                )
            })
            .collect();
        let material = materials.add(StandardMaterial {
            perceptual_roughness: 0.6,
            ..default()
        });
        let entity = commands
            .spawn((
                Mesh3d(meshes[0].clone()),
                MeshMaterial3d(material.clone()),
                Visibility::Hidden,
                NotShadowCaster,
                crate::farm::Unpainted,
            ))
            .id();
        (entity, material, meshes)
    });
    let Ok((mut transform, mut visibility, mut mesh)) = shown.get_mut(*entity) else {
        return;
    };
    // Waiting on the grill while the choice is made, then cooking there.
    let waiting = farm.kitchen.then(|| Cook::new(Method::Grill, farm.pantry));
    let Some(cook) = farm
        .cooking
        .or(waiting)
        .filter(|cook| cook.method == Method::Grill)
    else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let at = campfire_at() + GRILL_AT;
    // On its side, then over onto the other.
    let turned = ((cook.done - 0.5) * 8.0).clamp(0.0, 1.0);
    let lift = (turned * std::f32::consts::PI).sin() * 0.3;
    *transform = Transform::from_xyz(at.x, 0.53 + lift, at.y)
        .with_rotation(Quat::from_rotation_z(
            std::f32::consts::FRAC_PI_2 * (1.0 + 2.0 * turned),
        ))
        .with_scale(Vec3::splat(1.35));
    mesh.set_if_neq(Mesh3d(meshes[cook.species].clone()));
    visibility.set_if_neq(Visibility::Inherited);
    // Quantize browning to avoid a material upload every frame.
    let brown = (cook.done * 10.0).floor() / 10.0;
    let shade = Vec3::ONE.lerp(Vec3::new(0.80, 0.52, 0.26), brown);
    let color = Color::srgb(shade.x, shade.y, shade.z);
    if materials
        .get(&*material)
        .is_some_and(|skin| skin.base_color != color)
        && let Some(mut skin) = materials.get_mut(&*material)
    {
        skin.base_color = color;
    }
}

/// Feeds the page the fish to pick from, the fire's panel and the dish card.
#[cfg(target_arch = "wasm32")]
pub(crate) fn kitchen_hud(
    farm: Res<Farm>,
    time: Res<Time>,
    farmer: Query<&Transform, With<Player>>,
) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let find = |id: &str| document.get_element_by_id(id);
    // Written only on a change, so the page is not stirred every frame.
    let set = |element: &web_sys::Element, name: &str, value: &str| {
        if element.get_attribute(name).as_deref() != Some(value) {
            let _ = element.set_attribute(name, value);
        }
    };
    let show = |element: &web_sys::Element, on: bool| {
        if on == element.has_attribute("hidden") {
            let _ = if on {
                element.remove_attribute("hidden")
            } else {
                element.set_attribute("hidden", "")
            };
        }
    };
    let now = time.elapsed_secs();
    let near = farmer.single().is_ok_and(|at| {
        Farm::near_fire(super::horizontal(at.translation)) && !farm.sailing && !farm.is_indoors()
    });
    if let Some(open) = find("kitchen-open") {
        show(&open, near && !farm.kitchen && farm.eating.is_none());
    }
    if let Some(menu) = find("farm-kitchen") {
        show(&menu, farm.kitchen && farm.cooking.is_none());
        let fish: Vec<String> = (0..SPECIES.len())
            .filter(|&kind| farm.fish_held(kind) > 0)
            .map(|kind| format!("{kind}:{}:{}", farm.fish_held(kind), SPECIES[kind].name))
            .collect();
        set(&menu, "data-fish", &fish.join("|"));
        set(&menu, "data-picked", &farm.pantry.to_string());
        set(
            &menu,
            "data-water",
            if farm.can > 0 { "true" } else { "false" },
        );
    }
    if let Some(panel) = find("cook-game") {
        show(&panel, farm.cooking.is_some());
        if let Some(cook) = farm.cooking {
            let word = cook.prompt();
            set(
                &panel,
                "data-ready",
                if cook.ready() { "true" } else { "false" },
            );
            set(
                &panel,
                "data-step",
                if cook.stage == 0 { "first" } else { "last" },
            );
            if let Some(action) = find("cook-tend") {
                set(
                    &action,
                    "aria-disabled",
                    if cook.ready() { "false" } else { "true" },
                );
            }
            set(
                &panel,
                "data-method",
                match cook.method {
                    Method::Grill => "grill",
                    Method::Soup => "soup",
                },
            );
            if let Some(label) = find("cook-state")
                && label.text_content().as_deref() != Some(word)
            {
                label.set_text_content(Some(word));
            }
        }
    }
    let Some(card) = find("farm-meal") else {
        return;
    };
    let meal = farm.meal.filter(|meal| now - meal.at < 4.0);
    show(&card, meal.is_some());
    let Some(meal) = meal else {
        return;
    };
    set(
        &card,
        "data-method",
        if meal.method == Method::Grill {
            "grill"
        } else {
            "soup"
        },
    );
    let dish = super::dining::dish_name(meal.method, meal.species);
    let note = ["Charred or thin", "Tasty", "Perfect"][usize::from(meal.quality.min(2))];
    let note = format!("{note} · {} coins", meal.coins);
    for (id, text) in [("meal-name", dish), ("meal-note", note)] {
        if let Some(element) = find(id)
            && element.text_content().as_deref() != Some(text.as_str())
        {
            element.set_text_content(Some(&text));
        }
    }
    set(&card, "data-quality", &meal.quality.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn angler(fish: u32) -> Farm {
        let mut farm = Farm::default();
        farm.waters.basket[0] = fish;
        farm.waters.basket_value = fish * 6;
        farm
    }

    /// Cooks to the end, acting whenever `act` says to.
    fn cook(farm: &mut Farm, method: Method, act: impl Fn(&Cook) -> bool) -> u8 {
        farm.open_kitchen();
        farm.kitchen_order(Order::Start(method));
        for _ in 0..6000 {
            let pressed = farm.cooking.is_some_and(|cook| act(&cook));
            if let Some(quality) = farm.update_cooking(FRAME, pressed, 0.0) {
                return quality;
            }
        }
        panic!("never came off the fire");
    }

    fn tended(cook: &Cook) -> bool {
        cook.ready()
    }

    #[test]
    fn early_input_does_not_skip_a_step_and_one_missed_step_is_tasty() {
        for (method, cue) in [(Method::Grill, "Flip"), (Method::Soup, "Stir")] {
            let mut dish = Cook::new(method, 0);
            dish.step(0.1, true);
            dish.step(WARM_UP, true);
            assert_eq!(dish.prompt(), cue);
            dish.step(0.1, false);
            dish.step(0.1, true);
            assert_eq!(dish.done, 0.5);
            dish.step(WARM_UP, true);
            assert_eq!(dish.prompt(), "Serve");
            assert_eq!(
                cook(&mut angler(1), method, |c| c.stage == 1 && c.ready()),
                1
            );
        }
    }

    #[test]
    fn a_tended_dish_is_perfect_and_sells_for_more_than_the_raw_fish() {
        for method in [Method::Grill, Method::Soup] {
            let mut farm = angler(2);
            assert_eq!(cook(&mut farm, method, tended), 2, "{method:?}");
            assert_eq!(farm.fish_held(0), 1);
            assert!(farm.waters.meals_value > 6, "{method:?}");
            assert_eq!(
                farm.basket_value(),
                u64::from(farm.waters.meals_value) + 6,
                "{method:?}"
            );
        }
    }

    #[test]
    fn a_dish_left_alone_or_held_without_release_turns_out_poor() {
        for method in [Method::Grill, Method::Soup] {
            assert_eq!(cook(&mut angler(1), method, |_| false), 0, "{method:?}");
            assert_eq!(cook(&mut angler(1), method, |_| true), 0, "{method:?}");
        }
    }

    #[test]
    fn nothing_is_used_up_until_the_dish_comes_off_the_fire() {
        let mut farm = angler(1);
        let water = farm.can;
        farm.open_kitchen();
        farm.kitchen_order(Order::Start(Method::Soup));
        farm.update_cooking(FRAME, true, 0.0);
        farm.kitchen_order(Order::Close);
        assert_eq!((farm.fish_held(0), farm.can), (1, water));
        assert!(!farm.kitchen && farm.cooking.is_none());
        cook(&mut farm, Method::Soup, tended);
        assert_eq!((farm.fish_held(0), farm.can), (0, water - 1));
    }

    #[test]
    fn an_empty_basket_or_can_is_turned_away_with_a_reason() {
        let mut farm = angler(0);
        farm.open_kitchen();
        assert!(!farm.kitchen && !farm.message.is_empty());
        let mut farm = angler(1);
        farm.can = 0;
        farm.open_kitchen();
        farm.kitchen_order(Order::Start(Method::Soup));
        assert!(farm.cooking.is_none() && !farm.message.is_empty());
    }

    #[test]
    fn the_cook_has_clear_ground_behind_the_pit() {
        let farm = Farm::default();
        let at = campfire_at() + COOK_AT;
        assert!(farm.walkable(at) && Farm::near_fire(at));
        assert!(
            farm.route(at, campfire_at() + Vec2::new(0.0, -2.6))
                .is_some()
        );
    }

    #[test]
    fn fish_from_an_old_save_can_be_cooked_too() {
        let mut farm = Farm {
            fish: 1,
            ..Farm::default()
        };
        cook(&mut farm, Method::Grill, tended);
        assert_eq!(farm.fish_held(0), 0);
        assert_eq!(farm.waters.meals, 1);
    }
}
