//! What the farmer does with their hands at the fire: tending the grill or the pot while a
//! dish cooks, and eating it standing, later, out of the backpack. The clips have neither, so the
//! arms are re-aimed over whatever is playing and the utensils follow the hands.

use bevy::{gltf::GltfAssetLabel, light::NotShadowCaster, prelude::*};

use serde::{Deserialize, Serialize};

use super::{Farm, cooking::Method, species::SPECIES};
use crate::{
    character::Player,
    world::{GRILL_AT, POT_AT, campfire_at},
};

/// Seconds spent over a dish before it is gone.
const EAT: f32 = 6.0;
/// Seconds from the plate to the mouth and back.
const BITE: f32 = 1.2;

/// The dish being eaten.
#[derive(Clone, Copy, Debug)]
pub(super) struct Eating {
    pub(super) method: Method,
    pub(super) species: usize,
    elapsed: f32,
}

/// A cooked dish waiting in the backpack, and what it would sell for.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Dish {
    pub(super) method: Method,
    pub(super) species: usize,
    pub(super) coins: u32,
}

impl Dish {
    /// What the backpack calls it when asking to eat it.
    pub(super) fn code(self) -> usize {
        self.species * 2 + usize::from(self.method == Method::Soup)
    }
}

pub(super) fn dish_name(method: Method, species: usize) -> String {
    match method {
        Method::Grill => format!("Grilled {}", SPECIES[species].name.to_lowercase()),
        Method::Soup => format!("{} soup", SPECIES[species].name),
    }
}

/// A bone, the child it points at, and the way it should point, seen from the farmer
/// (+x is their left, +z ahead of them).
pub(crate) type Aim = (&'static str, &'static str, Vec3);

/// How far the fork or spoon is on its way to the mouth, from 0 to 1.
fn lift(elapsed: f32) -> f32 {
    (((elapsed / BITE).fract() * std::f32::consts::TAU).cos() * -0.5 + 0.5).powf(0.7)
}

impl Farm {
    pub(super) fn serve_up(&mut self, method: Method, species: usize) {
        self.eating = Some(Eating {
            method,
            species,
            elapsed: 0.0,
        });
    }

    /// Takes a dish out of the backpack and starts on it.
    pub(super) fn eat(&mut self, code: usize) -> bool {
        let Some(at) = self.dishes.iter().position(|dish| dish.code() == code) else {
            return false;
        };
        let dish = self.dishes.remove(at);
        self.waters.meals = self.waters.meals.saturating_sub(1);
        self.waters.meals_value = self.waters.meals_value.saturating_sub(dish.coins);
        self.serve_up(dish.method, dish.species);
        true
    }

    /// Eats on while they stand still; walking off leaves the rest.
    pub(super) fn tick_meal(&mut self, standing: bool, dt: f32) {
        if let Some(mut meal) = self.eating {
            meal.elapsed += dt;
            self.eating = (standing && meal.elapsed < EAT).then_some(meal);
        }
    }

    /// The bones to re-aim just now, parents first. Empty when they are free to do as the
    /// clips say. `fanning` shows as the left hand working the coals.
    pub(crate) fn fire_pose(&self, time: f32) -> Vec<Aim> {
        let aim = |bone, child, x, y, z| (bone, child, Vec3::new(x, y, z));
        if let Some(cook) = self.cooking {
            let mut pose = Vec::new();
            match cook.method {
                Method::Grill => {
                    // Over it goes, half way through.
                    let flip =
                        (((cook.done - 0.5) * 8.0).clamp(0.0, 1.0) * std::f32::consts::PI).sin();
                    let poke = (time * 2.3).sin();
                    pose.extend([
                        aim("Spine", "Spine1", 0.0, 1.0, 0.22),
                        aim("RightArm", "RightForeArm", -0.22, -0.75, 0.6),
                        aim(
                            "RightForeArm",
                            "RightHand",
                            0.08 + 0.12 * poke,
                            -0.2 + 0.8 * flip,
                            1.0,
                        ),
                    ]);
                }
                Method::Soup => {
                    let (sin, cos) = (time * 3.2).sin_cos();
                    pose.extend([
                        aim("Spine", "Spine1", 0.0, 1.0, 0.1),
                        aim("RightArm", "RightForeArm", -0.3, -0.65, 0.65),
                        aim(
                            "RightForeArm",
                            "RightHand",
                            0.25 + 0.28 * cos,
                            0.3,
                            1.0 + 0.3 * sin,
                        ),
                    ]);
                }
            }
            let flap = if self.fanning {
                (time * 17.0).sin()
            } else {
                -1.0
            };
            pose.extend([
                aim("LeftArm", "LeftForeArm", 0.35, -0.8, 0.4),
                aim("LeftForeArm", "LeftHand", -0.1, 0.1 + 0.25 * flap, 1.0),
            ]);
            pose.extend(fist(&LEFT_FIST, -1.0));
            pose.extend(fist(&RIGHT_FIST, 1.0));
            return pose;
        }
        let Some(meal) = self.eating else {
            return Vec::new();
        };
        let up = lift(meal.elapsed);
        let elbow = Vec3::new(-0.28, -0.85, 0.3).lerp(Vec3::new(-0.3, -0.5, 0.75), up);
        let fore = Vec3::new(0.35, 0.05, 1.0).lerp(Vec3::new(0.55, 0.85, -0.05), up);
        vec![
            ("Neck", "Head", Vec3::new(0.0, 1.0, 0.12 + 0.18 * up)),
            aim("LeftArm", "LeftForeArm", 0.22, -0.85, 0.35),
            aim("LeftForeArm", "LeftHand", -0.3, 0.12, 1.0),
            ("RightArm", "RightForeArm", elbow),
            ("RightForeArm", "RightHand", fore),
        ]
    }
}

/// Each hand's bones, wrist outwards: the hand, three fingers of three joints, then the thumb.
const LEFT_FIST: [(&str, &str); 12] = [
    ("LeftHand", "LeftHandMiddle1"),
    ("LeftHandIndex1", "LeftHandIndex2"),
    ("LeftHandIndex2", "LeftHandIndex3"),
    ("LeftHandIndex3", "LeftHandIndex4"),
    ("LeftHandMiddle1", "LeftHandMiddle2"),
    ("LeftHandMiddle2", "LeftHandMiddle3"),
    ("LeftHandMiddle3", "LeftHandMiddle4"),
    ("LeftHandRing1", "LeftHandRing2"),
    ("LeftHandRing2", "LeftHandRing3"),
    ("LeftHandRing3", "LeftHandRing4"),
    ("LeftHandThumb1", "LeftHandThumb2"),
    ("LeftHandThumb2", "LeftHandThumb3"),
];
const RIGHT_FIST: [(&str, &str); 12] = [
    ("RightHand", "RightHandMiddle1"),
    ("RightHandIndex1", "RightHandIndex2"),
    ("RightHandIndex2", "RightHandIndex3"),
    ("RightHandIndex3", "RightHandIndex4"),
    ("RightHandMiddle1", "RightHandMiddle2"),
    ("RightHandMiddle2", "RightHandMiddle3"),
    ("RightHandMiddle3", "RightHandMiddle4"),
    ("RightHandRing1", "RightHandRing2"),
    ("RightHandRing2", "RightHandRing3"),
    ("RightHandRing3", "RightHandRing4"),
    ("RightHandThumb1", "RightHandThumb2"),
    ("RightHandThumb2", "RightHandThumb3"),
];

/// Closes a hand round a handle held out ahead: knuckles turned `inward`, across it, then
/// the fingers curled down and back underneath and the thumb laid along the top.
fn fist(hand: &[(&'static str, &'static str); 12], inward: f32) -> Vec<Aim> {
    let way = |x: f32, y: f32, z: f32| Vec3::new(x * inward, y, z);
    let curl = [
        way(0.45, -0.9, 0.0),
        way(-0.5, -0.85, 0.0),
        way(-1.0, 0.0, 0.0),
    ];
    let ways = std::iter::once(way(0.9, -0.2, 0.35))
        .chain(curl.into_iter().cycle().take(9))
        .chain([way(0.5, -0.2, 0.85), way(0.5, -0.45, 0.75)]);
    hand.iter()
        .zip(ways)
        .map(|(&(bone, child), way)| (bone, child, way))
        .collect()
}

/// The utensils and the food in hand.
#[derive(Clone)]
pub(crate) struct Ware {
    turner: Entity,
    ladle: Entity,
    fan: Entity,
    plate: Entity,
    bowl: Entity,
    spoon: Entity,
    fork: Entity,
    morsel: Entity,
    fish: Entity,
    fishes: Vec<Handle<Mesh>>,
}

/// The bones a held tool is fitted to, left hand then right: the wrist and the middle knuckle.
const GRIPS: [[&str; 2]; 2] = [
    ["LeftHand", "LeftHandMiddle1"],
    ["RightHand", "RightHandMiddle1"],
];

/// Each hand's gripping bones, as found under the farmer.
type Grips = [[Entity; 2]; 2];

type Placed = (
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Visibility,
);

#[derive(Component)]
pub(crate) struct Utensil;

fn lay(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    server: &AssetServer,
) -> Ware {
    // The models carry their colours on their vertices.
    let painted = materials.add(StandardMaterial {
        perceptual_roughness: 0.55,
        ..default()
    });
    let cooked = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.52, 0.26),
        perceptual_roughness: 0.6,
        ..default()
    });
    let model = |path: String| -> Handle<Mesh> {
        server.load(
            GltfAssetLabel::Primitive {
                mesh: 0,
                primitive: 0,
            }
            .from_asset(path),
        )
    };
    let fishes: Vec<_> = SPECIES
        .iter()
        .map(|species| model(format!("farm/catch/{}.glb", species.model)))
        .collect();
    let mut part = |mesh: Handle<Mesh>, material: &Handle<StandardMaterial>| {
        commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Visibility::Hidden,
                NotShadowCaster,
                Utensil,
                crate::farm::Unpainted,
            ))
            .id()
    };
    let mut ware = |name: &str| part(model(format!("farm/tools/cookware/{name}.glb")), &painted);
    Ware {
        turner: ware("turner"),
        ladle: ware("ladle"),
        fan: ware("fan"),
        plate: ware("plate"),
        bowl: ware("bowl"),
        spoon: ware("spoon"),
        fork: ware("fork"),
        morsel: ware("morsel"),
        fish: part(fishes[0].clone(), &cooked),
        fishes,
    }
}

/// Draws what the hands hold, once they are where this frame leaves them.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cookware(
    mut commands: Commands,
    farm: Res<Farm>,
    time: Res<Time>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farmers: Query<(Entity, &GlobalTransform), (With<Player>, Without<Utensil>)>,
    named: Query<(Entity, &Name)>,
    parents: Query<&ChildOf>,
    bones: Query<&GlobalTransform, Without<Utensil>>,
    mut hands: Local<Option<Grips>>,
    mut ware: Local<Option<Ware>>,
    mut shown: Query<(Placed, &mut Mesh3d), With<Utensil>>,
) {
    let ware = ware
        .get_or_insert_with(|| lay(&mut commands, &mut materials, &server))
        .clone();
    let all = [
        ware.turner,
        ware.ladle,
        ware.fan,
        ware.plate,
        ware.bowl,
        ware.spoon,
        ware.fork,
        ware.morsel,
        ware.fish,
    ];
    let busy = farm.cooking.is_some() || farm.eating.is_some();
    let Some(([left, right], [left_palm, right_palm], ahead)) = busy
        .then(|| {
            let (farmer, stance) = farmers.single().ok()?;
            // Suppliers share the rig, so only the farmer's own hands count.
            if hands.is_none_or(|held| held.iter().flatten().any(|&bone| !bones.contains(bone))) {
                let find = |wanted: &str| {
                    named.iter().find_map(|(entity, name)| {
                        (name.as_str().strip_prefix("mixamorig:") == Some(wanted)
                            && parents.iter_ancestors(entity).any(|up| up == farmer))
                        .then_some(entity)
                    })
                };
                let [[a, b], [c, d]] = GRIPS;
                *hands = Some([[find(a)?, find(b)?], [find(c)?, find(d)?]]);
            }
            let at = |bone: Entity| Some(bones.get(bone).ok()?.translation());
            let [[left, left_knuckle], [right, right_knuckle]] = (*hands)?;
            let (left, right) = (at(left)?, at(right)?);
            // A handle lies across the palm, not through the wrist.
            let under = Vec3::Y * 0.022;
            let palms = [
                left.lerp(at(left_knuckle)?, 0.85) - under,
                right.lerp(at(right_knuckle)?, 0.85) - under,
            ];
            Some(([left, right], palms, stance.rotation() * Vec3::Z))
        })
        .flatten()
    else {
        for entity in all {
            if let Ok(((_, _, mut visibility), _)) = shown.get_mut(entity) {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    };
    let mut drawn = Vec::new();
    let mut place = |entity: Entity, at: Transform| {
        if let Ok(((mut transform, mut global, mut visibility), _)) = shown.get_mut(entity) {
            // Placed after propagation, so the drawn pose is written directly.
            *transform = at;
            *global = GlobalTransform::from(at);
            visibility.set_if_neq(Visibility::Inherited);
            drawn.push(entity);
        }
    };
    // A held tool: gripped at `from`, its working end at `to`, the face turned up.
    let held = |from: Vec3, to: Vec3, length: f32| {
        let span = to - from;
        let y = span.normalize_or(Vec3::Y);
        let z = (Vec3::Y - y * y.y).normalize_or(Vec3::Z);
        Transform::from_translation(from)
            .with_rotation(Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)))
            .with_scale(Vec3::splat((span.length() / length).clamp(0.8, 1.8)))
    };
    let now = time.elapsed_secs();
    if let Some(cook) = farm.cooking {
        let fire = campfire_at();
        match cook.method {
            // A turner resting on the fish.
            Method::Grill => {
                let at = fire + GRILL_AT;
                let end = Vec3::new(at.x + 0.05 * (now * 2.3).sin(), 0.62, at.y - 0.12);
                place(ware.turner, held(right_palm, end, 0.38));
            }
            // A ladle going round in the pot.
            Method::Soup => {
                let at = fire + POT_AT;
                let (sin, cos) = (now * 3.2).sin_cos();
                let end = Vec3::new(at.x + 0.08 * cos, 1.3, at.y + 0.08 * sin);
                place(ware.ladle, held(right_palm, end, 0.41));
            }
        }
        let flap = if farm.fanning {
            (now * 17.0).sin()
        } else {
            0.0
        };
        // Held out flat over the coals by its handle, beating up and down from the fist.
        let aside = Vec3::Y.cross(ahead) * 0.45;
        let out = (ahead + aside + Vec3::Y * (0.15 + 0.45 * flap)).normalize();
        place(ware.fan, held(left_palm, left_palm + out * 0.2, 0.2));
    } else if let Some(meal) = farm.eating {
        let dish = left + Vec3::Y * 0.05 + ahead * 0.05;
        match meal.method {
            Method::Grill => {
                place(
                    ware.plate,
                    Transform::from_translation(dish - Vec3::Y * 0.015)
                        .with_scale(Vec3::splat(1.1)),
                );
                // Smaller with every bite.
                let left_over = 1.0 - 0.7 * (meal.elapsed / BITE).floor() * BITE / EAT;
                place(
                    ware.fish,
                    Transform::from_translation(dish + Vec3::Y * 0.05)
                        .with_rotation(
                            Quat::from_rotation_arc(Vec3::Z, ahead)
                                * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                                * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                        )
                        .with_scale(Vec3::splat(0.65 * left_over)),
                );
            }
            Method::Soup => {
                place(
                    ware.bowl,
                    Transform::from_translation(dish - Vec3::Y * 0.035),
                );
            }
        }
        // Spoon or fork in the other hand, loaded on the way up.
        let tip = right + ahead * 0.1 + Vec3::Y * 0.07;
        let (cutlery, length) = match meal.method {
            Method::Grill => (ware.fork, 0.17),
            Method::Soup => (ware.spoon, 0.17),
        };
        place(cutlery, held(right, tip, length));
        let up = lift(meal.elapsed);
        let rising = (meal.elapsed / BITE).fract() < 0.5;
        if rising && up > 0.05 {
            place(ware.morsel, Transform::from_translation(tip));
        }
    }
    for entity in all {
        if !drawn.contains(&entity)
            && let Ok(((_, _, mut visibility), _)) = shown.get_mut(entity)
        {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    if let Some(meal) = farm.eating
        && let Ok((_, mut mesh)) = shown.get_mut(ware.fish)
    {
        mesh.set_if_neq(Mesh3d(ware.fishes[meal.species].clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dish_is_eaten_in_a_few_seconds_and_getting_up_leaves_it() {
        let mut farm = Farm::default();
        farm.serve_up(Method::Grill, 0);
        assert!(!farm.fire_pose(0.0).is_empty());
        for _ in 0..(EAT * 60.0) as u32 + 1 {
            farm.tick_meal(true, 1.0 / 60.0);
        }
        assert!(farm.eating.is_none() && farm.fire_pose(0.0).is_empty());
        farm.serve_up(Method::Soup, 0);
        farm.tick_meal(false, 1.0 / 60.0);
        assert!(farm.eating.is_none());
    }

    #[test]
    fn a_kept_dish_leaves_the_backpack_when_eaten() {
        let mut farm = Farm::default();
        let dish = Dish {
            method: Method::Soup,
            species: 1,
            coins: 9,
        };
        farm.dishes.push(dish);
        (farm.waters.meals, farm.waters.meals_value) = (1, 9);
        assert!(!farm.eat(0));
        assert!(farm.eat(dish.code()) && farm.eating.is_some());
        assert_eq!((farm.waters.meals, farm.waters.meals_value), (0, 0));
        assert!(farm.dishes.is_empty() && !farm.eat(dish.code()));
    }

    #[test]
    fn each_bite_goes_up_and_comes_back() {
        assert!(lift(0.0) < 0.001 && lift(BITE) < 0.001);
        assert!(lift(BITE * 0.5) > 0.999);
    }
}
