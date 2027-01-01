//! The highness meter. Smoking fills it, time empties it, and each strain lends a perk
//! that lasts until the farmer is sober again.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Crop, Farm};
use crate::{character::Player, world::YardCamera};

/// Seconds a full meter takes to wear off.
const FULL: f32 = 300.0;
/// Past this there is no room for more.
const ENOUGH: f32 = 0.9;
/// The save records the meter in steps this long, so it is not rewritten every frame.
const STEP: f32 = 10.0;
/// Metres the farmer sees clearly, and how much further with keen sight.
const SIGHT: f32 = 4.2;
const KEEN: f32 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Perk {
    Energy,
    Speed,
    Sight,
}

impl Perk {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) const ALL: [Self; 3] = [Self::Energy, Self::Speed, Self::Sight];

    pub(super) fn of(crop: Crop) -> Self {
        crop.strain().perk
    }

    /// The perk a strain file names.
    pub(super) fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|perk| perk.key() == key)
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Energy => "energy",
            Self::Speed => "speed",
            Self::Sight => "sight",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct High {
    seconds: f32,
    /// One bit for each `Perk`.
    perks: u8,
}

impl High {
    /// From 0 sober to 1.
    pub(super) fn level(self) -> f32 {
        self.seconds / FULL
    }

    pub(super) fn full(self) -> bool {
        self.level() >= ENOUGH
    }

    pub(super) fn has(self, perk: Perk) -> bool {
        self.perks & (1 << perk as u8) != 0
    }

    pub(super) fn take(&mut self, hit: f32, perk: Perk) {
        self.seconds = (self.seconds + hit * FULL).min(FULL);
        self.perks |= 1 << perk as u8;
    }

    fn fade(&mut self, dt: f32) {
        self.seconds = (self.seconds - dt).max(0.0);
        if self.seconds == 0.0 {
            self.perks = 0;
        }
    }

    pub(super) fn kept(self) -> Kept {
        Kept {
            steps: (self.seconds / STEP).ceil() as u8,
            perks: self.perks,
        }
    }
}

/// The meter as it is saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Kept {
    steps: u8,
    perks: u8,
}

impl Kept {
    pub(super) fn restore(self) -> High {
        let seconds = (f32::from(self.steps) * STEP).min(FULL);
        High {
            seconds,
            perks: if seconds > 0.0 { self.perks } else { 0 },
        }
    }
}

/// Wears the high off, hands its perks to the farmer and tells the page.
pub(crate) fn come_down(
    mut farm: ResMut<Farm>,
    time: Res<Time>,
    mut farmers: Query<(&GlobalTransform, &mut Player)>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
) {
    if farm.high.seconds > 0.0 {
        let before = farm.high.kept();
        let quiet = farm.bypass_change_detection();
        quiet.high.fade(time.delta_secs());
        if quiet.high.kept() != before {
            farm.set_changed();
        }
    }
    let Ok((farmer, mut player)) = farmers.single_mut() else {
        return;
    };
    player.boost(
        if farm.high.has(Perk::Energy) {
            1.7
        } else {
            1.0
        },
        if farm.high.has(Perk::Speed) {
            1.25
        } else {
            1.0
        },
    );
    page::meter(farm.high);

    // The soft surroundings are for going about on foot; work that needs the whole
    // view, and time at sea or indoors, keeps it sharp.
    let open = !farm.sailing
        && !farm.is_diving()
        && !farm.is_indoors()
        && !farm.designing()
        && !farm.yard_mode
        && farm.building.is_none()
        && farm.boat_camera().is_none();
    let sight = if farm.high.has(Perk::Sight) {
        SIGHT * KEEN
    } else {
        SIGHT
    };
    let view = cameras.single().ok().and_then(|(camera, transform)| {
        let middle = farmer.translation() + Vec3::Y * 0.8 * crate::character::SIZE;
        let edge = middle + transform.right() * sight;
        let size = camera.logical_viewport_size()?;
        let at = camera.world_to_viewport(transform, middle).ok()?;
        let to = camera.world_to_viewport(transform, edge).ok()?;
        Some((at / size * 100.0, at.distance(to) / size.y * 100.0))
    });
    page::haze(view.filter(|_| open));
}

#[cfg(target_arch = "wasm32")]
mod page {
    use bevy::prelude::Vec2;

    use super::{High, Perk};

    fn set(id: &str, name: &str, value: &str) {
        let element = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(id));
        // Only what changed is written, so a still view costs no restyling.
        if let Some(element) = element
            && element.get_attribute(name).as_deref() != Some(value)
        {
            let _ = element.set_attribute(name, value);
        }
    }

    pub(super) fn meter(high: High) {
        let percent = (high.level() * 100.0).ceil() as u32;
        let perks = Perk::ALL
            .into_iter()
            .filter(|perk| high.has(*perk))
            .map(Perk::key)
            .collect::<Vec<_>>()
            .join(" ");
        set("farm-high", "style", &format!("--left:{percent}%"));
        set("farm-high", "aria-valuenow", &percent.to_string());
        set("farm-high", "data-perks", &perks);
        set("farm-glow", "style", &format!("--high:{:.2}", high.level()));
    }

    pub(super) fn haze(view: Option<(Vec2, f32)>) {
        match view {
            Some((at, radius)) => {
                set(
                    "farm-haze",
                    "style",
                    &format!("--x:{:.1}%;--y:{:.1}%;--r:{radius:.1}", at.x, at.y),
                );
                set("farm-haze", "data-open", "true");
            }
            None => set("farm-haze", "data-open", "false"),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    use bevy::prelude::Vec2;

    static HAZE: std::sync::Mutex<Option<(Vec2, f32)>> = std::sync::Mutex::new(None);

    // Drawn from the farm itself.
    pub(super) fn meter(_: super::High) {}

    pub(super) fn haze(view: Option<(Vec2, f32)>) {
        if let Ok(mut haze) = HAZE.lock() {
            *haze = view;
        }
    }

    /// Where the farmer stands and how far they see clearly, in hundredths of the view.
    pub(in crate::farm) fn clear() -> Option<(Vec2, f32)> {
        HAZE.lock().ok().and_then(|haze| *haze)
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) use page::clear as haze;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perks_stack_and_leave_together_once_sober() {
        let mut high = High::default();
        high.take(0.4, Perk::of(Crop::TideCitrus));
        high.take(0.55, Perk::of(Crop::Radish));
        assert!(high.full() && high.has(Perk::Speed) && high.has(Perk::Sight));
        high.fade(FULL * 0.5);
        assert!(high.has(Perk::Speed) && !high.full());
        high.fade(FULL);
        assert_eq!(high, High::default());
    }

    #[test]
    fn the_meter_comes_back_from_a_save() {
        let mut high = High::default();
        high.take(0.4, Perk::Energy);
        assert_eq!(high.kept().restore(), high);
        assert_eq!(Kept::default().restore(), High::default());
    }
}
