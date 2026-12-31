//! What shows a catch: the fish held up out of the water, and the page's meters and card.

use bevy::{gltf::GltfAssetLabel, light::NotShadowCaster, prelude::*};

use super::{
    Farm,
    effects::{Flecks, spray},
    fishing::{CARD_SHOWN as SHOWN, Catch, Move},
    shore,
    species::SPECIES,
};
use crate::{character::Player, world::YardCamera};

/// Seconds it takes to leap from the float to the farmer.
const LEAP: f32 = 0.7;

impl Farm {
    /// Whether the fish just landed is still held up.
    pub(super) fn showing_catch(&self, now: f32) -> bool {
        self.held_catch(now).is_some()
    }

    /// Seconds the fish has been held up.
    pub(crate) fn showing_catch_for(&self, now: f32) -> Option<f32> {
        self.held_catch(now).map(|catch| now - catch.at)
    }

    fn held_catch(&self, now: f32) -> Option<Catch> {
        self.catch
            .filter(|catch| catch.stowed.is_none() && now - catch.at < SHOWN)
    }
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hold_up(
    mut commands: Commands,
    farm: Res<Farm>,
    time: Res<Time>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    flecks: Res<Flecks>,
    mut cheered: Local<Option<f32>>,
    farmer: Query<&Transform, With<Player>>,
    camera: Query<&GlobalTransform, With<YardCamera>>,
    mut held: Local<Option<(Entity, Vec<Handle<Mesh>>)>>,
    mut shown: Query<(&mut Transform, &mut Visibility, &mut Mesh3d), Without<Player>>,
) {
    let (entity, meshes) = held.get_or_insert_with(|| {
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
            perceptual_roughness: 0.45,
            ..default()
        });
        let entity = commands
            .spawn((
                Mesh3d(meshes[0].clone()),
                MeshMaterial3d(material),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        (entity, meshes)
    });
    let Ok((mut transform, mut visibility, mut mesh)) = shown.get_mut(*entity) else {
        return;
    };
    let now = time.elapsed_secs();
    let catch = farm.held_catch(now);
    let leaping = farm.tackle(now).filter(|tackle| tackle.act == Move::Leap);
    let (Ok(farmer), Ok(camera)) = (farmer.single(), camera.single()) else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    // Side on to the camera.
    let right = camera.right().with_y(0.0).normalize_or(Vec3::X);
    let side = Quat::from_rotation_arc(Vec3::Z, right);
    let size = |species: usize, grams: u32| {
        let scale = 1.1 + 0.5 * (1.0 + grams as f32 / 1000.0).log10();
        (meshes[species].clone(), scale)
    };
    // A jumping fish arcs clear of the water where the line goes in.
    if let Some(leap) = leaping {
        let toward = farm.cast_toward().map_or(farmer.rotation * Vec3::Z, |way| {
            Vec3::new(way.x, 0.0, way.y)
        });
        let through = leap.through;
        let mut at = farmer.translation + toward * farm.float_distance();
        at.y = shore::WATER_LEVEL + (through * std::f32::consts::PI).sin() * 1.3;
        // Nose up on the way out, down on the way back.
        let dive = Quat::from_axis_angle(right.cross(Vec3::Y), (0.5 - through) * 2.0);
        let (model, scale) = size(leap.species, SPECIES[leap.species].grams.0);
        *transform = Transform::from_translation(at)
            .with_rotation(dive * side)
            .with_scale(Vec3::splat(scale));
        mesh.set_if_neq(Mesh3d(model));
        visibility.set_if_neq(Visibility::Inherited);
        return;
    }
    let Some(catch) = catch else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    let age = now - catch.at;
    let leap = (age / LEAP).clamp(0.0, 1.0);
    let from = farmer.translation + farmer.rotation * Vec3::Z * catch.reach;
    let to = farmer.translation + Vec3::Y * 2.2 * crate::character::SIZE;
    let at = from.lerp(to, leap) + Vec3::Y * (leap * (1.0 - leap) * 2.4 + (age * 3.0).sin() * 0.04);
    // Gold flies as it reaches the hand: more the rarer it is, and again for a best.
    if leap >= 1.0 && *cheered != Some(catch.at) {
        *cheered = Some(catch.at);
        let rank = SPECIES[catch.species].rarity as u32;
        let best = if catch.first || catch.record { 16 } else { 0 };
        let count = 10 + rank * 8 + best;
        spray(
            &mut commands,
            &flecks,
            &flecks.gold,
            to,
            count,
            2.6,
            1.3,
            0.06,
        );
    }
    // It flaps as it settles.
    let flap = (age * 16.0).sin() * 0.25 * (1.0 - age / SHOWN);
    let (model, scale) = size(catch.species, catch.grams);
    *transform = Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(flap) * side)
        .with_scale(Vec3::splat(scale));
    mesh.set_if_neq(Mesh3d(model));
    visibility.set_if_neq(Visibility::Inherited);
}

/// The line as the browser's and the native HUD both show it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reel {
    /// `cast`, `wait`, `bite` or `reel`.
    pub(super) kind: &'static str,
    /// What the fish does: `calm`, `tell`, `run` or `leap`.
    pub(super) act: &'static str,
    pub(super) holding: bool,
    pub(super) taut: bool,
    /// The line is close to breaking.
    pub(super) pulling: bool,
    pub(super) word: &'static str,
    /// Throw power while winding up, line tension once hooked.
    pub(super) fill: f32,
    /// How much of the fish is in.
    pub(super) progress: f32,
}

/// What the card says of a fish just landed.
pub(super) struct Card {
    pub(super) at: f32,
    pub(super) name: &'static str,
    /// The picture's name under `icons/catch`.
    pub(super) portrait: &'static str,
    pub(super) rank: u8,
    pub(super) rarity: &'static str,
    pub(super) weight: String,
    pub(super) note: &'static str,
    pub(super) tally: String,
    pub(super) coins: u32,
}

impl Farm {
    pub(super) fn reel(&self, now: f32) -> Option<Reel> {
        use super::fishing::Stage;

        let cast = self.cast?;
        let fight = match cast.stage {
            Stage::Reeling(fight) => Some(fight),
            _ => None,
        };
        let kind = match cast.stage {
            Stage::Waiting { bite } if now >= bite => "bite",
            Stage::Waiting { .. } => "wait",
            Stage::Reeling(_) => "reel",
            Stage::Charging => "cast",
        };
        let act = match fight.map(|fight| fight.act) {
            Some(Move::Tell) => "tell",
            Some(Move::Run) => "run",
            Some(Move::Leap) => "leap",
            _ => "calm",
        };
        let pulling = matches!(act, "run" | "leap") || fight.is_some_and(|f| f.tension >= 0.85);
        let word = match kind {
            "cast" => "Release",
            "wait" => "Wait",
            "bite" => "Hook",
            _ if fight.is_some_and(|fight| fight.struck_well()) => "Perfect",
            _ if act == "tell" => "Ready…",
            _ if pulling => "Let go",
            _ => "Hold",
        };
        let fill = fight.map(|fight| fight.tension).or(self.wind_up(now));
        Some(Reel {
            kind,
            act,
            holding: self.tackle(now).is_some_and(|tackle| tackle.reeling),
            taut: fight.is_some_and(|fight| fight.taut()),
            pulling,
            word,
            fill: fill.unwrap_or(0.0).clamp(0.0, 1.0),
            progress: fight.map_or(0.0, |fight| fight.progress.clamp(0.0, 1.0)),
        })
    }

    /// For the tour: what the line is doing, and whether a careful hand would hold it now.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn line(&self, now: f32) -> Option<(&'static str, bool)> {
        self.reel(now)
            .map(|reel| (reel.kind, reel.fill < 0.7 && !reel.pulling))
    }

    pub(super) fn catch_card(&self, now: f32) -> Option<Card> {
        let catch = self.held_catch(now)?;
        let species = &SPECIES[catch.species];
        Some(Card {
            at: catch.at,
            name: species.name,
            portrait: species.portrait,
            rank: species.rarity as u8,
            rarity: species.rarity.name(),
            weight: if catch.grams < 1000 {
                format!("{} g", catch.grams)
            } else {
                format!("{:.1} kg", catch.grams as f32 / 1000.0)
            },
            note: if catch.first {
                "New species"
            } else if catch.record {
                "Heaviest yet"
            } else {
                ""
            },
            tally: format!(
                "{}/{} species · Basket {}",
                self.waters.caught.iter().filter(|n| **n > 0).count(),
                SPECIES.len(),
                self.waters.basket_value
            ),
            coins: catch.coins,
        })
    }
}

/// Feeds the page its power and tension meters and the catch card.
#[cfg(target_arch = "wasm32")]
pub(crate) fn fish_hud(farm: Res<Farm>, time: Res<Time>, mut carded: Local<Option<f32>>) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let find = |id: &str| document.get_element_by_id(id);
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

    if let Some(meters) = find("farm-reel") {
        let reel = farm.reel(now);
        show(&meters, reel.is_some());
        if let Some(reel) = reel {
            let yes = |on: bool| if on { "true" } else { "false" };
            for (name, value) in [
                ("data-kind", reel.kind),
                ("data-act", reel.act),
                ("data-holding", yes(reel.holding)),
                ("data-taut", yes(reel.taut)),
                ("data-pulling", yes(reel.pulling)),
                ("data-word", reel.word),
            ] {
                let _ = meters.set_attribute(name, value);
            }
            for (name, share) in [("data-fill", reel.fill), ("data-catch", reel.progress)] {
                let _ = meters.set_attribute(name, &format!("{share:.2}"));
            }
        }
    }

    // A fish that got away colours the message and shakes the view.
    if let Some(message) = find("farm-message") {
        let lost = farm.lost.filter(|lost| now - lost.at < 1.5);
        let _ = match lost {
            Some(lost) => {
                message.set_attribute("data-tone", if lost.snapped { "snapped" } else { "lost" })
            }
            None => message.remove_attribute("data-tone"),
        };
    }

    let Some(card) = find("farm-catch") else {
        return;
    };
    let catch = farm.catch_card(now);
    show(&card, catch.is_some());
    // Written once a catch, so it is read out once.
    let Some(catch) = catch.filter(|catch| *carded != Some(catch.at)) else {
        return;
    };
    *carded = Some(catch.at);
    for (id, text) in [
        ("catch-name", catch.name),
        ("catch-rarity", catch.rarity),
        ("catch-weight", &catch.weight),
        ("catch-note", catch.note),
        ("catch-tally", &catch.tally),
    ] {
        if let Some(element) = find(id) {
            element.set_text_content(Some(text));
        }
    }
    let _ = card.set_attribute("data-rarity", &catch.rank.to_string());
    // The stylesheet counts the coins up to this.
    let _ = card.set_attribute("style", &format!("--count: {}", catch.coins));
    if let Some(art) = find("catch-art") {
        let _ = art.set_attribute(
            "style",
            &format!("--art: url(\"icons/catch/{}.webp?v=6\")", catch.portrait),
        );
    }
}
