pub(crate) mod activity;
mod bank;
mod countryside;
pub(crate) mod crossing;
mod ecotope;
mod fire;
pub(crate) mod flora;
mod grass;
mod ground;
pub(crate) mod hedges;
mod life;
mod light;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn time_name(index: usize) -> &'static str {
    index
        .checked_sub(1)
        .and_then(|i| light::times().get(i).map(|t| t.0))
        .unwrap_or("Live")
}
mod paths;
mod paving;
pub(crate) mod relief;
pub(crate) mod sculpt;
mod strings;
pub(crate) mod town;

use crate::farm::{Movable, Painted, Site, Sites};
pub(crate) use fire::Fire;
pub(crate) use fire::flicker;
pub(crate) use flora::{belt_tree, seasons};
pub(crate) use grass::{
    Meadow, SnowCover, Snowpack, Sown, kick_up, refine, snow, soak, stir, tend, verge, wear_off,
};
pub(crate) use life::{Sway, flutter, flutter_tips, hop, rustle, wildlife};
pub(crate) use light::{
    Daylight, FirePit, GRILL_AT, Glow, POT_AT, StreetLamp, camp_covers, camp_depth, campfire_at,
    fill, fire_pits, hour, in_camp, lantern, minutes, small_lantern, street_lamps,
};
pub(crate) use light::{Embers, halo, hearth_fire};
pub(crate) use strings::string_lights;

use bevy::{
    asset::RenderAssetUsages,
    camera::Hdr,
    camera::primitives::Aabb,
    camera::visibility::NoFrustumCulling,
    light::{
        CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        NotShadowCaster, cluster::ClusterConfig,
    },
    mesh::{Indices, PrimitiveTopology},
    pbr::{DistanceFog, FogFalloff},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, ColorGradingGlobal},
};

use crate::{
    character::Player,
    football::court,
    visual::{self, Piece, Shape::Bevel, Visuals},
};

const CAMERA_OFFSET: Vec3 = Vec3::new(3.8, 5.4, 6.8);
const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 1.23, -0.28);
const OVERVIEW_SCALE: f32 = 3.15;
/// A narrow upright lens: long enough to stay calm at the edges, short enough to show depth.
const FOV: f32 = 28.0 * std::f32::consts::PI / 180.0;

/// How far back the camera stands to frame, at a view scale of `scale`, 5.9 m from top to
/// bottom, or more on a screen too narrow to fit 3.5 m across.
fn stand_off(scale: f32, aspect: f32) -> f32 {
    scale * 5.9_f32.max(3.5 / aspect) / (2.0 * (FOV / 2.0).tan())
}
pub(crate) const SKY_COLOR: Color = Color::srgb(0.49, 0.65, 0.69);

#[derive(Component)]
pub(crate) struct YardCamera;

#[derive(Component)]
pub(crate) struct Land;

/// The farm's ground would hang over the reef, so it goes while diving.
pub(crate) fn hide_land(
    farm: Res<crate::farm::Farm>,
    mut land: Query<&mut Visibility, With<Land>>,
) {
    for mut visibility in &mut land {
        visibility.set_if_neq(if farm.is_diving() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Screen tiles the lamps are sorted into in a browser. WebGL 2 holds 16,384 tile-lamp
/// pairs and 204 lamps, so this many tiles fit even when every lamp reaches every tile.
/// Over that, whole tiles lose their light and flicker.
const WEB_CLUSTERS: u32 = 64;

/// The fixed layout is for WebGL 2 only. On WebGPU it left the night lamps dim, and Bevy's own
/// default matched WebGL 2 at midnight with no cost in frame time.
fn lamp_clusters() -> ClusterConfig {
    if cfg!(target_arch = "wasm32") && !cfg!(feature = "webgpu") {
        ClusterConfig::FixedZ {
            total: WEB_CLUSTERS,
            // The view looks down on the farm: slicing by depth sorts nothing out.
            z_slices: 1,
            z_config: default(),
            dynamic_resizing: false,
        }
    } else {
        ClusterConfig::default()
    }
}

/// A camera that shows the world the way the farm looks, through a lens this wide.
pub(crate) fn eye(commands: &mut Commands, fov: f32, view: Transform) -> Entity {
    let mut camera = commands.spawn((
        Camera3d::default(),
        YardCamera,
        Hdr,
        lamp_clusters(),
        // Only flames and lamps are bright enough to bloom much.
        Bloom {
            intensity: 0.10,
            ..Bloom::NATURAL
        },
        ColorGrading {
            global: ColorGradingGlobal {
                temperature: 0.04,
                post_saturation: 1.08,
                ..default()
            },
            ..default()
        },
        Projection::Perspective(PerspectiveProjection { fov, ..default() }),
        view,
    ));
    if crate::quality::low() {
        camera.insert(Msaa::Off).remove::<Bloom>();
    } else {
        camera.insert(crate::optics::lens());
    }
    camera.id()
}

pub(crate) fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut burning: ResMut<Assets<Fire>>,
    mut painted: ResMut<Assets<crate::grain::Painted>>,
    mut images: ResMut<Assets<Image>>,
) {
    #[cfg(target_arch = "wasm32")]
    crate::startup::mark("orchard:terrain-start");
    commands.insert_resource(ClearColor(SKY_COLOR));
    let view = Transform::from_translation(CAMERA_OFFSET).looking_at(CAMERA_TARGET, Vec3::Y);
    let camera = eye(&mut commands, FOV, view);
    let mut camera = commands.entity(camera);
    // Distance fog is one more uniform buffer in every material's fragment stage, and WebGL 2
    // allows only 12. Light.rs sets its colour and reach each frame. Full has `optics.rs` instead.
    if crate::quality::low() && cfg!(any(not(target_arch = "wasm32"), feature = "webgpu")) {
        camera.insert(DistanceFog {
            color: Color::NONE,
            directional_light_color: Color::NONE,
            directional_light_exponent: 8.0,
            falloff: FogFalloff::Linear {
                start: 20.0,
                end: 60.0,
            },
        });
    }
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.72, 0.83, 1.0),
        brightness: 260.0,
        ..default()
    });
    // The web stays at the size every WebGL 2 device can hold.
    commands.insert_resource(DirectionalLightShadowMap {
        size: if cfg!(target_arch = "wasm32") {
            2048
        } else {
            4096
        },
    });
    commands.spawn((
        light::Sun,
        DirectionalLight {
            illuminance: 11_500.0,
            color: Color::srgb(1.0, 0.89, 0.71),
            // The shadow pass draws most of the farm a second time.
            shadow_maps_enabled: !crate::quality::low(),
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.95, -0.55, 0.0)),
    ));
    let sites = Sites::default();
    let ground = ground::Ground::new(&sites);
    let soil = painted.add(crate::grain::terrain());
    let spurs = paths::spurs(&sites);
    for zone in zones() {
        let mesh = terrain_zone(zone, &spurs);
        let flat = lies_flat(&mesh);
        let mut land = commands.spawn((
            Land,
            Earth(0),
            Zone(zone),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(soil.clone()),
        ));
        if flat {
            land.insert(NotShadowCaster);
        }
    }
    commands.spawn((
        Land,
        Earth(1),
        Mesh3d(meshes.add(ground.tiles())),
        MeshMaterial3d(soil.clone()),
    ));
    let stone = materials.add(StandardMaterial {
        perceptual_roughness: 0.88,
        ..default()
    });
    commands.spawn((
        Land,
        Earth(2),
        Mesh3d(meshes.add(paving::mesh(&sites, &Painted::default()))),
        MeshMaterial3d(stone),
        // Flat stones: their shadows hardly show, and cost 340k triangles in every shadow pass.
        NotShadowCaster,
    ));
    if !town::laid().is_empty() {
        commands.spawn((
            Land,
            Earth(3),
            Mesh3d(meshes.add(ground::town_roads(&Painted::default(), &spurs))),
            MeshMaterial3d(soil.clone()),
            NotShadowCaster,
        ));
    }
    commands.spawn((
        Land,
        Earth(BANK),
        Mesh3d(meshes.add(bank::mesh())),
        MeshMaterial3d(soil.clone()),
    ));
    for (positions, colors, indices) in relief::island_meshes() {
        commands.spawn((
            Land,
            Mesh3d(meshes.add(land_mesh(positions, colors, indices))),
            MeshMaterial3d(soil.clone()),
        ));
    }
    life::butterflies(&mut commands, &mut meshes, &mut materials);
    light::fires(
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut painted,
        &mut burning,
    );
    let mut visuals = Visuals::new(&mut meshes, &mut materials);
    relief::span(&mut commands, &mut visuals);
    meadow_gate(&mut commands, &mut visuals);
    relief::strew(&mut commands, &assets);
    relief::plant_islands(&mut commands, &assets);
    flora::scatter(&mut commands, &assets, &ground);
    countryside::spawn(&mut commands, &assets);
    let shade = crate::farm::contact_material(&mut materials, &mut images);
    flora::contact(&mut commands, &mut meshes, shade, &ground);
    town::spawn(&mut commands, &assets);
    for (model, site, turn) in [
        (
            "farm/cape-beacon.glb#Scene0",
            crate::farm::lighthouse_at(),
            0.0,
        ),
        (
            "farm/world/water-tower.glb#Scene0",
            crate::farm::tower_at(),
            crate::farm::tower_turn(),
        ),
    ] {
        // The lighthouse is modelled at its full size.
        let scale = if site == crate::farm::lighthouse_at() {
            1.0
        } else {
            crate::farm::BUILDING_SCALE
        };
        let model = visual::scene(
            &mut commands,
            &assets,
            model,
            Transform::from_xyz(site.x, 0., site.y)
                .with_rotation(Quat::from_rotation_y(turn))
                .with_scale(Vec3::splat(scale)),
            None,
        );
        commands.entity(model).insert(crate::weld::Weld);
    }
    // These can be moved, as can the nursery and terrace their own systems build; `place_buildings` keeps them where the farm has them.
    for (model, site, scale) in [
        ("farm/world/greenhouse.glb#Scene0", Site::Greenhouse, 1.3),
        (
            "farm/world/drying-station.glb#Scene0",
            Site::Shed,
            crate::farm::BUILDING_SCALE,
        ),
    ] {
        let at = sites.at(site);
        let building = visual::scene(
            &mut commands,
            &assets,
            model,
            Transform::from_xyz(at.x, 0., at.y).with_scale(Vec3::splat(scale)),
            None,
        );
        commands
            .entity(building)
            .insert((Movable(site), crate::weld::Weld));
    }
    let house = visual::scene(
        &mut commands,
        &assets,
        "farm/farmhouse.glb#Scene0",
        Transform::from_xyz(
            crate::farm::farmhouse_at().x,
            0.0,
            crate::farm::farmhouse_at().y,
        )
        .with_scale(Vec3::splat(crate::farm::BUILDING_SCALE)),
        None,
    );
    commands.entity(house).insert(crate::weld::Weld);
    crate::farm::attach_chimneys(&mut commands, house, "farmhouse");
    crate::farm::signs::fixed(&mut commands, house, "farmhouse", "farmhouse".into());
    #[cfg(target_arch = "wasm32")]
    crate::startup::mark("orchard:terrain-finish");
}

/// One shadow cascade, wrapped round the ground in view. Every cascade draws every caster
/// again, and the default four spend much of their range on empty air before and behind it.
pub(crate) fn fit_shadows(
    cameras: Query<(&Transform, &Projection), With<YardCamera>>,
    mut suns: Query<&mut CascadeShadowConfig, With<light::Sun>>,
) {
    let Ok((camera, Projection::Perspective(view))) = cameras.single() else {
        return;
    };
    let down = -camera.forward().y;
    if down <= 0.1 {
        return;
    }
    // Depth along the view to the ground at the foot and the top of the screen.
    let (pitch, half) = (down.asin(), view.fov / 2.0);
    let depth = |angle: f32| camera.translation.y * half.cos() / angle.max(0.1).sin();
    // Whole metres, with room for high ground and the sea floor, so a shadow does not crawl.
    let near = (depth(pitch + half) - 4.0).floor().max(0.1);
    let far = (depth(pitch - half) + 6.0).ceil();
    for mut shadows in &mut suns {
        if shadows.minimum_distance != near || shadows.bounds != [far] {
            *shadows = CascadeShadowConfigBuilder {
                num_cascades: 1,
                minimum_distance: near,
                maximum_distance: far,
                // Nothing to blend into, and no fade across the top of the screen.
                overlap_proportion: 0.0,
                ..default()
            }
            .build();
        }
    }
}

/// Everything planted or posted that stops a walker, as circles on the ground.
pub(crate) fn solids() -> Vec<(Vec2, f32)> {
    let mut solids = flora::solids(&ground::Ground::new(&Sites::default()));
    solids.extend(relief::boulder_rings());
    solids.extend([-GATE_HALF, GATE_HALF].map(|x| (GATE + Vec2::X * x, 0.18)));
    solids.extend(crate::farm::pond::solids());
    solids
}

/// How far a spot is from the nearest worn path, for keeping decorations off them.
pub(crate) fn path_distance(at: Vec2) -> f32 {
    lane_distance(at).min(court::gap(at).max(0.0))
}

/// How far `at` is from the middle of the nearest path alone.
pub(crate) fn lane_distance(at: Vec2) -> f32 {
    paths::distance(at)
}

fn aprons() -> [(Vec2, f32); 8] {
    use crate::farm::{farmhouse_at, harbour, lighthouse_at, stand_at, tower_at};
    [
        (
            Vec2::new(farmhouse_at().x - 0.3, farmhouse_at().y + 1.7),
            1.85,
        ),
        (Vec2::new(stand_at().x, stand_at().y - 0.2), 1.5),
        (tower_at(), 1.1),
        crate::farm::coop::clearing(),
        (harbour()[0].0, 2.1),
        (harbour()[1].0, 2.5),
        (harbour()[2].0, 1.9),
        (Vec2::new(lighthouse_at().x, lighthouse_at().y + 1.1), 3.0),
    ]
}

/// Smooth repeatable noise in [0, 1].
pub(crate) fn mottle(x: f32, z: f32) -> f32 {
    let speck = |x: f32, z: f32| ((x * 127.1 + z * 311.7).sin() * 43_758.547).fract().abs();
    let (ix, iz) = (x.floor(), z.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (ease(x - ix), ease(z - iz));
    let near = speck(ix, iz).lerp(speck(ix + 1.0, iz), u);
    near.lerp(speck(ix, iz + 1.0).lerp(speck(ix + 1.0, iz + 1.0), u), v)
}

/// How far `x` lies past the waterline.
fn past_coast(x: f32, z: f32) -> f32 {
    x - crate::farm::coast(z)
}

/// How far `x` lies past the edge of the meadow, where the beach begins.
fn past_turf(x: f32, z: f32) -> f32 {
    x - crate::farm::turf_line(z)
}

/// How far past the edge of the meadow grass still stands at `at`: tongues of it run down
/// onto an open beach.
fn frayed(at: Vec2) -> f32 {
    let fine = mottle(at.x * 2.3, at.y * 2.3) - 0.5;
    let tongue = mottle(at.x * 0.55 + 4.0, at.y * 0.8) - 0.42;
    -0.08 + fine * 0.24 + crate::farm::sandy(at.y) * (fine * 0.9 + tongue * 2.6)
}

/// How far a beach has fallen below the meadow at `x`, down to the bed of the sea.
fn beach_fall(x: f32, z: f32) -> f32 {
    let wide = crate::farm::sands(z).max(0.01);
    let out = past_turf(x, z).max(0.0);
    let t = (out / wide).min(1.0);
    0.481 * (0.55 * t + 0.45 * t * t * (3.0 - 2.0 * t)) + (0.20 * (out - wide).max(0.0)).min(1.0)
}

/// The fall of the beach underfoot; nothing in the sea, where nobody stands on the bottom.
fn beach_lift(x: f32, z: f32) -> f32 {
    if past_turf(x, z) <= 0.0 || past_coast(x, z) > 0.3 {
        return 0.0;
    }
    -crate::farm::sandy(z) * beach_fall(x, z)
}

/// The broad and fine ripples the ground's height and colour are drawn from.
fn ripples(x: f32, z: f32) -> (f32, f32) {
    (
        (x * 2.47 + z * 0.95).sin() * (z * 1.73 - x * 0.41).cos(),
        (x * 8.1 - z * 5.1).sin() * (z * 6.8 + x * 3.77).cos(),
    )
}

/// The ground's height. Past the coast it falls away under the water.
pub(crate) fn height(x: f32, z: f32) -> f32 {
    sculpt::blend(Vec2::new(x, z), natural_height(x, z))
}

fn natural_height(x: f32, z: f32) -> f32 {
    let out = past_coast(x, z);
    let sandy = crate::farm::sandy(z);
    let bank = ((out + 0.24) / 0.52).clamp(0.0, 1.0);
    let pond =
        (crate::farm::pond::within(Vec2::new(x, z)) + ripples(x, z).0 * 0.14).clamp(0.0, 0.85);
    -0.019 - pond * 0.64 - 0.30 * (pond / 0.28).min(1.0) + ripples(x, z).0 * 0.009
        - (0.94 * bank * bank * (3.0 - 2.0 * bank) + 0.55 * ((out - 0.4) / 3.0).clamp(0.0, 1.0))
            * (1.0 - sandy)
        - beach_fall(x, z) * sandy
        // Lanes lie a little below the meadow they are worn into.
        - 0.024 * ((0.6 - paths::distance(Vec2::new(x, z))) / 0.3).clamp(0.0, 1.0)
        + if past_turf(x, z) > 0.0 {
            0.0
        } else {
            relief::natural_lift(x, z)
        }
}

/// The ground's colour where it is `worn` from grass (0) to swept earth (1).
fn earth(x: f32, z: f32, worn: f32, tone: f32) -> [f32; 4] {
    const BED: [f32; 3] = [0.20, 0.36, 0.33];
    const GRASS: [f32; 3] = [0.33, 0.48, 0.23];
    const SAND: [f32; 3] = [0.66, 0.53, 0.355];
    const BEACH: [f32; 3] = [0.80, 0.69, 0.49];
    /// How meadow colour swings between lush and dry.
    const MEADOW: [f32; 3] = [0.20, 0.10, -0.03];
    let (patches, fine) = ripples(x, z);
    let shade = patches * 0.030 + fine * 0.014 + tone * 0.09;
    // Past the meadow the ground turns to beach, whatever grew there.
    // Raised land is land, however far out.
    let raised = 6.0 * sculpt::dry(Vec2::new(x, z));
    let out = past_coast(x, z) - raised;
    let sandy = crate::farm::sandy(z);
    let edge = past_turf(x, z) - raised - sandy * (frayed(Vec2::new(x, z)) + 0.5).max(0.0);
    let bank = (1.0
        - (crate::farm::pond::within(Vec2::new(x, z)) - 0.2 + mottle(x * 1.4, z * 1.4) * 0.3
            - 0.15)
            .abs()
            * 1.5)
        .max(0.0);
    // A lane frays into the turf in bites and fingers, not along a ruled line.
    let frayed =
        (worn + (mottle(x * 4.3 + 5.0, z * 4.3) - 0.5) * 1.2 * worn * (1.0 - worn)).clamp(0.0, 1.0);
    // A sandy shore about dug water, and on land raised from the sea to its waterline.
    let wet = sculpt::wet_share(Vec2::new(x, z));
    let ragged = (mottle(x * 2.1, z * 2.1) - 0.5) * 0.5;
    let shore = if wet > 0.0 {
        (wet * 3.4 + ragged).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let beach = if past_turf(x, z) > -0.6 {
        (sculpt::beach(Vec2::new(x, z)) * 1.6 + ragged).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let sand = frayed
        .max(bank)
        .max(shore)
        .max(beach)
        .max(((edge + 0.62 + patches * 0.10) * 1.55).clamp(0.0, 1.0));
    // Beach sand is paler than a lane, and dark where the last waves reached.
    let open = sandy * (edge * 0.9).clamp(0.0, 1.0);
    let soaked =
        open * ((out + 1.25 + (mottle(x * 0.7, z * 0.7) - 0.5) * 0.8) * 1.5).clamp(0.0, 1.0);
    let combed = ((past_turf(x, z) + patches * 0.25) * 11.0).sin() * 0.012 * open;
    let damp = (1.0 - 0.14 * ((out + 0.16) * 5.0).clamp(0.0, 1.0) * (1.0 - open))
        * (1.0 - 0.20 * soaked)
        * (1.0 - 0.22 * ((wet - 0.14) * 7.0).clamp(0.0, 1.0));
    // The shaded lip where the turf has been cut back.
    let lip = 1.0 - 0.08 * (worn * (1.0 - worn) * 4.0).clamp(0.0, 1.0);
    let sunk = ((out - 0.25 - open) / (2.2 + 1.5 * open))
        .max((wet - 0.5) * 2.0)
        .clamp(0.0, 1.0);
    // Drifts of lush and dry meadow, and worn specks in the sand.
    let drift = mottle(x * 0.9, z * 0.9) - 0.5;
    let speck = mottle(x * 3.7 + 11.0, z * 3.7) - 0.5;
    // Fine warm flecks keep worn lanes from reading as one flat ribbon and
    // soften the edge where cultivated soil meets meadow grass.
    let leaf_litter = (mottle(x * 8.6 + 31.0, z * 8.6) - 0.5) * (0.25 + worn * 0.75);
    let [r, g, b] = std::array::from_fn(|i| {
        let meadow = GRASS[i] + drift * MEADOW[i] + speck * 0.07;
        // Darker and damper in patches underfoot, pale where it has baked.
        let trod = (mottle(x * 1.9 + 3.0, z * 1.9) - 0.5) * worn * [0.17, 0.13, 0.08][i];
        let ground = (meadow * (1.0 - sand)
            + (SAND[i]
                + (BEACH[i] - SAND[i]) * open
                + combed
                + speck * (0.09 - 0.05 * open)
                + trod)
                * sand)
            * damp
            * lip;
        (ground * (1.0 - sunk) + BED[i] * sunk + shade + leaf_litter * [0.055, 0.038, 0.018][i])
            .clamp(0.0, 1.0)
    });
    // Bare rock where the ground is steep or cut deep, paler grass on the heights.
    let up = relief::lift(x, z);
    let grade = Vec2::new(
        relief::lift(x + 0.15, z) - relief::lift(x - 0.15, z),
        relief::lift(x, z + 0.15) - relief::lift(x, z - 0.15),
    )
    .length()
        / 0.3;
    let stone = if past_turf(x, z) > 0.0 && raised == 0.0 {
        0.0
    } else {
        ((grade - 0.55) * 1.6)
            .clamp(0.0, 1.0)
            .max((-up - 0.8).clamp(0.0, 1.0))
    };
    let dry = (up * 0.12).clamp(0.0, 0.16);
    let deep = 1.0 - 0.3 * (-up - 0.4).clamp(0.0, 1.0);
    const ROCK: [f32; 3] = [0.50, 0.44, 0.36];
    let [r, g, b] = [(r, 1.0), (g, 0.55), (b, 0.3)].map(|(c, warm)| c + dry * warm);
    let strata = (up * 11.0).sin() * 0.035 + fine * 0.03;
    // Snow settles on the peaks.
    let snow = ((up - 2.2 + mottle(x * 3.1, z * 3.1) * 0.35) * 2.2).clamp(0.0, 1.0);
    let ground = [r, g, b];
    let [r, g, b] = std::array::from_fn(|i| {
        let mixed = ground[i] * (1.0 - stone) + (ROCK[i] + strata) * stone;
        let mixed = mixed * (1.0 - snow) + 0.93 * snow;
        (mixed * deep).clamp(0.0, 1.0)
    });
    let color = Color::srgb(r, g, b).to_linear();
    [color.red, color.green, color.blue, 1.0]
}

fn land_mesh(positions: Vec<[f32; 3]>, colors: Vec<[f32; 4]>, indices: Vec<u32>) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_normals();
    mesh
}

/// The ground meshes, redrawn when a building moves.
#[derive(Component)]
pub(crate) struct Earth(usize);

/// The `Earth` of the bank down to the sea.
const BANK: usize = 4;

/// The alpha that tells `grain.wesl` it is painting land, not something built of wood.
const LAND: f32 = 0.5;

/// Whether paving, shaped ground or a building has taken the place of what grew at `at`.
pub(crate) fn covered(farm: &crate::farm::Farm, at: Vec2) -> bool {
    farm.painted().at(at).is_some_and(|tile| !tile.is_turf())
        || sculpt::near(at)
        || farm.sites().covers_ground(at, 0.3)
}

/// Redraws the paths and bare earth, and clears plants from under a moved building.
#[allow(clippy::too_many_arguments)]
pub(crate) fn reshape_ground(
    farm: Res<crate::farm::Farm>,
    mut commands: Commands,
    mut drawn: Local<(Sites, Painted, sculpt::Sculpt)>,
    mut overlay: Local<Option<(Entity, Handle<Mesh>)>>,
    mut water: Local<Option<Entity>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    // Not by material: `grain` swaps the ground's for its own soon after it is spawned.
    ground: Query<(Entity, &Earth, Option<&Zone>, &Mesh3d)>,
    mut plants: Query<(&flora::Greenery, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    stills: Option<ResMut<crate::still::Stills>>,
) {
    let sites = *farm.sites();
    let moved = drawn.0 != sites;
    let painted = drawn.1 != *farm.painted();
    let shaped = drawn.2 != *farm.sculpt();
    if !moved && !painted && !shaped {
        return;
    }
    sculpt::show(farm.sculpt());
    crossing::show(farm.sculpt(), farm.painted().roads());
    let reshaped: Vec<IVec2> = farm.sculpt().changes(&drawn.2).collect();
    // The worn tiles and stones are only laid again for a change where some lie.
    let restone = moved || {
        let ground = ground::Ground::new(&sites);
        farm.painted()
            .changes(&drawn.1)
            .chain(reshaped.iter().copied())
            .any(|cell| ground.stony(cell))
    };
    let shifted: Vec<Vec2> = reshaped
        .iter()
        .map(|&cell| crate::farm::PLOT_ORIGIN + crate::farm::grid::center(cell))
        .collect();
    #[cfg(target_arch = "wasm32")]
    crate::startup::mark_latest("orchard:ground-rebuild-start");
    let spurs = paths::spurs(&sites);
    for (entity, earth, zone, mesh) in &ground {
        let next = if let Some(&Zone(zone)) = zone {
            let (low, high) = zone_bounds(zone);
            // A raised hex and its slopes reach this far.
            let lifted = shifted
                .iter()
                .any(|middle| middle.cmpge(low - 1.6).all() && middle.cmple(high + 1.6).all());
            if lifted {
                // Its old bounds would cull the new height.
                commands.entity(entity).remove::<Aabb>();
                let mesh = terrain_zone(zone, &spurs);
                if lies_flat(&mesh) {
                    commands.entity(entity).insert(NotShadowCaster);
                } else {
                    commands.entity(entity).remove::<NotShadowCaster>();
                }
                mesh
            } else {
                if moved
                    && let Some(mut mesh) = meshes.get_mut(mesh.0.id())
                    && !recolor_moved_paths(&mut mesh, &drawn.0, &sites)
                {
                    warn!("The ground could not be recoloured");
                }
                continue;
            }
        } else if earth.0 == BANK {
            if !shaped {
                continue;
            }
            bank::mesh()
        } else if !restone {
            continue;
        } else if earth.0 == 1 {
            ground::Ground::new(&sites).tiles()
        } else if earth.0 == 3 {
            ground::town_roads(farm.painted(), &spurs)
        } else {
            paving::mesh(&sites, farm.painted())
        };
        // The handle is held by the entity, so the mesh is there to be replaced.
        let _ = meshes.insert(mesh.0.id(), next);
    }
    if farm.painted().is_empty() {
        if let Some((entity, _)) = overlay.take() {
            commands.entity(entity).despawn();
        }
    } else {
        let mesh = ground::painted(farm.painted(), &paths::spurs(&sites));
        if let Some((_, handle)) = overlay.as_ref() {
            // The entity holds the handle, so the mesh is there to be replaced.
            let _ = meshes.insert(handle.id(), mesh);
        } else {
            let soil = materials.add(StandardMaterial {
                perceptual_roughness: 0.95,
                ..default()
            });
            let handle = meshes.add(mesh);
            // Its bounds grow with every stroke, so it is never culled by the first ones.
            let entity = commands.spawn((
                Land,
                Mesh3d(handle.clone()),
                MeshMaterial3d(soil),
                NoFrustumCulling,
            ));
            *overlay = Some((entity.id(), handle));
        }
    }
    if shaped {
        if let Some(entity) = water.take() {
            commands.entity(entity).despawn();
        }
        if let Some(mesh) = ground::water(farm.sculpt()) {
            // Coloured by depth in the mesh itself.
            let blue = materials.add(StandardMaterial {
                perceptual_roughness: 0.18,
                ..default()
            });
            let entity = commands.spawn((
                Land,
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(blue),
                NoFrustumCulling,
            ));
            *water = Some(entity.id());
        }
    }
    *drawn = (sites, farm.painted().clone(), farm.sculpt().clone());
    // A plant under a building's default place was never sown, so only moves matter.
    for (plant, mut visibility) in &mut plants {
        visibility.set_if_neq(plant.shown(&farm, crate::weather::winter()));
    }
    if let Some(mut stills) = stills {
        stills.recheck(|at| covered(&farm, at));
    }
    #[cfg(target_arch = "wasm32")]
    crate::startup::mark_latest("orchard:ground-rebuild-finish");
}

/// `legs` are the paths that come near, from `paths::chunk_legs`.
fn terrain_color(at: Vec2, legs: &[[(f32, f32); 2]]) -> [f32; 4] {
    let [r, g, b, _] = earth(at.x, at.y, paths::chunk_wear(at, legs), 0.0);
    [r, g, b, LAND]
}

fn recolor_moved_paths(mesh: &mut Mesh, old: &Sites, new: &Sites) -> bool {
    use bevy::mesh::VertexAttributeValues;

    let Some(positions) = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(VertexAttributeValues::as_float3)
    else {
        return false;
    };
    let bounds: Vec<_> = paths::changed_spur_bounds(old, new).collect();
    let (low, high) = positions
        .iter()
        .map(|&[x, _, z]| Vec2::new(x, z))
        .fold((Vec2::MAX, Vec2::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        });
    let legs = paths::chunk_legs(low, high, &paths::spurs(new));
    let changed: Vec<_> = positions
        .iter()
        .enumerate()
        .filter_map(|(index, &[x, _, z])| {
            let at = Vec2::new(x, z);
            bounds
                .iter()
                .any(|&(min, max)| at.cmpge(min - 0.001).all() && at.cmple(max + 0.001).all())
                .then(|| (index, terrain_color(at, &legs)))
        })
        .collect();
    let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
    else {
        return false;
    };
    for (index, color) in changed {
        colors[index] = color;
    }
    true
}

// Fine triangles across the entire lane network, including the dock.
const COLS: u32 = 769;
const ROWS: u32 = 641;
/// Quads along a zone's side. Shaping the land rebuilds only the zones it touches.
const ZONE: u32 = 64;

/// A zone of the ground mesh, counted from the north-west.
#[derive(Component, Clone, Copy)]
pub(crate) struct Zone(UVec2);

fn zones() -> impl Iterator<Item = UVec2> {
    (0..(ROWS - 1).div_ceil(ZONE))
        .flat_map(|row| (0..(COLS - 1).div_ceil(ZONE)).map(move |col| UVec2::new(col, row)))
}

/// Where the grid's column `col` runs.
fn grid_x(col: u32) -> f32 {
    let col = col as f32;
    // Closest about the farm, wider over the country to the west, and widest beyond it.
    (col - 652.0) * 0.18 - (296.0 - col).max(0.0) * 0.1 - (24.0 - col).max(0.0) * 1.55
}

/// Where row `row` runs, keeping the playable mesh and spreading distant vertices.
fn grid_z(row: u32) -> f32 {
    let depth = row as f32 - 298.0;
    depth * 0.18 + (depth - depth.clamp(-250.0, 320.0)) * 0.62
}

fn zone_bounds(zone: UVec2) -> (Vec2, Vec2) {
    let (low, high) = (zone * ZONE, (zone + 1) * ZONE);
    (
        Vec2::new(grid_x(low.x), grid_z(low.y)),
        Vec2::new(grid_x(high.x.min(COLS - 1)), grid_z(high.y.min(ROWS - 1))),
    )
}

fn terrain_zone(zone: UVec2, spurs: &[[(f32, f32); 2]]) -> Mesh {
    let low = zone * ZONE;
    let high = ((zone + 1) * ZONE).min(UVec2::new(COLS - 1, ROWS - 1));
    grid_mesh(low, high, spurs)
}

/// The steepest ground that throws no shadow, as rise over run. The sun never stands lower than
/// 0.42 radians, at sunrise, where a slope has to reach 0.446 before it hides anything.
const SHADELESS: f32 = 0.42;

/// Whether no part of this ground can throw a shadow. Each zone is 8,192 triangles, drawn again
/// in every shadow map.
fn lies_flat(mesh: &Mesh) -> bool {
    let (Some(positions), Some(indices)) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(bevy::mesh::VertexAttributeValues::as_float3),
        mesh.indices(),
    ) else {
        return false;
    };
    let corners: Vec<usize> = indices.iter().collect();
    corners.chunks_exact(3).all(|corner| {
        let [a, b, c] = [corner[0], corner[1], corner[2]].map(|i| Vec3::from(positions[i]));
        let up = (b - a).cross(c - a);
        up.xz().length() <= SHADELESS * up.y.abs()
    })
}

/// The ground from grid point `low` to `high`. Its normals are read from the heights one
/// point further out, so neighbouring zones light without a seam.
fn grid_mesh(low: UVec2, high: UVec2, spurs: &[[(f32, f32); 2]]) -> Mesh {
    let from = low.saturating_sub(UVec2::ONE);
    let to = (high + 1).min(UVec2::new(COLS - 1, ROWS - 1));
    let wide = to.x - from.x + 1;
    let mut heights = Vec::with_capacity((wide * (to.y - from.y + 1)) as usize);
    for row in from.y..=to.y {
        for col in from.x..=to.x {
            heights.push(height(grid_x(col), grid_z(row)));
        }
    }
    let at_height = |col: u32, row: u32| heights[((row - from.y) * wide + col - from.x) as usize];
    let legs = paths::chunk_legs(
        Vec2::new(grid_x(low.x), grid_z(low.y)),
        Vec2::new(grid_x(high.x), grid_z(high.y)),
        spurs,
    );
    let size = high - low + 1;
    let mut positions = Vec::with_capacity((size.x * size.y) as usize);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(((size.x - 1) * (size.y - 1) * 6) as usize);
    for row in low.y..=high.y {
        let z = grid_z(row);
        let (north, south) = (row.saturating_sub(1).max(from.y), (row + 1).min(to.y));
        for col in low.x..=high.x {
            let x = grid_x(col);
            let (west, east) = (col.saturating_sub(1).max(from.x), (col + 1).min(to.x));
            positions.push([x, at_height(col, row), z]);
            let across =
                (at_height(east, row) - at_height(west, row)) / (grid_x(east) - grid_x(west));
            let along =
                (at_height(col, south) - at_height(col, north)) / (grid_z(south) - grid_z(north));
            normals.push(Vec3::new(-across, 1.0, -along).normalize().to_array());
            colors.push(terrain_color(Vec2::new(x, z), &legs));
            if row < high.y && col < high.x {
                let base = (row - low.y) * size.x + col - low.x;
                indices.extend([
                    base,
                    base + size.x,
                    base + 1,
                    base + 1,
                    base + size.x,
                    base + size.x + 1,
                ]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

#[cfg(test)]
fn terrain(sites: &Sites) -> Mesh {
    grid_mesh(
        UVec2::ZERO,
        UVec2::new(COLS - 1, ROWS - 1),
        &paths::spurs(sites),
    )
}

/// Where the lane passes under the timber gate to the south meadow.
const GATE: Vec2 = Vec2::new(-9.5, 44.4);
/// Half the way between the gate's posts, middle to middle.
const GATE_HALF: f32 = 0.85;

/// Two great posts, a lintel and braces over the lane.
fn meadow_gate(commands: &mut Commands, art: &mut Visuals) {
    let timber = Color::srgb(0.30, 0.19, 0.12);
    let pale = Color::srgb(0.57, 0.39, 0.23);
    let stone = Color::srgb(0.55, 0.51, 0.45);
    let mut part = |x: f32, y: f32, size: (f32, f32, f32), color: Color, lean: f32| {
        let piece = Piece::new(Bevel, (GATE.x + x, y, GATE.y), size, color).rolled(lean);
        art.spawn(commands, None, piece);
    };
    for side in [-1.0, 1.0] {
        let x = side * GATE_HALF;
        part(x, 0.95, (0.32, 1.9, 0.32), timber, 0.0);
        part(x, 0.08, (0.46, 0.2, 0.46), stone, 0.0);
        part(
            x - side * 0.3,
            1.62,
            (0.68, 0.15, 0.15),
            timber,
            side * 0.75,
        );
    }
    part(0.0, 1.98, (GATE_HALF * 2.0 + 0.8, 0.3, 0.36), timber, 0.0);
    part(0.0, 2.19, (GATE_HALF * 2.0 + 1.0, 0.1, 0.46), pale, 0.0);
}

/// The lens while the farmer takes time off, and the height it centres on.
const CHILL_SCALE: f32 = 0.55;
const CHILL_HEIGHT: f32 = 0.6;
// A standing farmer is taller: a wider lens, centred higher.
const STAND_SCALE: f32 = 0.7;
const STAND_HEIGHT: f32 = 0.95;

type FollowCamera = (With<YardCamera>, Without<Player>);

#[derive(Default)]
pub(crate) struct RoomView {
    zoom: f32,
    pan: Vec2,
}

impl RoomView {
    fn scale(&self, aspect: f32) -> f32 {
        // Fit the projected room continuously across portrait and landscape screens.
        12.8_f32.max(18.6 / aspect) / 5.9_f32.max(3.5 / aspect) / (1.0 + self.zoom)
    }
}

pub(crate) fn follow_player(
    farm: Res<crate::farm::Farm>,
    time: Option<Res<Time>>,
    player: Query<(&Transform, &Player)>,
    mut cameras: Query<(&mut Transform, &Projection), FollowCamera>,
    // How far the view looks ahead of the boat, and how far it has eased into sailing.
    mut voyage: Local<(Vec3, f32)>,
    // Where the view is centred while the farmer walks: it trails them a little.
    mut glide: Local<Option<Vec3>>,
    shake: Option<ResMut<crate::farm::Shake>>,
    mut jolt: Local<f32>,
    mut view: Local<RoomView>,
    camera_size: Query<&Window, With<bevy::window::PrimaryWindow>>,
    wheel: Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    motion: Option<Res<bevy::input::mouse::AccumulatedMouseMotion>>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
) {
    if let (Ok((player, farmer)), Ok((mut camera, projection))) =
        (player.single(), cameras.single_mut())
    {
        let aspect = match projection {
            Projection::Perspective(view) => view.aspect_ratio,
            _ => 1.0,
        };
        let sailing = farm.under_way() && !farm.is_diving();
        let calm = crate::farm::calm();
        let dt = time.map_or(0.0, |time| time.delta_secs());
        let way = if sailing && !calm {
            farmer.velocity().with_y(0.0)
        } else {
            Vec3::ZERO
        };
        voyage.0 = voyage.0.lerp(way * 0.9, 1.0 - (-1.4 * dt).exp());
        voyage.1 += (f32::from(sailing) - voyage.1) * (1.0 - (-2.0 * dt).exp());
        let (ahead, aboard) = *voyage;
        // The view draws back as she gathers way.
        let pace = (way.length() / 3.5).min(1.0);
        let room = farm.room();
        if room.is_none() {
            *view = RoomView::default();
        }
        let scale = if room.is_some() {
            if let Some(scroll) = wheel {
                let step = match scroll.unit {
                    bevy::input::mouse::MouseScrollUnit::Line => 0.15,
                    bevy::input::mouse::MouseScrollUnit::Pixel => 0.0015,
                };
                view.zoom = (view.zoom + scroll.delta.y * step).clamp(0.0, 2.0);
            }
            view.scale(aspect)
        } else if farm.is_diving() {
            if farm.close_view { 0.85 } else { 1.25 }
        } else if farm.boat_camera().is_some() {
            1.58
        } else if farm.choosing_storefront() {
            // The tallest roof has to clear the screen above the catalogue.
            1.75
        } else if farm.designing() {
            1.04
        } else if farm.close_view && farm.under_sail() {
            1.2
        } else if farm.close_view {
            1.0
        } else {
            OVERVIEW_SCALE
        };
        let scale = if sailing && room.is_none() && farm.boat_camera().is_none() {
            let wide = if farm.close_view {
                1.2 + 0.3 * pace
            } else {
                2.35 + 0.45 * pace
            };
            scale + (wide - scale) * aboard
        } else {
            scale
        };
        // Time off draws the view in on the farmer.
        let afoot = room.is_none()
            && !farm.is_diving()
            && !farm.designing()
            && farm.boat_camera().is_none();
        let chill = if afoot { farm.chill_focus() } else { 0.0 };
        let upright = farm.chill_upright();
        let close = CHILL_SCALE.lerp(STAND_SCALE, upright).min(scale);
        let lens = scale + (close - scale) * chill;
        let boat_view = farm.boat_camera().filter(|_| !farm.is_diving());
        let (target, offset) = if let Some(room) = room {
            let offset = Vec3::new(3.0, 7.0, 8.0);
            let forward = offset.xz().normalize();
            let right = Vec2::new(forward.y, -forward.x);
            let focus = room.lerp(player.translation.xz(), view.zoom.min(1.0));
            if view.zoom == 0.0 {
                view.pan = Vec2::ZERO;
            } else if buttons.is_some_and(|b| b.pressed(MouseButton::Middle))
                && let Some(motion) = motion
                && let Ok(size) = camera_size.single()
            {
                let delta = motion.delta
                    * stand_off(scale, aspect)
                    * (2.0 * (FOV / 2.0).tan() / size.height());
                view.pan -= right * delta.x + forward * delta.y / offset.normalize().y;
            }
            let limit = Vec2::new(7.0, 5.0);
            let centre = (focus + view.pan).clamp(room - limit, room + limit);
            view.pan = centre - focus;
            let shift = if farm.decorating() { scale * 1.05 } else { 0.0 };
            let at = centre + forward * shift;
            (Vec3::new(at.x, 0.55, at.y), offset)
        } else if let Some(boat) = boat_view {
            (
                boat + Vec3::new(0.18, 1.06, -0.31),
                Vec3::new(7.0, 4.2, 4.0),
            )
        } else if farm.designing() {
            let stand = crate::farm::stand_at();
            // The wide view aims higher. It stands no further back, which would bring the
            // trees in front of the stand into the picture.
            let height = if farm.choosing_storefront() {
                1.25
            } else {
                -0.18
            };
            (
                Vec3::new(stand.x, height, stand.y - 0.94),
                Vec3::new(-2.6, 3.7, 8.0),
            )
        } else {
            // The view eases after the farmer and looks a little ahead of the way they walk, so
            // starts and stops are soft. A jump, such as a door, snaps; so does reduced motion.
            let goal = player.translation + farmer.velocity().with_y(0.0) * 0.25;
            let centre = match *glide {
                Some(at) if !calm && at.distance(goal) < 2.5 => {
                    at.lerp(goal, 1.0 - (-7.0 * dt).exp())
                }
                _ => goal,
            };
            *glide = Some(centre);
            (
                centre
                    + ahead
                    + CAMERA_TARGET.lerp(Vec3::Y * CHILL_HEIGHT.lerp(STAND_HEIGHT, upright), chill)
                    + Vec3::Y
                        * if farm.under_sail() && farm.close_view {
                            0.65
                        } else {
                            0.0
                        },
                CAMERA_OFFSET - CAMERA_TARGET,
            )
        };
        if room.is_some() || boat_view.is_some() || farm.designing() {
            *glide = None;
        }
        // Each view picks the side to look from; the scale picks how far back.
        let offset = offset.normalize() * stand_off(lens, aspect);
        // A tree landing jolts the view; the jolt dies away, and reduced motion has none.
        let shaken = match shake {
            Some(mut shake) if !calm => {
                *jolt += dt * 70.0;
                let size = shake.0;
                shake.0 *= (-9.0 * dt).exp();
                Vec3::new((*jolt).sin(), (*jolt * 0.77 + 1.3).sin(), 0.0) * size
            }
            _ => Vec3::ZERO,
        };
        *camera = Transform::from_translation(target + offset + shaken).looking_at(target, Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_fits_across_screen_shapes_and_zooms_in() {
        for aspect in [0.45, 0.9, 1.0, 1.78] {
            let mut view = RoomView::default();
            let height = stand_off(view.scale(aspect), aspect) * 2.0 * (FOV / 2.0).tan();
            assert!(height >= 12.79 && height * aspect >= 18.59);
            let overview = view.scale(aspect);
            view.zoom = 1.0;
            assert_eq!(view.scale(aspect), overview / 2.0);
        }
    }

    #[test]
    fn every_lamp_fits_in_every_browser_cluster() {
        // Bevy's WebGL 2 limits: 16,384 indices and 204 lamps.
        assert!(WEB_CLUSTERS * 204 <= 16_384);
    }

    #[test]
    fn the_beach_is_walked_down_to_the_sea_and_the_harbour_has_none() {
        let dock = crate::farm::dock_at().y;
        assert_eq!(crate::farm::coast(dock), crate::farm::turf_line(dock));
        for z in [-5.0f32, 7.0, 22.0, 40.0] {
            let (turf, sea) = (crate::farm::turf_line(z), crate::farm::coast(z));
            assert!(sea - turf > 2.8, "{z}");
            for step in 0..=20 {
                let at = Vec2::new(turf + (sea - turf) * step as f32 / 20.0, z);
                let (foot, sand) = (relief::footing(at), height(at.x, at.y));
                assert!((foot - sand).abs() < 0.04, "{at}: {foot} over {sand}");
                assert!(!relief::steep(at), "{at}");
            }
            assert!((height(sea, z) - crate::farm::SEA_LEVEL).abs() < 0.03);
        }
        // Level with the meadow out on the boards.
        assert_eq!(relief::footing(Vec2::new(16.0, 2.5)), 0.0);
    }

    #[test]
    fn paths_and_the_town_stay_on_level_ground() {
        for path in paths::fixed() {
            for at in ground::walk(path) {
                // The ways to the piers end over the sand.
                assert!(crate::farm::on_pier(at) || !relief::rugged(at), "{at}");
            }
        }
        for building in town::buildings() {
            assert!(!relief::rugged(building.at), "{}", building.at);
        }
    }

    #[test]
    fn one_shadow_cascade_covers_the_ground_in_view() {
        let mut app = App::new();
        app.add_systems(Update, fit_shadows);
        let camera =
            Transform::from_translation(CAMERA_OFFSET * 3.15).looking_at(Vec3::ZERO, Vec3::Y);
        let view = PerspectiveProjection {
            fov: FOV,
            ..default()
        };
        app.world_mut()
            .spawn((YardCamera, camera, Projection::Perspective(view)));
        let sun = app
            .world_mut()
            .spawn((light::Sun, CascadeShadowConfig::default()))
            .id();
        app.update();
        let shadows = app.world().get::<CascadeShadowConfig>(sun).unwrap();
        assert_eq!(shadows.bounds.len(), 1);
        // How deep the ground lies at the foot and the top of the screen.
        for edge in [-FOV / 2.0, FOV / 2.0] {
            let ray = camera.rotation * Vec3::new(0.0, edge.tan(), -1.0);
            // A ray one metre deep along the view falls this far.
            let depth = camera.translation.y / -ray.y;
            assert!(depth > shadows.minimum_distance && depth < shadows.bounds[0]);
        }
    }

    #[test]
    fn only_ground_too_level_to_shade_anything_skips_the_shadow_maps() {
        for (_, _, sky) in light::times() {
            assert!(SHADELESS < (-sky.angle.0).tan());
        }
        let level = zones()
            .filter(|&zone| lies_flat(&terrain_zone(zone, &[])))
            .count();
        assert!(level * 2 > zones().count());
        // Banks and hills still throw theirs.
        assert!(level < zones().count());
    }

    #[test]
    fn overview_widens_the_field_without_changing_the_follow_target() {
        let mut app = App::new();
        app.init_resource::<crate::farm::Farm>()
            .add_systems(Update, follow_player);
        let position = Vec3::new(2., 0., -4.);
        app.world_mut()
            .spawn((Player::default(), Transform::from_translation(position)));
        let camera = app
            .world_mut()
            .spawn((
                YardCamera,
                Transform::default(),
                Projection::Perspective(PerspectiveProjection::default()),
            ))
            .id();
        for (close, scale) in [(false, 3.15), (true, 1.), (false, 3.15)] {
            app.world_mut()
                .resource_mut::<crate::farm::Farm>()
                .close_view = close;
            app.update();
            let entity = app.world().entity(camera);
            let offset = entity.get::<Transform>().unwrap().translation - position - CAMERA_TARGET;
            let away = (CAMERA_OFFSET - CAMERA_TARGET).normalize() * stand_off(scale, 16.0 / 9.0);
            assert!(offset.abs_diff_eq(away, 1e-4), "{offset} {away}");
        }
    }

    #[test]
    fn the_view_trails_a_walking_farmer_and_snaps_to_a_jump() {
        let mut app = App::new();
        app.init_resource::<crate::farm::Farm>()
            .init_resource::<Time>()
            .add_systems(Update, follow_player);
        let farmer = app
            .world_mut()
            .spawn((Player::default(), Transform::from_translation(Vec3::ZERO)))
            .id();
        let camera = app
            .world_mut()
            .spawn((
                YardCamera,
                Transform::default(),
                Projection::Perspective(PerspectiveProjection::default()),
            ))
            .id();
        let away = (CAMERA_OFFSET - CAMERA_TARGET).normalize() * stand_off(3.15, 16.0 / 9.0);
        let centre = |app: &App| {
            app.world()
                .entity(camera)
                .get::<Transform>()
                .unwrap()
                .translation
                .x
                - CAMERA_TARGET.x
                - away.x
        };
        let step = |app: &mut App, to: f32| {
            app.world_mut()
                .entity_mut(farmer)
                .get_mut::<Transform>()
                .unwrap()
                .translation
                .x = to;
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(16));
            app.update();
        };
        step(&mut app, 0.0);
        step(&mut app, 1.0);
        let trailing = centre(&app);
        assert!(trailing > 0.0 && trailing < 0.5, "{trailing}");
        for _ in 0..120 {
            step(&mut app, 1.0);
        }
        assert!((centre(&app) - 1.0).abs() < 0.01);
        step(&mut app, 30.0);
        assert!((centre(&app) - 30.0).abs() < 0.01);
    }
}
#[test]
fn recoloring_a_moved_path_matches_a_full_terrain_rebuild() {
    let old = Sites::default();
    // The greenhouse goes far enough off the lane for its own path to show.
    let new = serde_json::from_str("[[-180,-10],[-174,-74],[-104,-98],[-212,14]]").unwrap();
    let mut updated = terrain(&old);
    let original_colors = updated.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().clone();
    assert!(recolor_moved_paths(&mut updated, &old, &new));
    let rebuilt = terrain(&new);
    assert_ne!(
        updated.attribute(Mesh::ATTRIBUTE_COLOR),
        Some(&original_colors)
    );
    for attribute in [
        Mesh::ATTRIBUTE_POSITION,
        Mesh::ATTRIBUTE_NORMAL,
        Mesh::ATTRIBUTE_COLOR,
    ] {
        assert_eq!(updated.attribute(attribute), rebuilt.attribute(attribute));
    }
}
