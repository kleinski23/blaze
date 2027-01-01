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

use super::{hud, play::Input, settings::Options};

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
    pub(crate) options: Options,
    pub(crate) coop: bool,
    pub(crate) pause: bool,
    pub(crate) gamepad: bool,
    pub(crate) dirty_options: bool,
    other: Input,
    other_taps: Input,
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
            run: self.held.run || self.tapped.run,
            ..self.held
        }
    }

    /// The step has been played.
    pub(crate) fn taken(&mut self) {
        self.tapped = Input::default();
        self.other_taps = Input::default();
        self.pause = false;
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
        let previous_taps = self.tapped;
        use KeyCode::{
            ArrowDown, ArrowLeft, ArrowRight, ArrowUp, KeyA, KeyD, KeyF, KeyI, KeyJ, KeyK, KeyL,
            KeyS, KeyT, KeyU, KeyW, Space,
        };
        if self.coop {
            self.hands = Hands::Letters;
            self.told = true;
        }
        if !self.coop && keys.any_just_pressed([ArrowUp, ArrowDown, ArrowLeft, ArrowRight]) {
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
            run: keys.pressed(if self.hands == Hands::Letters {
                KeyCode::KeyQ
            } else {
                KeyCode::KeyR
            }),
        };
        self.tapped.pass |= keys.just_pressed(pass);
        self.tapped.through |= keys.just_pressed(through);
        self.tapped.shoot |= keys.just_pressed(shoot);
        self.tapped.lob |= keys.just_pressed(lob);
        self.tapped.trick |= keys.just_pressed(trick);
        self.tapped.dash |= keys.just_pressed(Space);
        self.tapped.taunt |= keys.just_pressed(KeyT);
        self.tapped.run |= keys.just_pressed(if self.hands == Hands::Letters {
            KeyCode::KeyQ
        } else {
            KeyCode::KeyR
        });
        if self.options.custom {
            let held = |action| self.options.held(keys, action);
            self.held = mapped(held);
            self.tapped = previous_taps;
            merge(
                &mut self.tapped,
                mapped(|action| self.options.tapped(keys, action)),
            );
        }
        if self.coop {
            let axis = |positive, negative| {
                f32::from(keys.pressed(positive)) - f32::from(keys.pressed(negative))
            };
            self.other = Input {
                way: Vec2::new(axis(ArrowRight, ArrowLeft), axis(ArrowDown, ArrowUp))
                    .normalize_or_zero(),
                pass: keys.pressed(KeyCode::Numpad0),
                shoot: keys.pressed(KeyCode::Numpad1),
                through: keys.pressed(KeyCode::Numpad2),
                lob: keys.pressed(KeyCode::Numpad3),
                trick: keys.pressed(KeyCode::Numpad4),
                dash: keys.pressed(KeyCode::Numpad5),
                run: keys.pressed(KeyCode::Numpad6),
                taunt: keys.pressed(KeyCode::Numpad7),
            };
            let tap = |key| keys.just_pressed(key);
            merge(
                &mut self.other_taps,
                Input {
                    pass: tap(KeyCode::Numpad0),
                    shoot: tap(KeyCode::Numpad1),
                    through: tap(KeyCode::Numpad2),
                    lob: tap(KeyCode::Numpad3),
                    trick: tap(KeyCode::Numpad4),
                    dash: tap(KeyCode::Numpad5),
                    run: tap(KeyCode::Numpad6),
                    taunt: tap(KeyCode::Numpad7),
                    ..Input::default()
                },
            );
        }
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
            "run" => input.run = true,
            _ => {}
        }
    }
}

fn mapped(mut pressed: impl FnMut(usize) -> bool) -> Input {
    Input {
        way: Vec2::new(
            f32::from(pressed(3)) - f32::from(pressed(2)),
            f32::from(pressed(1)) - f32::from(pressed(0)),
        )
        .normalize_or_zero(),
        pass: pressed(4),
        through: pressed(5),
        shoot: pressed(6),
        lob: pressed(7),
        trick: pressed(8),
        dash: pressed(9),
        taunt: pressed(10),
        run: pressed(11),
    }
}
fn merge(into: &mut Input, other: Input) {
    if other.way != Vec2::ZERO {
        into.way = other.way;
    }
    into.pass |= other.pass;
    into.through |= other.through;
    into.shoot |= other.shoot;
    into.lob |= other.lob;
    into.trick |= other.trick;
    into.dash |= other.dash;
    into.taunt |= other.taunt;
    into.run |= other.run;
}
fn pad_input(pad: &Gamepad, taps: bool) -> Input {
    let pressed = |button| {
        if taps {
            pad.just_pressed(button)
        } else {
            pad.pressed(button)
        }
    };
    let stick = pad.left_stick();
    let stick = Vec2::new(stick.x, -stick.y);
    let way = if stick.length() < 0.18 {
        Vec2::new(
            f32::from(pressed(GamepadButton::DPadRight))
                - f32::from(pressed(GamepadButton::DPadLeft)),
            f32::from(pressed(GamepadButton::DPadDown)) - f32::from(pressed(GamepadButton::DPadUp)),
        )
        .normalize_or_zero()
    } else {
        stick.clamp_length_max(1.0)
    };
    Input {
        way: if taps { Vec2::ZERO } else { way },
        pass: pressed(GamepadButton::South),
        shoot: pressed(GamepadButton::East),
        through: pressed(GamepadButton::West),
        lob: pressed(GamepadButton::North),
        trick: pressed(GamepadButton::LeftTrigger),
        dash: pressed(GamepadButton::RightTrigger),
        taunt: pressed(GamepadButton::RightThumb),
        run: pressed(GamepadButton::LeftThumb),
    }
}
impl Controls {
    pub(crate) fn load() -> Self {
        Self {
            options: Options::load(),
            ..Self::default()
        }
    }
    pub(crate) fn second(&self) -> Input {
        let mut input = self.other;
        merge(&mut input, self.other_taps);
        input
    }
}
pub(crate) fn read(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut controls: ResMut<Controls>,
) {
    controls.read(&keys);
    if keys.get_just_pressed().next().is_some() {
        controls.gamepad = false;
    }
    controls.feel(&hud::touched());
    let mut pads: Vec<_> = pads.iter().collect();
    if pads.is_empty() {
        controls.gamepad = false;
    }
    pads.sort_by_key(|(entity, _)| entity.to_bits());
    for (slot, (_, pad)) in pads
        .into_iter()
        .take(if controls.coop { 2 } else { 1 })
        .enumerate()
    {
        if pad_input(pad, false) != Input::default() {
            controls.gamepad = true;
        }
        if slot == 0 {
            merge(&mut controls.held, pad_input(pad, false));
            merge(&mut controls.tapped, pad_input(pad, true));
        } else {
            merge(&mut controls.other, pad_input(pad, false));
            merge(&mut controls.other_taps, pad_input(pad, true));
        }
        controls.pause |= pad.just_pressed(GamepadButton::Start);
    }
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
    fn a_controller_shoots_and_small_stick_drift_is_ignored() {
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::East);
        pad.analog_mut().set(GamepadAxis::LeftStickX, 0.1);
        assert!(pad_input(&pad, false).shoot);
        assert_eq!(pad_input(&pad, false).way, Vec2::ZERO);
        pad.analog_mut().set(GamepadAxis::LeftStickX, 0.8);
        assert!(pad_input(&pad, false).way.x > 0.7);
    }
    #[test]
    fn custom_keys_replace_default_actions_without_leaking_taps() {
        let mut controls = Controls::default();
        controls.options.bind(6, "KeyH");
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyK);
        controls.read(&keys);
        assert!(!controls.input().shoot);
        keys.release(KeyCode::KeyK);
        keys.press(KeyCode::KeyH);
        controls.read(&keys);
        assert!(controls.input().shoot);
    }
    #[test]
    fn player_two_arrows_do_not_change_player_ones_layout() {
        let mut controls = Controls {
            coop: true,
            ..Controls::default()
        };
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::Numpad1);
        controls.read(&keys);
        assert_eq!(controls.hands, Hands::Letters);
        assert_eq!(controls.input().way, Vec2::X);
        assert_eq!(controls.second().way, Vec2::NEG_Y);
        assert!(controls.second().shoot);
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
