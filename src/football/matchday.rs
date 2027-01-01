//! Match modes and the village league. Kept separately from the farm save.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Mode {
    #[default]
    Match,
    Season,
    Shooting,
    Passing,
    Tackling,
    Coop,
    FreeKick,
}
impl Mode {
    pub(crate) const ALL: [Self; 7] = [
        Self::Match,
        Self::Season,
        Self::Shooting,
        Self::Passing,
        Self::Tackling,
        Self::Coop,
        Self::FreeKick,
    ];
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Match => "Match",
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
            Self::Match => "match",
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Club {
    #[default]
    Town,
    Rovers,
    Foundry,
    Summit,
}
impl Club {
    pub(crate) const ALL: [Self; 4] = [Self::Town, Self::Rovers, Self::Foundry, Self::Summit];
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Town => "Town",
            Self::Rovers => "Rovers",
            Self::Foundry => "Foundry",
            Self::Summit => "Summit",
        }
    }
    pub(crate) fn short(self) -> &'static str {
        match self {
            Self::Town => "TWN",
            Self::Rovers => "ROV",
            Self::Foundry => "FND",
            Self::Summit => "SMT",
        }
    }
    pub(crate) fn roster(self) -> [&'static str; 5] {
        match self {
            Self::Town => ["Rafi", "Ada", "Otis", "Ivo", "Bram"],
            Self::Rovers => ["Mina", "Ellis", "Robin", "Tess", "Rowan"],
            Self::Foundry => ["Gwen", "Flint", "Kit", "Morgan", "Reed"],
            Self::Summit => ["Magnus", "Leopold", "Clara", "Anya", "Hugo"],
        }
    }
    pub(crate) fn tactic(self) -> &'static str {
        match self {
            Self::Town => "Balanced",
            Self::Rovers => "High press",
            Self::Foundry => "Counterattack",
            Self::Summit => "Possession",
        }
    }
    pub(crate) fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|club| club.name().eq_ignore_ascii_case(name))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Standing {
    pub(crate) played: u8,
    pub(crate) won: u8,
    pub(crate) drawn: u8,
    pub(crate) scored: u16,
    pub(crate) conceded: u16,
}
impl Standing {
    pub(crate) fn points(self) -> u16 {
        u16::from(self.won) * 3 + u16::from(self.drawn)
    }
    fn record(&mut self, ours: u16, theirs: u16) {
        self.played += 1;
        self.won += u8::from(ours > theirs);
        self.drawn += u8::from(ours == theirs);
        self.scored = self.scored.saturating_add(ours);
        self.conceded = self.conceded.saturating_add(theirs);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Rivalry {
    pub(crate) played: u32,
    pub(crate) won: u32,
    pub(crate) drawn: u32,
    pub(crate) last: [u8; 2],
}

// Each pair meets once, with one bye per side. Blaze's bye is played before its first fixture.
const ROUNDS: [[(usize, usize); 2]; 5] = [
    [(1, 4), (2, 3)],
    [(0, 1), (2, 4)],
    [(0, 2), (3, 4)],
    [(0, 3), (1, 2)],
    [(0, 4), (1, 3)],
];
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Profile {
    pub(crate) version: u8,
    pub(crate) played_modes: u8,
    pub(crate) rivalries: [Rivalry; 4],
    pub(crate) last_season: Option<[Standing; 5]>,
    pub(crate) round: usize,
    pub(crate) table: [Standing; 5],
    pub(crate) unlocked: usize,
    pub(crate) seasons: u32,
    pub(crate) best: [u8; 3],
    pub(crate) free_kick_best: u8,
}
impl Default for Profile {
    fn default() -> Self {
        let mut profile = Self {
            version: 1,
            played_modes: 0,
            rivalries: [Rivalry::default(); 4],
            last_season: None,
            round: 0,
            table: [Standing::default(); 5],
            unlocked: 0,
            seasons: 0,
            best: [0; 3],
            free_kick_best: 0,
        };
        profile.bye();
        profile
    }
}
impl Profile {
    fn other_game(&mut self, a: usize, b: usize) {
        let seed = (self.seasons as usize)
            .wrapping_mul(31)
            .wrapping_add(self.round * 17 + a * 7 + b * 13);
        let (ours, theirs) = ((seed % 4) as u16, ((seed / 3 + b) % 4) as u16);
        self.table[a].record(ours, theirs);
        self.table[b].record(theirs, ours);
    }
    fn bye(&mut self) {
        if self.round == 0 {
            for (a, b) in ROUNDS[0] {
                self.other_game(a, b);
            }
            self.round = 1;
        }
    }
    pub(crate) fn opponent(&self) -> Option<Club> {
        Club::ALL.get(self.round.checked_sub(1)?).copied()
    }
    pub(crate) fn record(&mut self, opponent: Club, goals: [u32; 2]) -> bool {
        if self.opponent() != Some(opponent) {
            return false;
        }
        self.remember(opponent, goals);
        let rival = opponent as usize + 1;
        let [ours, theirs] = goals.map(|goals| goals.min(99) as u16);
        self.table[0].record(ours, theirs);
        self.table[rival].record(theirs, ours);
        for (a, b) in ROUNDS[self.round] {
            if a != 0 && b != 0 {
                self.other_game(a, b);
            }
        }
        self.unlocked = self.unlocked.max((opponent as usize + 1).min(3));
        self.round += 1;
        true
    }
    pub(crate) fn remember(&mut self, club: Club, goals: [u32; 2]) {
        let row = &mut self.rivalries[club as usize];
        row.played = row.played.saturating_add(1);
        row.won = row.won.saturating_add(u32::from(goals[0] > goals[1]));
        row.drawn = row.drawn.saturating_add(u32::from(goals[0] == goals[1]));
        row.last = goals.map(|value| value.min(99) as u8);
    }
    pub(crate) fn new_season(&mut self) {
        let (played_modes, rivalries, last_season) =
            (self.played_modes, self.rivalries, Some(self.table));
        let free_kick_best = self.free_kick_best;
        let (seasons, unlocked, best) = (self.seasons.saturating_add(1), self.unlocked, self.best);
        *self = Self {
            played_modes,
            rivalries,
            last_season,
            seasons,
            free_kick_best,
            unlocked,
            best,
            ..Self::default()
        };
        // The opening bye is deterministic for this season too.
        self.table = [Standing::default(); 5];
        self.round = 0;
        self.bye();
    }
    pub(crate) fn ranks(&self) -> Vec<usize> {
        let mut rows: Vec<_> = (0..5).collect();
        rows.sort_by_key(|&i| {
            let row = self.table[i];
            (
                std::cmp::Reverse(row.points()),
                std::cmp::Reverse(i32::from(row.scored) - i32::from(row.conceded)),
                std::cmp::Reverse(row.scored),
                i,
            )
        });
        rows
    }
    pub(crate) fn decode(text: &str) -> Option<Self> {
        let profile: Self = serde_json::from_str(text).ok()?;
        let mut expected = [0_u8; 5];
        for round in ROUNDS.iter().take(profile.round) {
            for &(a, b) in round {
                expected[a] += 1;
                expected[b] += 1;
            }
        }
        (profile
            .table
            .iter()
            .zip(expected)
            .all(|(row, played)| row.played == played)
            && profile.table[0].played == profile.round.saturating_sub(1).min(4) as u8
            && profile.played_modes < 128
            && profile
                .rivalries
                .iter()
                .all(|row| row.won.saturating_add(row.drawn) <= row.played)
            && profile.version == 1
            && (1..=5).contains(&profile.round)
            && profile.unlocked < 4
            && profile.free_kick_best <= 5
            && profile.best.iter().all(|&best| best <= 5)
            && profile
                .table
                .iter()
                .all(|row| row.played <= 4 && row.won.saturating_add(row.drawn) <= row.played))
        .then_some(profile)
    }
    pub(crate) fn table_text(&self) -> String {
        self.ranks()
            .into_iter()
            .map(|i| {
                let name = if i == 0 {
                    "Blaze"
                } else {
                    Club::ALL[i - 1].name()
                };
                let row = self.table[i];
                format!(
                    "{name:<9} {:>2}  {:>2}  {:>3}",
                    row.played,
                    row.points(),
                    i32::from(row.scored) - i32::from(row.conceded)
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_three_drill_progress_loads_without_a_free_kick_record() {
        let profile = Profile::decode(r#"{"best":[5,4,3],"played_modes":63}"#).unwrap();
        assert_eq!(profile.best, [5, 4, 3]);
        assert_eq!(profile.free_kick_best, 0);
    }
    #[test]
    fn corrupt_or_future_progress_is_rejected_without_arithmetic_panics() {
        let mut value = serde_json::to_value(Profile::default()).unwrap();
        value["table"][0]["won"] = 255.into();
        value["table"][0]["drawn"] = 255.into();
        assert!(Profile::decode(&value.to_string()).is_none());
        value["round"] = 500.into();
        assert!(Profile::decode(&value.to_string()).is_none());
        assert!(Profile::decode("not-json").is_none());
    }
    #[test]
    fn a_season_plays_every_fixture_once_and_every_side_has_four_games() {
        let mut profile = Profile::default();
        for club in Club::ALL {
            assert_eq!(profile.opponent(), Some(club));
            assert!(profile.record(club, [2, 1]));
            assert!(!profile.record(club, [2, 1]));
        }
        assert!(profile.opponent().is_none());
        assert!(profile.table.iter().all(|row| row.played == 4));
        assert_eq!(profile.table[0].points(), 12);
        assert_eq!(profile.ranks()[0], 0);
        assert_eq!(profile.unlocked, 3);
        assert_eq!(
            profile.table.iter().map(|row| row.scored).sum::<u16>(),
            profile.table.iter().map(|row| row.conceded).sum::<u16>()
        );
        let round_trip = serde_json::to_string(&profile).unwrap();
        assert_eq!(Profile::decode(&round_trip), Some(profile));
    }
    #[test]
    fn rivalry_and_completed_season_survive_a_new_season() {
        let mut profile = Profile {
            played_modes: 63,
            ..Profile::default()
        };
        for club in Club::ALL {
            assert!(profile.record(club, [2, 1]));
        }
        let table = profile.table;
        profile.new_season();
        assert_eq!(profile.last_season, Some(table));
        assert_eq!(profile.played_modes, 63);
        assert!(
            profile
                .rivalries
                .iter()
                .all(|row| row.played == 1 && row.won == 1 && row.last == [2, 1])
        );
        let saved = serde_json::to_string(&profile).unwrap();
        assert_eq!(Profile::decode(&saved), Some(profile));
    }
    #[test]
    fn restarting_a_season_keeps_unlocks_and_practice_records() {
        let mut profile = Profile {
            unlocked: 3,
            best: [5, 4, 3],
            ..Profile::default()
        };
        profile.new_season();
        assert_eq!(
            (profile.round, profile.unlocked, profile.best),
            (1, 3, [5, 4, 3])
        );
        assert_eq!(profile.table[0].played, 0);
        assert!(Profile::decode("{}").is_some());
        assert!(Profile::decode("{\"version\":2}").is_none());
        assert!(Profile::decode("{\"round\":90}").is_none());
    }
}
