//! Match modes and practice records, kept apart from the farm save. The league is the farm's.
use serde::{Deserialize, Serialize};

use super::league::RIVALS;

/// The numbers are kept in [`Profile::played_modes`]. One of them was of a second league.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Against one of the clubs of the league, which counts.
    #[default]
    Season = 0,
    Shooting = 2,
    Passing,
    Tackling,
    Coop,
    FreeKick,
}
impl Mode {
    pub(crate) const ALL: [Self; 6] = [
        Self::Season,
        Self::Shooting,
        Self::Passing,
        Self::Tackling,
        Self::Coop,
        Self::FreeKick,
    ];
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Season => "Season",
            Self::Shooting => "Shooting",
            Self::Passing => "Passing",
            Self::Tackling => "Tackling",
            Self::Coop => "Two players",
            Self::FreeKick => "Free kicks",
        }
    }
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Season => "season",
            Self::Shooting => "shooting",
            Self::Passing => "passing",
            Self::Tackling => "tackling",
            Self::Coop => "coop",
            Self::FreeKick => "free-kick",
        }
    }
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.code() == name)
    }
    pub(crate) fn drill(self) -> Option<usize> {
        match self {
            Self::Shooting => Some(0),
            Self::Passing => Some(1),
            Self::Tackling => Some(2),
            Self::FreeKick => Some(3),
            _ => None,
        }
    }
}

/// How a club goes about it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tactic {
    #[default]
    Balanced,
    Press,
    Counter,
    Possession,
}
impl Tactic {
    pub(crate) fn of(club: &str) -> Self {
        match club {
            "harbour" => Self::Press,
            "foundry" => Self::Counter,
            "summit" => Self::Possession,
            _ => Self::Balanced,
        }
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Balanced => "Balanced",
            Self::Press => "High press",
            Self::Counter => "Counterattack",
            Self::Possession => "Possession",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Rivalry {
    pub(crate) played: u32,
    pub(crate) won: u32,
    pub(crate) drawn: u32,
    pub(crate) last: [u8; 2],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profile {
    pub(crate) version: u8,
    pub(crate) played_modes: u8,
    /// In the order of [`RIVALS`].
    pub(crate) rivalries: [Rivalry; RIVALS.len()],
    pub(crate) best: [u8; 3],
    pub(crate) free_kick_best: u8,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            version: 1,
            played_modes: 0,
            rivalries: [Rivalry::default(); RIVALS.len()],
            best: [0; 3],
            free_kick_best: 0,
        }
    }
}
impl Profile {
    fn place(club: &str) -> usize {
        RIVALS.iter().position(|rival| *rival == club).unwrap_or(0)
    }
    pub(crate) fn rivalry(&self, club: &str) -> Rivalry {
        self.rivalries[Self::place(club)]
    }
    pub(crate) fn remember(&mut self, club: &str, goals: [u32; 2]) {
        let row = &mut self.rivalries[Self::place(club)];
        row.played = row.played.saturating_add(1);
        row.won = row.won.saturating_add(u32::from(goals[0] > goals[1]));
        row.drawn = row.drawn.saturating_add(u32::from(goals[0] == goals[1]));
        row.last = goals.map(|value| value.min(99) as u8);
    }
    pub(crate) fn decode(text: &str) -> Option<Self> {
        let profile: Self = serde_json::from_str(text).ok()?;
        (profile.version == 1
            && profile.played_modes < 128
            && profile.free_kick_best <= 5
            && profile.best.iter().all(|&best| best <= 5)
            && profile
                .rivalries
                .iter()
                .all(|row| row.won.saturating_add(row.drawn) <= row.played))
        .then_some(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_kept_with_a_season_still_loads_its_records() {
        let old = r#"{"version":1,"best":[5,4,3],"played_modes":63,"round":3,"unlocked":2,
            "seasons":1,"table":[],"last_season":null,
            "rivalries":[{"played":2,"won":1,"drawn":0,"last":[3,1]},
            {"played":0,"won":0,"drawn":0,"last":[0,0]},{"played":0,"won":0,"drawn":0,"last":[0,0]},
            {"played":0,"won":0,"drawn":0,"last":[0,0]}]}"#;
        let profile = Profile::decode(old).unwrap();
        assert_eq!(profile.best, [5, 4, 3]);
        assert_eq!(profile.free_kick_best, 0);
        assert_eq!(profile.rivalry("town").last, [3, 1]);
        let again = serde_json::to_string(&profile).unwrap();
        assert_eq!(Profile::decode(&again), Some(profile));
    }
    #[test]
    fn corrupt_or_future_progress_is_rejected() {
        assert!(Profile::decode("{}").is_some());
        for text in [
            "not-json",
            r#"{"version":2}"#,
            r#"{"best":[6,0,0]}"#,
            r#"{"free_kick_best":6}"#,
        ] {
            assert!(Profile::decode(text).is_none(), "{text}");
        }
        let mut value = serde_json::to_value(Profile::default()).unwrap();
        value["rivalries"][0]["won"] = u32::MAX.into();
        value["rivalries"][0]["drawn"] = u32::MAX.into();
        assert!(Profile::decode(&value.to_string()).is_none());
    }
    #[test]
    fn every_club_has_its_own_tactic() {
        let all = RIVALS.map(Tactic::of);
        for (at, tactic) in all.iter().enumerate() {
            assert!(!all[..at].contains(tactic), "{}", tactic.name());
        }
    }
}
