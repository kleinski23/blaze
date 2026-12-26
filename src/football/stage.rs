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
    turf::{Blades, Turf},
};
use crate::{
    grade::Vignette,
    quality,
    startup::Session,
    still::{Place, Still},
    visual, weld, world,
};

/// How wide the view opens from top to bottom, how far back it is taken from, and how steeply
/// it looks down.
const FOV: f32 = 34.0 * std::f32::consts::PI / 180.0;
const AWAY: f32 = 18.5;
const FURTHEST: f32 = 26.0;
const DOWN: f32 = 17.5 * std::f32::consts::PI / 180.0;
/// How far along the pitch the middle of the view goes, either way.
const END: f32 = 8.4;
const AIR: Color = Color::srgb(0.70, 0.78, 0.80);

/// What the village sets out round the pitch: the model, where it stands, which way it is turned
/// in degrees from the camera, and its size.
#[rustfmt::skip]
const HOUSES: [(&str, f32, f32, f32, f32); 9] = [
    ("town/cabin", -27.5, -18.6, 14.0, 1.15),
    ("town/cottage", -20.6, -17.4, 8.0, 1.15),
    ("town/townhouse", -13.9, -17.8, 4.0, 1.15),
    ("town/bakery", -7.4, -17.4, 0.0, 1.15),
    ("town/pub", -0.2, -17.8, 0.0, 1.15),
    ("town/florist", 6.9, -17.4, -3.0, 1.15),
    ("town/general-store", 14.0, -17.6, -6.0, 1.15),
    ("town/cottage", 21.6, -17.8, -12.0, 1.15),
    ("town/church", 30.6, -22.0, -20.0, 1.3),
];

#[rustfmt::skip]
const TREES: [(&str, f32, f32, f32, f32); 13] = [
    ("oak-tree", -31.5, -15.0, 20.0, 1.5),
    ("oak-tree", -23.6, -22.6, 80.0, 1.6),
    ("pear-tree", -17.1, -15.6, 0.0, 1.05),
    ("oak-tree", -9.6, -23.4, 140.0, 1.75),
    ("apple-tree", -3.7, -16.0, 60.0, 1.0),
    ("oak-tree", 4.4, -23.6, 200.0, 1.7),
    ("pear-tree", 10.5, -15.8, 90.0, 1.05),
    ("oak-tree", 17.4, -23.0, 30.0, 1.7),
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

pub(crate) fn set(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Paint>>,
    mut turfs: ResMut<Assets<Turf>>,
    mut grass: ResMut<Assets<Blades>>,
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
    for mesh in [pitch::woodwork(), pitch::bunting()] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(daubed.clone()),
        ));
    }
    let blades = grass.add(Blades::default());
    for (low, high) in [
        (Vec2::new(-20.0, -13.4), Vec2::new(20.0, -9.4)),
        (Vec2::new(-20.0, 9.2), Vec2::new(20.0, 13.2)),
        (Vec2::new(-18.4, -9.4), Vec2::new(-14.4, 9.2)),
        (Vec2::new(14.0, -9.4), Vec2::new(18.0, 9.2)),
    ] {
        // Only this strip: the last square of one would reach into the next. Half as thick as on
        // the farm, where people wade through it.
        let growth = |at: Vec2| {
            let inside = at.cmpge(low).all() && at.cmplt(high).all();
            let sown = quality::low() || world::mottle(at.x * 61.3, at.y * 47.9) < 0.5;
            if inside && sown {
                pitch::growth(at)
            } else {
                0.0
            }
        };
        for (mesh, at, bounds) in world::verge(low, high, growth, pitch::meadow) {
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
    commands
        .entity(camera)
        .insert((look, DespawnOnExit(Session::Pitch)));
}

/// Late afternoon, the sun low over the camera's left shoulder.
fn light(commands: &mut Commands, vignette: &mut Vignette) {
    commands.insert_resource(ClearColor(AIR));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.66, 0.74, 1.0),
        brightness: 620.0,
        ..default()
    });
    commands.insert_resource(DirectionalLightShadowMap {
        size: if cfg!(target_arch = "wasm32") {
            2048
        } else {
            4096
        },
    });
    vignette.0 = 0.12;
    commands.spawn((
        DespawnOnExit(Session::Pitch),
        DirectionalLight {
            illuminance: 9_500.0,
            color: Color::srgb(1.0, 0.90, 0.73),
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

/// Where the camera looks: a spot on the ground, and how far back it stands.
#[derive(Component, Clone, Copy)]
pub(crate) struct Look {
    spot: Vec2,
    away: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            spot: Vec2::new(-3.0, 0.4),
            away: AWAY,
        }
    }
}

impl Look {
    fn view(&self) -> Transform {
        let spot = Vec3::new(self.spot.x, 0.55, self.spot.y);
        // Nearer a goal it hangs back and turns to look into it.
        let share = ((self.spot.x.abs() - 1.0) / (END - 1.0)).clamp(0.0, 1.0);
        let lag = share * share * (3.0 - 2.0 * share) * 3.4 * self.spot.x.signum();
        let (up, back) = (DOWN.sin() * self.away, DOWN.cos() * self.away);
        Transform::from_translation(spot + Vec3::new(-lag, up, back)).looking_at(spot, Vec3::Y)
    }

    /// The view that shows what matters in `game`, on a screen `wide` times as wide as high.
    fn wish(game: &Kickabout, wide: f32) -> Self {
        let play = &game.now;
        let ball = game.ball();
        let half = (FOV / 2.0).tan() * wide.max(0.5);
        let lead = play.bodies[play.lead].at;
        // Ahead of whoever is attacking.
        let on = if play.is_ours() { 1.7 } else { -1.2 };
        let near = lead.distance(ball) < 7.0;
        let mut spot = ball.lerp(lead, if near { 0.3 } else { 0.12 }) + Vec2::new(on, 0.0);
        let mut away = AWAY.max(6.4 / half);
        if play.aim.is_some() || (play.is_shot() && play::side(play.shot.who) == play::HOME) {
            // The shooter and the whole goal, however far apart.
            let (left, right) = (lead.x.min(ball.x) - 1.6, HALF.x + 1.9);
            let need = (right - left) / 2.0 / half * 1.06;
            away = need.clamp(away, FURTHEST);
            spot.x = spot.x.max((left + right) / 2.0);
        }
        if let Phase::Goal(scorer, since) = play.phase
            && since > 0.5
        {
            // In on the one who scored.
            spot = play.bodies[scorer].at;
            away = AWAY * 0.72;
        }
        let room = (away * half - AWAY * half).max(0.0);
        Self {
            spot: Vec2::new(
                spot.x
                    .clamp(-END, END.max(HALF.x + 4.4 - away * half) - room),
                (spot.y * 0.5).clamp(-3.4, 3.6) + 0.3,
            ),
            away,
        }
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
    let ease = 1.0 - (-time.delta_secs().min(0.1) / 0.28).exp();
    look.spot = look.spot.lerp(wish.spot, ease);
    look.away += (wish.away - look.away) * ease;
    *at = look.view();
    // Knocked about by whatever was hit hard, less and less.
    let (jolt, beat) = (game.jolt, time.elapsed_secs() * 60.0);
    if jolt > 0.0 {
        let (right, up) = (at.right(), at.up());
        at.translation += (right * beat.sin() + up * (beat * 1.3).cos()) * jolt * 0.16;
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
