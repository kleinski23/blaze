//! The hour of the day, and the fires that take over as it fades.

use bevy::{
    camera::visibility::NoFrustumCulling,
    color::Alpha,
    light::NotShadowCaster,
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
};

use super::fire::{self, Fire};
use crate::{
    farm::Farm,
    grain::{self, Painted},
    visual::{Piece, Shape::*, VisualAssets, Visuals},
};

#[derive(Resource, Default)]
pub(crate) struct Daylight {
    pub(crate) sun: f32,
    pub(crate) hours_per_second: f32,
    pub(crate) night: bool,
    pub(crate) minute: u32,
    /// How far the lamps have taken over from the sun, 0 to 1.
    pub(crate) late: f32,
}

impl Daylight {
    pub(crate) const SUNRISE: u32 = 360;
    pub(crate) const SUNSET: u32 = 1200;

    pub(crate) fn sample(minute: u32, cloud: f32, eclipse: bool, hours_per_second: f32) -> Self {
        let fraction =
            (minute as f32 - Self::SUNRISE as f32) / (Self::SUNSET - Self::SUNRISE) as f32;
        let elevation = (fraction * std::f32::consts::PI).sin().max(0.0);
        let sun = if (Self::SUNRISE..Self::SUNSET).contains(&minute) {
            elevation * (1.0 - cloud.clamp(0.0, 1.0) * 0.8) * if eclipse { 0.1 } else { 1.0 }
        } else {
            0.0
        };
        Self {
            sun,
            hours_per_second,
            minute,
            late: 0.0,
            night: !(Self::SUNRISE..Self::SUNSET).contains(&minute),
        }
    }
}

/// Seconds of warm daylight each morning before the sun starts to set.
const GOLDEN: f32 = 150.0;
/// Seconds the sunset takes to turn into dusk, which holds until the day is ended.
const FADE: f32 = 120.0;

/// The minute of the day on the HUD clock, in ten-minute steps: the golden hours run
/// from 6 AM to 5 PM, sunset lands on 8 PM, and night creeps on until the day is ended.
fn clock_minutes(since_morning: f32) -> u32 {
    let minutes = if since_morning <= GOLDEN {
        360.0 + since_morning / GOLDEN * 660.0
    } else if since_morning <= GOLDEN + FADE {
        1020.0 + (since_morning - GOLDEN) / FADE * 180.0
    } else {
        1200.0 + (since_morning - GOLDEN - FADE) * 1.5
    };
    (minutes.clamp(360.0, 1439.0) as u32) / 10 * 10
}

/// The minute of the day the sky and HUD clock show.
pub(crate) fn minutes(since_morning: f32) -> u32 {
    held_time().map_or_else(|| clock_minutes(since_morning), |(minutes, _)| minutes)
}

/// Which painted sky sits in the clock.
#[cfg(any(target_arch = "wasm32", test))]
fn phase(minutes: u32) -> &'static str {
    match minutes {
        0..420 => "sunrise",
        420..660 => "morning",
        660..780 => "noon",
        780..1020 => "afternoon",
        1020..1110 => "sunset",
        1110..1200 => "evening",
        1200..1380 => "night",
        _ => "midnight",
    }
}

/// Where the campfire burns, on the green between the house and the shop.
pub(crate) fn campfire_at() -> Vec2 {
    super::town::structure("campfire")
}
/// The great oak.
pub(crate) fn camp_oak() -> Vec2 {
    super::town::structure("oak")
}
/// The swept-earth lawn that carries the camp south from the fire, leaving a clear plot
/// for a house between the south bench and the west path.
pub(crate) fn camp_lawn() -> Vec2 {
    campfire_at() + Vec2::new(0.15, 2.65)
}
pub(crate) const CAMP_LAWN_RADII: Vec2 = Vec2::new(3.15, 2.45);
/// How far the camp's open ground, and anything within `margin` of it, reaches from `at`.
pub(crate) fn camp_covers(at: Vec2, margin: f32) -> bool {
    let lawn = (at - camp_lawn()) / (CAMP_LAWN_RADII + Vec2::splat(margin));
    at.distance(campfire_at()) < 2.78 + margin || lawn.length_squared() < 1.0
}

/// About how many metres `at` lies inside the camp's open ground, less than none outside it.
pub(crate) fn camp_depth(at: Vec2) -> f32 {
    let lawn = (at - camp_lawn()) / CAMP_LAWN_RADII;
    (2.78 - at.distance(campfire_at())).max((1.0 - lawn.length()) * CAMP_LAWN_RADII.min_element())
}

/// Whether `at` lies on the camping ground, old circle and southern lawn together.
pub(crate) fn in_camp(at: Vec2) -> bool {
    camp_covers(at, 0.0)
}

/// How far the day has slid from golden afternoon (0) to dusk (1).
fn dusk(since_morning: f32) -> f32 {
    let t = ((since_morning - GOLDEN) / FADE).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Golden afternoon, then sunset, then a blue dusk.
fn blend(dusk: f32, [day, set, night]: [Vec3; 3]) -> Vec3 {
    if dusk < 0.5 {
        day.lerp(set, dusk * 2.0)
    } else {
        set.lerp(night, dusk * 2.0 - 1.0)
    }
}

/// How the world is lit at one time of day.
#[derive(Clone, Copy)]
pub(super) struct Sky {
    sun: Vec3,
    lux: f32,
    /// Where the sun stands: its height, then the side it shines from.
    pub(super) angle: (f32, f32),
    ambient: Vec3,
    brightness: f32,
    air: Vec3,
    /// How far the lamps have taken over from the sun.
    late: f32,
}

impl Sky {
    /// Along the day's own slide from golden afternoon (0) to dusk (1).
    fn at(late: f32) -> Self {
        Self {
            sun: blend(
                late,
                [
                    Vec3::new(1.0, 0.91, 0.76),
                    Vec3::new(1.0, 0.64, 0.46),
                    Vec3::new(0.48, 0.60, 1.0),
                ],
            ),
            lux: 8_000.0 + (2_000.0 - 8_000.0) * late,
            // The sun sinks, and every shadow lengthens with it.
            angle: (-0.78 + 0.30 * late, -0.80 + 0.15 * late),
            ambient: blend(
                late,
                [
                    Vec3::new(0.66, 0.70, 1.0),
                    Vec3::new(0.66, 0.60, 1.0),
                    Vec3::new(0.46, 0.55, 1.0),
                ],
            ),
            brightness: 950.0 - 760.0 * late,
            air: blend(
                late,
                [
                    Vec3::new(0.62, 0.68, 0.62),
                    Vec3::new(0.66, 0.45, 0.38),
                    Vec3::new(0.10, 0.13, 0.24),
                ],
            ),
            late,
        }
    }
}

/// The times of day Settings can hold the sky at, in the order the page lists them after
/// "Auto", each with the minute the HUD clock shows.
pub(super) fn times() -> [(&'static str, u32, Sky); 8] {
    [
        (
            "Sunrise",
            360,
            Sky {
                sun: Vec3::new(1.0, 0.66, 0.60),
                lux: 6_500.0,
                angle: (-0.42, 0.70),
                ambient: Vec3::new(0.86, 0.72, 0.94),
                brightness: 230.0,
                air: Vec3::new(0.80, 0.62, 0.62),
                late: 0.3,
            },
        ),
        (
            "Morning",
            540,
            Sky {
                sun: Vec3::new(1.0, 0.95, 0.86),
                lux: 7_600.0,
                angle: (-0.72, 0.45),
                ambient: Vec3::new(0.68, 0.75, 1.0),
                brightness: 950.0,
                air: Vec3::new(0.64, 0.74, 0.76),
                late: 0.0,
            },
        ),
        (
            "Noon",
            720,
            Sky {
                sun: Vec3::new(1.0, 0.98, 0.94),
                lux: 8_800.0,
                angle: (-1.25, -0.20),
                ambient: Vec3::new(0.76, 0.83, 1.0),
                brightness: 1_000.0,
                air: Vec3::new(0.62, 0.75, 0.82),
                late: 0.0,
            },
        ),
        ("Afternoon", 900, Sky::at(0.0)),
        ("Sunset", 1050, Sky::at(0.5)),
        ("Evening", 1140, Sky::at(0.75)),
        ("Night", 1260, Sky::at(1.0)),
        (
            "Midnight",
            1430,
            Sky {
                sun: Vec3::new(0.40, 0.50, 1.0),
                lux: 1_100.0,
                ambient: Vec3::new(0.36, 0.44, 0.95),
                brightness: 120.0,
                air: Vec3::new(0.05, 0.07, 0.15),
                ..Sky::at(1.0)
            },
        ),
    ]
}

/// The time picked on the page: `None` lets the day run.
fn held_time() -> Option<(u32, Sky)> {
    #[cfg(target_arch = "wasm32")]
    let choice: Option<usize> = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-time"))
        .and_then(|choice| choice.parse().ok());
    // Natively there is no Settings panel; the choice comes from the environment.
    #[cfg(not(target_arch = "wasm32"))]
    let choice: Option<usize> = std::env::var("ORCHARD_TIME")
        .ok()
        .and_then(|choice| choice.parse().ok());
    let (_, minutes, sky) = times().get(choice?.checked_sub(1)?).copied()?;
    Some((minutes, sky))
}

fn color(rgb: Vec3) -> Color {
    Color::srgb(rgb.x, rgb.y, rgb.z)
}

#[derive(Component)]
pub(crate) struct Sun;

/// A local source of warm light.
#[derive(Component)]
pub(crate) struct Glow {
    lumens: f32,
    fire: bool,
    /// Lays a pool of light on the ground once it is night.
    pool: bool,
    /// Throws shadows once the sun no longer drowns them.
    shadows: bool,
}

impl Glow {
    /// A lamp that gives `lumens` at night.
    pub(crate) fn lamp(lumens: f32) -> Self {
        Self {
            lumens,
            fire: false,
            pool: false,
            shadows: false,
        }
    }
}

/// How many times brighter a lantern's pool is at night than its glow at dusk, and how far it
/// reaches at each. It has the moon to outshine, which is weaker in Low, where reach also costs more.
const POOL: f32 = 5.0;
const POOL_LOW: f32 = 4.2;
const DUSK_REACH: f32 = 5.5;
const POOL_REACH: f32 = 7.0;

/// How far a lantern has gone from its glow at dusk to its pool at night.
fn pooled(late: f32) -> f32 {
    let share = ((late - 0.5) / 0.4).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// The harbour's lanterns, which hang closer together.
pub(crate) fn small_lantern() -> (Glow, PointLight) {
    let (glow, light) = lantern();
    let lumens = glow.lumens * 0.4;
    (Glow { lumens, ..glow }, light)
}

/// The light of a lantern post: warm, wide and bright enough to lay a pool of light on
/// the planks under it. The path lamps and the port's gate and post lanterns use this,
/// so the port is lit as brightly as the yard.
pub(crate) fn lantern() -> (Glow, PointLight) {
    (
        Glow {
            lumens: 70_000.0,
            fire: false,
            pool: true,
            shadows: false,
        },
        PointLight {
            color: Color::srgb(1.0, 0.66, 0.33),
            range: DUSK_REACH,
            radius: 0.18,
            ..default()
        },
    )
}

/// Light thrown back onto the farmer from the side they are seen from, so that their face reads
/// under their hair and they do not sink into the night.
#[derive(Component)]
pub(crate) struct Fill;

/// Full only: Low weighs every light for every pixel.
pub(crate) fn fill(
    mut commands: Commands,
    farm: Res<Farm>,
    lit: Res<Daylight>,
    player: Query<&GlobalTransform, With<crate::character::Player>>,
    camera: Query<&GlobalTransform, With<super::YardCamera>>,
    mut fills: Query<(&mut Transform, &mut PointLight), With<Fill>>,
) {
    if crate::quality::low() {
        return;
    }
    let (Ok(player), Ok(camera)) = (player.single(), camera.single()) else {
        return;
    };
    let Ok((mut place, mut light)) = fills.single_mut() else {
        commands.spawn((
            Fill,
            PointLight {
                color: Color::srgb(1.0, 0.93, 0.84),
                range: 3.2,
                radius: 0.3,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
        ));
        return;
    };
    let toward = (camera.back().as_vec3() * Vec3::new(1.0, 0.35, 1.0)).normalize_or_zero();
    place.translation = player.translation() + Vec3::Y * 1.15 + toward * 1.5;
    light.intensity = if farm.is_indoors() || farm.is_diving() {
        0.0
    } else {
        26_000.0 + (15_000.0 - 26_000.0) * (1.0 - lit.sun)
    };
}

/// The materials that change with the hour and the flicker of the fire.
#[derive(Resource)]
pub(crate) struct Embers {
    pub(super) fire: Handle<Fire>,
    pub(super) glass: Handle<Painted>,
}

/// The soft bloom about a lantern at `at`, `width` across.
pub(crate) fn halo(
    meshes: &mut Assets<Mesh>,
    embers: &Embers,
    at: Vec3,
    width: f32,
) -> impl Bundle {
    (
        Mesh3d(meshes.add(fire::haloes(std::iter::once((at, width))))),
        MeshMaterial3d(embers.fire.clone()),
        Transform::default(),
        NotShadowCaster,
        NoFrustumCulling,
    )
}

/// The campfire's own flames, `size` against it, for a fireplace whose logs lie at `at`.
pub(crate) fn hearth_fire(
    meshes: &mut Assets<Mesh>,
    embers: &Embers,
    at: Transform,
    size: f32,
) -> impl Bundle {
    (
        Mesh3d(meshes.add(fire::grate(size))),
        MeshMaterial3d(embers.fire.clone()),
        at,
        NotShadowCaster,
        NoFrustumCulling,
    )
}

/// Lamp glass: dim amber by day, glowing once the light goes.
fn glass(dusk: f32) -> Color {
    let lit = Vec3::new(0.50, 0.30, 0.10).lerp(Vec3::new(6.0, 3.1, 0.95), dusk);
    Color::LinearRgba(LinearRgba::rgb(lit.x, lit.y, lit.z))
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn hour(
    time: Res<Time>,
    farm: Res<Farm>,
    mut daylight: ResMut<Daylight>,
    mut morning: Local<Option<(u32, f32)>>,
    mut suns: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut vignette: ResMut<crate::grade::Vignette>,
    mut sky: ResMut<ClearColor>,
    mut glows: Query<(&mut PointLight, &Glow, &mut Transform, &mut Visibility), Without<Sun>>,
    mut hazes: Query<
        (&Transform, &mut DistanceFog),
        (With<super::YardCamera>, Without<Sun>, Without<Glow>),
    >,
    embers: Option<Res<Embers>>,
    mut fires: ResMut<Assets<Fire>>,
    mut painted: ResMut<Assets<Painted>>,
) {
    let now = time.elapsed_secs();
    let day = farm.day();
    let start = match *morning {
        Some((seen, start)) if seen == day => start,
        _ => {
            *morning = Some((day, now));
            now
        }
    };
    let held = held_time();
    let lit_by = held.map_or_else(|| Sky::at(dusk(now - start)), |(_, sky)| sky);
    let late = lit_by.late;
    let dark = crate::farm::eclipse(day, minutes(now - start));
    let (dim, copper) = if dark {
        (0.3, Vec3::new(1.0, 0.6, 0.4))
    } else {
        (1.0, Vec3::ONE)
    };
    #[cfg(target_arch = "wasm32")]
    update_clock(held.map_or_else(|| clock_minutes(now - start), |(minutes, _)| minutes));
    let weather = crate::weather::at(time.elapsed_secs_wrapped());
    let minute = minutes(now - start);
    *daylight = Daylight::sample(
        minute,
        weather.cloud,
        dark,
        if now - start < GOLDEN {
            660.0 / 60.0 / GOLDEN
        } else {
            0.025
        },
    );
    daylight.late = late;
    // Winter light is cooler, and the white ground throws more of it back.
    let cold = f32::from(crate::weather::winter());
    // Full has the blue of the sky itself in the shadows, so there the light keeps its warmth.
    let frost = if crate::quality::low() {
        Vec3::new(0.84, 0.94, 1.14)
    } else {
        Vec3::new(0.90, 0.97, 1.12)
    };
    let chill = |rgb: Vec3| rgb * Vec3::ONE.lerp(frost, cold);
    let overcast =
        |rgb: Vec3| chill(rgb.lerp(Vec3::splat(rgb.element_sum() / 3.0), weather.cloud * 0.7));

    // Full lights by the sky as well, which wants a stronger sun to set against it.
    // Its moon is strong enough to find the way by.
    let strong = if crate::quality::low() {
        1.0
    } else {
        1.3 + 1.9 * late * late
    };
    for (mut sun, mut transform) in &mut suns {
        // Indoors it goes from daylight through gold to a dim moon, and leaves the evening to the
        // lamps. `grain.wesl` takes the colour and strength of what falls in at the windows from it.
        if farm.is_indoors() {
            let (from, to, share) = if late < 0.5 {
                (
                    Vec3::new(1.0, 0.93, 0.80),
                    Vec3::new(1.0, 0.74, 0.46),
                    late * 2.0,
                )
            } else {
                (
                    Vec3::new(1.0, 0.74, 0.46),
                    Vec3::new(0.52, 0.66, 1.0),
                    late * 2.0 - 1.0,
                )
            };
            sun.color = color(from.lerp(to, share));
            sun.illuminance =
                (5_200.0 + (650.0 - 5_200.0) * late) * (1.0 - 0.4 * weather.cloud * (1.0 - late));
            transform.rotation = Quat::from_euler(EulerRot::XYZ, -1.0, 0.45, 0.0);
            continue;
        }
        // Under water the light falls straight and green-blue, whatever the hour.
        if farm.is_diving() {
            sun.color = Color::srgb(0.66, 0.93, 1.0);
            sun.illuminance = 9_000.0;
            transform.rotation = Quat::from_euler(EulerRot::XYZ, -1.1, -0.35, 0.0);
            continue;
        }
        // The dock faces away from the sunset. Show paint in consistent daylight.
        if farm.boat_camera().is_some() {
            sun.color = Color::srgb(1.0, 0.94, 0.86);
            sun.illuminance = 9_500.0;
            transform.rotation = Transform::from_xyz(6.0, 7.0, 1.0)
                .looking_at(Vec3::ZERO, Vec3::Y)
                .rotation;
            continue;
        }
        // A low sun turns gold in Full, where the grass would go grey under pink.
        let low_sun = 4.0 * lit_by.late * (1.0 - lit_by.late);
        let gold = if crate::quality::low() {
            Vec3::ONE
        } else {
            Vec3::ONE.lerp(Vec3::new(1.0, 1.14, 0.88), low_sun)
        };
        sun.color = color(overcast(lit_by.sun * gold) * copper);
        let (angle, share) = if crate::quality::low() {
            (lit_by.angle, 1.0)
        } else {
            moonrise(lit_by.late, lit_by.angle)
        };
        sun.illuminance = lit_by.lux * (1.0 - 0.55 * weather.cloud) * dim * strong * share;
        transform.rotation = Quat::from_euler(EulerRot::XYZ, angle.0, angle.1, 0.0);
    }
    vignette.0 = if farm.is_indoors() {
        0.22 + 0.14 * late
    } else if farm.is_diving() {
        0.10
    } else {
        0.12 + 0.16 * late
    };
    ambient.color = color(chill(lit_by.ambient) * copper);
    ambient.brightness = lit_by.brightness * if dark { 0.55 } else { 1.0 };
    if !crate::quality::low() {
        // Snow throws a plain white light back into the shadows.
        let white = Vec3::new(0.84, 0.88, 1.0);
        ambient.color = color(chill(lit_by.ambient.lerp(white, cold * 0.8)) * copper);
        ambient.brightness *= 1.0 + 1.3 * late * late;
    }
    if farm.is_diving() {
        ambient.color = Color::srgb(0.45, 0.78, 0.95);
        ambient.brightness = 420.0;
    }
    if farm.is_indoors() {
        ambient.color = color(Vec3::new(0.94, 0.88, 0.82).lerp(Vec3::new(0.56, 0.62, 0.92), late));
        ambient.brightness = 210.0 + (105.0 - 210.0) * late;
    }
    sky.0 = if farm.is_indoors() {
        Color::srgb(0.10, 0.08, 0.07)
    } else if farm.is_diving() {
        Color::srgb(0.17, 0.40, 0.46)
    } else {
        color(overcast(lit_by.air) * copper * dim * (1.0 - 0.35 * weather.cloud))
    };
    // Far ground fades toward the colour of the air, more so in mist: it parts the layers of the
    // overview and hides what pops in at the edge.
    let thin = farm.is_indoors() || farm.is_diving();
    for (transform, mut haze) in &mut hazes {
        let reach = transform.translation.y / (-transform.forward().y).max(0.25);
        haze.color = sky.0.with_alpha(if thin {
            0.0
        } else {
            0.12 + 0.25 * weather.mist
        });
        haze.falloff = FogFalloff::Linear {
            start: reach * 1.15,
            end: reach * (2.4 - 0.8 * weather.mist),
        };
    }
    let calm = crate::farm::calm();
    let unrest = if calm { 0.2 } else { 1.0 };
    let burn = 1.0 + (fire::flicker(now, 0.0) - 1.0) * unrest;
    let faint = if crate::quality::low() && !dark {
        low_faint(late)
    } else {
        1.0
    };
    for (mut light, glow, mut transform, mut shown) in &mut glows {
        // Faint beside the sun, then the main thing you see by.
        if glow.fire {
            let shaded = if crate::quality::low() {
                0.0
            } else if dark {
                1.0
            } else {
                shaded_share(late)
            };
            let lumens = if glow.shadows {
                glow.lumens * shaded
            } else {
                glow.lumens + FIRE_SHADED * (1.0 - shaded)
            };
            light.intensity = lumens * (0.45 + 0.55 * late) * burn;
            // Indoors the hearth has the one shadow map WebGL 2 allows.
            light.shadow_maps_enabled = glow.shadows && shaded > 0.0 && !farm.is_indoors();
            transform.translation = heart() + fire::lean(now) * unrest;
        } else {
            light.intensity = glow.lumens * (0.15 * faint + 0.85 * late);
            if glow.pool {
                let (bright, reach) = if crate::quality::low() {
                    (POOL_LOW, DUSK_REACH)
                } else {
                    (POOL, POOL_REACH)
                };
                // Snow shows far more of it than grass does.
                let bright = bright * (1.0 - 0.55 * cold);
                light.intensity *= 1.0 + (bright - 1.0) * pooled(late);
                light.range = DUSK_REACH + (reach - DUSK_REACH) * pooled(late);
            }
            if crate::quality::low() {
                // Even a dark lamp is weighed for every pixel in its reach. Hidden ones are not.
                shown.set_if_neq(if light.intensity > 0.0 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
    let Some(embers) = embers else {
        return;
    };
    let look = Vec4::new(late, f32::from(calm), burn, farm.on_the_fire());
    if let Some(mut flames) = fires.get_mut(&embers.fire) {
        flames.look = look;
    }
    // Only as it changes: taking a material mutably uploads it again.
    let lit = glass((late * 50.0).round() / 50.0);
    if painted
        .get(&embers.glass)
        .is_some_and(|pane| pane.base.base_color != lit)
        && let Some(mut pane) = painted.get_mut(&embers.glass)
    {
        pane.base.base_color = lit;
    }
}

#[cfg(target_arch = "wasm32")]
fn update_clock(minutes: u32) {
    let Some(doc) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let (Some(clock), Some(timer)) = (
        doc.get_element_by_id("farm-clock"),
        doc.get_element_by_id("farm-clock-time"),
    ) else {
        return;
    };
    let stamp = minutes.to_string();
    if clock.get_attribute("data-minutes").as_deref() == Some(&stamp) {
        return;
    }
    let _ = clock.set_attribute("data-minutes", &stamp);
    let _ = clock.set_attribute("data-phase", phase(minutes));
    let (hour, minute) = (minutes / 60, minutes % 60);
    let half = if hour < 12 { "AM" } else { "PM" };
    timer.set_text_content(Some(&format!(
        "{}:{minute:02} {half}",
        (hour + 11) % 12 + 1
    )));
}

/// The part of the campfire's light that throws shadows, and the part that does not. Most of it
/// casts none, so what shadows the rest throws stay faint.
const FIRE_SHADED: f32 = 36_000.0;
const FIRE_PLAIN: f32 = 90_000.0;

/// Where the light stands and how much of it there is. The sun goes down on one side and the moon
/// comes up on the other, so night has shadows of its own. They change over while both are faint.
fn moonrise(late: f32, sun: (f32, f32)) -> ((f32, f32), f32) {
    const CHANGE: f32 = 0.82;
    // High, so that a shadow stays by whatever throws it: low and across the farm, the dock's sign
    // left a black patch on the grass far from its posts. This side meets that sign nearly edge on.
    const MOON: (f32, f32) = (-1.0, -0.35);
    // It lights the ground more squarely from there, and is not to drown the lamps.
    const MOONLIGHT: f32 = 0.42;
    let share = ((late - CHANGE).abs() / 0.14).clamp(0.0, 1.0);
    if late > CHANGE {
        (MOON, share * MOONLIGHT)
    } else {
        (sun, share)
    }
}

/// How much of `FIRE_SHADED` throws shadows. By day the sun drowns them, and their six maps cost
/// over 400 draws a frame, so the plain light carries it all. It is handed over as dusk begins.
fn shaded_share(late: f32) -> f32 {
    (late / 0.15).clamp(0.0, 1.0)
}

/// How much of their daytime glow Low leaves the lamps. The sun drowns it at noon, so there they
/// are put out, and it comes back as dusk begins.
fn low_faint(late: f32) -> f32 {
    (late / 0.1).clamp(0.0, 1.0)
}

/// The open fire and the grill, from the middle of the long pit.
const FIRE_AT: Vec2 = Vec2::new(-0.55, 0.0);
/// The soup pot hangs over the open fire.
pub(crate) const POT_AT: Vec2 = FIRE_AT;
pub(crate) const GRILL_AT: Vec2 = Vec2::new(0.65, 0.0);
/// Where the light of the campfire sits.
fn heart() -> Vec3 {
    let fire = campfire_at();
    Vec3::new(fire.x + FIRE_AT.x, 0.85, fire.y + FIRE_AT.y)
}

/// A campfire with log seats, and lantern posts along the paths.
pub(super) fn fires(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    painted: &mut Assets<Painted>,
    burning: &mut Assets<Fire>,
) {
    let pane = painted.add(grain::glowing(glass(0.0)));
    let flames = burning.add(Fire::default());
    commands.insert_resource(Embers {
        fire: flames.clone(),
        glass: pane.clone(),
    });
    let fire = Vec3::new(campfire_at().x, 0.0, campfire_at().y);
    commands.spawn((
        Mesh3d(meshes.add(fire::campfire(FIRE_AT, GRILL_AT))),
        MeshMaterial3d(flames.clone()),
        Transform::from_translation(fire),
        NotShadowCaster,
        NoFrustumCulling,
    ));
    let haloes = crate::farm::pond::lamp_heads().into_iter();
    commands.spawn((
        Mesh3d(meshes.add(fire::haloes(haloes))),
        MeshMaterial3d(flames),
        Transform::default(),
        NotShadowCaster,
        NoFrustumCulling,
    ));
    for (lumens, shadow_maps_enabled) in [(FIRE_PLAIN, false), (FIRE_SHADED, true)] {
        commands.spawn((
            Glow {
                lumens,
                fire: true,
                pool: false,
                shadows: shadow_maps_enabled,
            },
            PointLight {
                color: Color::srgb(1.0, 0.52, 0.18),
                range: 9.0,
                radius: 0.3,
                shadow_maps_enabled: shadow_maps_enabled && !crate::quality::low(),
                ..default()
            },
            Transform::from_translation(heart()),
        ));
    }
    let mut art = Visuals::new(meshes, materials);
    let mut piece = |part| {
        art.spawn(commands, None, part);
    };
    camp(&mut piece, campfire_at());
}

/// A lamp by the paths. Its post, glass and light are built about wherever it stands.
#[derive(Component)]
pub(crate) struct StreetLamp;

/// A fire pit from the yard, to be lit.
#[derive(Component)]
pub(crate) struct FirePit;

pub(crate) fn fire_pits(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    embers: Option<Res<Embers>>,
    pits: Query<Entity, Added<FirePit>>,
    mut flames: Local<Option<Handle<Mesh>>>,
) {
    let Some(embers) = embers else {
        return;
    };
    if pits.is_empty() {
        return;
    }
    let flames = flames.get_or_insert_with(|| meshes.add(fire::pit()));
    for pit in &pits {
        commands.entity(pit).with_children(|parts| {
            parts.spawn((
                Mesh3d(flames.clone()),
                MeshMaterial3d(embers.fire.clone()),
                Transform::default(),
                NotShadowCaster,
                NoFrustumCulling,
            ));
        });
    }
}

#[derive(Default)]
pub(crate) struct StreetLampAssets {
    glazing: Option<Handle<Mesh>>,
    halo: Option<Handle<Mesh>>,
    post: VisualAssets,
}

pub(crate) fn street_lamps(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    embers: Option<Res<Embers>>,
    lamps: Query<Entity, Added<StreetLamp>>,
    mut assets: Local<StreetLampAssets>,
) {
    let Some(embers) = embers else {
        return;
    };
    if lamps.is_empty() {
        return;
    }
    // Six-sided glass, narrower at the foot.
    let glazing = assets
        .glazing
        .get_or_insert_with(|| {
            meshes.add(
                ConicalFrustum {
                    radius_top: 0.5,
                    radius_bottom: 0.34,
                    height: 1.0,
                }
                .mesh()
                .resolution(6),
            )
        })
        .clone();
    let head = Vec3::new(ARM.x, LANTERN_AT, ARM.y);
    let halo = assets
        .halo
        .get_or_insert_with(|| meshes.add(fire::haloes(std::iter::once((head, 1.5)))))
        .clone();
    let [iron, bark, brass, stone] = [
        Color::srgb(0.12, 0.15, 0.15),
        Color::srgb(0.34, 0.21, 0.13),
        Color::srgb(0.66, 0.48, 0.20),
        Color::srgb(0.47, 0.45, 0.43),
    ];
    for lamp in &lamps {
        let at = Transform::from_translation(head);
        commands.entity(lamp).with_children(|parts| {
            parts.spawn((
                Mesh3d(glazing.clone()),
                MeshMaterial3d(embers.glass.clone()),
                at.with_scale(Vec3::splat(0.27)),
                NotShadowCaster,
            ));
            parts.spawn((
                Mesh3d(halo.clone()),
                MeshMaterial3d(embers.fire.clone()),
                Transform::default(),
                NotShadowCaster,
                NoFrustumCulling,
            ));
            parts.spawn((lantern(), at));
        });
    }
    for lamp in &lamps {
        lamp_post(
            &mut |piece| {
                assets
                    .post
                    .fix(&mut commands, &mut meshes, &mut materials, lamp, piece);
            },
            Vec2::ZERO,
            [iron, bark, brass, stone],
        );
    }
}

/// A stone foot, a ringed oak post and a scrolled iron arm holding the lantern over the way.
fn lamp_post(piece: &mut impl FnMut(Piece), at: Vec2, [iron, bark, brass, stone]: [Color; 4]) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let Vec2 { x, y: z } = at;
    for (shape, y, width, height, color) in [
        (Bevel, 0.06, 0.40, 0.12, stone),
        (Bevel, 0.16, 0.30, 0.10, stone),
        (Shade, 0.36, 0.30, 0.30, iron),
        (Cylinder, 0.52, 0.17, 0.05, brass),
        (Cylinder, 0.95, 0.125, 0.86, bark),
        (Cylinder, 1.40, 0.15, 0.05, iron),
        (Cylinder, 1.78, 0.095, 0.74, bark),
        (Cylinder, 2.17, 0.15, 0.06, brass),
        (Shade, 2.27, 0.13, 0.14, iron),
        (Round, 2.37, 0.08, 0.09, brass),
    ] {
        piece(Piece::new(shape, (x, y, z), (width, height, width), color));
    }
    let yaw = (-ARM.y).atan2(ARM.x);
    let along = |t: f32, y: f32| (x + ARM.x * t, y, z + ARM.y * t);
    let reach = ARM.length();
    // The arm arches from the head of the post down to the lantern's ring.
    let arch = |k: f32| {
        Vec2::new(
            k * reach,
            2.08 + (k * std::f32::consts::PI * 0.8).sin() * 0.16 - k * 0.04,
        )
    };
    for i in 0..6 {
        let (a, b) = (arch(i as f32 / 6.0), arch((i + 1) as f32 / 6.0));
        let (middle, run) = (a.midpoint(b), b - a);
        piece(
            Piece::new(
                Bevel,
                along(middle.x / reach, middle.y),
                (run.length() + 0.02, 0.04, 0.04),
                iron,
            )
            .turned(yaw)
            .rolled(run.to_angle()),
        );
    }
    // A scroll tucked under the arch.
    for i in 0..26 {
        let k = i as f32 / 26.0;
        let turn = FRAC_PI_2 - k * TAU * 1.15;
        let wide = 0.095 * (1.0 - k * 0.55);
        piece(Piece::new(
            Round,
            along(0.34 + turn.cos() * wide / reach, 1.97 + turn.sin() * wide),
            (0.032, 0.032, 0.032),
            iron,
        ));
    }
    let (lx, lz) = (x + ARM.x, z + ARM.y);
    for (shape, y, width, height, color) in [
        (Cylinder, LANTERN_AT + 0.27, 0.022, 0.09, iron),
        (Round, LANTERN_AT + 0.245, 0.06, 0.06, brass),
        (Shade, LANTERN_AT + 0.195, 0.40, 0.11, iron),
        (Cylinder, LANTERN_AT + 0.14, 0.38, 0.025, brass),
        (Cylinder, LANTERN_AT - 0.145, 0.22, 0.04, iron),
        (Cylinder, LANTERN_AT - 0.172, 0.14, 0.025, brass),
        (Round, LANTERN_AT - 0.205, 0.065, 0.075, brass),
    ] {
        piece(Piece::new(
            shape,
            (lx, y, lz),
            (width, height, width),
            color,
        ));
    }
    // Glazing bars on the glass's six corners, leaning out with it.
    for i in 0..6 {
        let turn = i as f32 * TAU / 6.0;
        let (sin, cos) = turn.sin_cos();
        piece(
            Piece::new(
                Bevel,
                (lx + cos * 0.115, LANTERN_AT, lz - sin * 0.115),
                (0.02, 0.285, 0.02),
                iron,
            )
            .turned(turn)
            .rolled(-(0.043_f32 / 0.27).atan()),
        );
    }
}

/// Where a lantern hangs from its post, and how high.
const ARM: Vec2 = Vec2::new(0.3, -0.17);
const LANTERN_AT: f32 = 1.79;

/// The hearth, the pot over it and the benches drawn up to it.
fn camp(piece: &mut impl FnMut(Piece), at: Vec2) {
    use std::f32::consts::TAU;
    let stones = [
        Color::srgb(0.47, 0.45, 0.43),
        Color::srgb(0.59, 0.49, 0.40),
        Color::srgb(0.38, 0.37, 0.37),
    ];
    let paver = Color::srgb(0.62, 0.55, 0.45);
    let ash = Color::srgb(0.17, 0.14, 0.13);
    let char = Color::srgb(0.11, 0.08, 0.07);
    let ember = Color::srgb(0.55, 0.15, 0.05);
    let bark = Color::srgb(0.34, 0.21, 0.13);
    let linen = Color::srgb(0.95, 0.83, 0.60);
    let clay = Color::srgb(0.72, 0.29, 0.17);
    let pine = Color::srgb(0.20, 0.40, 0.35);
    let iron = Color::srgb(0.14, 0.15, 0.16);
    let brass = Color::srgb(0.66, 0.48, 0.20);
    let ground = |x: f32, y: f32, z: f32| (at.x + x, y, at.y + z);

    // A sunburst of sandstone and terracotta set into the swept earth.
    for i in 0..48 {
        let turn = i as f32 * TAU / 48.0;
        let (sin, cos) = turn.sin_cos();
        let tone = match i % 6 {
            0 => clay,
            1 | 5 => linen,
            _ => paver,
        };
        piece(
            Piece::new(
                Bevel,
                ground(2.55 * cos, 0.013, 2.52 * sin),
                (0.24, 0.042, 0.30),
                tone,
            )
            .turned(-turn),
        );
    }
    // Flags about a long stone pit: the open fire at one end, the grill at the other.
    for i in 0..30 {
        let k = i as f32;
        let turn = k * TAU / 30.0;
        let (sin, cos) = turn.sin_cos();
        piece(
            Piece::new(
                Cylinder,
                ground(cos * 1.72, 0.005, sin * 1.08),
                (0.27, 0.03, 0.23 + 0.04 * (k * 1.9).cos()),
                paver,
            )
            .turned(-turn),
        );
    }
    piece(Piece::new(
        Bevel,
        ground(0.03, 0.0, 0.0),
        (2.45, 0.045, 1.14),
        ash,
    ));
    // Two courses of dressed stone, long sides and ends, and a low divider.
    let mut block = |x: f32, z: f32, wide: f32, deep: f32, tall: f32, k: usize| {
        piece(Piece::new(
            Bevel,
            ground(x, tall * 0.45, z),
            (wide, tall, deep),
            stones[k % 3],
        ));
    };
    for i in 0..8 {
        let x = -1.085 + i as f32 * 0.31;
        for (side, z) in [-0.62_f32, 0.62].into_iter().enumerate() {
            let tall = 0.2 + 0.04 * ((i * 3 + side) as f32 * 1.7).sin().abs();
            block(x, z, 0.3, 0.19, tall, i + side);
        }
    }
    for i in 0..3 {
        let z = (i as f32 - 1.0) * 0.35;
        block(-1.26, z, 0.2, 0.33, 0.23, i);
        block(1.32, z, 0.2, 0.33, 0.23, i + 1);
        block(0.07, z, 0.13, 0.32, 0.15, i + 2);
    }
    // Embers under a tepee of split logs, and a flat bed of coals under the grill.
    for (middle, count, spread) in [(FIRE_AT, 18, 0.085), (GRILL_AT, 26, 0.09)] {
        for i in 0..count {
            let k = i as f32;
            let spot = middle + Vec2::from_angle(k * 2.4) * (spread * k.sqrt());
            piece(Piece::new(
                Round,
                ground(spot.x, 0.05, spot.y),
                (0.11, 0.06, 0.1),
                if i % 3 == 0 { char } else { ember },
            ));
        }
    }
    // A rod leaning in from `foot` metres out to meet the middle of the fire at `top`.
    let mut leaning = |turn: f32, foot: f32, top: f32, thick: f32, color: Color| {
        let (sin, cos) = turn.sin_cos();
        piece(
            Piece::new(
                Cylinder,
                ground(
                    FIRE_AT.x + cos * foot * 0.5,
                    top * 0.5,
                    FIRE_AT.y - sin * foot * 0.5,
                ),
                (thick, foot.hypot(top), thick),
                color,
            )
            .turned(turn)
            .rolled((foot / top).atan()),
        );
    };
    for i in 0..8 {
        let turn = i as f32 * TAU / 8.0 + 0.3;
        leaning(turn, 0.42, 0.44, 0.11, if i % 2 == 0 { bark } else { char });
    }
    // An iron tripod with the soup pot hung above the flames.
    for i in 0..3 {
        leaning(i as f32 * TAU / 3.0 + 0.5, 0.64, 1.72, 0.045, iron);
    }
    let over = |y: f32| ground(FIRE_AT.x, y, FIRE_AT.y);
    piece(Piece::new(Round, over(1.72), (0.11, 0.11, 0.11), brass));
    piece(Piece::new(Cylinder, over(1.47), (0.018, 0.48, 0.018), iron));
    for (y, size, color) in [
        (1.1, (0.42, 0.32, 0.42), iron),
        (1.23, (0.38, 0.045, 0.38), brass),
        (1.262, (0.29, 0.055, 0.29), iron),
        (1.305, (0.07, 0.045, 0.07), brass),
    ] {
        let shape = if y < 1.15 { Round } else { Cylinder };
        piece(Piece::new(shape, over(y), size, color));
    }

    // The grill: four legs, a frame and bars over the coals.
    let grill = |x: f32, y: f32, z: f32| ground(GRILL_AT.x + x, y, GRILL_AT.y + z);
    for x in [-0.45, 0.45] {
        for z in [-0.4, 0.4] {
            piece(Piece::new(
                Bevel,
                grill(x, 0.19, z),
                (0.055, 0.38, 0.055),
                iron,
            ));
        }
        piece(Piece::new(
            Bevel,
            grill(x, 0.36, 0.0),
            (0.06, 0.05, 0.86),
            iron,
        ));
        piece(Piece::new(
            Round,
            grill(x, 0.42, 0.46),
            (0.085, 0.085, 0.085),
            brass,
        ));
    }
    for z in [-0.4, 0.4] {
        piece(Piece::new(
            Bevel,
            grill(0.0, 0.36, z),
            (0.96, 0.05, 0.05),
            iron,
        ));
    }
    for i in 0..9 {
        let z = -0.32 + i as f32 * 0.08;
        piece(Piece::new(
            Bevel,
            grill(0.0, 0.365, z),
            (0.9, 0.022, 0.026),
            iron,
        ));
    }

    // A kettle keeping warm on the stone between the fire and the grill.
    let kettle = |x: f32, y: f32| ground(0.07 + x, y, 0.0);
    for (shape, x, y, size, color) in [
        (Round, 0.0, 0.24, (0.2, 0.18, 0.2), pine),
        (Cylinder, 0.0, 0.335, (0.11, 0.025, 0.11), brass),
        (Round, 0.0, 0.365, (0.04, 0.04, 0.04), bark),
        (Round, 0.12, 0.27, (0.09, 0.05, 0.05), pine),
    ] {
        piece(Piece::new(shape, kettle(x, y), size, color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop_app() -> App {
        let mut app = App::new();
        let mut fires = Assets::<Fire>::default();
        let mut painted = Assets::<Painted>::default();
        let embers = Embers {
            fire: fires.add(Fire::default()),
            glass: painted.add(grain::glowing(Color::BLACK)),
        };
        app.insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<StandardMaterial>::default())
            .insert_resource(painted)
            .insert_resource(fires)
            .insert_resource(embers)
            .add_systems(Update, (street_lamps, fire_pits));
        app
    }

    type MeshPart = (
        AssetId<Mesh>,
        Option<bevy::asset::UntypedAssetId>,
        Option<AssetId<Fire>>,
        Transform,
    );

    fn mesh_parts(world: &World, parent: Entity) -> Vec<MeshPart> {
        world
            .get::<Children>(parent)
            .unwrap()
            .iter()
            .filter_map(|child| {
                Some((
                    world.get::<Mesh3d>(child)?.0.id(),
                    world
                        .get::<MeshMaterial3d<StandardMaterial>>(child)
                        .map(|m| m.0.id().untyped())
                        .or_else(|| {
                            let glass = world.get::<MeshMaterial3d<Painted>>(child)?;
                            Some(glass.0.id().untyped())
                        }),
                    world.get::<MeshMaterial3d<Fire>>(child).map(|m| m.0.id()),
                    *world.get::<Transform>(child).unwrap(),
                ))
            })
            .collect()
    }

    #[test]
    fn street_lamps_reuse_assets_across_placement_batches() {
        let mut app = prop_app();
        app.update();
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 0);
        let first = app
            .world_mut()
            .spawn((StreetLamp, Transform::from_xyz(2.0, 0.0, 3.0)))
            .id();
        app.update();
        let parts = mesh_parts(app.world(), first);
        assert!(parts.len() > 10);
        // The glass is seen through with the rest of the lamp when it hides the farmer.
        let glass = app.world().resource::<Embers>().glass.id().untyped();
        assert!(parts.iter().any(|part| part.1 == Some(glass)));
        let counts = (
            app.world().resource::<Assets<Mesh>>().len(),
            app.world().resource::<Assets<StandardMaterial>>().len(),
        );
        let second_at =
            Transform::from_xyz(-4.0, 0.0, 8.0).with_rotation(Quat::from_rotation_y(1.0));
        let second = app.world_mut().spawn((StreetLamp, second_at)).id();
        app.update();
        assert_eq!(mesh_parts(app.world(), second), parts);
        assert_eq!(*app.world().get::<Transform>(second).unwrap(), second_at);
        assert_eq!(
            counts,
            (
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len(),
            )
        );
        let lamps = [first, second].map(|parent| {
            app.world()
                .get::<Children>(parent)
                .unwrap()
                .iter()
                .find(|child| app.world().get::<PointLight>(*child).is_some())
                .unwrap()
        });
        assert_ne!(lamps[0], lamps[1]);
        app.world_mut()
            .get_mut::<PointLight>(lamps[0])
            .unwrap()
            .intensity = 123.0;
        assert_ne!(
            app.world().get::<PointLight>(lamps[1]).unwrap().intensity,
            123.0
        );
        app.world_mut().despawn(first);
        app.world_mut().despawn(second);
        app.update();
        let replacement = app
            .world_mut()
            .spawn((StreetLamp, Transform::default()))
            .id();
        app.update();
        assert_eq!(mesh_parts(app.world(), replacement), parts);
        assert_eq!(
            counts,
            (
                app.world().resource::<Assets<Mesh>>().len(),
                app.world().resource::<Assets<StandardMaterial>>().len(),
            )
        );
    }

    #[test]
    fn fire_pits_reuse_flames_across_placement_batches() {
        let mut app = prop_app();
        let first = app.world_mut().spawn((FirePit, Transform::default())).id();
        app.update();
        let parts = mesh_parts(app.world(), first);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].2, Some(app.world().resource::<Embers>().fire.id()));
        let second = app
            .world_mut()
            .spawn((FirePit, Transform::from_xyz(5.0, 0.0, 2.0)))
            .id();
        app.update();
        assert_eq!(mesh_parts(app.world(), second), parts);
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 1);
    }

    #[test]
    fn low_puts_the_lamps_out_only_while_the_sun_drowns_them() {
        assert_eq!(low_faint(0.0), 0.0);
        assert!(low_faint(0.05) > 0.0);
        // From dusk on they glow as in Full.
        for late in [0.1, 0.5, 1.0] {
            assert_eq!(low_faint(late), 1.0);
        }
    }

    #[test]
    fn no_lamp_post_crowds_the_storefront() {
        for &(x, z) in super::super::town::lanterns() {
            assert!(Vec2::new(x, z).distance(crate::farm::stand_at()) > 3.5);
        }
    }

    #[test]
    fn no_lamp_post_stands_in_the_camp() {
        for &(x, z) in super::super::town::lanterns() {
            assert!(Vec2::new(x, z).distance(campfire_at()) > 3.0, "{x} {z}");
        }
    }

    #[test]
    fn a_lantern_post_lights_the_ground_as_brightly_as_a_path_lamp() {
        // The port builds its lanterns from the same helper as the path lamps. They were
        // once left at a sixth of this, so the deck stayed dark under a lit lantern.
        let (glow, light) = lantern();
        assert_eq!(glow.lumens, 70_000.0);
        assert_eq!(light.range, 5.5);
        assert!(!glow.fire && glow.pool);
    }

    #[test]
    fn lantern_pools_come_only_after_sunset() {
        for (name, _, sky) in times() {
            let night = ["Night", "Midnight"].contains(&name);
            if name == "Evening" {
                continue;
            }
            assert_eq!(pooled(sky.late), if night { 1.0 } else { 0.0 }, "{name}");
        }
    }

    #[test]
    fn the_moon_stands_high_enough_to_keep_shadows_by_their_casters() {
        let ((height, side), _) = moonrise(1.0, (0.0, 0.0));
        let way = Quat::from_euler(EulerRot::XYZ, height, side, 0.0) * Vec3::NEG_Z;
        assert!(way.xz().length() < 1.1 * -way.y, "{way}");
    }

    #[test]
    fn the_settings_panel_lists_every_time_in_order() {
        let page = std::fs::read_to_string("web/index.html").unwrap();
        let names: Vec<_> = std::iter::once("Auto")
            .chain(times().iter().map(|time| time.0))
            .map(|name| format!("\"{name}\""))
            .collect();
        assert!(page.contains(&format!("const times = [{}];", names.join(", "))));
        for (name, minutes, _) in times() {
            // The clock's painted sky agrees with the name picked.
            assert_eq!(phase(minutes), name.to_lowercase());
        }
    }

    #[test]
    fn clock_runs_from_sunrise_to_midnight() {
        for (since, minutes, sky) in [
            (0.0, 360, "sunrise"),
            (GOLDEN / 2.0, 690, "noon"),
            (GOLDEN, 1020, "sunset"),
            (GOLDEN + FADE, 1200, "night"),
            (GOLDEN + FADE * 10.0, 1430, "midnight"),
        ] {
            assert_eq!(clock_minutes(since), minutes);
            assert_eq!(phase(minutes), sky);
        }
    }
}
