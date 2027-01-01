//! Football input and accessibility preferences, independent of farm saves.
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub(crate) const SAVE_FAILED: &str = "Controls could not be saved. Keep this game open.";
pub(crate) const ACTIONS: [&str; 12] = [
    "Up", "Down", "Left", "Right", "Pass", "Through", "Shoot", "Lob", "Trick", "Dash", "Taunt",
    "Call run",
];
const DEFAULT: [&str; 12] = [
    "KeyW", "KeyS", "KeyA", "KeyD", "KeyJ", "KeyU", "KeyK", "KeyL", "KeyI", "Space", "KeyT", "KeyQ",
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Options {
    pub(crate) custom: bool,
    pub(crate) keys: [String; 12],
    pub(crate) assist: bool,
    pub(crate) calm: bool,
    pub(crate) flashes: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            custom: false,
            keys: DEFAULT.map(str::to_owned),
            assist: true,
            calm: false,
            flashes: true,
        }
    }
}
impl Options {
    pub(crate) fn bind(&mut self, action: usize, name: &str) -> bool {
        if action >= self.keys.len() || key(name).is_none() {
            return false;
        }
        // Swap, rather than leaving two actions on the same key or losing a binding.
        if let Some(other) = self.keys.iter().position(|bound| bound == name) {
            self.keys.swap(action, other);
        } else {
            self.keys[action] = name.to_owned();
        }
        self.custom = true;
        true
    }
    pub(crate) fn valid(&self) -> bool {
        self.keys.iter().all(|name| key(name).is_some())
            && self
                .keys
                .iter()
                .enumerate()
                .all(|(i, name)| !self.keys[..i].contains(name))
    }
    pub(crate) fn label(&self, action: usize) -> String {
        label(&self.keys[action])
    }
    pub(crate) fn held(&self, keys: &ButtonInput<KeyCode>, action: usize) -> bool {
        key(&self.keys[action]).is_some_and(|code| keys.pressed(code))
    }
    pub(crate) fn tapped(&self, keys: &ButtonInput<KeyCode>, action: usize) -> bool {
        key(&self.keys[action]).is_some_and(|code| keys.just_pressed(code))
    }
    pub(crate) fn load() -> Self {
        super::hud::kept(key_name(false))
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub(crate) fn save(&self) -> bool {
        let Ok(text) = serde_json::to_string(self) else {
            return false;
        };
        super::hud::keep(key_name(false), &text);
        super::hud::kept(key_name(false)).as_deref() == Some(text.as_str())
    }
}
pub(crate) fn key_name(career: bool) -> &'static str {
    #[cfg(target_arch = "wasm32")]
    let dev = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|query| {
            query
                .trim_start_matches('?')
                .split('&')
                .any(|part| part.split('=').next() == Some("dev"))
        });
    #[cfg(not(target_arch = "wasm32"))]
    let dev = std::env::args().any(|arg| arg == "--dev");
    match (career, dev) {
        (true, true) => "bevyhorde.football-career-dev",
        (true, false) => "bevyhorde.football-career",
        (false, true) => "bevyhorde.football-options-dev",
        (false, false) => "bevyhorde.football-options",
    }
}
const LETTERS: [KeyCode; 26] = [
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
    KeyCode::KeyM,
    KeyCode::KeyN,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyT,
    KeyCode::KeyU,
    KeyCode::KeyV,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::KeyZ,
];
pub(crate) fn key(name: &str) -> Option<KeyCode> {
    if let Some(letter) = name.strip_prefix("Key")
        && letter.len() == 1
    {
        let byte = letter.as_bytes()[0];
        if byte.is_ascii_uppercase() {
            return LETTERS.get((byte - b'A') as usize).copied();
        }
    }
    Some(match name {
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        "Space" => KeyCode::Space,
        "ShiftLeft" => KeyCode::ShiftLeft,
        "ShiftRight" => KeyCode::ShiftRight,
        "ControlLeft" => KeyCode::ControlLeft,
        "ControlRight" => KeyCode::ControlRight,
        _ => return None,
    })
}
pub(crate) fn code(key: KeyCode) -> Option<String> {
    if let Some(i) = LETTERS.iter().position(|&letter| letter == key) {
        return Some(format!("Key{}", char::from(b'A' + i as u8)));
    }
    for name in [
        "ArrowUp",
        "ArrowDown",
        "ArrowLeft",
        "ArrowRight",
        "Space",
        "ShiftLeft",
        "ShiftRight",
        "ControlLeft",
        "ControlRight",
    ] {
        if self::key(name) == Some(key) {
            return Some(name.to_owned());
        }
    }
    None
}
fn label(name: &str) -> String {
    match name {
        "ShiftLeft" => "L Shift",
        "ShiftRight" => "R Shift",
        "ControlLeft" => "L Ctrl",
        "ControlRight" => "R Ctrl",
        _ => name
            .strip_prefix("Key")
            .or_else(|| name.strip_prefix("Arrow"))
            .unwrap_or(name),
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remapping_swaps_conflicts_and_rejects_reserved_or_unknown_keys() {
        let mut options = Options::default();
        assert!(options.bind(6, "KeyJ"));
        assert_eq!(options.keys[4], "KeyK");
        assert!(options.valid());
        let old = options.clone();
        assert!(!options.bind(6, "Escape"));
        assert!(!options.bind(12, "KeyB"));
        assert_eq!(options, old);
        assert!(options.bind(6, "ShiftLeft"));
        assert!(options.valid());
    }
    #[test]
    fn every_supported_key_round_trips() {
        for key in LETTERS {
            let name = code(key).unwrap();
            assert_eq!(self::key(&name), Some(key));
        }
        assert!(Options::default().valid());
    }
}
