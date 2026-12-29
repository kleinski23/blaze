//! What people on the farm are painted with: the standard material, with the side away from the
//! sun lifted so that a face still reads there.

use std::collections::HashMap;

use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use super::{Player, join::Joined, villagers::Villager};

pub(crate) type Filled = ExtendedMaterial<StandardMaterial, Fill>;

#[derive(Asset, TypePath, AsBindGroup, Clone, Default)]
pub(crate) struct Fill {}

impl MaterialExtension for Fill {
    fn fragment_shader() -> ShaderRef {
        "shaders/folk.wesl".into()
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

/// Paints the farmer and the villagers as they are joined. `football::repaint` does the players.
// A Bevy system spells out its filters.
#[allow(clippy::type_complexity)]
pub(crate) fn fill(
    mut commands: Commands,
    fresh: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        (Added<MeshMaterial3d<StandardMaterial>>, With<Joined>),
    >,
    parents: Query<&ChildOf>,
    people: Query<(), Or<(With<Player>, With<Villager>)>>,
    plain: Res<Assets<StandardMaterial>>,
    mut filled: ResMut<Assets<Filled>>,
    // Weak, so that what a bought coat was painted with goes when the coat does.
    mut twins: Local<HashMap<AssetId<StandardMaterial>, AssetId<Filled>>>,
) {
    for (piece, material) in &fresh {
        if !parents
            .iter_ancestors(piece)
            .any(|above| people.contains(above))
        {
            continue;
        }
        let Some(base) = plain.get(&material.0) else {
            continue;
        };
        let known = twins
            .get(&material.id())
            .and_then(|&id| filled.get_strong_handle(id));
        let twin = known.unwrap_or_else(|| {
            filled.add(Filled {
                base: base.clone(),
                extension: Fill {},
            })
        });
        twins.insert(material.id(), twin.id());
        commands
            .entity(piece)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(twin));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_on_the_farm_share_a_filled_paint_and_players_are_left_alone() {
        let mut app = App::new();
        app.init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Filled>>()
            .add_systems(Update, fill);
        let plain = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let bodies = [
            app.world_mut().spawn(Player::default()).id(),
            app.world_mut().spawn(Villager::new(0)).id(),
            app.world_mut().spawn_empty().id(),
        ];
        let pieces = bodies.map(|body| {
            app.world_mut()
                .spawn((Joined, MeshMaterial3d(plain.clone()), ChildOf(body)))
                .id()
        });
        app.update();
        let paint = |piece| app.world().get::<MeshMaterial3d<Filled>>(piece);
        assert!(paint(pieces[0]).is_some());
        assert_eq!(
            paint(pieces[0]).map(|paint| paint.id()),
            paint(pieces[1]).map(|paint| paint.id())
        );
        assert!(paint(pieces[2]).is_none());
    }
}
