//! The farmer on the page where the player makes them, before there is a farm. The page draws the
//! choices and says where to stand and which way to turn (`assets/farm/ui/creator.js`); `look.rs`
//! dresses them, just as it does the farmer.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages, core_pipeline::tonemapping::Tonemapping, gltf::Gltf,
    light::AmbientLight, prelude::*,
};

use super::{
    SIZE,
    animate::rig,
    look::{Fitting, Wearer},
    villagers,
};
use crate::startup::{self, Session};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod page;

const BACKDROP: &str = "farm/people/camp.jpg";
/// Its width for its height.
const BACKDROP_SHAPE: f32 = 16.0 / 9.0;
/// Narrow, so that standing to one side of the view does not show the farmer from the side.
const LENS: f32 = 0.24;
/// The middle of what is shown and how much of it there is, in metres: the whole farmer, or their
/// head.
const WHOLE: Vec2 = Vec2::new(0.84, 1.86);
const CLOSE: Vec2 = Vec2::new(1.26, 0.84);

pub(crate) struct Creator;

impl Plugin for Creator {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use super::farmer;
            farmer::show(&farmer::current(), false);
            app.add_systems(OnEnter(Session::Character), page::enter)
                .add_systems(OnExit(Session::Character), page::leave)
                .add_systems(
                    Update,
                    (page::stand, page::scroll, page::draw)
                        .chain()
                        .before(frame)
                        .run_if(in_state(Session::Character)),
                );
        }
        #[cfg(target_arch = "wasm32")]
        app.add_systems(
            Update,
            listen.before(frame).run_if(in_state(Session::Character)),
        );
        app.init_resource::<Stand>()
            .add_systems(OnEnter(Session::Character), enter)
            .add_systems(OnExit(Session::Character), leave)
            .add_systems(
                Update,
                (appear, put_tools_away, breathe, frame, tell).run_if(in_state(Session::Character)),
            );
    }
}

#[derive(Component)]
struct Model;

/// Where the farmer's own scene goes.
#[derive(Component)]
struct Farmer;

#[derive(Component)]
struct Eye {
    /// The middle and the height of what is in view now.
    view: Option<Vec2>,
}

#[derive(Component)]
struct Backdrop;

/// Keeps the files the page needs from being dropped between two looks, and before the farm asks
/// for the same ones: each would be downloaded and read again.
///
/// The parts are kept as the scene the racks and the villagers ask for. Asking for the file in one
/// place and for its scene in another starts two downloads while neither is done.
#[derive(Resource)]
struct Kept {
    farmer: Handle<Gltf>,
    _parts: Handle<WorldAsset>,
}

/// Where on the page the farmer stands, as shares of it, how far they are turned, and whether
/// their head fills it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
struct Stand {
    middle: Vec2,
    size: Vec2,
    turn: f32,
    close: bool,
}

impl Stand {
    #[cfg(any(test, target_arch = "wasm32"))]
    fn read(text: &str) -> Option<Self> {
        let numbers: Vec<f32> = text
            .split_whitespace()
            .map(|number| {
                number
                    .parse()
                    .ok()
                    .filter(|number: &f32| number.is_finite())
            })
            .collect::<Option<_>>()?;
        let [x, y, wide, tall, turn, close] = numbers[..] else {
            return None;
        };
        (wide > 0.0 && tall > 0.0).then_some(Self {
            middle: Vec2::new(x + wide / 2.0, y + tall / 2.0),
            size: Vec2::new(wide, tall),
            turn,
            close: close > 0.0,
        })
    }

    /// How much the whole window shows, in metres of height, for `tall` to fit where they stand.
    fn window(&self, tall: f32, aspect: f32) -> f32 {
        // The farmer is about three quarters as wide as tall, with their arms.
        (tall / self.size.y).max(tall * 0.75 / (self.size.x * aspect))
    }

    /// How tall the backdrop is and how far up its middle sits, in heights of the window. It ends
    /// just under their feet, so that they stand on its ground above the choices on a phone too.
    fn backdrop(&self, aspect: f32) -> (f32, f32) {
        let end = (self.middle.y + self.size.y / 2.0 + 0.05).min(1.0);
        let tall = end.max(aspect / BACKDROP_SHAPE);
        (tall, 0.5 - end + tall / 2.0)
    }
}

fn enter(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut time: ResMut<Time<Virtual>>,
) {
    // Stopped until there is a farm, but the farmer breathes here.
    time.unpause();
    let here = DespawnOnExit(Session::Character);
    commands.insert_resource(Kept {
        farmer: assets.load(rig()),
        _parts: assets
            .load_builder()
            .with_settings(villagers::off_the_gpu)
            .load(GltfAssetLabel::Scene(0).from_asset(villagers::WARDROBE)),
    });
    commands
        .spawn((
            here.clone(),
            Model,
            Wearer,
            Transform::IDENTITY,
            // In the browser a painting covers them until they are ready.
            if cfg!(target_arch = "wasm32") {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ))
        .with_child((
            Farmer,
            Transform::from_scale(Vec3::splat(SIZE)),
            Visibility::Inherited,
        ));
    commands.spawn((
        here.clone(),
        Mesh3d(meshes.add(shade())),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.004, 0.0),
    ));
    // The last of the day from the front and one side, so that a face has a light and a dark half,
    // and the fire and lantern behind them along the other edge: a lamp, for a browser has room for one sun. Nothing
    // maps the tones here, so all of it together has to stay below white, and then skin and cloth
    // are the colours that were picked.
    commands.spawn((
        here.clone(),
        DirectionalLight {
            illuminance: 2_400.0,
            color: Color::srgb(1.0, 0.94, 0.85),
            ..default()
        },
        Transform::from_xyz(-1.9, 2.7, 4.6).looking_at(Vec3::Y, Vec3::Y),
    ));
    commands.spawn((
        here.clone(),
        PointLight {
            intensity: 620_000.0,
            color: Color::srgb(1.0, 0.64, 0.34),
            range: 8.0,
            ..default()
        },
        Transform::from_xyz(1.6, 1.3, -1.7),
    ));
    commands
        .spawn((
            here,
            Eye { view: None },
            Camera3d::default(),
            Tonemapping::None,
            Camera {
                // Over the curtain, which goes on hiding the farm.
                order: 3,
                ..default()
            },
            AmbientLight {
                color: Color::srgb(1.0, 0.92, 0.92),
                brightness: 460.0,
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: LENS,
                ..default()
            }),
            Transform::from_xyz(0.0, 1.0, 10.0),
        ))
        .with_child((
            Backdrop,
            Mesh3d(meshes.add(Rectangle::new(BACKDROP_SHAPE, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                unlit: true,
                base_color_texture: Some(assets.load(BACKDROP)),
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, -30.0),
        ));
}

fn leave(mut time: ResMut<Time<Virtual>>) {
    time.pause();
}

/// The soft shade they stand on: close about the feet, and away from the fire.
fn shade() -> Mesh {
    const ROUND: u32 = 40;
    let mut places = Vec::new();
    let mut colors = Vec::new();
    let mut corners = Vec::new();
    for (middle, reach, dark) in [
        (Vec2::new(-0.26, 0.42), Vec2::new(0.72, 0.95), 0.50),
        (Vec2::new(0.0, 0.04), Vec2::new(0.42, 0.42), 0.90),
    ] {
        let first = places.len() as u32;
        places.push([middle.x, 0.0, middle.y]);
        colors.push([0.03, 0.012, 0.01, dark]);
        for step in 0..ROUND {
            let (sin, cos) = (step as f32 / ROUND as f32 * TAU).sin_cos();
            places.push([middle.x + cos * reach.x, 0.0, middle.y + sin * reach.y]);
            colors.push([0.03, 0.012, 0.01, 0.0]);
        }
        corners.extend(
            (0..ROUND).flat_map(|step| {
                [0, (step + 1) % ROUND + 1, step + 1].map(|corner| first + corner)
            }),
        );
    }
    let normals = vec![[0.0, 1.0, 0.0]; places.len()];
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(bevy::mesh::Indices::U32(corners))
}

/// Their model holds every tool there is, all in hand at once.
fn put_tools_away(mut commands: Commands, nodes: Query<(Entity, &Name), Added<Name>>) {
    for (node, name) in &nodes {
        if name.starts_with("Tool_") {
            commands.entity(node).insert(Visibility::Hidden);
        }
    }
}

/// Brings the farmer in once the whole file is there. Asking for its scene while the file is still
/// on its way would download it a second time.
fn appear(
    mut commands: Commands,
    kept: Res<Kept>,
    files: Res<Assets<Gltf>>,
    waiting: Query<Entity, (With<Farmer>, Without<WorldAssetRoot>)>,
) {
    let Some(scene) = files.get(&kept.farmer).and_then(|file| file.scenes.first()) else {
        return;
    };
    for entity in &waiting {
        commands
            .entity(entity)
            .insert(WorldAssetRoot(scene.clone()));
    }
}

fn breathe(
    mut commands: Commands,
    kept: Res<Kept>,
    files: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    models: Query<(), With<Model>>,
    parents: Query<&ChildOf>,
    mut rigs: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    for (entity, mut player) in &mut rigs {
        if !parents.iter_ancestors(entity).any(|up| models.contains(up)) {
            continue;
        }
        let Some(idle) = files
            .get(&kept.farmer)
            .and_then(|file| file.named_animations.get("idle"))
        else {
            continue;
        };
        let (graph, node) = AnimationGraph::from_clip(idle.clone());
        player.play(node).repeat();
        commands
            .entity(entity)
            .insert(AnimationGraphHandle(graphs.add(graph)));
    }
}

/// Asks the page where to stand.
#[cfg(target_arch = "wasm32")]
fn listen(mut stand: ResMut<Stand>) {
    if let Some(now) = startup::page_says("data-stand").and_then(|text| Stand::read(&text)) {
        stand.set_if_neq(now);
    }
}

/// Stands the farmer where the page has room for them.
fn frame(
    time: Res<Time<Real>>,
    stand: Res<Stand>,
    mut models: Query<&mut Transform, (With<Model>, Without<Eye>, Without<Backdrop>)>,
    mut eyes: Query<(&mut Eye, &mut Transform, &Camera), Without<Backdrop>>,
    mut backdrops: Query<&mut Transform, With<Backdrop>>,
) {
    let Ok((mut eye, mut at, camera)) = eyes.single_mut() else {
        return;
    };
    // Until the page has said where.
    if stand.size == Vec2::ZERO {
        return;
    }
    let Some(window) = camera.logical_viewport_size().filter(|size| size.y > 0.0) else {
        return;
    };
    let aspect = window.x / window.y;
    for mut model in &mut models {
        model.rotation = Quat::from_rotation_y(stand.turn.to_radians());
    }
    let wanted = if stand.close { CLOSE } else { WHOLE };
    let ease = 1.0 - (-time.delta_secs() / 0.09).exp();
    let view = eye.view.map_or(wanted, |view| view.lerp(wanted, ease));
    eye.view = Some(view);
    let tall = stand.window(view.y, aspect);
    let away = tall / 2.0 / (LENS / 2.0).tan();
    at.translation = Vec3::new(
        (0.5 - stand.middle.x) * tall * aspect,
        view.x + (stand.middle.y - 0.5) * tall,
        away,
    );
    for mut backdrop in &mut backdrops {
        let behind = away + 4.0;
        let high = 2.0 * behind * (LENS / 2.0).tan();
        let (scale, up) = stand.backdrop(aspect);
        backdrop.translation = Vec3::new(0.0, high * up, -behind);
        backdrop.scale = Vec3::splat(high * scale);
    }
}

/// Lets the page know when what it shows is what was chosen.
fn tell(
    kept: Res<Kept>,
    assets: Res<AssetServer>,
    fitting: Res<Fitting>,
    parts: Query<&Name>,
    #[cfg(not(target_arch = "wasm32"))] mut models: Query<&mut Visibility, With<Model>>,
) {
    let there = |file: &Handle<Gltf>| assets.is_loaded_with_dependencies(file);
    let ready = there(&kept.farmer)
        && fitting.done()
        && parts.iter().any(|name| name.as_str() == "body.head");
    startup::tell_page("data-ready", ready);
    // Nobody is seen half dressed. Once there, they stay while another part is fitted.
    #[cfg(not(target_arch = "wasm32"))]
    for mut model in &mut models {
        if ready {
            model.set_if_neq(Visibility::Inherited);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_says_where_to_stand() {
        let stand = Stand::read("0.1 0 0.4 1 -30 1").unwrap();
        assert!(stand.middle.abs_diff_eq(Vec2::new(0.3, 0.5), 1e-6));
        assert_eq!((stand.turn, stand.close), (-30.0, true));
        for wrong in [
            "",
            "0 0 1 1 0",
            "0 0 0 1 0 0",
            "0 0 1 NaN 0 0",
            "a b c d e f",
        ] {
            assert_eq!(Stand::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_narrow_place_shows_more_of_the_room_so_nothing_is_cut_off() {
        let wide = Stand::read("0 0 1 1 0 0").unwrap();
        assert_eq!(wide.window(2.0, 2.0), 2.0);
        let narrow = Stand::read("0 0 0.5 1 0 0").unwrap();
        assert_eq!(narrow.window(2.0, 1.0), 3.0);
    }

    #[test]
    fn the_backdrop_fills_the_view_down_to_their_feet() {
        for (at, aspect) in [
            ("0 0.03 0.63 0.92 0 0", 16.0 / 9.0),
            ("0 0.03 0.45 0.92 0 0", 2.4),
            ("0 0.01 1 0.36 0 0", 0.46),
        ] {
            let stand = Stand::read(at).unwrap();
            let (tall, up) = stand.backdrop(aspect);
            let feet = 0.5 - (stand.middle.y + stand.size.y / 2.0);
            assert!(up + tall / 2.0 >= 0.499);
            assert!(up - tall / 2.0 <= feet && up - tall / 2.0 >= feet - 0.051);
            assert!(tall * BACKDROP_SHAPE >= aspect * 0.999);
        }
    }
}
