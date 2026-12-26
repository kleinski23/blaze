//! Keeps the farm as it stands while something else is played. It is put out of sight, not taken
//! down, so coming back is at once and nothing has moved.

use bevy::prelude::*;

use crate::{startup, world::YardCamera};

/// What of the farm is out of sight, to be shown again. It is there from the first time the farm
/// is left.
#[derive(Resource, Default)]
pub(crate) struct Aside {
    hidden: Vec<(Entity, Visibility)>,
    cameras: Vec<Entity>,
}

/// Whether the farm has yet to be set out.
pub(crate) fn first_visit(aside: Option<Res<Aside>>) -> bool {
    aside.is_none()
}

pub(crate) fn put(
    mut commands: Commands,
    mut roots: Query<(Entity, &mut Visibility), Without<ChildOf>>,
    mut cameras: Query<(Entity, &mut Camera), With<YardCamera>>,
) {
    let mut aside = Aside::default();
    for (entity, mut shown) in &mut roots {
        if *shown != Visibility::Hidden {
            aside.hidden.push((entity, *shown));
            *shown = Visibility::Hidden;
        }
    }
    for (entity, mut camera) in &mut cameras {
        camera.is_active = false;
        // Whatever follows the view must find only the one in use.
        commands.entity(entity).remove::<YardCamera>();
        aside.cameras.push(entity);
    }
    commands.insert_resource(aside);
    startup::show("farm-ui", false);
}

pub(crate) fn take_up(
    mut commands: Commands,
    mut aside: ResMut<Aside>,
    mut shown: Query<&mut Visibility>,
    mut cameras: Query<&mut Camera>,
) {
    for (entity, before) in aside.hidden.drain(..) {
        if let Ok(mut now) = shown.get_mut(entity) {
            *now = before;
        }
    }
    for entity in aside.cameras.drain(..) {
        if let Ok(mut camera) = cameras.get_mut(entity) {
            camera.is_active = true;
            commands.entity(entity).insert(YardCamera);
        }
    }
    startup::show("farm-ui", true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::startup::Session;

    #[derive(Resource, Default)]
    struct SetOut(u32);

    #[test]
    fn a_match_leaves_the_farm_as_it_was_and_never_sets_it_out_twice() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
            .init_state::<Session>()
            .init_resource::<SetOut>()
            .add_systems(
                OnEnter(Session::Yard),
                (
                    (|mut set_out: ResMut<SetOut>| set_out.0 += 1).run_if(first_visit),
                    take_up.run_if(resource_exists::<Aside>),
                ),
            )
            .add_systems(OnExit(Session::Yard), put);
        let world = app.world_mut();
        let house = world.spawn(Visibility::Inherited).id();
        let door = world.spawn((Visibility::Inherited, ChildOf(house))).id();
        let spare = world.spawn(Visibility::Hidden).id();
        let camera = world.spawn((Camera::default(), YardCamera)).id();
        let go = |app: &mut App, to: Session| {
            app.world_mut().resource_mut::<NextState<Session>>().set(to);
            app.update();
        };
        let look = |app: &App, entity| *app.world().get::<Visibility>(entity).unwrap();

        go(&mut app, Session::Yard);
        for _ in 0..2 {
            go(&mut app, Session::Pitch);
            assert_eq!(look(&app, house), Visibility::Hidden);
            assert_eq!(look(&app, door), Visibility::Inherited);
            assert!(!app.world().get::<Camera>(camera).unwrap().is_active);
            assert!(app.world().get::<YardCamera>(camera).is_none());

            go(&mut app, Session::Yard);
            assert_eq!(look(&app, house), Visibility::Inherited);
            assert_eq!(look(&app, spare), Visibility::Hidden);
            assert!(app.world().get::<Camera>(camera).unwrap().is_active);
            assert!(app.world().get::<YardCamera>(camera).is_some());
        }
        assert_eq!(app.world().resource::<SetOut>().0, 1);
    }
}
