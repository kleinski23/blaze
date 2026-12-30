//! The weather is a pure function of the clock, so the sea, the sky and the boat always agree.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use bevy::{
    core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use crate::{farm, grain::Painted, world::YardCamera};

/// Seconds one spell holds, the last of them turning into the next.
const SPELL: f32 = 100.0;
const TURN: f32 = 18.0;
/// Seconds for the land to turn white once the season does.
const WHITENING: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Weather {
    /// Height of the sea against a fair day.
    pub(crate) swell: f32,
    /// Strength of the wind against a fair day.
    pub(crate) wind: f32,
    pub(crate) rain: f32,
    pub(crate) cloud: f32,
    pub(crate) mist: f32,
    /// How hard it snows. Only winter has any.
    pub(crate) snow: f32,
}

const fn spell(swell: f32, wind: f32, rain: f32, cloud: f32, mist: f32) -> Weather {
    Weather {
        swell,
        wind,
        rain,
        cloud,
        mist,
        snow: 0.0,
    }
}

const CLEAR: Weather = spell(1.0, 1.0, 0.0, 0.0, 0.0);
const BREEZY: Weather = spell(1.55, 1.4, 0.0, 0.2, 0.0);
const DRIZZLE: Weather = spell(0.9, 0.9, 0.35, 0.45, 0.0);
const MIST: Weather = spell(0.55, 0.6, 0.0, 0.4, 1.0);

/// Twelve spells, so the cycle comes round evenly when the hour-long shader clock wraps.
const SPELLS: [Weather; 12] = [
    CLEAR, BREEZY, DRIZZLE, CLEAR, CLEAR, BREEZY, CLEAR, DRIZZLE, CLEAR, MIST, CLEAR, BREEZY,
];

/// The farm's day, which has weather of its own. Away from the farm it is none, and the spells mix.
static TODAY: AtomicU32 = AtomicU32::new(0);

/// A day of rain hides the sun, where a passing drizzle only dims it.
const RAIN: Weather = spell(0.9, 0.9, 0.35, 0.95, 0.0);
const SHOWER: Weather = spell(0.95, 1.0, 0.16, 0.8, 0.0);

/// The three spells a day goes round, and what the evening before calls it.
fn day_of(day: u32) -> ([Weather; 3], &'static str) {
    let mixed = day.wrapping_mul(2_654_435_761) >> 16;
    match mixed % 10 {
        // The soil dries faster on these.
        _ if farm::breezy(day) => ([BREEZY, BREEZY, CLEAR], "A breezy day"),
        // The first days are dry, so that the can is learned.
        0..=3 if day > 3 => ([RAIN, SHOWER, RAIN], "Rain"),
        4 if day > 3 => ([MIST, CLEAR, MIST], "Morning mist"),
        _ => ([CLEAR, CLEAR, BREEZY], "Clear skies"),
    }
}

/// What the sky will do on `day`, for the evening before.
pub(crate) fn forecast(day: u32) -> &'static str {
    match day_of(day).1 {
        "Rain" if winter() => "Snow",
        name => name,
    }
}

/// Whether the Season switch is on, as last read by [`season`].
static AUTUMN: AtomicBool = AtomicBool::new(false);

pub(crate) fn autumn() -> bool {
    AUTUMN.load(Ordering::Relaxed)
}

static WINTER: AtomicBool = AtomicBool::new(false);

/// The one place that says it is winter, so that a calendar can take over from the switch.
pub(crate) fn winter() -> bool {
    WINTER.load(Ordering::Relaxed)
}

/// Reads the switch: the Settings box on the page, or `ORCHARD_WINTER` without one.
fn season(
    farm: Option<Res<farm::Farm>>,
    #[cfg(not(target_arch = "wasm32"))] settings: Res<crate::desktop_settings::Settings>,
) {
    TODAY.store(farm.map_or(0, |farm| farm.day()), Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let on = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-winter"))
        .is_some_and(|choice| choice == "on");
    #[cfg(not(target_arch = "wasm32"))]
    let on = settings.season == 2;
    WINTER.store(on, Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let autumn = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-autumn"))
        .is_some_and(|choice| choice == "on");
    #[cfg(not(target_arch = "wasm32"))]
    let autumn = settings.season == 1;
    AUTUMN.store(autumn && !on, Ordering::Relaxed);
}

/// The same spell in winter: what would have been rain falls as thicker snow.
fn wintered(weather: Weather) -> Weather {
    Weather {
        rain: 0.0,
        cloud: weather.cloud.max(0.3),
        snow: 0.55 + weather.rain / DRIZZLE.rain * 0.45,
        ..weather
    }
}

pub(crate) fn at(time: f32) -> Weather {
    if winter() {
        wintered(of_spell(time))
    } else {
        of_spell(time)
    }
}

fn of_spell(time: f32) -> Weather {
    match TODAY.load(Ordering::Relaxed) {
        0 => turning(&SPELLS, time),
        day => turning(&day_of(day).0, time),
    }
}

fn turning(round: &[Weather], time: f32) -> Weather {
    let spells = time.max(0.0) / SPELL;
    let index = spells as usize % round.len();
    let (from, to) = (round[index], round[(index + 1) % round.len()]);
    let turn = ((spells.fract() * SPELL - (SPELL - TURN)) / TURN).clamp(0.0, 1.0);
    let turn = turn * turn * (3.0 - 2.0 * turn);
    let mix = |a: f32, b: f32| a + (b - a) * turn;
    Weather {
        swell: mix(from.swell, to.swell),
        wind: mix(from.wind, to.wind),
        rain: mix(from.rain, to.rain),
        cloud: mix(from.cloud, to.cloud),
        mist: mix(from.mist, to.mist),
        snow: 0.0,
    }
}

/// How wet the ground still is: it soaks at once and dries over most of a minute.
fn wet(time: f32) -> f32 {
    (0..10)
        .map(|back| {
            let ago = back as f32 * 5.0;
            at((time - ago).rem_euclid(3600.0)).rain / DRIZZLE.rain * (1.0 - ago / 50.0)
        })
        .fold(0.0, f32::max)
        .min(1.0)
}

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Sky {
    /// x: seconds. y: mist.
    look: Vec4,
}

impl FullscreenMaterial for Sky {
    fn fragment_shader() -> ShaderRef {
        "shaders/weather.wesl".into()
    }
}

/// Mist, sea state and wet scenery.
fn sky(
    farm: Res<farm::Farm>,
    time: Res<Time>,
    mut commands: Commands,
    mut cameras: Query<(Entity, Option<&mut Sky>), With<YardCamera>>,
    seas: Query<&MeshMaterial3d<farm::Water>>,
    mut waters: ResMut<Assets<farm::Water>>,
    mut painted: ResMut<Assets<Painted>>,
    mut meadows: ResMut<Assets<crate::world::Meadow>>,
    mut lying: Local<f32>,
) {
    let now = time.elapsed_secs_wrapped();
    let weather = at(now);
    if let Ok(handle) = seas.single() {
        let sea = Vec4::new(weather.swell, weather.rain, weather.cloud, 0.0);
        if waters.get(&handle.0).is_some_and(|w| w.weather != sea)
            && let Some(mut water) = waters.get_mut(&handle.0)
        {
            water.weather = sea;
        }
    }
    // Rounded, so the scenery is only repainted when the change could be seen.
    let soaked = Vec4::new((wet(now) * 40.0).round() / 40.0, 0.0, 0.0, 0.0);
    // The land turns white, and clears again, over a few seconds.
    let season = f32::from(winter());
    let step = time.delta_secs() / WHITENING;
    *lying += (season - *lying).clamp(-step, step);
    let hidden = farm.is_diving() || farm.is_indoors();
    let snow = if hidden {
        0.0
    } else {
        (*lying * 40.0).round() / 40.0
    };
    // Cloud shadows drift over the land whenever the sky holds cloud, a little even on a fair day.
    let shade = if hidden {
        0.0
    } else {
        ((0.25 + weather.cloud * 1.2) * 40.0).round() / 40.0
    };
    crate::world::soak(&mut meadows, soaked.x, snow, shade);
    let stale: Vec<_> = painted
        .iter()
        .filter(|(_, paint)| {
            paint.extension.wet.x != soaked.x
                || paint.extension.snow.x != snow
                || paint.extension.snow.y != shade
        })
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut paint) = painted.get_mut(id) {
            paint.extension.wet.x = soaked.x;
            paint.extension.snow.x = snow;
            paint.extension.snow.y = shade;
        }
    }
    let look = Vec4::new(now, weather.mist, 0.0, 0.0);
    let fair = weather.mist < 0.001 || farm.is_diving() || farm.is_indoors();
    for (camera, sky) in &mut cameras {
        match (fair, sky) {
            (false, Some(mut sky)) => sky.look = look,
            (false, None) => {
                commands.entity(camera).insert(Sky { look });
            }
            (true, Some(_)) => {
                commands.entity(camera).remove::<Sky>();
            }
            (true, None) => (),
        }
    }
}

#[derive(Component)]
struct Rain;

fn spawn_rain(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Rain,
        Mesh3d::default(),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })),
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
        bevy::camera::visibility::NoFrustumCulling,
    ));
}

// Each metre of ground has its own clock. Moving the camera only changes which cells we draw.
fn drop_at(cell: IVec2, now: f32) -> Vec3 {
    let mut seed = (cell.x as u32).wrapping_mul(73856093) ^ (cell.y as u32).wrapping_mul(19349663);
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.0
    };
    let cycle = now * (1.15 + sample() * 0.4) + sample();
    let phase = cycle.fract();
    let x = (sample() + cycle.floor() * 0.618).fract();
    let z = (sample() + cycle.floor() * 0.414).fract();
    Vec3::new(
        cell.x as f32 + x - phase * 0.58,
        (1.0 - phase) * 5.0,
        cell.y as f32 + z,
    )
}

/// A flake's own place in the air above its metre of ground: it sinks slowly and sways.
fn flake_at(cell: IVec2, now: f32) -> Vec3 {
    let mut seed =
        (cell.x as u32).wrapping_mul(83492791) ^ (cell.y as u32).wrapping_mul(2654435761);
    let mut sample = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.0
    };
    let cycle = now * (0.14 + sample() * 0.08) + sample();
    let phase = cycle.fract();
    let x = (sample() + cycle.floor() * 0.618).fract();
    let z = (sample() + cycle.floor() * 0.414).fract();
    let sway = (now * (0.7 + sample()) + sample() * 6.3).sin() * 0.22;
    Vec3::new(
        cell.x as f32 + x + sway,
        (1.0 - phase) * 5.0,
        cell.y as f32 + z,
    )
}

fn drizzle(
    farm: Res<farm::Farm>,
    time: Res<Time>,
    camera: Query<&Transform, With<YardCamera>>,
    mut rain: Query<(&mut Mesh3d, &mut Visibility), With<Rain>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Ok((mut handle, mut visibility)) = rain.single_mut() else {
        return;
    };
    let now = time.elapsed_secs_wrapped();
    let weather = at(now);
    let snowing = weather.snow > 0.0;
    let strength = if snowing {
        weather.snow
    } else {
        weather.rain / DRIZZLE.rain
    };
    if strength < 0.001 || farm.is_diving() || farm.is_indoors() {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    }
    let Ok(view) = camera.single() else { return };
    let forward = view.forward().as_vec3();
    let center = (view.translation - forward * ((view.translation.y - 2.5) / forward.y))
        .xz()
        .floor()
        .as_ivec2();
    let side = view.right().as_vec3() * 0.009;
    let mut points = Vec::with_capacity(48 * 48 * 3);
    let mut colors = Vec::with_capacity(points.capacity());
    let up = view.up().as_vec3();
    for z in -24..24 {
        for x in -24..24 {
            if snowing {
                let at = flake_at(center + IVec2::new(x, z), now);
                let size = 0.022 + 0.014 * (x * 7 + z * 13).rem_euclid(5) as f32 / 4.0;
                let (across, along) = (view.right().as_vec3() * size, up * size);
                let alpha = strength * 0.85 * (5.0 - at.y).min(1.0) * at.y.min(1.0);
                let [a, b, c, d] = [at - across, at - along, at + across, at + along];
                for point in [a, b, c, a, c, d] {
                    points.push(point.to_array());
                    colors.push([0.95, 0.97, 1.0, alpha]);
                }
                continue;
            }
            let tip = drop_at(center + IVec2::new(x, z), now);
            let tail = tip + Vec3::new(0.024, 0.21, 0.0);
            let alpha = strength * 0.24 * (5.0 - tip.y).min(1.0);
            for (point, opacity) in [(tip - side, alpha), (tip + side, alpha), (tail, 0.0)] {
                points.push(point.to_array());
                colors.push([0.68, 0.81, 0.89, opacity]);
            }
        }
    }
    if handle.0 == Handle::default() {
        handle.0 = meshes.add(Mesh::new(
            bevy::mesh::PrimitiveTopology::TriangleList,
            default(),
        ));
    }
    let mut mesh = meshes.get_mut(&handle.0).unwrap();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    visibility.set_if_neq(Visibility::Inherited);
}

pub(crate) struct Skies;

impl Plugin for Skies {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<Sky>::default())
            .add_systems(PreUpdate, season)
            .add_systems(
                OnEnter(crate::startup::Session::Yard),
                spawn_rain.run_if(crate::aside::first_visit),
            )
            .add_systems(
                Update,
                farm::Farm::rain_water
                    .after(farm::interact)
                    .before(farm::autosave)
                    .in_set(crate::startup::YardSystems)
                    .run_if(crate::startup::playing),
            )
            .add_systems(
                Update,
                sky.after(farm::interact)
                    .in_set(crate::startup::YardSystems),
            )
            .add_systems(PostUpdate, drizzle.in_set(crate::startup::YardSystems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_fall_in_world_space_and_reset_over_the_ground() {
        let cell = IVec2::new(-8, 3);
        let start = drop_at(cell, 200.0);
        let next = drop_at(cell, 200.01);
        assert!(next.y < start.y && next.x < start.x);
        assert_eq!(start.z, next.z);
        assert_ne!(start.z, drop_at(cell, 201.0).z);
        assert_eq!(DRIZZLE.mist, 0.0);
    }

    #[test]
    fn a_rainy_day_never_dries_up_and_the_others_never_rain() {
        let mut rainy = 0;
        for day in 1..200 {
            let rains = day_of(day).1 == "Rain";
            rainy += u32::from(rains);
            assert!(!rains || day > 3 && !farm::breezy(day));
            for step in 0..60 {
                let rain = turning(&day_of(day).0, step as f32 * 10.0).rain;
                assert_eq!(rain > 0.01, rains, "day {day}");
            }
        }
        assert!((30..80).contains(&rainy), "{rainy}");
    }

    #[test]
    fn winter_snows_and_never_rains() {
        for spell in SPELLS {
            let cold = wintered(spell);
            assert_eq!(cold.rain, 0.0);
            assert!((0.5..=1.0).contains(&cold.snow), "{}", cold.snow);
            assert!(cold.cloud >= spell.cloud);
        }
    }

    #[test]
    fn spells_turn_smoothly_and_the_cycle_closes_with_the_clock() {
        assert_eq!(at(0.0), CLEAR);
        assert_eq!(at(SPELL), BREEZY);
        assert_eq!(at(SPELL * 2.0), DRIZZLE);
        assert_eq!(wet(SPELL), 0.0);
        assert_eq!(wet(SPELL * 2.0), 1.0);
        // Still damp after the drizzle has passed.
        assert!((0.05..1.0).contains(&wet(SPELL * 3.0 + 25.0)));
        assert_eq!(at(3600.0), CLEAR);
        let mut last = at(0.0);
        for step in 1..36_000 {
            let now = at(step as f32 * 0.1);
            assert!((now.swell - last.swell).abs() < 0.02);
            last = now;
        }
    }
}
