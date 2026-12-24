//! Fairy lights strung between the light poles, wherever the player has stood them. The
//! bulbs only glow; the poles' lanterns are what the night is seen by.

use bevy::{
    camera::visibility::NoFrustumCulling, light::NotShadowCaster, mesh::VertexAttributeValues,
    prelude::*,
};

use super::light::{Embers, Glow};
use crate::farm::{Farm, Pole, Strand};

/// The farthest two poles will share a line, in metres.
const REACH: f32 = 6.5;

/// Everything hung for the poles as they stand, rebuilt when one moves.
#[derive(Component)]
pub(crate) struct Strung;

/// The pairs to string: each pole to its two nearest within reach.
fn links(tops: &[Vec3]) -> Vec<(usize, usize)> {
    let mut links = Vec::new();
    for (i, &top) in tops.iter().enumerate() {
        let mut near: Vec<(f32, usize)> = tops
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(j, &other)| (top.distance(other), j))
            .filter(|&(far, _)| far <= REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, j) in near.iter().take(2) {
            let pair = (i.min(j), i.max(j));
            if !links.contains(&pair) {
                links.push(pair);
            }
        }
    }
    links
}

fn cord_point(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a.lerp(b, t) - Vec3::Y * (0.85 * t * (1.0 - t))
}

/// A bulb round a hot middle: brightest where it faces the camera, deep amber at the rim.
fn bulb() -> Mesh {
    let mut mesh = Sphere::new(0.06).mesh().uv(14, 10);
    let view = Vec3::new(3.8, 4.17, 7.08).normalize();
    if let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    {
        let colors: Vec<[f32; 4]> = normals
            .iter()
            .map(|&normal| {
                let heat = Vec3::from(normal).dot(view).max(0.0).powi(3);
                Vec3::new(0.42, 0.26, 0.12)
                    .lerp(Vec3::ONE, heat)
                    .extend(1.0)
            })
            .map(|color: Vec4| color.to_array())
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }
    mesh
}

/// The bulbs burn warm even by day, and reach the lamps' own glow by night. `pane` is the
/// lamp glass's colour, whose red runs from 0.5 at noon to 6 after dark.
fn filament(pane: LinearRgba) -> Color {
    let late = ((pane.red - 0.5) / 5.5).clamp(0.0, 1.0);
    let lit = Vec3::new(2.6, 1.35, 0.42).lerp(Vec3::new(7.0, 3.5, 1.05), late);
    Color::linear_rgb(lit.x, lit.y, lit.z)
}

/// The series lights of Christmas, as shares of the warm filament.
const SERIES: [Vec3; 4] = [
    Vec3::new(1.15, 0.22, 0.2),
    Vec3::new(0.25, 0.95, 0.4),
    Vec3::new(1.0, 1.0, 0.7),
    Vec3::new(0.25, 0.6, 2.4),
];

/// The colour of one bulb in the series.
fn tinted(filament: Color, tint: Vec3) -> Color {
    let lit = filament.to_linear();
    Color::linear_rgb(lit.red * tint.x, lit.green * tint.y, lit.blue * tint.z)
}

impl Strand {
    /// The colours its bulbs take in turn, in place of the warm white's.
    fn colors(self) -> &'static [[f32; 3]] {
        match self {
            Self::Warm => &[],
            // Deeper amber, honey and linen, and blush: all close to the warm white.
            Self::Festoon => &[[2.6, 1.05, 0.25]],
            Self::Star => &[[2.6, 1.7, 0.8], [2.4, 2.0, 1.4]],
            Self::Blossom => &[[2.6, 1.15, 0.85], [2.5, 1.65, 0.95]],
        }
    }

    /// A bulb's size and the cord between two of them.
    fn spacing(self) -> (f32, f32) {
        match self {
            Self::Festoon => (1.15, 0.5),
            _ => (1.0, 0.39),
        }
    }
}

/// The cords to hang: between linked poles, and down to a peg from a pole on its own.
fn cords(poles: &[Pole]) -> Vec<(Vec3, Vec3, Strand)> {
    let tops: Vec<Vec3> = poles.iter().map(|pole| pole.top).collect();
    let links = links(&tops);
    let linked = links.iter().map(|&(a, b)| {
        // A coloured pole shares its colour with a plain neighbour.
        let strand = match poles[a].strand {
            Strand::Warm => poles[b].strand,
            own => own,
        };
        (tops[a], tops[b], strand)
    });
    let alone = poles
        .iter()
        .enumerate()
        .filter(|&(i, _)| links.iter().all(|&(a, b)| a != i && b != i))
        .map(|(_, pole)| (pole.top, pole.peg, pole.strand));
    linked.chain(alone).collect()
}

fn lamp(lumens: f32, range: f32, at: Vec3) -> impl Bundle {
    (
        Strung,
        Glow::lamp(lumens),
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.46),
            range,
            radius: 0.2,
            ..default()
        },
        Transform::from_translation(at),
    )
}

/// Fixed fixtures shared by every layout; the position-dependent halo stays separate.
pub(crate) struct StringLightAssets {
    globe: Handle<Mesh>,
    socket: Handle<Mesh>,
    wire: Handle<Mesh>,
    brass: Handle<StandardMaterial>,
    hemp: Handle<StandardMaterial>,
}

impl StringLightAssets {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            globe: meshes.add(bulb()),
            socket: meshes.add(Cylinder::new(0.025, 0.04).mesh().resolution(10)),
            wire: meshes.add(Cylinder::new(0.012, 1.0).mesh().resolution(6)),
            brass: materials.add(Color::srgb(0.24, 0.17, 0.09)),
            hemp: materials.add(Color::srgb(0.25, 0.15, 0.07)),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn string_lights(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    embers: Option<Res<Embers>>,
    painted: Res<Assets<crate::grain::Painted>>,
    hung: Query<Entity, With<Strung>>,
    mut shown: Local<Option<(Vec<Pole>, bool)>>,
    mut glass: Local<Vec<Handle<StandardMaterial>>>,
    mut tinted_glass: Local<Vec<([f32; 3], Handle<StandardMaterial>)>>,
    mut fixtures: Local<Option<StringLightAssets>>,
) {
    let Some(embers) = embers else {
        return;
    };
    let pane = painted.get(&embers.glass).map(|pane| pane.base.base_color);
    let lit = filament(pane.unwrap_or(Color::BLACK).to_linear());
    // The plain warm bulb first, then the colours of the Christmas series.
    let tints = std::iter::once(Vec3::ONE).chain(SERIES);
    if glass.is_empty() {
        glass.extend(tints.clone().map(|tint| {
            materials.add(StandardMaterial {
                base_color: tinted(lit, tint),
                unlit: true,
                ..default()
            })
        }));
    }
    // Only as it changes: taking a material mutably uploads it again.
    for (bulbs, tint) in glass.iter().zip(tints) {
        let lit = tinted(lit, tint);
        if materials
            .get(bulbs)
            .is_some_and(|bulbs| bulbs.base_color != lit)
            && let Some(mut bulbs) = materials.get_mut(bulbs)
        {
            bulbs.base_color = lit;
        }
    }
    if tinted_glass.is_empty() {
        for &color in [Strand::Festoon, Strand::Star, Strand::Blossom]
            .iter()
            .flat_map(|strand| strand.colors())
        {
            let material = materials.add(StandardMaterial {
                base_color: Color::linear_rgb(color[0], color[1], color[2]),
                unlit: true,
                ..default()
            });
            tinted_glass.push((color, material));
        }
    }
    // Restrung only as the farm or the season changes.
    let winter = crate::weather::winter();
    if !farm.is_changed() && shown.as_ref().is_some_and(|(_, season)| *season == winter) {
        return;
    }
    let poles: Vec<Pole> = farm.light_poles().collect();
    if shown
        .as_ref()
        .is_some_and(|(hung, season)| *hung == poles && *season == winter)
    {
        return;
    }
    for entity in &hung {
        commands.entity(entity).despawn();
    }
    let fixtures =
        fixtures.get_or_insert_with(|| StringLightAssets::new(&mut meshes, &mut materials));
    let StringLightAssets {
        globe,
        socket,
        wire,
        brass,
        hemp,
    } = fixtures;
    let mut bulbs = 0;
    for (a, b, strand) in cords(&poles) {
        let (size, apart) = strand.spacing();
        let colors = strand.colors();
        let steps = (a.distance(b) / apart).ceil().max(1.0) as usize;
        let mut last = a;
        for i in 1..=steps {
            let next = cord_point(a, b, i as f32 / steps as f32);
            let delta = next - last;
            commands.spawn((
                Strung,
                Mesh3d(wire.clone()),
                MeshMaterial3d(hemp.clone()),
                Transform::from_translation(last.midpoint(next))
                    .with_rotation(Quat::from_rotation_arc(
                        Vec3::Y,
                        delta.normalize_or(Vec3::Y),
                    ))
                    .with_scale(Vec3::new(1.0, delta.length(), 1.0)),
                NotShadowCaster,
            ));
            if i < steps {
                commands.spawn((
                    Strung,
                    Mesh3d(globe.clone()),
                    // At Christmas every strand takes the series colours.
                    MeshMaterial3d(if winter {
                        glass[1 + bulbs % SERIES.len()].clone()
                    } else {
                        colors
                            .get((i - 1) % colors.len().max(1))
                            .and_then(|color| tinted_glass.iter().find(|(tint, _)| tint == color))
                            .map_or_else(|| glass[0].clone(), |(_, material)| material.clone())
                    }),
                    Transform::from_translation(next - Vec3::Y * (0.032 + 0.056 * size))
                        .with_scale(Vec3::new(size, 1.22 * size, size)),
                    NotShadowCaster,
                ));
                commands.spawn((
                    Strung,
                    Mesh3d(socket.clone()),
                    MeshMaterial3d(brass.clone()),
                    Transform::from_translation(next - Vec3::Y * 0.012),
                    NotShadowCaster,
                ));
                bulbs += 1;
            }
            last = next;
        }
    }
    for pole in &poles {
        commands.spawn(lamp(52_000.0, 6.5, pole.lamp));
    }
    if !poles.is_empty() {
        let haloes = super::fire::haloes(poles.iter().map(|pole| (pole.lamp, 1.3)));
        commands.spawn((
            Strung,
            Mesh3d(meshes.add(haloes)),
            MeshMaterial3d(embers.fire.clone()),
            Transform::default(),
            NotShadowCaster,
            NoFrustumCulling,
        ));
    }
    *shown = Some((poles, winter));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Force a rebuild so the test exercises asset reuse, rather than the unchanged-layout exit.
    #[allow(clippy::too_many_arguments)]
    fn rebuild_each_frame(
        commands: Commands,
        meshes: ResMut<Assets<Mesh>>,
        materials: ResMut<Assets<StandardMaterial>>,
        farm: Res<Farm>,
        embers: Option<Res<Embers>>,
        painted: Res<Assets<crate::grain::Painted>>,
        hung: Query<Entity, With<Strung>>,
        mut shown: Local<Option<(Vec<Pole>, bool)>>,
        glass: Local<Vec<Handle<StandardMaterial>>>,
        tinted_glass: Local<Vec<([f32; 3], Handle<StandardMaterial>)>>,
        fixtures: Local<Option<StringLightAssets>>,
    ) {
        *shown = None;
        string_lights(
            commands,
            meshes,
            materials,
            farm,
            embers,
            painted,
            hung,
            shown,
            glass,
            tinted_glass,
            fixtures,
        );
    }

    #[test]
    fn restringing_reuses_fixtures_and_replaces_the_old_entities() {
        use super::super::Fire;
        let mut app = App::new();
        let mut fires = Assets::<Fire>::default();
        let mut painted = Assets::<crate::grain::Painted>::default();
        let embers = Embers {
            fire: fires.add(Fire::default()),
            glass: painted.add(crate::grain::glowing(Color::BLACK)),
        };
        app.insert_resource(Assets::<Mesh>::default())
            .insert_resource(Assets::<StandardMaterial>::default())
            .insert_resource(painted)
            .insert_resource(fires)
            .insert_resource(embers)
            .insert_resource(Farm::default())
            .add_systems(Update, rebuild_each_frame);
        app.update();
        let mut entities = app.world_mut().query_filtered::<Entity, With<Strung>>();
        let old: Vec<_> = entities.iter(app.world()).collect();
        assert!(!old.is_empty());
        let mut pieces = app.world_mut().query_filtered::<
            (&Mesh3d, &MeshMaterial3d<StandardMaterial>, &Transform), With<Strung>
        >();
        let before: Vec<_> = pieces
            .iter(app.world())
            .map(|(mesh, material, transform)| (mesh.0.id(), material.0.id(), *transform))
            .collect();
        let unique: std::collections::HashSet<_> = before.iter().map(|part| part.0).collect();
        assert_eq!(unique.len(), 3, "one mesh each for bulbs, sockets and wire");
        let mesh_count = app.world().resource::<Assets<Mesh>>().len();
        let material_count = app.world().resource::<Assets<StandardMaterial>>().len();
        app.update();
        assert!(
            old.iter()
                .all(|entity| app.world().get_entity(*entity).is_err())
        );
        let mut after: Vec<_> = pieces
            .iter(app.world())
            .map(|(mesh, material, transform)| (mesh.0.id(), material.0.id(), *transform))
            .collect();
        assert_eq!(before.len(), after.len());
        for piece in before {
            let index = after
                .iter()
                .position(|other| *other == piece)
                .expect("rebuilt fixtures keep their mesh, material and placement");
            after.swap_remove(index);
        }
        assert_eq!(
            app.world().resource::<Assets<StandardMaterial>>().len(),
            material_count
        );
        // Only the position-dependent combined halo mesh is regenerated.
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), mesh_count + 1);
    }

    #[test]
    fn the_lights_hang_below_the_line_between_poles() {
        let a = Vec3::new(1.0, 2.0, 0.0);
        let b = Vec3::new(1.0, 2.4, 2.0);
        assert_eq!(cord_point(a, b, 0.0), a);
        assert_eq!(cord_point(a, b, 1.0), b);
        assert!(cord_point(a, b, 0.5).y < a.y);
    }

    #[test]
    fn a_lone_pole_is_pegged_down_and_a_pair_shares_the_coloured_strand() {
        let pole = |x: f32, strand| Pole {
            top: Vec3::new(x, 2.4, 0.0),
            lamp: Vec3::new(x, 2.0, 0.0),
            peg: Vec3::new(x - 0.85, 0.05, 0.0),
            strand,
        };
        let poles = [
            pole(0.0, Strand::Warm),
            pole(3.0, Strand::Star),
            pole(30.0, Strand::Warm),
        ];
        assert_eq!(
            cords(&poles),
            [
                (poles[0].top, poles[1].top, Strand::Star),
                (poles[2].top, poles[2].peg, Strand::Warm),
            ]
        );
    }

    #[test]
    fn four_poles_round_a_fire_make_one_loop_and_a_far_one_stands_alone() {
        let tops = [
            Vec3::new(-2.5, 2.4, 1.9),
            Vec3::new(-1.4, 2.4, -2.6),
            Vec3::new(2.5, 2.4, -2.5),
            Vec3::new(2.5, 2.4, 1.9),
            Vec3::new(30.0, 2.4, 0.0),
        ];
        assert_eq!(links(&tops).len(), 4);
        assert!(links(&tops).iter().all(|&(a, b)| a < 4 && b < 4));
    }
}
