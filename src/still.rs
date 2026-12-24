//! Joins the scenery that never moves into a few large meshes, for low graphics. Each plant,
//! plank and post is otherwise an object of its own, which costs the processor time every frame
//! whether or not it is in view. Full graphics keeps them apart, so that plants can sway.

use std::collections::{HashMap, hash_map::Entry};

use bevy::{
    asset::RenderAssetUsages,
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    mesh::AttributeQuantization,
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::{farm::Farm, startup::Curtain, weld, world::Land};

/// The side of the square of ground one mesh covers, in metres.
const BLOCK: f32 = 16.0;
/// Shapes with more corners than this are drawn from one shared copy. Written out again for
/// every place they stand, they would fill the memory a small graphics chip has.
const HEAVY: usize = 1500;
/// Corners joined in one frame once the farm is showing, so that a change does not hitch.
const BATCH: usize = 60_000;
/// Seconds to wait for a model that does not arrive before joining the rest without it.
const PATIENCE: f32 = 3.0;

/// Something fixed, to be joined with its neighbours. It stands where its `Transform` says, and
/// is gone again as soon as it has been noted down.
#[derive(Component)]
pub(crate) struct Still {
    pub(crate) shape: Form,
    /// The spot it grows on, if it gives way to paving and buildings.
    pub(crate) foot: Option<Vec2>,
    pub(crate) place: Place,
}

pub(crate) enum Form {
    /// A model file's path, with its scene.
    Model(String),
    Piece(Handle<Mesh>, Handle<StandardMaterial>),
}

/// What a joined mesh belongs to.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum Place {
    /// The open ground.
    #[default]
    Ground,
    /// An island, which goes with the rest of the land while the farmer dives.
    Island,
    /// Something that moves, hides or is taken away as a whole.
    On(Entity),
}

impl Still {
    pub(crate) fn model(path: impl Into<String>) -> Self {
        Self::new(Form::Model(path.into()))
    }

    pub(crate) fn piece(mesh: Handle<Mesh>, material: Handle<StandardMaterial>) -> Self {
        Self::new(Form::Piece(mesh, material))
    }

    fn new(shape: Form) -> Self {
        Self {
            shape,
            foot: None,
            place: Place::Ground,
        }
    }

    pub(crate) fn growing(mut self, foot: Vec2) -> Self {
        self.foot = Some(foot);
        self
    }

    pub(crate) fn on(mut self, place: Place) -> Self {
        self.place = place;
        self
    }
}

/// A model spawned once, out of sight, to read its parts from.
#[derive(Component)]
pub(crate) struct Pattern(String);

#[derive(Clone)]
struct Part {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    at: Transform,
}

#[derive(Clone, Copy)]
struct Spot {
    at: Transform,
    foot: Option<Vec2>,
    place: Place,
}

/// One part of something that stands in a block.
struct Source {
    part: Part,
    foot: Option<Vec2>,
    hidden: bool,
}

#[derive(Default)]
struct Block {
    sources: Vec<Source>,
    made: Vec<Entity>,
    stale: bool,
}

/// A part as told apart from others: its mesh, its paint and its pose.
type Trait = (AssetId<Mesh>, AssetId<StandardMaterial>, [u32; 10]);

impl Source {
    fn tell(&self) -> Trait {
        let Transform {
            translation: t,
            rotation: r,
            scale: s,
        } = self.part.at;
        (
            self.part.mesh.id(),
            self.part.material.id(),
            [t.x, t.y, t.z, r.x, r.y, r.z, r.w, s.x, s.y, s.z].map(f32::to_bits),
        )
    }
}

/// A joined mesh ready to stand, and the space it fills.
#[derive(Clone)]
struct Whole(Part, Option<Aabb>);

/// How many joined sets are remembered before starting afresh.
const SETS: usize = 64;

#[derive(Resource, Default)]
pub(crate) struct Stills {
    patterns: HashMap<String, Option<Vec<Part>>>,
    waiting: Vec<(String, Spot)>,
    blocks: HashMap<(Place, IVec2), Block>,
    /// What was joined on one thing, for the next one just like it.
    sets: HashMap<Vec<Trait>, Vec<Whole>>,
    /// One white twin of each finish, shared by every block.
    finishes: HashMap<String, Handle<StandardMaterial>>,
    waited: f32,
}

impl Stills {
    fn put(&mut self, part: Part, spot: Spot) {
        let at = spot.at.translation.xz();
        let cell = match spot.place {
            Place::On(_) => IVec2::ZERO,
            Place::Ground | Place::Island => (at / BLOCK).floor().as_ivec2(),
        };
        let block = self.blocks.entry((spot.place, cell)).or_default();
        block.stale = true;
        block.sources.push(Source {
            part: Part {
                at: spot.at * part.at,
                ..part
            },
            foot: spot.foot,
            hidden: false,
        });
    }

    /// Marks the blocks where something has been covered or bared since they were joined.
    pub(crate) fn recheck(&mut self, covered: impl Fn(Vec2) -> bool) {
        for block in self.blocks.values_mut() {
            block.stale |= block
                .sources
                .iter()
                .any(|source| source.foot.is_some_and(&covered) != source.hidden);
        }
    }
}

/// Notes down a pattern's parts and takes it away. Runs before anything repaints them.
// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn learn(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    patterns: Query<&Pattern>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    parts: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>,
    mut stills: ResMut<Stills>,
) {
    let root = ready.entity;
    let Ok(Pattern(path)) = patterns.get(root) else {
        return;
    };
    let known = children
        .iter_descendants(root)
        .filter_map(|part| {
            let (mesh, material) = parts.get(part).ok()?;
            let mut at = transforms.get(part).copied().unwrap_or_default();
            for above in parents.iter_ancestors(part).take_while(|&e| e != root) {
                at = transforms.get(above).copied().unwrap_or_default() * at;
            }
            Some(Part {
                mesh: mesh.0.clone(),
                material: material.0.clone(),
                at,
            })
        })
        .collect();
    stills.patterns.insert(path.clone(), Some(known));
    commands.entity(root).despawn();
}

/// A mesh being joined, and the look all of it shares.
struct Joint {
    material: StandardMaterial,
    mesh: Mesh,
}

// A Bevy system takes each thing it touches as an argument.
#[allow(clippy::too_many_arguments)]
pub(crate) fn join(
    mut commands: Commands,
    assets: Res<AssetServer>,
    time: Res<Time<Real>>,
    farm: Option<Res<Farm>>,
    curtain: Option<Res<Curtain>>,
    fresh: Query<(Entity, &Still, &Transform)>,
    standing: Query<()>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut stills: ResMut<Stills>,
) {
    let stills = &mut *stills;
    for (entity, still, &at) in &fresh {
        let spot = Spot {
            at,
            foot: still.foot,
            place: still.place,
        };
        match &still.shape {
            Form::Piece(mesh, material) => {
                let part = Part {
                    mesh: mesh.clone(),
                    material: material.clone(),
                    at: Transform::IDENTITY,
                };
                stills.put(part, spot);
            }
            Form::Model(path) => {
                if let Entry::Vacant(unknown) = stills.patterns.entry(path.clone()) {
                    unknown.insert(None);
                    commands.spawn((
                        Pattern(path.clone()),
                        WorldAssetRoot(assets.load(path.clone())),
                        Transform::default(),
                        Visibility::Hidden,
                    ));
                }
                stills.waiting.push((path.clone(), spot));
            }
        }
        commands.entity(entity).despawn();
    }
    for (path, spot) in std::mem::take(&mut stills.waiting) {
        match stills.patterns.get(&path).cloned().flatten() {
            Some(parts) => {
                stills.waited = 0.0;
                for part in parts {
                    stills.put(part, spot);
                }
            }
            None => stills.waiting.push((path, spot)),
        }
    }
    // Joining a block before all of it has arrived would only have to be done again.
    if !stills.waiting.is_empty() {
        stills.waited += time.delta_secs();
        if stills.waited < PATIENCE {
            return;
        }
    }
    let covered = |foot: Vec2| {
        farm.as_ref()
            .is_some_and(|f| crate::world::covered(f, foot))
    };
    let mut joined = 0;
    stills.blocks.retain(|&(place, _), block| {
        if let Place::On(owner) = place
            && !standing.contains(owner)
        {
            return false;
        }
        if !block.stale || (curtain.is_none() && joined > BATCH) {
            return true;
        }
        block.stale = false;
        for source in &mut block.sources {
            source.hidden = source.foot.is_some_and(covered);
        }
        for entity in block.made.drain(..) {
            commands.entity(entity).try_despawn();
        }
        let alone = matches!(place, Place::On(_));
        let set: Vec<Trait> = if alone {
            block.sources.iter().map(Source::tell).collect()
        } else {
            Vec::new()
        };
        let wholes = stills.sets.get(&set).cloned().unwrap_or_else(|| {
            let (joints, apart) = merge(&block.sources, &meshes, &materials);
            let mut wholes: Vec<_> = apart.into_iter().map(|part| Whole(part, None)).collect();
            for (kind, joint) in joints {
                joined += joint.mesh.count_vertices();
                let finish = stills.finishes.entry(kind).or_insert_with(|| {
                    materials.add(StandardMaterial {
                        base_color: Color::WHITE,
                        ..joint.material
                    })
                });
                let mut mesh = joint.mesh;
                // The mesh goes to the graphics chip at once, too soon for Bevy to measure it.
                let bounds = bounds(&mesh);
                // What the farmer works at is outlined in white, which reads its shape again.
                if !alone {
                    pack(&mut mesh);
                }
                wholes.push(Whole(
                    Part {
                        mesh: meshes.add(mesh),
                        material: finish.clone(),
                        at: Transform::IDENTITY,
                    },
                    bounds,
                ));
            }
            if alone {
                if stills.sets.len() >= SETS {
                    stills.sets.clear();
                }
                stills.sets.insert(set, wholes.clone());
            }
            wholes
        });
        for Whole(part, bounds) in wholes {
            let mut entity =
                commands.spawn((Mesh3d(part.mesh), MeshMaterial3d(part.material), part.at));
            if let Some(bounds) = bounds {
                entity.insert((bounds, NoAutoAabb));
            }
            match place {
                Place::Ground => {}
                Place::Island => {
                    entity.insert(Land);
                }
                Place::On(owner) => {
                    entity.insert(ChildOf(owner));
                }
            }
            block.made.push(entity.id());
        }
        // What stands on something else goes with it and is never joined again.
        !alone
    });
}

/// Joins what shows of a block, a mesh for each finish. What is better left whole comes second.
fn merge(
    sources: &[Source],
    meshes: &Assets<Mesh>,
    materials: &Assets<StandardMaterial>,
) -> (HashMap<String, Joint>, Vec<Part>) {
    let mut joints: HashMap<String, Joint> = HashMap::new();
    let mut apart = Vec::new();
    // Alone, it is better shared with others of its kind.
    if let [only] = sources {
        apart.extend((!only.hidden).then(|| only.part.clone()));
        return (joints, apart);
    }
    for Source { part, .. } in sources.iter().filter(|source| !source.hidden) {
        let light = meshes
            .get(&part.mesh)
            .zip(materials.get(&part.material))
            .filter(|(mesh, material)| {
                mesh.count_vertices() <= HEAVY && matches!(material.alpha_mode, AlphaMode::Opaque)
            })
            .and_then(|(mesh, material)| {
                let mesh = weld::painted(mesh, part.at, material.base_color.to_linear())?;
                Some((weld::kind(material, &mesh)?, material, mesh))
            });
        let Some((kind, material, mesh)) = light else {
            apart.push(part.clone());
            continue;
        };
        match joints.entry(kind) {
            Entry::Occupied(mut joint) => {
                if joint.get_mut().mesh.merge(&mesh).is_err() {
                    apart.push(part.clone());
                }
            }
            Entry::Vacant(first) => {
                first.insert(Joint {
                    material: material.clone(),
                    mesh,
                });
            }
        }
    }
    (joints, apart)
}

/// The space a mesh fills.
fn bounds(mesh: &Mesh) -> Option<Aabb> {
    let corners = mesh
        .try_attribute(Mesh::ATTRIBUTE_POSITION)
        .ok()?
        .as_float3()?;
    Aabb::enclosing(corners.iter().copied().map(Vec3::from))
}

fn pack(mesh: &mut Mesh) {
    // Nothing reads it again, so keep no second copy.
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh.compress_indices();
    for packed in [
        mesh.compress_normals().map(drop),
        // Eight bits would show steps in the dark paints.
        mesh.quantize_colors(AttributeQuantization::Float16)
            .map(drop),
    ] {
        if let Err(error) = packed {
            warn!("Joined scenery stays large: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn yard() -> (App, Handle<Mesh>, Handle<StandardMaterial>) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<Stills>()
            .add_systems(Update, join);
        let cube = app
            .world_mut()
            .resource_mut::<Assets<Mesh>>()
            .add(Cuboid::default());
        let paint = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        (app, cube, paint)
    }

    fn shown(app: &mut App) -> Vec<usize> {
        let meshes: Vec<_> = app
            .world_mut()
            .query::<&Mesh3d>()
            .iter(app.world())
            .map(|mesh| mesh.0.clone())
            .collect();
        let assets = app.world().resource::<Assets<Mesh>>();
        let mut counts: Vec<_> = meshes
            .iter()
            .map(|mesh| assets.get(mesh).unwrap().count_vertices())
            .collect();
        counts.sort_unstable();
        counts
    }

    #[test]
    fn neighbours_become_one_mesh_and_leave_nothing_behind() {
        let (mut app, cube, paint) = yard();
        for x in [1.0, 2.0, 3.0, 40.0] {
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
        app.update();
        app.update();
        assert_eq!(shown(&mut app), [24, 72], "one mesh a block");
        let left = app.world_mut().query::<&Still>().iter(app.world()).count();
        assert_eq!(left, 0);
    }

    #[test]
    fn what_is_covered_goes_and_comes_back() {
        let (mut app, cube, paint) = yard();
        for x in [1.0, 2.0] {
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()).growing(Vec2::new(x, 1.0)),
                Transform::from_xyz(x, 0.0, 1.0),
            ));
        }
        app.update();
        let mut stills = app.world_mut().resource_mut::<Stills>();
        stills.recheck(|_| false);
        assert!(stills.blocks.values().all(|block| !block.stale));
        stills.recheck(|at| at.x < 1.5);
        assert!(stills.blocks.values().all(|block| block.stale));
        let assets = app.world().resource::<Assets<Mesh>>();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let block = app.world().resource::<Stills>().blocks.values().next();
        let mut sources: Vec<_> = block
            .unwrap()
            .sources
            .iter()
            .map(|source| Source {
                part: source.part.clone(),
                foot: source.foot,
                hidden: source.foot.is_some_and(|at| at.x < 1.5),
            })
            .collect();
        let count = |sources: &[Source]| {
            let (joints, _) = merge(sources, assets, materials);
            joints
                .values()
                .map(|j| j.mesh.count_vertices())
                .sum::<usize>()
        };
        assert_eq!(count(&sources), 24);
        for source in &mut sources {
            source.hidden = false;
        }
        assert_eq!(count(&sources), 48);
    }

    #[test]
    fn plants_make_way_for_a_paved_tile() {
        let (mut app, cube, paint) = yard();
        let mut farm = Farm::default();
        let (cell, at) = (-20..20)
            .flat_map(|x| (-20..20).map(move |y| IVec2::new(x, y)))
            .map(|cell| {
                (
                    cell,
                    crate::farm::PLOT_ORIGIN + crate::farm::grid::center(cell),
                )
            })
            .find(|&(cell, at)| {
                !crate::world::covered(&farm, at) && {
                    farm.paint_tile(cell, crate::farm::Tile::Cobble);
                    crate::world::covered(&farm, at)
                }
            })
            .unwrap();
        app.insert_resource(Farm::default());
        for x in [0.0, 30.0] {
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()).growing(at + Vec2::X * x),
                Transform::from_xyz(at.x, 0.0, at.y),
            ));
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()),
                Transform::from_xyz(at.x, 0.0, at.y),
            ));
        }
        app.update();
        app.update();
        let before: usize = shown(&mut app).iter().sum();
        let mut paved = Farm::default();
        paved.paint_tile(cell, crate::farm::Tile::Cobble);
        app.world_mut()
            .resource_mut::<Stills>()
            .recheck(|at| crate::world::covered(&paved, at));
        app.insert_resource(paved);
        app.update();
        assert_eq!(shown(&mut app).iter().sum::<usize>(), before - 24);
        app.insert_resource(Farm::default());
        app.world_mut()
            .resource_mut::<Stills>()
            .recheck(|at| crate::world::covered(&Farm::default(), at));
        app.update();
        assert_eq!(shown(&mut app).iter().sum::<usize>(), before);
    }

    #[test]
    fn what_the_farmer_works_at_can_still_be_outlined() {
        let (mut app, cube, paint) = yard();
        let bed = app.world_mut().spawn(Transform::default()).id();
        for x in [0.0, 1.0] {
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()).on(Place::On(bed)),
                Transform::from_xyz(x, 0.0, 0.0),
            ));
        }
        app.update();
        let joined = app
            .world_mut()
            .query::<&Mesh3d>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        let mesh = app.world().resource::<Assets<Mesh>>().get(&joined).unwrap();
        assert!(mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD));
        let normals = mesh.try_attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
        assert!(normals.as_float3().is_some());
    }

    #[test]
    fn what_stands_on_something_goes_with_it() {
        let (mut app, cube, paint) = yard();
        let post = app.world_mut().spawn(Transform::default()).id();
        for x in [0.0, 1.0] {
            app.world_mut().spawn((
                Still::piece(cube.clone(), paint.clone()).on(Place::On(post)),
                Transform::from_xyz(x, 0.0, 0.0),
            ));
        }
        app.update();
        assert_eq!(shown(&mut app), [48]);
        assert!(app.world().resource::<Stills>().blocks.is_empty());
        app.world_mut().entity_mut(post).despawn();
        app.update();
        assert!(shown(&mut app).is_empty());
    }
}
