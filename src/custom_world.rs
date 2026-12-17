//! A world built in the workspace's World Editor, walked in the game.
//!
//! It stands well away from the farm. The page asks for it with `?world=draft`, which reads
//! the editor's autosaved draft; a desktop run reads the file named by `ORCHARD_WORLD`.
//! Without either, nothing here runs.

use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_3, FRAC_PI_6};

use bevy::prelude::*;
use bevy_horde::world_file::World;

use crate::character::Player;
use crate::farm::{catalog_model, hex};
use crate::visual;

/// Where the world's middle cell stands, clear of the farm and its sea.
const ORIGIN: Vec3 = Vec3::new(0.0, 0.0, 400.0);
/// One height step, and the top of water, as in the editor.
const STEP: f32 = 0.18;
const WATER_TOP: f32 = -0.08;
/// How far past the outermost cell the player may wander before the edge stops them.
const MARGIN: f32 = 1.0;

#[derive(Resource)]
pub(crate) struct Custom {
    world: World,
    /// Ground and height of each cell by `(column, row)`.
    cells: HashMap<(i32, i32), (&'static str, i32)>,
}

fn ground(name: &str) -> &'static str {
    bevy_horde::world_file::GROUNDS
        .into_iter()
        .find(|ground| *ground == name)
        .unwrap_or("grass")
}

fn top(kind: &str, height: i32) -> f32 {
    if kind == "water" {
        WATER_TOP
    } else {
        height as f32 * STEP
    }
}

/// The packed-earth colour of a cell a path line runs over.
const TRAIL: Color = Color::srgb(0.722, 0.600, 0.416);

/// Which side of `from` the cell `to` is across, if they touch.
fn side_toward(from: IVec2, to: IVec2) -> Option<usize> {
    (0..6).find(|&side| hex::beside(from, side) == to)
}

/// Where a line's pieces stand: a fence has an arm on each side its cell joins, an end
/// running straight on; a hedge has one piece a cell, lying along the line. Matches
/// `pieces` in `web/workspace/world-edit.js`.
fn pieces(kind: &str, points: &[[i32; 2]]) -> Vec<(IVec2, usize)> {
    let cells: Vec<IVec2> = points.iter().map(|p| IVec2::new(p[0], p[1])).collect();
    let mut out = Vec::new();
    for (i, &cell) in cells.iter().enumerate() {
        let toward: Vec<usize> = [i.checked_sub(1), Some(i + 1)]
            .into_iter()
            .flatten()
            .filter_map(|j| cells.get(j))
            .filter_map(|&other| side_toward(cell, other))
            .collect();
        match kind {
            "fence" => {
                let mut sides: Vec<usize> = toward.clone();
                if let [only] = toward[..] {
                    sides.push((only + 3) % 6);
                }
                sides.sort_unstable();
                sides.dedup();
                out.extend(sides.into_iter().map(|side| (cell, side)));
            }
            "hedge" => out.push((cell, toward.last().copied().unwrap_or(0))),
            _ => {}
        }
    }
    out
}

fn color(kind: &str) -> Color {
    match kind {
        "dirt" => Color::srgb_u8(169, 139, 98),
        "sand" => Color::srgb_u8(211, 189, 140),
        "cobble" => Color::srgb_u8(141, 139, 131),
        "water" => Color::srgb_u8(77, 125, 120),
        _ => Color::srgb_u8(127, 154, 82),
    }
}

impl Custom {
    fn new(world: World) -> Self {
        let cells = world
            .cells
            .iter()
            .map(|cell| ((cell.0, cell.1), (ground(&cell.2), cell.3)))
            .collect();
        Self { world, cells }
    }

    /// The floor under a point of the world (not offset by `ORIGIN`): its height, if it is dry land.
    fn floor(&self, at: Vec2) -> Option<f32> {
        let cell = hex::cell_at(at);
        let (kind, height) = self.cells.get(&(cell.x, cell.y))?;
        (*kind != "water").then(|| top(kind, *height))
    }

    /// The box the player may move in: the cells, and a margin.
    pub(crate) fn bounds(&self) -> (Vec3, Vec3) {
        let mut low = Vec2::splat(f32::MAX);
        let mut high = Vec2::splat(f32::MIN);
        for (column, row) in self.cells.keys() {
            let at = hex::center(IVec2::new(*column, *row));
            low = low.min(at);
            high = high.max(at);
        }
        let margin = Vec2::splat(MARGIN);
        (
            Vec3::new(low.x - margin.x, 0.0, low.y - margin.y) + ORIGIN.with_y(0.0),
            Vec3::new(high.x + margin.x, 0.0, high.y + margin.y) + ORIGIN.with_y(0.0),
        )
    }

    /// A dry cell near the middle of the world to start on.
    fn start(&self) -> Vec3 {
        let (low, high) = self.bounds();
        let middle = ((low + high) / 2.0 - ORIGIN).xz();
        let cell = self
            .cells
            .iter()
            .filter(|(_, (kind, _))| *kind != "water")
            .map(|((column, row), _)| IVec2::new(*column, *row))
            .min_by(|a, b| {
                hex::center(*a)
                    .distance_squared(middle)
                    .total_cmp(&hex::center(*b).distance_squared(middle))
            })
            .unwrap_or_default();
        let at = hex::center(cell);
        let floor = self.floor(at).unwrap_or(0.0);
        ORIGIN + Vec3::new(at.x, floor, at.y)
    }
}

/// The world the page or the environment asks for, if it is valid.
pub(crate) fn requested() -> Option<Custom> {
    let text = source()?;
    match World::parse(&text) {
        Ok(world) => Some(Custom::new(world)),
        Err(error) => {
            warn!("Not loading the custom world: {error}");
            None
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn source() -> Option<String> {
    let window = web_sys::window()?;
    let search = window.location().search().ok()?;
    if !search
        .trim_start_matches('?')
        .split('&')
        .any(|part| part == "world=draft")
    {
        return None;
    }
    window
        .local_storage()
        .ok()??
        .get_item("orchard-world-draft")
        .ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn source() -> Option<String> {
    let path = std::env::var_os("ORCHARD_WORLD")?;
    std::fs::read_to_string(&path)
        .inspect_err(|error| warn!("Cannot read {}: {error}", path.to_string_lossy()))
        .ok()
}

pub(crate) fn spawn(
    mut commands: Commands,
    custom: Res<Custom>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Pointy-top hexes, a hair inside the cell so neighbours show a seam.
    let tile = meshes.add(
        Cylinder::new(hex::WIDTH / 3.0_f32.sqrt() * 0.985, 1.0)
            .mesh()
            .resolution(6),
    );
    let paints: HashMap<&str, Handle<StandardMaterial>> = bevy_horde::world_file::GROUNDS
        .into_iter()
        .map(|kind| {
            let paint = materials.add(StandardMaterial {
                base_color: color(kind),
                perceptual_roughness: 0.95,
                ..default()
            });
            (kind, paint)
        })
        .collect();
    let trail = materials.add(StandardMaterial {
        base_color: TRAIL,
        perceptual_roughness: 0.95,
        ..default()
    });
    let trodden: HashSet<(i32, i32)> = custom
        .world
        .paths
        .iter()
        .filter(|line| line.kind == "path")
        .flat_map(|line| line.points.iter().map(|p| (p[0], p[1])))
        .collect();
    for ((column, row), (kind, height)) in &custom.cells {
        let paint = if *kind != "water" && trodden.contains(&(*column, *row)) {
            trail.clone()
        } else {
            paints[kind].clone()
        };
        let at = hex::center(IVec2::new(*column, *row));
        let top = top(kind, *height);
        commands.spawn((
            Name::new("World cell"),
            Mesh3d(tile.clone()),
            MeshMaterial3d(paint),
            Transform {
                translation: ORIGIN + Vec3::new(at.x, (top - 0.5) / 2.0, at.y),
                rotation: Quat::from_rotation_y(FRAC_PI_6),
                scale: Vec3::new(1.0, top + 0.5, 1.0),
            },
        ));
    }
    for prop in &custom.world.props {
        let at = hex::center(IVec2::new(prop.column, prop.row));
        let floor = custom.floor(at).unwrap_or(0.0);
        // Garden and yard pieces come from the yard catalogue; the rest are flora.
        let (model, scale) = catalog_model(&prop.id).map_or_else(
            || {
                // The SDF kit (scripts/sdf-kit.mjs) lives in `sdf`, everything else is flora.
                let folder = if prop.id.starts_with("sdf-") {
                    "sdf"
                } else {
                    "flora"
                };
                (format!("{folder}/{}", prop.id), 1.0)
            },
            |(m, s)| (m.to_owned(), s),
        );
        visual::scene(
            &mut commands,
            &assets,
            format!("farm/{model}.glb#Scene0"),
            Transform {
                translation: ORIGIN + Vec3::new(at.x, floor, at.y),
                rotation: Quat::from_rotation_y(-f32::from(prop.rot) * FRAC_PI_3),
                scale: Vec3::splat(scale * prop.scale),
            },
            None,
        );
    }
    let mut standing = HashSet::new();
    for line in &custom.world.paths {
        let model = match line.kind.as_str() {
            "fence" => "yard/picket-fence",
            "hedge" => "sdf/sdf-hedge-1",
            _ => continue,
        };
        for (cell, side) in pieces(&line.kind, &line.points) {
            if !standing.insert((model, cell, side)) {
                continue;
            }
            let at = hex::center(cell);
            let floor = custom.floor(at).unwrap_or(0.0);
            visual::scene(
                &mut commands,
                &assets,
                format!("farm/{model}.glb#Scene0"),
                Transform {
                    translation: ORIGIN + Vec3::new(at.x, floor, at.y),
                    rotation: Quat::from_rotation_y(-(side as f32) * FRAC_PI_3),
                    ..default()
                },
                None,
            );
        }
    }
}

/// Puts the farmer on the world's start cell, once the farm has finished placing them.
pub(crate) fn arrive(
    custom: Res<Custom>,
    mut players: Query<&mut Transform, With<Player>>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    if let Ok(mut transform) = players.single_mut() {
        transform.translation = custom.start();
        *done = true;
    }
}

/// Keeps the farmer on dry ground and at its height; water and the edge stop them.
pub(crate) fn stand(
    custom: Res<Custom>,
    mut players: Query<&mut Transform, With<Player>>,
    mut last: Local<Option<Vec3>>,
) {
    let Ok(mut transform) = players.single_mut() else {
        return;
    };
    let now = transform.translation;
    let Some(before) = *last else {
        *last = Some(now);
        return;
    };
    let dry = |at: Vec3| custom.floor((at - ORIGIN).xz());
    let mut spot = now;
    let mut floor = dry(spot);
    if floor.is_none() {
        // Slide along the shore: keep whichever axis still lands on dry ground.
        for slid in [
            Vec3::new(now.x, now.y, before.z),
            Vec3::new(before.x, now.y, now.z),
            before,
        ] {
            if let Some(found) = dry(slid) {
                spot = slid;
                floor = Some(found);
                break;
            }
        }
    }
    let Some(floor) = floor else {
        return;
    };
    spot.y = floor;
    transform.translation = spot;
    *last = Some(spot);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Custom {
        let text = include_str!("../web/workspace/worlds/mill-creek.json");
        Custom::new(World::parse(text).unwrap())
    }

    #[test]
    fn water_stops_the_farmer_and_land_holds_them() {
        let custom = sample();
        // Row 0 of the sample is water, row 2 is dirt.
        assert!(custom.floor(hex::center(IVec2::new(0, 0))).is_none());
        assert_eq!(custom.floor(hex::center(IVec2::new(0, 2))), Some(0.0));
        assert!(custom.floor(hex::center(IVec2::new(40, 40))).is_none());
    }

    #[test]
    fn the_farmer_starts_on_dry_land_inside_the_bounds() {
        let custom = sample();
        let start = custom.start();
        let (low, high) = custom.bounds();
        assert!(custom.floor((start - ORIGIN).xz()).is_some());
        assert!(start.cmpge(low).all() && start.cmple(high).all());
    }

    #[test]
    fn fences_join_along_a_run_and_ends_run_on() {
        let run = [[0, 0], [1, 0], [2, 0], [3, 0]];
        let arms = pieces("fence", &run);
        let at = |column: i32| -> Vec<usize> {
            let mut sides: Vec<usize> = arms
                .iter()
                .filter(|(cell, _)| cell.x == column)
                .map(|(_, side)| *side)
                .collect();
            sides.sort_unstable();
            sides
        };
        assert_eq!(at(0), [0, 3]);
        assert_eq!(at(1), [0, 3]);
        assert_eq!(pieces("hedge", &run).len(), 4);
        assert!(pieces("path", &run).is_empty());
        assert_eq!(
            side_toward(IVec2::new(0, 0), hex::beside(IVec2::new(0, 0), 4)),
            Some(4)
        );
    }

    #[test]
    fn heights_raise_the_floor_and_water_sits_low() {
        assert_eq!(top("grass", 2), 2.0 * STEP);
        assert!(top("water", 5) < 0.0);
    }
}
