//! Water pipes laid under the ground from the tower, and the beds they keep watered.

use std::collections::BTreeSet;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use serde::{Deserialize, Serialize};

use super::{
    BEDS, Farm, LAND_MAX, LAND_MIN, PLOT_ORIGIN, SOAKED, hex, plot_cell, pond, tower_at, tower_turn,
};
use crate::{visual, world::relief};

/// Hexes on each side of a connected pipe that its water reaches, by tower level.
const REACH: [i32; 3] = [1, 2, 3];
/// Lengths of pipe the tower can feed, by tower level.
const LENGTHS: [usize; 3] = [150, 300, 500];
/// Coins and farming level each step past the first asks for.
const UPGRADES: [(u32, u8); 2] = [(120, 2), (320, 4)];
/// A pipe this near the middle of the tower draws from it.
const INTAKE: f32 = 2.0;

type Cell = (i16, i16);

/// The lengths of pipe laid, one to a hex.
pub(crate) type Run = BTreeSet<Cell>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pipes {
    #[serde(default)]
    pub(super) run: Run,
    /// Upgrades bought for the tower.
    #[serde(default)]
    tower: u8,
}

fn key(cell: IVec2) -> Cell {
    (cell.x as i16, cell.y as i16)
}

fn cell((x, y): Cell) -> IVec2 {
    IVec2::new(x.into(), y.into())
}

fn middle(at: IVec2) -> Vec2 {
    PLOT_ORIGIN + hex::center(at)
}

fn around(at: IVec2) -> impl Iterator<Item = IVec2> {
    (0..6).map(move |side| hex::beside(at, side))
}

/// The hexes from `from` to `to`, each sharing a side with the last so water can pass.
pub(super) fn stroke(from: IVec2, to: IVec2) -> Vec<IVec2> {
    let goal = hex::center(to);
    std::iter::successors(Some(from), |&at| {
        (at != to).then(|| {
            around(at)
                .min_by(|a, b| {
                    hex::center(*a)
                        .distance_squared(goal)
                        .total_cmp(&hex::center(*b).distance_squared(goal))
                })
                .unwrap_or(to)
        })
    })
    .collect()
}

fn intake(at: IVec2) -> bool {
    middle(at).distance(tower_at()) <= INTAKE
}

impl Pipes {
    pub(super) fn is_empty(&self) -> bool {
        self.run.is_empty() && self.tower == 0
    }

    /// The tower's level, counted from 0.
    pub(super) fn level(&self) -> usize {
        usize::from(self.tower).min(REACH.len() - 1)
    }

    /// Keeps a save from claiming more than the game offers.
    pub(super) fn clamped(mut self) -> Self {
        self.tower = self.level() as u8;
        while self.run.len() > LENGTHS[LENGTHS.len() - 1] {
            self.run.pop_last();
        }
        self
    }

    pub(super) fn has(&self, at: IVec2) -> bool {
        self.run.contains(&key(at))
    }

    /// These pipes with the run from `from` to `to` laid on top, as far as the tower feeds.
    fn stretched(&self, from: IVec2, to: IVec2) -> Self {
        let mut after = self.clone();
        for at in stroke(from, to) {
            if after.run.len() < LENGTHS[self.level()] && after.takes(at) {
                after.run.insert(key(at));
            }
        }
        after
    }

    /// Whether pipe can go under this hex: dry land with nothing laid there yet.
    pub(super) fn takes(&self, at: IVec2) -> bool {
        let point = middle(at);
        !self.has(at)
            && point.cmpge(LAND_MIN.xz()).all()
            && point.cmple(LAND_MAX.xz()).all()
            && !pond::water(point)
    }

    /// The pipes with an unbroken way back to the tower.
    pub(super) fn connected(&self) -> BTreeSet<Cell> {
        let mut wet: BTreeSet<Cell> = self
            .run
            .iter()
            .copied()
            .filter(|&at| intake(cell(at)))
            .collect();
        let mut next: Vec<Cell> = wet.iter().copied().collect();
        while let Some(at) = next.pop() {
            for beside in around(cell(at)).map(key) {
                if self.run.contains(&beside) && wet.insert(beside) {
                    next.push(beside);
                }
            }
        }
        wet
    }

    /// Every hex the water reaches.
    pub(super) fn covered(&self) -> BTreeSet<Cell> {
        let mut covered = self.connected();
        let mut edge: Vec<Cell> = covered.iter().copied().collect();
        for _ in 0..REACH[self.level()] {
            edge = edge
                .iter()
                .flat_map(|&at| around(cell(at)).map(key))
                .filter(|&at| covered.insert(at))
                .collect();
        }
        covered
    }
}

impl Farm {
    /// Soaks every dug or planted bed the pipes reach.
    pub(super) fn pipe_water(&mut self) {
        let covered = self.pipes.covered();
        if covered.is_empty() {
            return;
        }
        for bed in 0..BEDS {
            if !self.has_bed(bed) || !covered.contains(&key(plot_cell(bed))) {
                continue;
            }
            let plot = &mut self.plots[bed];
            if (plot.tilled || plot.crop.is_some()) && plot.moisture < SOAKED {
                plot.moisture = SOAKED;
            }
        }
    }

    pub(super) fn lay_pipe(&mut self, at: IVec2) {
        if !self.pipes.takes(at) {
            return;
        }
        if self.pipes.run.len() >= LENGTHS[self.pipes.level()] {
            self.message = "The tower can’t feed more pipe. Upgrade it.";
            return;
        }
        self.pipes.run.insert(key(at));
        self.message = if self.pipes.connected().contains(&key(at)) {
            ""
        } else {
            "Not connected yet. Run the pipe to the water tower."
        };
        self.pipe_water();
    }

    /// Takes up the length under `at`, if there is one.
    pub(super) fn lift_pipe(&mut self, at: IVec2) -> bool {
        if !self.pipes.has(at) {
            return false;
        }
        self.pipes.run.remove(&key(at));
        self.message = "Removed.";
        true
    }

    /// What the button for the next tower level says, and whether it can be pressed.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) fn tower_offer(&self) -> (String, bool) {
        let level = self.pipes.level();
        let Some(&(price, farming)) = UPGRADES.get(level) else {
            return (format!("Tower {}", level + 1), false);
        };
        if self.level() < farming {
            return (format!("Tower {} · Farming {farming}", level + 2), false);
        }
        (
            format!("Tower {} · {price} coins", level + 2),
            self.market.coins >= price,
        )
    }

    pub(super) fn upgrade_tower(&mut self) {
        let Some(&(price, farming)) = UPGRADES.get(self.pipes.level()) else {
            self.message = "The tower is as tall as it gets.";
            return;
        };
        if self.level() < farming {
            self.message = "Raise your farming level first.";
            return;
        }
        let Some(coins) = self.market.coins.checked_sub(price) else {
            self.message = "You don’t have enough coins.";
            return;
        };
        self.market.coins = coins;
        self.pipes.tower += 1;
        self.pipe_water();
        self.message = "Tower upgraded. The water reaches further.";
    }
}

/// Flat hexes and straight lengths gathered into one mesh.
#[derive(Default)]
struct Sheet {
    positions: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl Sheet {
    /// A fan around `middle`, its corners counter-clockwise seen from above.
    fn fan(&mut self, middle: Vec3, corners: &[Vec3]) {
        let first = self.positions.len() as u32;
        self.positions.push(middle.into());
        self.positions
            .extend(corners.iter().map(|at| at.to_array()));
        let count = corners.len() as u32;
        for side in 0..count {
            self.indices
                .extend([first, first + 1 + side, first + 1 + (side + 1) % count]);
        }
    }

    fn hex(&mut self, at: Vec2, height: f32, radius: f32) {
        let middle = Vec3::new(at.x, height, at.y);
        // A point faces north, like the hexes of the ground.
        let corners: [Vec3; 6] = std::array::from_fn(|side| {
            let angle = std::f32::consts::FRAC_PI_3 * side as f32;
            middle + Vec3::new(angle.sin(), 0.0, angle.cos()) * radius
        });
        self.fan(middle, &corners);
    }

    fn length(&mut self, from: Vec3, to: Vec3, width: f32) {
        let along = (to - from).with_y(0.0).normalize_or_zero();
        let side = Vec3::new(along.z, 0.0, -along.x) * width / 2.0;
        self.fan(
            (from + to) / 2.0,
            &[from + side, to + side, to - side, from - side],
        );
    }

    fn mesh(self) -> Mesh {
        let normals = vec![[0.0, 1.0, 0.0]; self.positions.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Coverage, wet pipe, dry pipe and where to start.
const COLORS: [(f32, f32, f32, f32); 4] = [
    (0.16, 0.36, 0.95, 0.42),
    (0.35, 0.96, 0.82, 0.95),
    (0.62, 0.62, 0.6, 0.9),
    (1.0, 0.82, 0.3, 0.6),
];

fn sheets(pipes: &Pipes) -> [Sheet; 4] {
    let mut sheets: [Sheet; 4] = default();
    let height = |at: Vec2, lift: f32| relief::footing(at) + lift;
    let radius = hex::WIDTH / 3f32.sqrt();
    for at in pipes.covered() {
        let at = middle(cell(at));
        sheets[0].hex(at, height(at, 0.1), radius);
    }
    let wet = pipes.connected();
    for &at in &pipes.run {
        let sheet = &mut sheets[if wet.contains(&at) { 1 } else { 2 }];
        let here = middle(cell(at));
        let joint = Vec3::new(here.x, height(here, 0.14), here.y);
        sheet.hex(here, joint.y, 0.2);
        for side in 0..6 {
            let beside = hex::beside(cell(at), side);
            if pipes.has(beside) {
                let there = middle(beside);
                let end = Vec3::new(there.x, height(there, 0.14), there.y);
                sheet.length(joint, joint.lerp(end, 0.5), 0.26);
            }
        }
    }
    let reach = (INTAKE / hex::ROW).ceil() as i32 + 1;
    let tower = hex::cell_at(tower_at() - PLOT_ORIGIN);
    for y in -reach..=reach {
        for x in -reach - 1..=reach + 1 {
            let at = tower + IVec2::new(x, y);
            if intake(at) {
                let at = middle(at);
                sheets[3].hex(at, height(at, 0.12), radius * 0.55);
            }
        }
    }
    sheets
}

#[derive(Default)]
pub(crate) struct Underground {
    drawn: Option<Pipes>,
    entities: Vec<Entity>,
}

/// The blue view of what the pipes reach, shown while pipe is in hand.
pub(crate) fn show_pipes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    mut shown: Local<Underground>,
) {
    // While a run is being stretched, it is shown as it would lie.
    let wanted = farm
        .building
        .filter(|build| build.choice.pipes())
        .map(|build| match build.from.or(build.anchor).zip(build.hover) {
            Some((from, to)) => farm.pipes.stretched(from, to),
            None => farm.pipes.clone(),
        });
    if shown.drawn == wanted {
        return;
    }
    shown.drawn.clone_from(&wanted);
    for entity in shown.entities.drain(..) {
        commands.entity(entity).despawn();
    }
    let Some(pipes) = &wanted else {
        return;
    };
    for (index, (sheet, (r, g, b, a))) in sheets(pipes).into_iter().zip(COLORS).enumerate() {
        if sheet.indices.is_empty() {
            continue;
        }
        let material = materials.add(StandardMaterial {
            base_color: Color::srgba(r, g, b, a),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            // This large a bias shows the underground through whatever stands on it,
            // with the pipes over their own coverage.
            depth_bias: 2.0e7 + 1000.0 * index as f32,
            ..default()
        });
        let entity = commands.spawn((
            Mesh3d(meshes.add(sheet.mesh())),
            MeshMaterial3d(material),
            bevy::camera::visibility::NoFrustumCulling,
        ));
        shown.entities.push(entity.id());
    }
}

/// Where the spout ends and the trough's water lies, as model-buildings.py::water_tower has them.
const SPOUT: Vec3 = Vec3::new(1.1, 1.88, 0.0);
const TROUGH: f32 = 0.44;
const DROPS: usize = 14;
const RIPPLES: usize = 3;

/// A moving bit of the tower's water, by its place in the cycle.
#[derive(Component)]
pub(crate) enum Flow {
    Drop(f32),
    Ripple(f32),
}

/// The parts an upgrade bolts on, shown from that tower level up.
#[derive(Component)]
pub(crate) struct Fitting(usize);

/// Pours the tower's water and shows what has been built onto it.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tower(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    farm: Res<Farm>,
    time: Res<Time>,
    mut flows: Query<(&Flow, &mut Transform)>,
    mut fittings: Query<(&Fitting, &mut Visibility)>,
    mut built: Local<bool>,
) {
    if !std::mem::replace(&mut *built, true) {
        let at = tower_at();
        let root = commands
            .spawn((
                Transform::from_xyz(at.x, 0.0, at.y)
                    .with_rotation(Quat::from_rotation_y(tower_turn()))
                    .with_scale(Vec3::splat(super::BUILDING_SCALE)),
                Visibility::Inherited,
            ))
            .id();
        for level in 1..REACH.len() {
            let path = format!("farm/world/water-tower-{}.glb#Scene0", level + 1);
            let part = visual::scene(
                &mut commands,
                &assets,
                path,
                Transform::IDENTITY,
                Some(root),
            );
            commands
                .entity(part)
                .insert((Fitting(level), Visibility::Hidden));
        }
        let water = materials.add(StandardMaterial {
            base_color: Color::srgba(0.55, 0.82, 0.92, 0.85),
            emissive: LinearRgba::rgb(0.02, 0.06, 0.09),
            perceptual_roughness: 0.15,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let drop = meshes.add(Capsule3d::new(0.028, 0.09));
        let ripple = meshes.add(Torus::new(0.93, 1.0));
        let parts = (0..DROPS)
            .map(|n| (Flow::Drop(n as f32 / DROPS as f32), drop.clone()))
            .chain((0..RIPPLES).map(|n| (Flow::Ripple(n as f32 / RIPPLES as f32), ripple.clone())));
        for (flow, mesh) in parts {
            commands.spawn((
                flow,
                Mesh3d(mesh),
                MeshMaterial3d(water.clone()),
                Transform::IDENTITY,
                ChildOf(root),
            ));
        }
        return;
    }
    let level = farm.pipes.level();
    for (fitting, mut visibility) in &mut fittings {
        visibility.set_if_neq(if fitting.0 <= level {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    // A bigger tower pours faster and fuller.
    let now = time.elapsed_secs_wrapped() * (1.3 + 0.35 * level as f32);
    let girth = 1.0 + 0.3 * level as f32;
    for (flow, mut transform) in &mut flows {
        *transform = match *flow {
            Flow::Drop(phase) => {
                let fallen = (now + phase).fract();
                let sway = (phase * 37.0).sin() * 0.018 * fallen;
                // Gathers speed, and draws out as it goes.
                let y = SPOUT.y - (SPOUT.y - TROUGH) * fallen * fallen.sqrt();
                Transform::from_xyz(SPOUT.x + sway, y, sway).with_scale(Vec3::new(
                    girth,
                    0.8 + fallen * 1.1,
                    girth,
                ))
            }
            Flow::Ripple(phase) => {
                let spread = (now * 0.8 + phase).fract();
                let radius = 0.04 + 0.27 * spread;
                Transform::from_xyz(SPOUT.x, TROUGH, 0.0).with_scale(Vec3::new(
                    radius,
                    0.6 * (1.0 - spread),
                    radius,
                ))
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight-enough run from the tower to `bed`.
    fn run_to(bed: usize) -> Vec<IVec2> {
        stroke(hex::cell_at(tower_at() - PLOT_ORIGIN), plot_cell(bed))
    }

    #[test]
    fn only_pipe_that_reaches_the_tower_carries_water() {
        let mut farm = Farm::default();
        let bed = 4;
        farm.plots[bed] = super::super::Plot {
            tilled: true,
            ..default()
        };
        let run = run_to(bed);
        assert!(
            run.len() <= LENGTHS[0],
            "the first tower reaches the garden"
        );
        farm.lay_pipe(*run.last().unwrap());
        assert_eq!(farm.plots[bed].moisture, 0);
        for &at in &run {
            farm.lay_pipe(at);
        }
        assert_eq!(farm.plots[bed].moisture, SOAKED);
        assert!(farm.lift_pipe(run[run.len() / 2]));
        farm.plots[bed].moisture = 0;
        farm.pipe_water();
        assert_eq!(farm.plots[bed].moisture, 0);
    }

    #[test]
    fn a_taller_tower_waters_further_and_is_kept() {
        let mut farm = Farm::default();
        for at in run_to(4) {
            farm.lay_pipe(at);
        }
        let before = farm.pipes.covered().len();
        farm.market.coins = 1000;
        farm.xp = 100_000;
        farm.upgrade_tower();
        assert!(farm.pipes.covered().len() > before);
        assert_eq!(farm.market.coins, 880);
        let kept = serde_json::to_string(&farm.pipes).unwrap();
        assert_eq!(serde_json::from_str::<Pipes>(&kept).unwrap(), farm.pipes);
    }
}
