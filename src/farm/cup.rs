//! The league's golden cup: over Summit's door until Blaze win it, and then by their own.

use bevy::{gltf::GltfMaterialName, prelude::*};

use super::{Farm, yard::YardProp};

/// Where it stands before the Blaze clubhouse, to the left of the door.
const PLACE: Vec3 = Vec3::new(-0.66, 0.0, 1.86);

/// Summit's own, as part of their house.
#[derive(Component)]
pub(crate) struct Theirs;

#[derive(Component)]
pub(crate) struct Ours;

pub(crate) fn show(
    mut commands: Commands,
    assets: Res<AssetServer>,
    farm: Res<Farm>,
    arrived: Query<(Entity, &GltfMaterialName), Added<GltfMaterialName>>,
    mut theirs: Query<&mut Visibility, With<Theirs>>,
    houses: Query<(Entity, &YardProp)>,
    ours: Query<(Entity, &ChildOf), With<Ours>>,
) {
    for (part, paint) in &arrived {
        // Nothing else in the valley is painted with it.
        if paint.0 == "Champion gold" {
            commands.entity(part).insert(Theirs);
        }
    }
    let won = farm.league.is_champion();
    let wish = if won {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut seen in &mut theirs {
        seen.set_if_neq(wish);
    }
    for (cup, _) in &ours {
        if !won {
            commands.entity(cup).despawn();
        }
    }
    if !won {
        return;
    }
    for (house, prop) in &houses {
        if prop.is("club-blaze") && !ours.iter().any(|(_, of)| of.parent() == house) {
            let at = Transform::from_translation(PLACE);
            let path = "farm/town/club-cup.glb#Scene0".to_owned();
            let cup = crate::visual::scene(&mut commands, &assets, path, at, Some(house));
            commands.entity(cup).insert((Ours, crate::weld::Weld));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_summits_own_cup_has_the_paint_that_hides_it() {
        let painted = |model: &str| {
            let path = format!("assets/farm/town/{model}.glb");
            let bytes = std::fs::read(path).unwrap();
            let paint = b"\"Champion gold\"";
            bytes.windows(paint.len()).any(|found| found == paint)
        };
        assert!(painted("club-summit"));
        assert!(!painted("club-cup") && !painted("club-blaze"));
    }
}
