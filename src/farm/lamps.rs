//! The light in the rooms: what the lamps and screens throw, the daylight at the farmhouse
//! windows, and the evening that settles outside them.

use bevy::{gltf::GltfMaterialName, prelude::*};

use super::{
    Farm,
    home::{Home, Layout},
};
use crate::{
    grain::Painted,
    world::{Daylight, Embers},
};

/// How a light stirs.
#[derive(Clone, Copy, PartialEq)]
enum Stir {
    Still,
    /// Breathes like embers.
    Fire,
    /// Changes with the picture.
    Screen,
    /// Comes through moving water.
    Water,
}
use Stir::{Fire, Screen, Still, Water};

/// A piece that lights the room.
struct Lit {
    key: &'static str,
    /// Where the light sits in the model.
    at: Vec3,
    color: Vec3,
    lumens: f32,
    reach: f32,
    /// How wide its halo is after dark. None for screens and tubes, which only bloom.
    halo: f32,
    stir: Stir,
}

const WARM: Vec3 = Vec3::new(1.0, 0.68, 0.36);
const EMBER: Vec3 = Vec3::new(1.0, 0.46, 0.16);
const MINT: Vec3 = Vec3::new(0.30, 1.0, 0.70);
const ROSE: Vec3 = Vec3::new(1.0, 0.36, 0.46);

#[rustfmt::skip]
#[allow(clippy::too_many_arguments)]
const fn lit(key: &'static str, x: f32, y: f32, z: f32, color: Vec3, lumens: f32, reach: f32, halo: f32, stir: Stir) -> Lit {
    Lit { key, at: Vec3::new(x, y, z), color, lumens, reach, halo, stir }
}

/// The open fires, big enough to throw shadows across the room: where the logs lie, and the size
/// of the flames against the campfire's.
const HEARTHS: [(&str, Vec3, f32); 5] = [
    ("hearth", Vec3::new(0.0, 0.15, -0.05), 0.64),
    ("brick-fireplace", Vec3::new(0.0, 0.14, -0.06), 0.62),
    ("brick-chimney", Vec3::new(0.0, 0.15, -0.05), 0.68),
    ("marble-fireplace", Vec3::new(0.0, 0.14, -0.05), 0.62),
    ("cone-fireplace", Vec3::new(0.0, 0.36, 0.03), 0.4),
];

/// Everything in the catalogue that gives light, by key.
#[rustfmt::skip]
const LAMPS: [Lit; 46] = [
    lit("lamp", 0.0, 1.3, 0.0, WARM, 88_000.0, 5.0, 1.1, Still),
    lit("table-lamp", 0.0, 0.4, 0.0, WARM, 51_000.0, 4.0, 0.8, Still),
    lit("lantern", 0.0, 0.22, 0.0, WARM, 37_000.0, 3.5, 0.7, Fire),
    lit("copper-lantern", 0.0, 0.45, 0.0, WARM, 37_000.0, 3.5, 0.7, Fire),
    lit("candle-tray", 0.0, 0.8, 0.0, EMBER, 31_000.0, 3.2, 0.6, Fire),
    lit("bulb-lamp", 0.3, 1.8, 0.0, WARM, 78_000.0, 5.0, 1.0, Still),
    lit("bell-jar", 0.0, 0.35, 0.0, WARM, 27_000.0, 3.0, 0.6, Still),
    lit("hearth", 0.0, 0.6, 0.6, EMBER, 136_000.0, 5.5, 0.0, Fire),
    lit("string-lights", 0.0, 0.3, 0.4, WARM, 31_000.0, 3.2, 0.0, Still),
    lit("neon-open", 0.0, 0.4, 0.5, MINT, 20_000.0, 3.0, 0.0, Still),
    lit("neon-grow", 0.0, 0.4, 0.5, MINT, 20_000.0, 3.0, 0.0, Still),
    lit("neon-leaf", 0.0, 0.4, 0.5, MINT, 20_000.0, 3.0, 0.0, Still),
    lit("neon-love", 0.0, 0.4, 0.5, ROSE, 24_000.0, 3.0, 0.0, Still),
    lit("neon-bloom", 0.0, 0.4, 0.5, ROSE, 24_000.0, 3.0, 0.0, Still),
    lit("neon-sun", 0.0, 0.4, 0.5, WARM, 24_000.0, 3.0, 0.0, Still),
    lit("console-tv", -0.22, 0.65, 0.75, Vec3::new(1.0, 0.56, 0.62), 41_000.0, 3.6, 0.0, Screen),
    lit("computer-desk", -0.14, 1.1, 0.5, Vec3::new(0.46, 0.92, 1.0), 24_000.0, 2.8, 0.0, Still),
    lit("hifi", 0.2, 0.85, 0.45, WARM, 15_000.0, 2.4, 0.0, Still),
    lit("boombox", 0.0, 0.3, 0.35, WARM, 8_000.0, 1.8, 0.0, Still),
    lit("arcade", 0.0, 1.35, 0.6, Vec3::new(0.70, 0.60, 1.0), 34_000.0, 3.2, 0.0, Screen),
    lit("jukebox", 0.0, 0.95, 0.65, Vec3::new(1.0, 0.60, 0.34), 51_000.0, 3.8, 0.0, Still),
    lit("fish-tank", 0.0, 0.95, 0.5, Vec3::new(0.36, 0.92, 0.95), 31_000.0, 3.0, 0.0, Water),
    lit("aquarium", 0.0, 1.05, 0.65, Vec3::new(0.36, 0.92, 0.95), 52_000.0, 3.8, 0.0, Water),
    lit("lava-lamp", 0.0, 0.38, 0.0, Vec3::new(1.0, 0.40, 0.22), 31_000.0, 3.2, 0.7, Fire),
    lit("mushroom-lamp", 0.0, 0.5, 0.0, WARM, 44_000.0, 3.8, 0.9, Still),
    lit("arc-lamp", 0.74, 1.25, 0.0, WARM, 88_000.0, 5.0, 0.8, Still),
    lit("vine-lights", 0.0, -0.25, 0.4, WARM, 27_000.0, 3.0, 0.0, Still),
    lit("canopy-bed", 0.0, 1.6, 0.7, WARM, 24_000.0, 3.0, 0.0, Still),
    lit("paper-lamp", 0.0, 0.9, 0.0, WARM, 80_000.0, 4.8, 1.2, Still),
    lit("globe-lamp", 0.0, 0.31, 0.0, WARM, 50_000.0, 4.0, 0.8, Still),
    lit("candle-trio", 0.0, 0.3, 0.0, EMBER, 31_000.0, 3.2, 0.5, Fire),
    lit("wicker-lamp", 0.0, 1.27, 0.0, WARM, 78_000.0, 4.8, 1.0, Still),
    lit("pierced-lanterns", 0.0, 0.2, 0.0, EMBER, 34_000.0, 3.2, 0.5, Fire),
    lit("brick-fireplace", 0.0, 0.6, 0.6, EMBER, 136_000.0, 5.5, 0.0, Fire),
    lit("brick-chimney", 0.0, 0.6, 0.6, EMBER, 136_000.0, 5.5, 0.0, Fire),
    lit("marble-fireplace", 0.0, 0.6, 0.6, EMBER, 136_000.0, 5.5, 0.0, Fire),
    lit("potbelly-stove", 0.0, 0.55, 0.55, EMBER, 62_000.0, 4.4, 0.0, Fire),
    lit("enamel-stove", 0.0, 0.45, 0.6, EMBER, 16_000.0, 2.6, 0.0, Still),
    lit("range-hood", 0.0, -0.45, 0.35, WARM, 36_000.0, 3.2, 0.0, Still),
    lit("cone-fireplace", 0.0, 0.62, 0.5, EMBER, 80_000.0, 4.8, 0.0, Fire),
    lit("tripod-lamp", 0.0, 1.29, 0.0, WARM, 80_000.0, 4.8, 1.0, Still),
    lit("candle-arch", 0.0, 0.3, 0.1, EMBER, 36_000.0, 3.4, 0.5, Fire),
    lit("paper-star", 0.0, 0.0, 0.35, WARM, 48_000.0, 3.8, 0.0, Still),
    lit("wall-sconce", 0.0, 0.16, 0.3, WARM, 52_000.0, 4.0, 0.0, Still),
    lit("trophy-case", 0.0, 1.35, 0.6, WARM, 40_000.0, 3.4, 0.0, Still),
    lit("scoreboard", 0.0, 0.0, 0.4, WARM, 18_000.0, 2.6, 0.0, Still),
];

/// How many pieces light a room before the rest only glow. In Low every light in reach is weighed
/// for each pixel.
const MOST: usize = 28;
const MOST_LOW: usize = 10;

/// A light in a room, by day and by night.
#[derive(Component)]
pub(crate) struct RoomLight {
    day: f32,
    night: f32,
    stir: Stir,
    seed: f32,
}

impl RoomLight {
    pub(super) fn steady(day: f32, night: f32) -> Self {
        Self {
            day,
            night,
            stir: Still,
            seed: 0.0,
        }
    }
}

/// The daylight from a farmhouse window, which goes gold and then out as the sun sets.
#[derive(Component)]
pub(crate) struct WindowLight;

/// What belongs to a piece of furniture, and goes when the room is set out again.
#[derive(Component)]
pub(crate) struct LampOf;

/// Lights the room by what stands in it.
pub(super) fn light(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    embers: Option<&Embers>,
    home: &Home,
    room: Layout,
) {
    let most = if crate::quality::low() {
        MOST_LOW
    } else {
        MOST
    };
    if let Some(embers) = embers {
        for piece in home.pieces() {
            let key = piece.item.entry().key;
            if let Some((_, logs, size)) = HEARTHS.iter().find(|(hearth, ..)| *hearth == key) {
                let at = home.placed(room, piece) * Transform::from_translation(*logs);
                commands.spawn((LampOf, crate::world::hearth_fire(meshes, embers, at, *size)));
            }
        }
    }
    let mut lamps: Vec<_> = home
        .pieces()
        .filter_map(|piece| {
            let lamp = of(piece.item.entry().key)?;
            Some((lamp, home.placed(room, piece).transform_point(lamp.at)))
        })
        .collect();
    // Where not all of them can light the room, the brightest do.
    lamps.sort_by(|(a, _), (b, _)| b.lumens.total_cmp(&a.lumens));
    let mut hearths = 0;
    for (index, (lamp, at)) in lamps.into_iter().take(most).enumerate() {
        // One fire throws shadows across the room. WebGL 2 has room for the shadows of one lamp.
        let hearth = HEARTHS.iter().any(|(key, ..)| *key == lamp.key) && !crate::quality::low();
        hearths += usize::from(hearth);
        commands.spawn((
            LampOf,
            RoomLight {
                day: lamp.lumens * 0.5,
                night: lamp.lumens,
                stir: lamp.stir,
                seed: index as f32,
            },
            PointLight {
                color: tone(lamp.color),
                intensity: 0.0,
                range: lamp.reach,
                radius: 0.08,
                shadow_maps_enabled: hearth && hearths == 1,
                ..default()
            },
            Transform::from_translation(at),
        ));
        if let Some(embers) = embers.filter(|_| lamp.halo > 0.0) {
            commands.spawn((LampOf, crate::world::halo(meshes, embers, at, lamp.halo)));
        }
    }
}

fn of(key: &str) -> Option<&'static Lit> {
    LAMPS.iter().find(|lamp| lamp.key == key)
}

/// How many of the pieces light the room.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(super) fn count(home: &Home) -> usize {
    home.pieces()
        .filter(|piece| of(piece.item.entry().key).is_some())
        .count()
}

/// The light of a lamp still in hand, so that you see what it does before you set it down.
pub(super) fn preview(key: &str) -> Option<impl Bundle> {
    let lamp = of(key)?;
    Some((
        RoomLight {
            day: lamp.lumens * 0.5,
            night: lamp.lumens,
            stir: lamp.stir,
            seed: 0.0,
        },
        PointLight {
            color: tone(lamp.color),
            intensity: 0.0,
            range: lamp.reach,
            radius: 0.08,
            ..default()
        },
        Transform::from_translation(lamp.at),
    ))
}

/// The lights at the farmhouse windows, each at the middle of its panes and the way it shines.
pub(super) fn window_lights(commands: &mut Commands, windows: impl Iterator<Item = (Vec2, Vec2)>) {
    if crate::quality::low() {
        return;
    }
    for (face, inward) in windows {
        let at = face + inward * 0.55;
        commands.spawn((
            WindowLight,
            PointLight {
                intensity: 0.0,
                range: 3.4,
                radius: 0.3,
                ..default()
            },
            Transform::from_xyz(at.x, 1.35, at.y),
        ));
    }
}

/// A farmhouse window pane: whether it is a lower one, which shows the horizon.
#[derive(Component)]
pub(crate) struct Pane(bool);

/// What a window shows: day, sunset and night, for the upper and the lower panes.
const VIEWS: [[Vec3; 3]; 2] = [
    [
        Vec3::new(0.25, 0.57, 0.71),
        Vec3::new(0.62, 0.30, 0.38),
        Vec3::new(0.020, 0.040, 0.115),
    ],
    [
        Vec3::new(0.42, 0.54, 0.44),
        Vec3::new(1.10, 0.50, 0.20),
        Vec3::new(0.035, 0.065, 0.150),
    ],
];
const DAYLIGHT: [Vec3; 2] = [Vec3::new(0.86, 0.94, 1.0), Vec3::new(1.0, 0.56, 0.28)];

/// Day, then sunset, then night.
fn view(late: f32, [day, set, night]: [Vec3; 3]) -> Vec3 {
    if late < 0.5 {
        day.lerp(set, late * 2.0)
    } else {
        set.lerp(night, late * 2.0 - 1.0)
    }
}

fn tone(color: Vec3) -> Color {
    Color::srgb(color.x, color.y, color.z)
}

/// How bright a light burns at `now`, about 1.
fn stirred(stir: Stir, now: f32, seed: f32) -> f32 {
    match stir {
        Still => 1.0,
        Fire => crate::world::flicker(now, seed),
        Water => 1.0 + 0.06 * (now * 1.3 + seed).sin() + 0.04 * (now * 2.1 + seed * 3.0).sin(),
        // Scenes a few seconds long, eased from one to the next.
        Screen => {
            let t = now * 0.45 + seed * 7.3;
            let scene = |n: f32| 0.72 + 0.5 * ((n * 91.7).sin() * 437.5).rem_euclid(1.0);
            let ease = ((t.fract() - 0.8) / 0.2).max(0.0);
            scene(t.floor()).lerp(scene(t.floor() + 1.0), ease)
        }
    }
}

// A Bevy system takes each thing it touches as an argument.
/// Turns the rooms from day to evening.
#[allow(clippy::too_many_arguments)]
pub(crate) fn glimmer(
    mut commands: Commands,
    time: Res<Time>,
    farm: Res<Farm>,
    daylight: Res<Daylight>,
    mut lamps: Query<(&RoomLight, &mut PointLight), Without<WindowLight>>,
    mut windows: Query<&mut PointLight, With<WindowLight>>,
    fresh: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>,
    panes: Query<(&Pane, &MeshMaterial3d<Painted>)>,
    mut painted: ResMut<Assets<Painted>>,
) {
    for (entity, name) in &fresh {
        if name.0 == "Sky glass" || name.0 == "Horizon glass" {
            commands
                .entity(entity)
                .insert(Pane(name.0 == "Horizon glass"));
        }
    }
    if !farm.is_indoors() {
        return;
    }
    let (now, late) = (time.elapsed_secs_wrapped(), daylight.late);
    let calm = crate::farm::calm();
    for (lamp, mut light) in &mut lamps {
        let stir = if calm {
            1.0
        } else {
            stirred(lamp.stir, now, lamp.seed)
        };
        light.intensity = lamp.day.lerp(lamp.night, late) * stir;
    }
    for mut light in &mut windows {
        light.color = tone(DAYLIGHT[0].lerp(DAYLIGHT[1], (late * 2.0).min(1.0)));
        light.intensity = 40_000.0 * (1.0 - late);
    }
    // Only as it changes: taking a material mutably uploads it again.
    let late = (late * 50.0).round() / 50.0;
    for (pane, paint) in &panes {
        let seen = view(late, VIEWS[usize::from(pane.0)]);
        let glow = LinearRgba::rgb(seen.x, seen.y, seen.z);
        if painted
            .get(&paint.0)
            .is_some_and(|paint| paint.base.emissive != glow)
            && let Some(mut paint) = painted.get_mut(&paint.0)
        {
            paint.base.emissive = glow;
            paint.base.base_color = Color::LinearRgba(glow);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::home::Item;

    #[test]
    fn every_lamp_is_in_the_catalogue_and_reaches_a_little_way() {
        for lamp in &LAMPS {
            assert!(Item::named(lamp.key).is_some(), "{}", lamp.key);
            // Low weighs each for every pixel in its reach.
            assert!((1.0..=5.5).contains(&lamp.reach), "{}", lamp.key);
            assert!(lamp.lumens > 0.0, "{}", lamp.key);
        }
    }

    #[test]
    fn a_screen_never_flashes() {
        let mut last = stirred(Screen, 0.0, 1.0);
        for step in 1..6000 {
            let next = stirred(Screen, step as f32 / 60.0, 1.0);
            assert!((0.7..=1.25).contains(&next));
            assert!((next - last).abs() < 0.03, "{last} to {next}");
            last = next;
        }
    }
}
