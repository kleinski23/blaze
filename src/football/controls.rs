//! What is pressed, as the game wants it. Both hands work either way round: the arrows with S
//! and D, or WASD with J and K. Whichever was touched last is the one the page explains.
//!
//! S and D mean something to both. Nobody shoots before they run, so pressed first of all they
//! are taken for WASD.

use bevy::prelude::*;

use super::play::Input;

/// Which keys are being used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Hands {
    /// Arrows to run, S to pass and D to shoot.
    #[default]
    Arrows,
    /// WASD to run, J to pass and K to shoot.
    Letters,
}

#[derive(Resource, Default)]
pub(crate) struct Controls {
    pub(crate) hands: Hands,
    /// Whether anything has been pressed to tell the hands by.
    told: bool,
    held: Input,
    /// A key pressed and let go between two steps still counts for one.
    tapped: (bool, bool),
}

impl Controls {
    /// What to play the next step with.
    pub(crate) fn input(&self) -> Input {
        Input {
            pass: self.held.pass || self.tapped.0,
            shoot: self.held.shoot || self.tapped.1,
            ..self.held
        }
    }

    /// The step has been played.
    pub(crate) fn taken(&mut self) {
        self.tapped = (false, false);
    }

    fn read(&mut self, keys: &ButtonInput<KeyCode>) {
        use KeyCode::{
            ArrowDown, ArrowLeft, ArrowRight, ArrowUp, KeyA, KeyD, KeyJ, KeyK, KeyS, KeyW,
            ShiftLeft, ShiftRight, Space,
        };
        if keys.any_just_pressed([ArrowUp, ArrowDown, ArrowLeft, ArrowRight]) {
            (self.hands, self.told) = (Hands::Arrows, true);
        } else if keys.any_just_pressed([KeyW, KeyA, KeyJ, KeyK])
            || !self.told && keys.any_just_pressed([KeyS, KeyD])
        {
            (self.hands, self.told) = (Hands::Letters, true);
        }
        let ([up, down, left, right], pass, shoot) = match self.hands {
            Hands::Arrows => ([ArrowUp, ArrowDown, ArrowLeft, ArrowRight], KeyS, KeyD),
            Hands::Letters => ([KeyW, KeyS, KeyA, KeyD], KeyJ, KeyK),
        };
        let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
        self.held = Input {
            way: Vec2::new(axis(right, left), axis(down, up)).normalize_or_zero(),
            sprint: keys.any_pressed([ShiftLeft, ShiftRight, Space]),
            pass: keys.pressed(pass),
            shoot: keys.pressed(shoot),
        };
        self.tapped.0 |= keys.just_pressed(pass);
        self.tapped.1 |= keys.just_pressed(shoot);
    }
}

pub(crate) fn read(keys: Res<ButtonInput<KeyCode>>, mut controls: ResMut<Controls>) {
    controls.read(&keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(keys: &[KeyCode]) -> Controls {
        let mut controls = Controls::default();
        let mut input = ButtonInput::default();
        for &key in keys {
            input.press(key);
        }
        controls.read(&input);
        controls
    }

    #[test]
    fn either_pair_of_hands_runs_passes_and_shoots() {
        let arrows = press(&[KeyCode::ArrowRight, KeyCode::KeyD]);
        assert_eq!(arrows.hands, Hands::Arrows);
        assert_eq!(arrows.input().way, Vec2::X);
        assert!(arrows.input().shoot && !arrows.input().pass);

        let letters = press(&[KeyCode::KeyW, KeyCode::KeyJ, KeyCode::ShiftLeft]);
        assert_eq!(letters.hands, Hands::Letters);
        assert_eq!(
            letters.input().way,
            Vec2::NEG_Y,
            "up is away from the camera"
        );
        assert!(letters.input().pass && letters.input().sprint);
    }

    #[test]
    fn d_runs_or_shoots_by_the_hand_that_plays() {
        let mut d = ButtonInput::default();
        d.press(KeyCode::KeyD);
        // Whether it follows another letter or comes first of all.
        for mut letters in [press(&[KeyCode::KeyW]), Controls::default()] {
            letters.read(&d);
            assert_eq!(letters.hands, Hands::Letters);
            assert_eq!(letters.input().way, Vec2::X);
            assert!(!letters.input().shoot);
        }
        let mut arrows = press(&[KeyCode::ArrowRight]);
        arrows.read(&d);
        assert_eq!(arrows.hands, Hands::Arrows);
        assert!(arrows.input().shoot);
    }

    #[test]
    fn a_quick_tap_lasts_until_a_step_has_seen_it() {
        let mut controls = press(&[KeyCode::ArrowUp, KeyCode::KeyS]);
        controls.read(&ButtonInput::default());
        assert!(controls.input().pass);
        controls.taken();
        assert!(!controls.input().pass);
    }
}
