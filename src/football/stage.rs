//! The village green the pitch lies on: the picture behind it, the afternoon light, and the
//! camera that follows the ball along the touchline.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::{NoAutoAabb, NoFrustumCulling},
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{
    Kickabout,
    crowd::{self, Crowd},
    field::{self, HALF, MOUTH},
    paint::{Finish, Paint},
    pitch,
    play::{self, Phase},
    turf::{Backdrop, Blades, Turf},
};
use crate::{grade::Vignette, quality, startup::Session, world};

/// How wide the view opens from top to bottom, how far back it is taken from, and how high
/// up for the broadcast view.
const FOV: f32 = 34.0 * std::f32::consts::PI / 180.0;
const AWAY: f32 = 17.0;
const FURTHEST: f32 = 24.0;
const HIGH: f32 = 7.5;
/// How far along the pitch the middle of the view goes, either way.
const END: f32 = 9.4;
const AIR: Color = Color::srgb(0.70, 0.78, 0.80);

/// What lies behind the pitch is three pictures, each on a drum of its own, so that they slide past
/// one another as the camera moves. `scripts/render-football-backdrop.py` takes them, with the lens
/// focused on the players, and has the same numbers: where the middle of the drums is, then how far
/// off each stands and how high it goes. The green is nearly sharp, the village softer, and the
/// hills softest.
pub(super) const MIDDLE: f32 = 17.0;
const GREEN: (f32, f32) = (32.5, 10.0);
const VILLAGE: (f32, f32) = (43.0, 16.0);
pub(super) const HILLS: (f32, f32) = (60.0, 40.0);

/// Everything that stays put. It goes when the pitch is left.
#[derive(Component)]
pub(crate) struct Stage;

/// One side of the cage, by its number in [`field::boards`].
#[derive(Component)]
pub(crate) struct Cage(usize);

/// A drum, open at both ends. The picture of all of it starts behind the camera. One in two rows
/// has the half ahead of the camera over the half behind it.
fn drum((reach, tall): (f32, f32), rows: bool) -> Mesh {
    const SIDES: u32 = 96;
    let (mut positions, mut normals, mut spots) = (Vec::new(), Vec::new(), Vec::new());
    let halves = if rows { 2 } else { 1 };
    for half in 0..halves {
        for side in 0..=SIDES {
            let across = side as f32 / SIDES as f32;
            let turn = if rows {
                (across - 0.5 + half as f32) * std::f32::consts::PI
            } else {
                (across - 0.5) * std::f32::consts::TAU
            };
            let (x, z) = turn.sin_cos();
            // Clear of the other row, whose sky and grass would show at the edge.
            let edge = if rows { 0.004 } else { 0.0 };
            for (up, down) in [(0.0, 1.0 - edge), (tall, edge)] {
                positions.push([x * reach, up, MIDDLE - z * reach]);
                normals.push([-x, 0.0, z]);
                spots.push([across, (down + half as f32) / halves as f32]);
            }
        }
    }
    let indices = (0..halves)
        .flat_map(|half| (0..SIDES).map(move |side| (half * (SIDES + 1) + side) * 2))
        .flat_map(|a| [a, a + 2, a + 3, a, a + 3, a + 1])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, spots);
    mesh.insert_indices(Indices::U32(indices));
    mesh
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
    mut backdrops: ResMut<Assets<Backdrop>>,
    mut crowds: ResMut<Assets<Crowd>>,
    mut images: ResMut<Assets<Image>>,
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

    let picture = |name: &str| {
        assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                // The hills meet themselves behind the camera, and the boards all round.
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: ImageAddressMode::Repeat,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load(format!("farm/football/{name}"))
    };
    for (name, size, clear) in [
        ("hills.jpg", HILLS, None),
        ("village.png", VILLAGE, Some(-200.0)),
        ("green.png", GREEN, Some(-100.0)),
    ] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(drum(size, clear.is_some()))),
            MeshMaterial3d(backdrops.add(Backdrop {
                picture: picture(name),
                clear,
            })),
            NotShadowCaster,
            NoFrustumCulling,
        ));
    }
    commands.spawn((
        ChildOf(root),
        Mesh3d(meshes.add(crowd::people())),
        MeshMaterial3d(crowds.add(Crowd::new(assets.load("farm/football/crowd.png")))),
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
    for mesh in [pitch::goals(), pitch::bunting(), crowd::seats()] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(daubed.clone()),
        ));
    }
    let signs = StandardMaterial {
        base_color_texture: Some(picture("sponsor-boards.png")),
        cull_mode: None,
        perceptual_roughness: 0.7,
        ..default()
    };
    let signs = paints.add(Paint::like(&signs, Finish::Smooth));
    let wire = paints.add(Paint::like(&pitch::wire(&mut images), Finish::Smooth));
    for side in 0..field::boards().len() {
        let [frame, boards, mesh] = pitch::cage(side);
        let stand = commands
            .spawn((
                ChildOf(root),
                Cage(side),
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        commands.spawn((
            ChildOf(stand),
            Mesh3d(meshes.add(frame)),
            MeshMaterial3d(daubed.clone()),
        ));
        for (mesh, paint) in [(boards, &signs), (mesh, &wire)] {
            if mesh.count_vertices() > 0 {
                commands.spawn((
                    ChildOf(stand),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(paint.clone()),
                    NotShadowCaster,
                ));
            }
        }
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
        // From the foot of the view to the far side of the pitch.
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
    /// On the camcorder of somebody by the touchline, for the goal once more.
    Filmed,
}

impl Cut {
    fn of(game: &Kickabout) -> Self {
        if game.steady {
            return Self::Side;
        }
        match game.now.phase {
            _ if game.replay.is_some() => Self::Filmed,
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
        if game.now.is_free_kick() {
            let at = game.now.bodies[game.now.lead].at;
            let toward = (super::field::goal() - at).normalize_or(Vec2::X);
            let behind = at - toward * 12.0;
            let middle = at.lerp(super::field::goal(), 0.35);
            return Self {
                cut: Cut::Side,
                eye: Vec3::new(behind.x, 6.0, behind.y),
                spot: Vec3::new(middle.x, 0.8, middle.y),
            };
        }
        let half = (FOV / 2.0).tan() * wide.max(0.45);
        let ball = game.ball_at();
        let end = match &game.replay {
            Some(replay) => 1.0_f32.copysign(replay.ends().x),
            None => 1.0_f32.copysign(ball.x),
        };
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
            (Cut::Filmed, _) => {
                // The ball and the goal it is going into, and closer to them as they zoom in.
                let zoom = game.replay.as_ref().map_or(0.0, |replay| replay.zoom());
                let goal = Vec3::new(end * HALF.x, 0.9, 0.0);
                let back = ((4.0 - 1.5 * zoom) / half.max(0.24)).max(4.5);
                // Never so far ahead that the ball leaves a narrow picture.
                let at = ball.with_y(0.55 + ball.y * 0.5);
                let ahead = (goal - at) * (0.3 - 0.2 * zoom);
                let spot = at + ahead.clamp_length_max(back * half * 0.4);
                // Held up over the heads of whoever is nearer.
                // From further round in front when it goes in by the near post, which would hide it.
                let ends = game.replay.as_ref().map_or(0.0, |replay| replay.ends().z);
                let round = 7.0 * (ends / MOUTH * 3.0).clamp(0.0, 1.0);
                let from = Vec3::new(end * (9.6 - round), 4.4, HALF.y + 1.6);
                (spot + (from - spot).normalize() * back, spot)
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
        if play.asks_keeper() {
            // The keeper, and whoever they can reach.
            away *= 1.3;
            spot.x += 3.5;
        }
        if let Some(pair) = play.pair {
            let a = play.bodies[pair.players[0]].at;
            let b = play.bodies[pair.players[1]].at;
            let low = a.min(b).min(ball) - Vec2::splat(2.0);
            let high = a.max(b).max(ball) + Vec2::splat(2.0);
            spot = (low + high) * 0.5;
            away = away
                .max((high.x - low.x) * 0.65 / half)
                .max((high.y - low.y) * 1.8);
        } else {
            spot.x = spot.x.clamp(-END, END);
        }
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
        let slow = match wish.cut {
            Cut::Side => 0.19,
            Cut::Filmed => 0.24,
            _ => 0.16,
        };
        let ease = 1.0 - (-time.delta_secs().min(0.1) / slow).exp();
        look.eye = look.eye.lerp(wish.eye, ease);
        look.spot = look.spot.lerp(wish.spot, ease);
    } else {
        *look = wish;
    }
    *at = look.view();
    // Held in the hand.
    if look.cut == Cut::Filmed && !game.steady {
        let beat = time.elapsed_secs();
        let (yaw, pitch) = (
            (beat * 1.7).sin() + (beat * 3.1).sin() * 0.4,
            (beat * 2.3).cos(),
        );
        at.rotate_local_y(yaw * 0.006);
        at.rotate_local_x(pitch * 0.005);
        at.rotate_local_z((beat * 1.1).sin() * 0.008);
    }
    // Knocked about by whatever was hit hard, less and less.
    let (jolt, beat) = (game.jolt, time.elapsed_secs() * 60.0);
    if jolt > 0.0 && look.cut == Cut::Side {
        let (right, up) = (at.right(), at.up());
        at.translation += (right * beat.sin() + up * (beat * 1.3).cos()) * jolt * 0.12;
    }
}

/// The close views are taken from outside the cage, and whatever side of it is in the way is left
/// out of them.
pub(crate) fn open(
    cameras: Query<(&Look, &Transform)>,
    mut cages: Query<(&Cage, &mut Visibility)>,
) {
    let Ok((look, at)) = cameras.single() else {
        return;
    };
    for (cage, mut shown) in &mut cages {
        let (faces, reach) = field::boards()[cage.0];
        let outside = at.translation.xz().dot(faces) + reach < 0.4;
        shown.set_if_neq(if outside && look.cut != Cut::Side {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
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
        play::{Input, Level},
    };

    #[test]
    fn the_hills_go_round_the_pitch_and_fill_every_view_above_it() {
        let middle = Vec3::new(0.0, 0.0, MIDDLE);
        for at in [Vec2::new(-14.0, -9.0), Vec2::ZERO, Vec2::new(14.0, 9.0)] {
            assert!(Vec3::new(at.x, 0.0, at.y).distance(middle) < HILLS.0 - 2.0);
            for phase in [
                Phase::Play,
                Phase::Goal(0, 0.0),
                Phase::Goal(0, 0.5),
                Phase::Goal(0, 2.0),
            ] {
                for wide in [0.45, 1.0, 1.78, 2.4] {
                    let mut game = Kickabout::new(3, Level::Normal);
                    game.now.bodies[0].at = at;
                    game.now.ball = Ball::resting(at);
                    game.now.phase = phase;
                    game.before = game.now.clone();
                    let view = Look::wish(&game, wide).view();
                    let (eye, up) = (view.translation, (FOV / 2.0).tan());
                    assert!(eye.with_y(0.0).distance(middle) < HILLS.0, "{eye}");
                    for side in [-up * wide, 0.0, up * wide] {
                        let way = view.rotation * Vec3::new(side, up, -1.0);
                        // Where that line of sight meets the drum.
                        let (from, along) = (eye.xz() - middle.xz(), way.xz());
                        let (a, b) = (along.length_squared(), from.dot(along));
                        let c = from.length_squared() - HILLS.0 * HILLS.0;
                        let far = (-b + (b * b - a * c).sqrt()) / a;
                        let high = eye.y + way.y * far;
                        assert!(high < HILLS.1, "{high} at {at}, {phase:?}, {wide}");
                    }
                }
            }
        }
    }

    #[test]
    fn free_kicks_frame_the_taker_wall_and_goal_before_charging() {
        for wide in [0.45, 0.9, 1.78] {
            for at in [
                Vec2::new(2., -4.5),
                Vec2::new(0., 5.),
                Vec2::new(-3., -1.5),
                Vec2::new(-4., 3.),
                Vec2::new(3., -6.),
            ] {
                let mut game = Kickabout::new(3, Level::Normal);
                game.now.start_training(3);
                game.now.bodies[0].at = at;
                game.now.ball = Ball::resting(at);
                game.before = game.now.clone();
                let view = Look::wish(&game, wide).view().compute_affine().inverse();
                let feet = view.transform_point3(Vec3::new(at.x, 0., at.y));
                assert!(
                    feet.y > feet.z * (FOV / 2.).tan() * 0.75,
                    "charge bar needs room below {at} at {wide}"
                );
                for point in [
                    Vec3::new(at.x, 1., at.y),
                    Vec3::new(HALF.x, 1., -2.1),
                    Vec3::new(HALF.x, 1., 2.1),
                ] {
                    let seen = view.transform_point3(point);
                    assert!(
                        seen.x.abs() < -seen.z * (FOV / 2.).tan() * wide,
                        "{at} {wide}: {seen}"
                    );
                    assert!(
                        seen.y.abs() < -seen.z * (FOV / 2.).tan(),
                        "{at} {wide}: {seen}"
                    );
                }
            }
        }
    }
    #[test]
    fn shared_camera_keeps_both_players_and_ball_visible() {
        for wide in [0.45, 0.9, 1.78, 2.4] {
            let mut game = Kickabout::new(3, Level::Normal);
            game.now.two_players();
            game.now.bodies[0].at = Vec2::new(-12., -7.);
            game.now.bodies[1].at = Vec2::new(12., 7.);
            game.now.ball = Ball::resting(Vec2::new(10., -7.));
            game.before = game.now.clone();
            let view = Look::wish(&game, wide).view().compute_affine().inverse();
            for at in [
                game.now.bodies[0].at,
                game.now.bodies[1].at,
                Vec2::new(10., -7.),
            ] {
                let point = view.transform_point3(Vec3::new(at.x, 1., at.y));
                assert!(point.z < 0.);
                assert!(point.x.abs() < -point.z * (FOV / 2.).tan() * wide * 0.95);
                assert!(point.y.abs() < -point.z * (FOV / 2.).tan() * 0.95);
            }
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
