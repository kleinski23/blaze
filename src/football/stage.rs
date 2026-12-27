//! The village green the pitch lies on: what stands round it, the afternoon light, and the
//! camera that follows the ball along the touchline.

use bevy::{
    camera::visibility::{NoAutoAabb, NoFrustumCulling},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    prelude::*,
};

use super::{
    Kickabout,
    field::HALF,
    paint::{Finish, Paint},
    pitch,
    play::{self, Phase},
    turf::{Blades, Sky, Turf},
};
use crate::{
    grade::Vignette,
    quality,
    startup::Session,
    still::{Place, Still},
    visual, weld, world,
};

/// How wide the view opens from top to bottom, how far back it is taken from, and how high
/// up for the broadcast view.
const FOV: f32 = 34.0 * std::f32::consts::PI / 180.0;
const AWAY: f32 = 17.0;
const FURTHEST: f32 = 24.0;
const HIGH: f32 = 7.5;
/// How far along the pitch the middle of the view goes, either way.
const END: f32 = 9.4;
/// How far off the sky is.
const FAR: f32 = 240.0;
const AIR: Color = Color::srgb(0.70, 0.78, 0.80);

/// What the village sets out round the pitch: the model, where it stands, which way it is turned
/// in degrees from the camera, and its size.
#[rustfmt::skip]
const HOUSES: [(&str, f32, f32, f32, f32); 9] = [
    ("town/cabin", -33.5, -25.6, 14.0, 1.15),
    ("town/cottage", -25.1, -24.4, 8.0, 1.15),
    ("town/townhouse", -17.0, -24.8, 4.0, 1.15),
    ("town/bakery", -9.0, -24.4, 0.0, 1.15),
    ("town/pub", -0.2, -24.8, 0.0, 1.15),
    ("town/florist", 8.4, -24.4, -3.0, 1.15),
    ("town/general-store", 17.1, -24.6, -6.0, 1.15),
    ("town/cottage", 26.4, -24.8, -12.0, 1.15),
    ("town/church", 37.3, -29.0, -20.0, 1.3),
];

#[rustfmt::skip]
const TREES: [(&str, f32, f32, f32, f32); 17] = [
    ("oak-tree", -14.2, -15.7, 45.0, 2.35),
    ("oak-tree", -5.0, -17.2, 90.0, 1.55),
    ("oak-tree", 5.9, -15.8, 10.0, 2.15),
    ("oak-tree", 15.0, -17.0, 170.0, 2.05),
    ("oak-tree", -31.5, -15.0, 20.0, 1.5),
    ("oak-tree", -28.8, -29.6, 80.0, 1.6),
    ("pear-tree", -20.9, -22.6, 0.0, 1.05),
    ("oak-tree", -11.7, -30.4, 140.0, 3.1),
    ("apple-tree", -4.5, -23.0, 60.0, 1.0),
    ("oak-tree", 5.4, -30.6, 200.0, 3.4),
    ("pear-tree", 12.8, -22.8, 90.0, 1.05),
    ("oak-tree", 21.2, -30.0, 30.0, 1.7),
    ("oak-tree", 25.4, -14.4, 250.0, 1.35),
    ("apple-tree", 21.0, -8.2, 120.0, 1.15),
    ("oak-tree", 24.6, -3.0, 300.0, 1.45),
    ("oak-tree", -20.4, -8.6, 170.0, 1.35),
    ("apple-tree", -18.2, -2.4, 10.0, 1.1),
];

/// Small things, joined together in low graphics.
#[rustfmt::skip]
const FURNISHING: [(&str, f32, f32, f32, f32); 34] = [
    ("yard/park-bench", -9.4, -10.9, 0.0, 1.0),
    ("yard/park-bench", 1.7, -10.9, 0.0, 1.0),
    ("yard/hay-bales", -4.0, -10.9, 12.0, 1.0),
    ("yard/hay-bales", 9.6, -10.9, -14.0, 1.0),
    ("yard/cider-barrels", 6.2, -10.9, 0.0, 0.9),
    ("yard/flower-bed", -1.2, -10.8, 0.0, 1.0),
    ("yard/flower-bed", -12.4, -10.7, 0.0, 1.0),
    ("yard/farm-cart", 13.6, -11.0, -24.0, 1.0),
    ("yard/milk-churns", -6.6, -10.8, 0.0, 1.0),
    ("yard/cider-barrels", 17.6, -9.2, -70.0, 0.9),
    ("yard/parasol-table", -16.6, -11.0, 0.0, 1.0),
    ("yard/lamp-post", -15.2, -12.0, 0.0, 1.0),
    ("yard/lamp-post", -5.4, -12.0, 0.0, 1.0),
    ("yard/lamp-post", 4.4, -12.0, 0.0, 1.0),
    ("yard/lamp-post", 15.6, -12.0, 0.0, 1.0),
    ("yard/hedge-1x5", -24.2, -15.4, 0.0, 1.0),
    ("yard/hedge-1x5", 17.8, -15.2, 0.0, 1.0),
    ("yard/lavender-row", -10.6, -15.1, 0.0, 1.0),
    ("yard/lavender-row", 3.3, -15.1, 0.0, 1.0),
    ("yard/tulip-tub", -5.4, -15.2, 0.0, 1.0),
    ("yard/tulip-tub", 8.9, -15.2, 0.0, 1.0),
    ("yard/hedge-1x3", 19.0, -5.0, 90.0, 1.0),
    ("yard/hedge-1x3", 19.0, -1.2, 90.0, 1.0),
    ("yard/hedge-1x3", 19.0, 2.6, 90.0, 1.0),
    ("yard/hedge-1x3", 19.0, 6.4, 90.0, 1.0),
    ("yard/hedge-1x3", -17.2, 1.8, 90.0, 1.0),
    ("yard/hedge-1x3", -17.2, 5.6, 90.0, 1.0),
    ("yard/hay-bales", 17.4, -6.9, 60.0, 1.0),
    ("yard/hay-bales", -16.4, -6.0, 100.0, 1.0),
    ("yard/flower-bed", 17.4, 3.9, 90.0, 1.0),
    ("flora/daisy", -14.2, 10.6, 0.0, 1.0),
    ("flora/poppy", -5.0, 10.8, 40.0, 1.0),
    ("flora/buttercup", 3.4, 10.7, 90.0, 1.0),
    ("flora/daisy", 10.8, 10.6, 20.0, 1.0),
];

/// Leafy or tufted things: too many points to draw again for shadows that hardly show.
const FEATHERY: [&str; 4] = ["hedge", "lavender", "flower", "flora"];

/// Everything that stays put. It goes when the pitch is left.
#[derive(Component)]
pub(crate) struct Stage;

/// A model that throws no shadow. The sun is behind the camera, so those of the houses fall
/// where nobody sees them.
#[derive(Component)]
pub(crate) struct Shadowless;

/// Models come apart into their pieces once they have loaded, and each has to be told.
#[allow(clippy::type_complexity)]
pub(crate) fn hush(
    mut commands: Commands,
    pieces: Query<Entity, (Added<Mesh3d>, Without<NotShadowCaster>)>,
    parents: Query<&ChildOf>,
    shadowless: Query<(), With<Shadowless>>,
) {
    for piece in &pieces {
        if parents
            .iter_ancestors(piece)
            .any(|above| shadowless.contains(above))
        {
            commands.entity(piece).insert(NotShadowCaster);
        }
    }
}

fn placed(x: f32, z: f32, turn: f32, size: f32) -> Transform {
    Transform::from_xyz(x, 0.0, z)
        .with_rotation(Quat::from_rotation_y(turn.to_radians()))
        .with_scale(Vec3::splat(size))
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn set(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut turfs: ResMut<Assets<Turf>>,
    mut grass: ResMut<Assets<Blades>>,
    mut skies: ResMut<Assets<Sky>>,
    mut vignette: ResMut<Vignette>,
) {
    let root = commands
        .spawn((
            Stage,
            DespawnOnExit(Session::Pitch),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    light(&mut commands, &mut vignette);

    commands.spawn((
        ChildOf(root),
        Mesh3d(meshes.add(Sphere::new(FAR).mesh().uv(48, 24))),
        MeshMaterial3d(skies.add(Sky::default())),
        NotShadowCaster,
        NoFrustumCulling,
    ));
    let turf = turfs.add(Turf::default());
    for mesh in [pitch::surroundings(), pitch::grass()] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(turf.clone()),
            NotShadowCaster,
        ));
    }
    let daubed = paints.add(Paint::like(&StandardMaterial::default(), Finish::Daubed));
    for mesh in [pitch::goals(), pitch::bunting()] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(daubed.clone()),
        ));
    }
    let blades = grass.add(Blades::default());
    let beds = [
        (Vec2::new(-20.0, -13.4), Vec2::new(20.0, -9.4)),
        (Vec2::new(-20.0, 9.2), Vec2::new(20.0, 13.2)),
        (Vec2::new(-18.4, -9.4), Vec2::new(-14.4, 9.2)),
        (Vec2::new(14.0, -9.4), Vec2::new(18.0, 9.2)),
        // The pitch itself, which low graphics leaves bare.
        (Vec2::new(-14.4, -9.4), Vec2::new(14.0, 9.2)),
    ];
    for (low, high) in beds.into_iter().take(if quality::low() { 4 } else { 5 }) {
        // Only this strip: the last square of one would reach into the next. Half as thick as on
        // the farm, where people wade through it.
        let growth = |at: Vec2| {
            let inside = at.cmpge(low).all() && at.cmplt(high).all();
            let tall = pitch::growth(at);
            let thick = quality::low() || tall > 0.2;
            if inside && (thick || world::mottle(at.x * 61.3, at.y * 47.9) < 0.5) {
                tall
            } else {
                0.0
            }
        };
        for (mesh, at, bounds) in world::verge(low, high, growth, pitch::soil) {
            commands.spawn((
                ChildOf(root),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(blades.clone()),
                at,
                bounds,
                NoAutoAabb,
                NotShadowCaster,
            ));
        }
    }

    for (model, x, z, turn, size) in HOUSES {
        let path = format!("farm/{model}.glb#Scene0");
        let at = placed(x, z, turn, size);
        let model = visual::scene(&mut commands, &assets, path, at, Some(root));
        commands.entity(model).insert((weld::Weld, Shadowless));
    }
    for (model, x, z, turn, size) in TREES {
        let path = format!("farm/{model}.glb#Scene0");
        let at = placed(x, z, turn, size);
        visual::scene(&mut commands, &assets, path, at, Some(root));
    }
    for (model, x, z, turn, size) in FURNISHING {
        let path = format!("farm/{model}.glb#Scene0");
        let at = placed(x, z, turn, size);
        if quality::low() {
            commands.spawn((Still::model(path).on(Place::On(root)), at));
            continue;
        }
        let made = visual::scene(&mut commands, &assets, path, at, Some(root));
        let mut made = commands.entity(made);
        made.insert(weld::Weld);
        if FEATHERY.iter().any(|kind| model.contains(kind)) {
            made.insert(Shadowless);
        }
    }

    let look = Look::default();
    let camera = world::eye(&mut commands, FOV, look.view());
    commands.entity(camera).insert((
        look,
        bevy::render::view::ColorGrading::default(),
        DespawnOnExit(Session::Pitch),
    ));
}

/// Late afternoon, the sun low over the camera's left shoulder.
fn light(commands: &mut Commands, vignette: &mut Vignette) {
    commands.insert_resource(ClearColor(AIR));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.70, 0.80, 1.0),
        brightness: 415.0,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap {
        size: if cfg!(target_arch = "wasm32") {
            2048
        } else {
            4096
        },
    });
    vignette.0 = 0.22;
    commands.spawn((
        DespawnOnExit(Session::Pitch),
        DirectionalLight {
            illuminance: 14_000.0,
            color: Color::srgb(1.0, 0.94, 0.82),
            shadow_maps_enabled: !quality::low(),
            ..default()
        },
        // From the foot of the view to the fronts of the houses.
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 4.0,
            maximum_distance: 38.0,
            overlap_proportion: 0.0,
            ..default()
        }
        .build(),
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.80, -0.72, 0.0)),
    ));
}

/// Where the picture is taken from. It jumps from one of these to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Cut {
    /// From the touchline, low, turning after the ball.
    #[default]
    Side,
    /// By the net the ball has just gone into.
    Net,
    /// In front of whoever celebrates.
    Close,
    /// Behind the goal, for the goal once more.
    Behind,
}

impl Cut {
    fn of(game: &Kickabout) -> Self {
        match game.now.phase {
            _ if game.replay.is_some() => Self::Behind,
            Phase::Goal(_, since) if since < 0.22 => Self::Side,
            Phase::Goal(_, since) if since < 1.1 => Self::Net,
            Phase::Goal(..) => Self::Close,
            _ => Self::Side,
        }
    }
}

/// Where the camera stands and what it looks at.
#[derive(Component, Clone, Copy)]
pub(crate) struct Look {
    cut: Cut,
    eye: Vec3,
    spot: Vec3,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            cut: Cut::Side,
            eye: Vec3::new(-0.6, HIGH, AWAY),
            spot: Vec3::new(0.4, 0.95, -0.5),
        }
    }
}

impl Look {
    fn view(&self) -> Transform {
        Transform::from_translation(self.eye).looking_at(self.spot, Vec3::Y)
    }

    /// The view that shows what matters in `game`, on a screen `wide` times as wide as high.
    fn wish(game: &Kickabout, wide: f32) -> Self {
        let cut = Cut::of(game);
        let half = (FOV / 2.0).tan() * wide.max(0.45);
        let ball = game.ball_at();
        let end = if ball.x < 0.0 { -1.0 } else { 1.0 };
        let (eye, spot) = match (cut, game.now.phase) {
            (Cut::Net, _) => {
                let back = (0.85 / half).max(2.5);
                (
                    ball + Vec3::new(end * 1.5, 0.75, back),
                    ball + Vec3::Y * 0.12,
                )
            }
            (Cut::Close, Phase::Goal(scorer, _)) => {
                let at = game.now.bodies[scorer].at;
                let spot = Vec3::new(at.x, 0.80, at.y - 0.5);
                let back = (2.5 / half).max(5.4);
                (spot + Vec3::new(-0.7 * end, 0.35, back), spot)
            }
            (Cut::Behind, _) => {
                let eye = Vec3::new(end * 16.7, 1.05, 3.1);
                (eye, ball.with_y(ball.y * 0.6 + 0.5))
            }
            _ => Self::side(game, half),
        };
        Self { cut, eye, spot }
    }

    fn side(game: &Kickabout, half: f32) -> (Vec3, Vec3) {
        let play = &game.now;
        let ball = game.ball();
        let lead = play.bodies[play.lead].at;
        // Ahead of whoever is attacking.
        let on = if play.is_ours() { 1.0 } else { -1.0 };
        let near = lead.distance(ball) < 7.0;
        let mut spot = ball.lerp(lead, if near { 0.3 } else { 0.12 }) + Vec2::new(on, 0.0);
        if !matches!(play.holder, play::Holder::Feet(_)) {
            spot.x += (play.ball.velocity.x * 0.14).clamp(-2.5, 2.5);
        }
        let mut away = AWAY.max(5.6 / half);
        if play.aim.is_some() || (play.is_shot() && play::side(play.shot.who) == play::HOME) {
            // The shooter and the whole goal, however far apart.
            let (left, right) = (lead.x.min(ball.x) - 1.6, HALF.x + 1.6);
            away = ((right - left) / 2.0 / half * 1.12).clamp(away, FURTHEST.max(away));
            spot.x = spot.x.max((left + right) / 2.0);
        }
        spot.x = spot.x.clamp(-END, END);
        // It stands nearer the middle than what it looks at, and so turns with it.
        let lag = if play.aim.is_some() { 0.9 } else { 0.75 };
        let eye = Vec3::new(spot.x * lag, HIGH * away / AWAY, away + spot.y * 0.64);
        (eye, Vec3::new(spot.x, 0.95, spot.y * 0.64 - 0.5))
    }
}

pub(crate) fn follow(
    game: Res<Kickabout>,
    time: Res<Time>,
    mut cameras: Query<(&mut Look, &mut Transform, &Projection)>,
) {
    let Ok((mut look, mut at, Projection::Perspective(lens))) = cameras.single_mut() else {
        return;
    };
    let wish = Look::wish(&game, lens.aspect_ratio);
    if look.cut == wish.cut {
        let slow = if wish.cut == Cut::Side { 0.19 } else { 0.16 };
        let ease = 1.0 - (-time.delta_secs().min(0.1) / slow).exp();
        look.eye = look.eye.lerp(wish.eye, ease);
        look.spot = look.spot.lerp(wish.spot, ease);
    } else {
        *look = wish;
    }
    *at = look.view();
    // Knocked about by whatever was hit hard, less and less.
    let (jolt, beat) = (game.jolt, time.elapsed_secs() * 60.0);
    if jolt > 0.0 && look.cut == Cut::Side {
        let (right, up) = (at.right(), at.up());
        at.translation += (right * beat.sin() + up * (beat * 1.3).cos()) * jolt * 0.12;
    }
}

/// A net, and where every point of it hangs when nothing pulls at it.
#[derive(Component)]
pub(crate) struct Netting {
    /// Whether it hangs at -X, turned half round.
    far: bool,
    rest: Vec<Vec3>,
    outs: Vec<Vec3>,
    /// How far the ball has pushed it, where, and how fast that springs back.
    push: f32,
    speed: f32,
    at: Vec3,
}

pub(crate) fn hang(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (mesh, outs) = pitch::net();
    let rest: Vec<Vec3> = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|points| points.as_float3())
        .unwrap_or_default()
        .iter()
        .map(|&at| Vec3::from(at))
        .collect();
    let string = pitch::string(&mut images);
    let string = paints.add(Paint::like(&string, Finish::Smooth));
    for far in [false, true] {
        let turn = if far { std::f32::consts::PI } else { 0.0 };
        commands.spawn((
            DespawnOnExit(Session::Pitch),
            Netting {
                far,
                rest: rest.clone(),
                outs: outs.clone(),
                push: 0.0,
                speed: 0.0,
                at: Vec3::ZERO,
            },
            // Each swings by itself.
            Mesh3d(meshes.add(mesh.clone())),
            MeshMaterial3d(string.clone()),
            Transform::from_rotation(Quat::from_rotation_y(turn)),
            NotShadowCaster,
            // It is out of sight at first, and would stop the game for a moment when it came into
            // view.
            NoFrustumCulling,
        ));
    }
}

/// A net bulges where the ball is in it, then swings back.
pub(crate) fn billow(
    game: Res<Kickabout>,
    time: Res<Time>,
    mut nets: Query<(&mut Netting, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (mut net, mesh) in &mut nets {
        swing(
            &game,
            time.delta_secs().min(0.05),
            &mut net,
            mesh,
            &mut meshes,
        );
    }
}

fn swing(game: &Kickabout, dt: f32, net: &mut Netting, mesh: &Mesh3d, meshes: &mut Assets<Mesh>) {
    let ball = game.now.ball.at;
    let ball = if net.far {
        super::ball::about(ball)
    } else {
        ball
    };
    let deepest = super::ball::net()
        .iter()
        .map(|(faces, point)| super::ball::RADIUS - (ball - *point).dot(*faces))
        .fold(0.0, f32::max);
    let was = net.push;
    if game.now.ball.is_in_goal() && ball.x > 0.0 && deepest > net.push {
        net.at = ball;
        net.speed = (deepest - net.push) / dt.max(0.004);
        net.push = deepest;
    } else {
        let pull = -net.push * 90.0 - net.speed * 7.0;
        net.speed += pull * dt;
        net.push += net.speed * dt;
    }
    if net.push.abs() < 0.002 && net.speed.abs() < 0.02 {
        net.push = 0.0;
        net.speed = 0.0;
        if was == 0.0 {
            return;
        }
    }
    let Some(mut mesh) = meshes.get_mut(&mesh.0) else {
        return;
    };
    let points: Vec<[f32; 3]> = net
        .rest
        .iter()
        .zip(&net.outs)
        .map(|(&rest, &out)| {
            let near = (1.0 - rest.distance(net.at) / 1.7).max(0.0);
            (rest + out * net.push * near * near * (3.0 - 2.0 * near)).to_array()
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::{
        ball::Ball,
        field,
        play::{Input, Level},
    };

    #[test]
    fn nothing_stands_on_the_pitch_or_in_the_net() {
        for (model, x, z, ..) in HOUSES.into_iter().chain(TREES).chain(FURNISHING) {
            let at = Vec2::new(x, z);
            let out = -field::boards()
                .iter()
                .map(|(faces, reach)| at.dot(*faces) + reach)
                .fold(f32::MAX, f32::min);
            assert!(out > 1.2, "{model} at {at}");
            let near_net = x.abs() < HALF.x + field::DEPTH + 1.0 && z.abs() < field::MOUTH + 1.0;
            assert!(!near_net, "{model} at {at}");
        }
    }

    #[test]
    fn kickoff_keeps_the_pass_target_visible() {
        let game = Kickabout::new(3, Level::Normal);
        let mate = game.now.bodies[game.now.mate()].at;
        for wide in [0.75, 1.33, 1.78] {
            let view = Look::wish(&game, wide).view().compute_affine().inverse();
            let head = view.transform_point3(Vec3::new(mate.x, 1.55, mate.y));
            let lead = game.now.bodies[game.now.lead].at;
            let arrow = view.transform_point3(Vec3::new(lead.x, 1.8, lead.y));
            assert!((head.x / head.z - arrow.x / arrow.z).abs() > 0.035);
            assert!(head.x.abs() < -head.z * (FOV / 2.0).tan() * wide * 0.83);
        }
    }

    #[test]
    fn broadcast_keeps_the_ball_above_the_controls_on_both_wings() {
        for y in [-8.7, 0.0, 8.7] {
            let mut game = Kickabout::new(3, Level::Normal);
            let at = Vec2::new(0.0, y);
            game.now.bodies[0].at = at;
            game.now.ball = Ball::resting(at);
            game.before = game.now.clone();
            let view = Look::wish(&game, 16.0 / 9.0).view();
            let ball = view
                .compute_affine()
                .inverse()
                .transform_point3(game.ball_at());
            let height = ball.y / (-ball.z * (FOV * 0.5).tan());
            assert!((-0.72..0.72).contains(&height), "at {y}: {height}");
        }
    }

    #[test]
    fn the_view_shows_the_shooter_and_the_goal_together() {
        for (x, wide) in [(-6.0, 1.78), (2.0, 1.78), (9.0, 1.78), (4.0, 1.2)] {
            let mut game = Kickabout::new(3, Level::Normal);
            game.now.bodies[0].at = Vec2::new(x, 1.0);
            let hold = Input {
                shoot: true,
                ..default()
            };
            game.now.step(hold);
            assert!(game.now.aim.is_some());
            game.before = game.now.clone();
            let look = Look::wish(&game, wide);
            let view = look.view();
            for (name, point) in [
                ("shooter", Vec3::new(x, 0.6, 1.0)),
                ("goal", Vec3::new(HALF.x, 1.95, 0.0)),
            ] {
                let seen = view.compute_affine().inverse().transform_point3(point);
                let across = seen.x / -seen.z / ((FOV / 2.0).tan() * wide);
                assert!(across.abs() < 0.97, "{name} from {x} at {wide}: {across}");
            }
        }
    }

    #[test]
    fn there_is_ground_to_the_bottom_of_a_window_of_any_shape() {
        for wide in [0.3, 0.5, 0.75, 1.33, 1.78, 2.4] {
            for at in [Vec2::new(-12.0, -8.0), Vec2::ZERO, Vec2::new(12.0, 8.0)] {
                let mut game = Kickabout::new(3, Level::Normal);
                game.now.bodies[0].at = at;
                game.now.ball = Ball::resting(at);
                game.before = game.now.clone();
                let view = Look::wish(&game, wide).view();
                let down = (FOV / 2.0).tan();
                for side in [-down * wide, down * wide] {
                    let way = view.rotation * Vec3::new(side, -down, -1.0);
                    let spot = view.translation - way * (view.translation.y / way.y);
                    assert!(spot.z < pitch::NEAR, "{spot} at {at}, {wide}");
                }
            }
        }
    }
}
