//! What is pressed, as the game wants it. Both hands work either way round: the arrows with A, S,
//! D, W and F, or WASD with J, K, L,
//! U and I. Space dashes and T taunts for both. Whichever was touched last is the one the page
//! explains.
//!
//! A, S, D and W mean something to both. Nobody shoots before they run, so pressed first of all they
//! are taken for WASD.
//!
//! On a touch screen a stick and buttons stand in for the keys: `assets/farm/ui/football-touch.js`.

use bevy::prelude::*;

use super::{hud, play::Input};

/// Which keys are being used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Hands {
    /// Arrows to run, S to pass, W to pass ahead, D to shoot, A to lob and F for tricks.
    #[default]
    Arrows,
    /// WASD to run, J to pass, U to pass ahead, K to shoot, L to lob and I for tricks.
    Letters,
}

#[derive(Resource, Default)]
pub(crate) struct Controls {
    pub(crate) hands: Hands,
    /// Whether anything has been pressed to tell the hands by.
    told: bool,
    held: Input,
    /// A key pressed and let go between two steps still counts for one.
    tapped: Input,
}

impl Controls {
    /// What to play the next step with.
    pub(crate) fn input(&self) -> Input {
        Input {
            pass: self.held.pass || self.tapped.pass,
            through: self.held.through || self.tapped.through,
            shoot: self.held.shoot || self.tapped.shoot,
            lob: self.held.lob || self.tapped.lob,
            trick: self.held.trick || self.tapped.trick,
            dash: self.held.dash || self.tapped.dash,
            taunt: self.held.taunt || self.tapped.taunt,
            ..self.held
        }
    }

    /// The step has been played.
    pub(crate) fn taken(&mut self) {
        self.tapped = Input::default();
    }

    /// Adds what the thumbs do to what the keys do.
    fn feel(&mut self, touch: &Touch) {
        let way = touch.stick.clamp_length_max(1.0);
        if way != Vec2::ZERO {
            self.held.way = way;
        }
        press(&mut self.held, &touch.held);
        press(&mut self.tapped, &touch.tapped);
    }

    fn read(&mut self, keys: &ButtonInput<KeyCode>) {
        use KeyCode::{
            ArrowDown, ArrowLeft, ArrowRight, ArrowUp, KeyA, KeyD, KeyF, KeyI, KeyJ, KeyK, KeyL,
            KeyS, KeyT, KeyU, KeyW, Space,
        };
        if keys.any_just_pressed([ArrowUp, ArrowDown, ArrowLeft, ArrowRight]) {
            (self.hands, self.told) = (Hands::Arrows, true);
        } else if keys.any_just_pressed([KeyJ, KeyK, KeyL, KeyU, KeyI])
            || !self.told && keys.any_just_pressed([KeyW, KeyA, KeyS, KeyD])
        {
            (self.hands, self.told) = (Hands::Letters, true);
        }
        let ([up, down, left, right], [pass, through, shoot, lob, trick]) = match self.hands {
            Hands::Arrows => (
                [ArrowUp, ArrowDown, ArrowLeft, ArrowRight],
                [KeyS, KeyW, KeyD, KeyA, KeyF],
            ),
            Hands::Letters => ([KeyW, KeyS, KeyA, KeyD], [KeyJ, KeyU, KeyK, KeyL, KeyI]),
        };
        let axis = |more, less| f32::from(keys.pressed(more)) - f32::from(keys.pressed(less));
        self.held = Input {
            way: Vec2::new(axis(right, left), axis(down, up)).normalize_or_zero(),
            pass: keys.pressed(pass),
            through: keys.pressed(through),
            shoot: keys.pressed(shoot),
            lob: keys.pressed(lob),
            trick: keys.pressed(trick),
            dash: keys.pressed(Space),
            taunt: keys.pressed(KeyT),
        };
        self.tapped.pass |= keys.just_pressed(pass);
        self.tapped.through |= keys.just_pressed(through);
        self.tapped.shoot |= keys.just_pressed(shoot);
        self.tapped.lob |= keys.just_pressed(lob);
        self.tapped.trick |= keys.just_pressed(trick);
        self.tapped.dash |= keys.just_pressed(Space);
        self.tapped.taunt |= keys.just_pressed(KeyT);
    }
}

/// What the page says of the thumbs on it.
#[derive(Debug, Default)]
pub(super) struct Touch {
    /// How far the stick is pushed, down the screen for more of y.
    pub(super) stick: Vec2,
    /// The names of the buttons held.
    pub(super) held: String,
    /// Those pressed since this was last asked.
    pub(super) tapped: String,
}

/// The stick as the page writes it, or at rest.
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn stick(says: &str) -> Vec2 {
    let mut parts = says.split_whitespace().map(str::parse::<f32>);
    match (parts.next(), parts.next()) {
        (Some(Ok(x)), Some(Ok(y))) if x.is_finite() && y.is_finite() => Vec2::new(x, y),
        _ => Vec2::ZERO,
    }
}

fn press(input: &mut Input, names: &str) {
    for name in names.split_whitespace() {
        match name {
            "pass" => input.pass = true,
            "through" => input.through = true,
            "shoot" => input.shoot = true,
            "lob" => input.lob = true,
            "trick" => input.trick = true,
            "dash" => input.dash = true,
            "taunt" => input.taunt = true,
            _ => {}
        }
    }
}

pub(crate) fn read(keys: Res<ButtonInput<KeyCode>>, mut controls: ResMut<Controls>) {
    controls.read(&keys);
    controls.feel(&hud::touched());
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

        let letters = press(&[KeyCode::KeyW, KeyCode::KeyJ, KeyCode::KeyU]);
        assert_eq!(letters.hands, Hands::Letters);
        assert_eq!(
            letters.input().way,
            Vec2::NEG_Y,
            "up is away from the camera"
        );
        assert!(letters.input().pass && letters.input().through);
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
    fn a_lobs_with_the_arrows_and_runs_without() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyA);
        let mut arrows = press(&[KeyCode::ArrowRight]);
        arrows.read(&keys);
        assert_eq!(arrows.hands, Hands::Arrows);
        assert!(arrows.input().lob);
        let mut fresh = Controls::default();
        fresh.read(&keys);
        assert_eq!(fresh.input().way, Vec2::NEG_X);
        assert!(!fresh.input().lob);
    }

    #[test]
    fn space_dashes_and_t_taunts_for_either_hand() {
        for run in [KeyCode::ArrowRight, KeyCode::KeyW] {
            let input = press(&[run, KeyCode::Space, KeyCode::KeyT]).input();
            assert!(input.dash && input.taunt);
        }
    }

    #[test]
    fn w_passes_ahead_with_the_arrows_and_runs_without() {
        let arrows = press(&[KeyCode::ArrowRight, KeyCode::KeyW]);
        assert_eq!(arrows.hands, Hands::Arrows);
        assert!(arrows.input().through && arrows.input().way == Vec2::X);
        let letters = press(&[KeyCode::KeyW]);
        assert_eq!(letters.input().way, Vec2::NEG_Y);
        assert!(!letters.input().through);
    }

    #[test]
    fn thumbs_run_as_far_as_they_push_and_press_what_they_name() {
        let mut controls = press(&[]);
        controls.feel(&Touch {
            stick: stick("0.300 -0.400"),
            held: "shoot dash".into(),
            tapped: " pass".into(),
        });
        let input = controls.input();
        assert_eq!(input.way, Vec2::new(0.3, -0.4));
        assert!(input.shoot && input.dash && input.pass && !input.lob);
        // Let go of, only the tap is left, until a step has seen it.
        controls.read(&ButtonInput::default());
        controls.feel(&Touch::default());
        let input = controls.input();
        assert!(input.pass && !input.shoot && input.way == Vec2::ZERO);
        controls.taken();
        assert!(!controls.input().pass);
        for nonsense in ["", "1", "a b", "NaN 1"] {
            assert_eq!(stick(nonsense), Vec2::ZERO);
        }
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
