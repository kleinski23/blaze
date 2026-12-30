//! Gives the scenery its painted grain by trading each standard material for a textured twin.

use std::collections::{HashMap, HashSet};

use bevy::{
    camera::primitives::Aabb,
    mesh::{MeshVertexBufferLayoutRef, skinning::SkinnedMesh},
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::{character::Player, farm::Unpainted};

pub(crate) type Painted = ExtendedMaterial<StandardMaterial, Grain>;

/// Bindless where the GPU allows, so the many painted twins share one bind group. Bound one by one,
/// each was a batch of its own, written again for every view and shadow face.
#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
#[data(50, GrainData, binding_array(101))]
#[bindless(index_table(range(50..53), binding(100)))]
pub(crate) struct Grain {
    /// x: how wet the surface is. yzw: where the farmer stands.
    pub(crate) wet: Vec4,
    /// xyz: how fast the farmer is moving. w: the clock time `wet` was written. The shader
    /// carries the farmer along from there, so a walk does not rewrite every material.
    pub(crate) drift: Vec4,
    /// x: snow cover. y: cloud shadow strength. z: broadleaf foliage lighting. w: terrain.
    pub(crate) snow: Vec4,
    /// The normal and roughness maps of `surface.rs`. Low graphics leaves them alone.
    #[texture(51, dimension = "2d_array")]
    #[sampler(52)]
    pub(crate) relief: Handle<Image>,
}

/// A paint for something that glows by itself, such as lamp glass: it takes no grain, rain or snow,
/// and is only seen through like the rest of the scenery.
pub(crate) fn glowing(color: Color) -> Painted {
    Painted {
        base: StandardMaterial {
            base_color: color,
            unlit: true,
            ..default()
        },
        extension: Grain::elsewhere(),
    }
}

pub(crate) fn terrain() -> Painted {
    let mut extension = Grain::elsewhere();
    extension.snow.w = 1.0;
    Painted {
        base: StandardMaterial {
            perceptual_roughness: 0.95,
            ..default()
        },
        extension,
    }
}

impl Grain {
    /// A paint that knows nothing of the farmer, so it hides nobody.
    fn elsewhere() -> Self {
        Self {
            wet: Vec4::new(0.0, NOWHERE.x, NOWHERE.y, NOWHERE.z),
            drift: Vec4::ZERO,
            snow: Vec4::ZERO,
            relief: crate::surface::MAPS,
        }
    }

    fn tell(&mut self, at: Vec3, way: Vec3, when: f32) {
        self.wet.y = at.x;
        self.wet.z = at.y;
        self.wet.w = at.z;
        self.drift = way.extend(when);
    }
}

#[derive(Clone, Copy, Default, ShaderType)]
pub(crate) struct GrainData {
    wet: Vec4,
    drift: Vec4,
    snow: Vec4,
}

impl From<&Grain> for GrainData {
    fn from(grain: &Grain) -> Self {
        Self {
            wet: grain.wet,
            drift: grain.drift,
            snow: grain.snow,
        }
    }
}

impl MaterialExtension for Grain {
    // Only what moves by itself is noted in the prepass: see `optics.rs`.
    fn enable_prepass() -> bool {
        false
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/grain.wesl".into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        crate::quality::lighten(descriptor);
        Ok(())
    }
}

// A Bevy system spells out its query filters in its signature.
#[allow(clippy::type_complexity)]
pub(crate) fn paint(
    mut commands: Commands,
    fresh: Query<
        (
            Entity,
            &MeshMaterial3d<StandardMaterial>,
            Option<&crate::canopy::Tips>,
        ),
        (
            Added<MeshMaterial3d<StandardMaterial>>,
            Without<SkinnedMesh>,
        ),
    >,
    parents: Query<&ChildOf>,
    // Things that move would slide under a grain fixed in the world.
    moving: Query<(), Or<(With<Player>, With<Unpainted>)>>,
    plain: Res<Assets<StandardMaterial>>,
    mut painted: ResMut<Assets<Painted>>,
    mut twins: Local<HashMap<AssetId<StandardMaterial>, Handle<Painted>>>,
    // Model files repeat the same paints. Without bindless, as on the web, every change of
    // material rebinds its textures, so materials that read the same share one twin.
    mut alike: Local<HashMap<String, Handle<Painted>>>,
) {
    for (entity, material, foliage) in &fresh {
        if std::iter::once(entity)
            .chain(parents.iter_ancestors(entity))
            .any(|node| moving.contains(node))
        {
            continue;
        }
        let Some(base) = plain.get(&material.0) else {
            continue;
        };
        if base.unlit || !matches!(base.alpha_mode, AlphaMode::Opaque | AlphaMode::Mask(_)) {
            continue;
        }
        let twin = twins.entry(material.0.id()).or_insert_with(|| {
            // `Debug` spells out every field, so nothing that shows can be left out.
            alike
                .entry(format!("{base:?}:foliage={}", foliage.is_some()))
                .or_insert_with(|| {
                    painted.add(Painted {
                        base: base.clone(),
                        extension: {
                            let mut grain = Grain::elsewhere();
                            grain.snow.z = f32::from(foliage.is_some());
                            grain
                        },
                    })
                })
                .clone()
        });
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(twin.clone()));
    }
}

/// Far enough off that nothing is ever between it and the camera.
const NOWHERE: Vec3 = Vec3::splat(1.0e6);
/// How far the shader may carry the farmer along, in seconds; the clock it reads wraps hourly.
const CARRY: f32 = 0.4;
/// How far the farmer may stray from the carried position before the scenery is told.
const SLACK: f32 = 0.05;

/// Where the scenery was last told the farmer was, and the way they were heading.
#[derive(Default)]
pub(crate) struct Told {
    at: Vec3,
    way: Vec3,
    when: f32,
    last: Vec3,
    /// Where the paints near the line of sight were last looked up, and for which view.
    scanned: Vec3,
    toward: Vec3,
    paints: usize,
    looked: f32,
    polled: f32,
    off: bool,
    /// The paints that were told, because something wearing them could hide the farmer.
    near: HashSet<AssetId<Painted>>,
}

/// How far the farmer may go before the paints near them are looked up again.
const RESCAN: f32 = 0.2;
/// How far from the farmer's line of sight a prop can be and still hide them: the
/// see-through reach, their height, and a margin for the next walk before the next look.
const HIDES: f32 = 1.15 + 0.7 + 0.5;

/// The browser settings switch.
#[cfg(target_arch = "wasm32")]
fn enabled() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-see-through"))
        .is_none_or(|choice| choice != "off")
}

/// Whether something within `size` of `center` could be seen through for a farmer at `feet`:
/// it lies near the ray from their middle toward the camera.
fn may_hide(center: Vec3, size: f32, feet: Vec3, toward: Vec3) -> bool {
    let offset = center - (feet + Vec3::Y * 0.97);
    (offset - toward * offset.dot(toward)).length() < size + HIDES
}

/// Tells the scenery where the farmer is, so what stands in front of them can be seen through.
/// Every change re-uploads a material, so only the paints that something near the farmer's line
/// of sight wears are told, and only a turn, a stop or a start is sent; the shader follows a
/// steady walk by itself.
pub(crate) fn see_through(
    #[cfg(not(target_arch = "wasm32"))] settings: Option<Res<crate::desktop_settings::Settings>>,
    farm: Res<crate::farm::Farm>,
    time: Res<Time>,
    player: Query<&GlobalTransform, With<Player>>,
    camera: Query<&GlobalTransform, With<crate::world::YardCamera>>,
    props: Query<
        (
            &GlobalTransform,
            Option<&Aabb>,
            &MeshMaterial3d<Painted>,
            Option<&ChildOf>,
        ),
        Without<Player>,
    >,
    lamps: Query<(), With<crate::world::StreetLamp>>,
    swapped: Query<(), Changed<MeshMaterial3d<Painted>>>,
    mut painted: ResMut<Assets<Painted>>,
    mut told: Local<Told>,
) {
    let at = match player.single() {
        // Cooking, it is the fire in front of them that wants to be seen.
        Ok(player) if !farm.is_diving() => farm.cook_spot().map_or(player.translation(), |spot| {
            let fire = crate::world::campfire_at();
            player
                .translation()
                .lerp(Vec3::new(spot.x, 0.0, fire.y), 0.7)
        }),
        _ => NOWHERE,
    };
    let toward = camera
        .single()
        .map_or(Vec3::Z, |view| view.back().as_vec3());
    let now = time.elapsed_secs_wrapped();
    if (now - told.polled).rem_euclid(3600.0) > 0.5 {
        told.polled = now;
        #[cfg(target_arch = "wasm32")]
        let off = !enabled();
        #[cfg(not(target_arch = "wasm32"))]
        let off = settings.is_some_and(|prefs| !prefs.transparent);
        if off != told.off {
            told.off = off;
            if off {
                // Nothing hides the farmer: every paint is told they are elsewhere.
                let ids: Vec<_> = painted.iter().map(|(id, _)| id).collect();
                for id in ids {
                    if let Some(mut paint) = painted.get_mut(id) {
                        paint.extension.tell(NOWHERE, Vec3::ZERO, 0.0);
                    }
                }
                told.near.clear();
            } else {
                told.scanned = NOWHERE;
            }
        }
    }
    if told.off {
        return;
    }
    let carried = (now - told.when).rem_euclid(3600.0).min(CARRY);
    let moved = at.distance(told.at + told.way * carried) > SLACK;
    let rescan = at.distance(told.scanned) > RESCAN
        || toward.distance(told.toward) > 0.01
        || painted.len() != told.paints
        || !swapped.is_empty()
        // Buildings move and props come and go without a word, so look again now and then.
        || (now - told.looked).rem_euclid(3600.0) > 1.0;
    if moved {
        let step = time.delta_secs();
        let way = if step > 1e-4 && at.distance(told.last) < 2.0 {
            ((at - told.last) / step).clamp_length_max(8.0)
        } else {
            Vec3::ZERO
        };
        (told.at, told.way, told.when) = (at, way, now);
    }
    told.last = at;
    if !moved && !rescan {
        return;
    }
    let (mut left, mut fresh) = (Vec::new(), HashSet::new());
    if rescan {
        let mut near = HashSet::new();
        if at != NOWHERE {
            // The ray from the farmer's middle toward the camera.
            for (place, bounds, paint, stands) in &props {
                // A lamp post is too slender to hide anyone, and half faded it looks broken.
                if !crate::quality::low() && stands.is_some_and(|of| lamps.contains(of.parent())) {
                    continue;
                }
                let (center, size) = bounds.map_or((Vec3::ZERO, f32::MAX), |bounds| {
                    (
                        Vec3::from(bounds.center),
                        Vec3::from(bounds.half_extents).length() * place.scale().max_element(),
                    )
                });
                if may_hide(place.transform_point(center), size, at, toward) {
                    near.insert(paint.0.id());
                }
            }
        }
        left.extend(told.near.difference(&near).copied());
        fresh = near.difference(&told.near).copied().collect();
        told.near = near;
        told.scanned = at;
        told.toward = toward;
        told.paints = painted.len();
        told.looked = now;
    }
    for id in left {
        if let Some(mut paint) = painted.get_mut(id) {
            paint.extension.tell(NOWHERE, Vec3::ZERO, 0.0);
        }
    }
    let (at, way, when) = (told.at, told.way, told.when);
    let targets: Vec<_> = if moved {
        told.near.iter().copied().collect()
    } else {
        fresh.into_iter().collect()
    };
    for id in targets {
        if let Some(mut paint) = painted.get_mut(id) {
            paint.extension.tell(at, way, when);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shader's own test for a point being cut away around the farmer.
    fn cut(point: Vec3, feet: Vec3, toward: Vec3, up: Vec3) -> bool {
        let offset = point - feet;
        let height = (offset.dot(up) / up.y.max(0.01)).clamp(0.28, 1.65);
        let rel = offset - Vec3::Y * height;
        let front = rel.dot(toward);
        (rel - toward * front).length() < 1.15 && front > 0.12
    }

    #[test]
    fn whatever_the_shader_cuts_away_is_near_enough_to_be_told() {
        let toward = Vec3::new(3.8, 5.4, 6.8).normalize();
        let up = Vec3::Y.reject_from(toward).normalize();
        let feet = Vec3::new(-3.0, 0.4, 2.0);
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.0
        };
        for _ in 0..200_000 {
            let point = feet + Vec3::new(next() - 0.5, next() * 0.6, next() - 0.5) * 30.0;
            if cut(point, feet, toward, up) {
                assert!(may_hide(point, 0.0, feet, toward), "{point}");
            }
        }
    }
}
