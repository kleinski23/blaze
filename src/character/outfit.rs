use std::collections::HashMap;

use bevy::{gltf::GltfExtras, prelude::*};
use serde::Deserialize;

/// Part name to shown, as resolved by `web/workspace/player-parts.js`.
type Outfit = HashMap<String, bool>;

/// Replaces the saved outfit, so tests never read the player's own file.
#[derive(Resource)]
pub(crate) struct Preset(Outfit);

#[derive(Deserialize)]
struct Part {
    worn: bool,
}

fn saved() -> Outfit {
    crate::farm::outfit_json()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Shows the picked parts of the imported rig; unlisted parts keep the model's default.
pub(crate) fn dress(
    mut commands: Commands,
    parts: Query<(Entity, &Name, &GltfExtras), Added<GltfExtras>>,
    mut outfit: Local<Option<Outfit>>,
    preset: Option<Res<Preset>>,
) {
    for (entity, name, extras) in &parts {
        let Ok(part) = serde_json::from_str::<Part>(&extras.value) else {
            continue;
        };
        let worn = *outfit
            .get_or_insert_with(|| {
                preset
                    .as_ref()
                    .map_or_else(saved, |preset| preset.0.clone())
            })
            .get(name.as_str())
            .unwrap_or(&part.worn);
        commands.entity(entity).insert(if worn {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_choice_overrides_the_model_default() {
        let mut app = App::new();
        let picked = Outfit::from([("Shorts".into(), true), ("Cargos".into(), false)]);
        app.insert_resource(Preset(picked))
            .add_systems(Update, dress);
        let mut spawn = |name: &'static str, worn: bool| {
            app.world_mut()
                .spawn((
                    Name::new(name),
                    GltfExtras {
                        value: format!("{{\"worn\":{worn}}}"),
                    },
                ))
                .id()
        };
        let cases = [
            (spawn("Shorts", false), Visibility::Inherited),
            (spawn("Cargos", true), Visibility::Hidden),
            (spawn("Body", true), Visibility::Inherited),
            (spawn("Head_Female", false), Visibility::Hidden),
        ];
        app.update();
        for (entity, expected) in cases {
            assert_eq!(app.world().get::<Visibility>(entity), Some(&expected));
        }
    }
}
