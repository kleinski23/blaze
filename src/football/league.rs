//! The clubs of the valley: whom Blaze have beaten, who has joined them for it, and who of them
//! starts the next match. The farm saves it.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::play::{ALL, FIVE, Gift};
use crate::character::villagers::{self, BLAZE, FREE};

/// Who there is to play, the champions last. They only play whoever has beaten the rest.
pub(crate) const RIVALS: [&str; 4] = ["town", "harbour", "foundry", "summit"];
/// Places beside the farmer: two wings, a back and the keeper.
pub(crate) const PLACES: usize = FIVE - 1;
/// Everybody in the league, the strongest first, for whoever is level on everything.
const CLUBS: [&str; RIVALS.len() + 1] = ["summit", "foundry", "harbour", "town", BLAZE];
/// What the others make of each other, in the order the results come in.
const ELSEWHERE: [(&str, &str, [u32; 2]); 6] = [
    ("harbour", "summit", [1, 2]),
    ("town", "foundry", [1, 1]),
    ("town", "summit", [0, 3]),
    ("harbour", "town", [2, 1]),
    ("foundry", "summit", [1, 2]),
    ("foundry", "harbour", [2, 1]),
];
/// How many of those are in once Blaze have met none, one and so on of them.
const IN_BY: [usize; RIVALS.len() + 1] = [0, 2, 3, 5, 6];
const GOAL: usize = PLACES - 1;
/// Joins whoever asks.
const KEEN: &str = "nico";
/// The farmer, and who started before anybody joined.
const FARMER: &str = "striker";
const FIRST: [&str; PLACES] = ["left-wing", "right-wing", "back", "keeper"];

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub(crate) struct League {
    /// Clubs that have lost to Blaze.
    beaten: Vec<String>,
    /// The best there has been against each club, for the table: theirs are the second goals.
    results: Vec<(String, [u32; 2])>,
    /// Who has joined, in that order.
    joined: Vec<String>,
    /// Who starts beside the farmer, the keeper last.
    starts: [String; PLACES],
}

impl Default for League {
    fn default() -> Self {
        Self {
            beaten: Vec::new(),
            results: Vec::new(),
            joined: Vec::new(),
            starts: FIRST.map(String::from),
        }
    }
}

/// A club's line in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) club: &'static str,
    pub(crate) won: u32,
    pub(crate) drawn: u32,
    pub(crate) lost: u32,
    scored: u32,
    conceded: u32,
    /// Whether the cup is theirs.
    pub(crate) cup: bool,
}

impl Row {
    pub(crate) fn played(&self) -> u32 {
        self.won + self.drawn + self.lost
    }

    pub(crate) fn points(&self) -> u32 {
        self.won * 3 + self.drawn
    }

    pub(crate) fn difference(&self) -> i32 {
        self.scored as i32 - self.conceded as i32
    }

    fn add(&mut self, [scored, conceded]: [u32; 2]) {
        match scored.cmp(&conceded) {
            Ordering::Greater => self.won += 1,
            Ordering::Equal => self.drawn += 1,
            Ordering::Less => self.lost += 1,
        }
        self.scored += scored;
        self.conceded += conceded;
    }
}

/// How things stand between Blaze and somebody in a club's strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Terms {
    /// Their club has to be beaten first.
    Play(&'static str),
    /// Not before others have been beaten.
    Wait,
    Willing,
    Joined,
}

impl League {
    /// Leaves out whoever and whatever a save names that there is not, or not any more.
    pub(crate) fn clamped(mut self) -> Self {
        let mut known = Vec::new();
        self.beaten.retain(|club| {
            let new = RIVALS.contains(&club.as_str()) && !known.contains(club);
            known.push(club.clone());
            new
        });
        let mut known = Vec::new();
        self.results.retain(|(club, _)| {
            let new = RIVALS.contains(&club.as_str()) && !known.contains(club);
            known.push(club.clone());
            new
        });
        let mut known = Vec::new();
        self.joined.retain(|id| {
            let new = villagers::club_of(id).is_some() && !known.contains(id);
            known.push(id.clone());
            new
        });
        for (place, first) in FIRST.into_iter().enumerate() {
            let id = &self.starts[place];
            if !self.fits(id, place) || self.starts[..place].contains(id) {
                let spare = self.choices(place).find(|id| !self.starts.contains(id));
                self.starts[place] = spare.unwrap_or_else(|| first.into());
            }
        }
        self
    }

    pub(crate) fn has_beaten(&self, club: &str) -> bool {
        self.beaten.iter().any(|beaten| beaten == club)
    }

    /// Whether `club` will play them.
    pub(crate) fn meets(&self, club: &str) -> bool {
        let (champions, rest) = RIVALS.split_last().unwrap();
        club != *champions || rest.iter().all(|club| self.has_beaten(club))
    }

    /// The first of those still to be beaten.
    pub(crate) fn next(&self) -> &'static str {
        RIVALS
            .into_iter()
            .find(|club| !self.has_beaten(club))
            .unwrap_or(RIVALS[0])
    }

    /// Notes how a match ended, and says whether it was the first win over them. A rematch only
    /// counts in the table if it went better.
    pub(crate) fn record(&mut self, club: &str, goals: [u32; 2]) -> bool {
        let worth = |[ours, theirs]: [u32; 2]| (i64::from(ours) - i64::from(theirs), ours);
        match self.results.iter_mut().find(|(known, _)| known == club) {
            Some((_, best)) if worth(goals) > worth(*best) => *best = goals,
            Some(_) => {}
            None => self.results.push((club.into(), goals)),
        }
        goals[0] > goals[1] && self.beat(club)
    }

    /// The best there has been against `club`, if they have met.
    fn result(&self, club: &str) -> Option<[u32; 2]> {
        let known = self.results.iter().find(|(known, _)| known == club);
        known
            .map(|(_, goals)| *goals)
            .or_else(|| self.has_beaten(club).then_some([1, 0]))
    }

    /// Everybody plays everybody once. Level on points, whoever holds the cup stays ahead.
    pub(crate) fn table(&self) -> [Row; CLUBS.len()] {
        let holder = if self.is_champion() { BLAZE } else { CLUBS[0] };
        let mut rows = CLUBS.map(|club| Row {
            club,
            won: 0,
            drawn: 0,
            lost: 0,
            scored: 0,
            conceded: 0,
            cup: club == holder,
        });
        let mut enter = |home: &str, away: &str, [ours, theirs]: [u32; 2]| {
            for row in &mut rows {
                if row.club == home {
                    row.add([ours, theirs]);
                } else if row.club == away {
                    row.add([theirs, ours]);
                }
            }
        };
        let mut met = 0;
        for club in RIVALS {
            if let Some(goals) = self.result(club) {
                enter(BLAZE, club, goals);
                met += 1;
            }
        }
        for &(home, away, goals) in &ELSEWHERE[..IN_BY[met]] {
            enter(home, away, goals);
        }
        rows.sort_by_key(|row| {
            let key = (row.points(), row.cup, row.difference(), row.scored);
            std::cmp::Reverse(key)
        });
        rows
    }

    /// Notes a win, and says whether it is the first over them.
    pub(crate) fn beat(&mut self, club: &str) -> bool {
        let first = !self.has_beaten(club);
        if first {
            self.beaten.push(club.into());
        }
        first
    }

    pub(crate) fn is_champion(&self) -> bool {
        self.has_beaten(RIVALS[RIVALS.len() - 1])
    }

    pub(crate) fn has(&self, id: &str) -> bool {
        self.joined.iter().any(|joined| joined == id)
    }

    /// How many have joined, and which of them `id` was.
    pub(crate) fn place_of(&self, id: &str) -> Option<usize> {
        self.joined.iter().position(|joined| joined == id)
    }

    /// Nothing for whoever is no player.
    pub(crate) fn terms(&self, id: &str) -> Option<Terms> {
        let club = villagers::club_of(id)?;
        Some(if self.has(id) {
            Terms::Joined
        } else if club == FREE {
            // One looks for any club, the other for one that wins.
            if id != KEEN && self.beaten.is_empty() {
                Terms::Wait
            } else {
                Terms::Willing
            }
        } else if self.has_beaten(club) {
            Terms::Willing
        } else if self.meets(club) {
            Terms::Play(club)
        } else {
            Terms::Wait
        })
    }

    /// Takes in somebody who is willing. They start at once in place of whoever was there before
    /// anybody joined.
    pub(crate) fn join(&mut self, id: &str) -> bool {
        if self.terms(id) != Some(Terms::Willing) {
            return false;
        }
        self.joined.push(id.into());
        let place = (0..PLACES)
            .find(|&place| self.fits(id, place) && FIRST.contains(&self.starts[place].as_str()));
        if let Some(place) = place {
            self.starts[place] = id.into();
        }
        true
    }

    /// Whether `id` is of Blaze and plays there: keepers in goal, and nobody else.
    fn fits(&self, id: &str, place: usize) -> bool {
        (FIRST.contains(&id) || self.has(id)) && villagers::keeps_goal(id) == (place == GOAL)
    }

    fn choices(&self, place: usize) -> impl Iterator<Item = String> + '_ {
        FIRST
            .into_iter()
            .chain(self.joined.iter().map(String::as_str))
            .filter(move |id| self.fits(id, place))
            .map(String::from)
    }

    /// Whether there is anybody on the bench for this place.
    pub(crate) fn has_spare(&self, place: usize) -> bool {
        self.choices(place).any(|id| !self.starts.contains(&id))
    }

    /// Puts the next one from the bench in this place.
    pub(crate) fn swap(&mut self, place: usize) {
        let all: Vec<_> = self.choices(place).collect();
        let now = all.iter().position(|id| *id == self.starts[place]);
        let from = now.map_or(0, |now| now + 1);
        let next = (0..all.len())
            .map(|step| &all[(from + step) % all.len()])
            .find(|id| !self.starts.contains(*id));
        if let Some(next) = next {
            self.starts[place] = next.clone();
        }
    }

    /// Who starts for either side against `club`, by the numbers the match knows them by.
    pub(crate) fn sides(&self, club: &'static str) -> [Starter; ALL] {
        let mut ours = vec![FARMER];
        ours.extend(self.starts.iter().map(String::as_str));
        let squad = villagers::club_squad(club);
        let left = |keeps: bool| {
            squad
                .iter()
                .map(String::as_str)
                .filter(move |id| !self.has(id) && villagers::keeps_goal(id) == keeps)
        };
        let theirs: Vec<_> = left(false)
            .take(FIVE - 1)
            .chain(left(true).take(1))
            .collect();
        let both = [(BLAZE, ours), (club, theirs)].map(|(club, ids)| {
            let mut numbers: Vec<String> = Vec::new();
            ids.into_iter()
                .map(|id| {
                    // Two of them may bring the same one.
                    let own = villagers::number(id).to_string();
                    let number = if numbers.contains(&own) {
                        (2..=11)
                            .map(|number| number.to_string())
                            .find(|number| !numbers.contains(number))
                            .unwrap_or(own)
                    } else {
                        own
                    };
                    numbers.push(number.clone());
                    Starter {
                        id: id.into(),
                        club,
                        number,
                    }
                })
                .collect::<Vec<_>>()
        });
        both.concat().try_into().expect("five on each side")
    }
}

/// One of the ten of a match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Starter {
    pub(crate) id: String,
    pub(crate) club: &'static str,
    pub(crate) number: String,
}

impl Starter {
    pub(crate) fn name(&self) -> &'static str {
        villagers::name(&self.id)
    }

    pub(crate) fn gift(&self) -> Option<Gift> {
        Gift::named(villagers::gift(&self.id))
    }

    /// Which of the portraits is of them.
    pub(crate) fn portrait(&self) -> usize {
        villagers::portrait(self.club, &self.id)
    }
}

/// What the ten of a match are good at.
pub(crate) fn gifts(sides: &[Starter; ALL]) -> [Option<Gift>; ALL] {
    std::array::from_fn(|who| sides[who].gift())
}

/// The names as they are said: `Finn, Marina and Boone`.
pub(crate) fn list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).into(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Who of `club` can be asked to join once it has been beaten.
pub(crate) fn recruits(club: &str) -> Vec<&'static str> {
    villagers::club_squad(club)
        .iter()
        .filter(|id| villagers::club_of(id) == Some(club))
        .map(|id| villagers::name(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(clubs: &[&str]) -> League {
        let mut league = League::default();
        for club in clubs {
            assert!(league.beat(club));
        }
        league
    }

    fn ids(league: &League, club: &'static str) -> [String; ALL] {
        league.sides(club).map(|starter| starter.id)
    }

    #[test]
    fn players_join_once_their_club_is_beaten_and_start_at_once() {
        let mut league = League::default();
        assert_eq!(league.terms("finn"), Some(Terms::Play("harbour")));
        assert!(!league.join("finn"));
        assert!(league.beat("harbour") && !league.beat("harbour"));
        assert_eq!(league.terms("finn"), Some(Terms::Willing));
        assert!(league.join("finn") && !league.join("finn"));
        assert!(league.join("boone"));
        assert_eq!(league.terms("finn"), Some(Terms::Joined));
        assert_eq!(
            ids(&league, "town")[..5],
            ["striker", "finn", "right-wing", "back", "boone"]
        );
        assert_eq!(league.terms("kenji"), None);
    }

    #[test]
    fn of_those_without_a_club_one_joins_anybody_and_the_other_a_winner() {
        let league = League::default();
        assert_eq!(league.terms("nico"), Some(Terms::Willing));
        assert_eq!(league.terms("tove"), Some(Terms::Wait));
        assert_eq!(after(&["town"]).terms("tove"), Some(Terms::Willing));
    }

    #[test]
    fn the_champions_play_whoever_has_beaten_everybody_else() {
        let mut league = after(&["town", "foundry"]);
        assert!(!league.meets("summit") && league.meets("harbour"));
        assert_eq!(league.terms("magnus"), Some(Terms::Wait));
        assert_eq!(league.next(), "harbour");
        league.beat("harbour");
        assert_eq!(league.next(), "summit");
        assert_eq!(league.terms("magnus"), Some(Terms::Play("summit")));
        league.beat("summit");
        assert!(league.is_champion());
    }

    fn standing(league: &League) -> Vec<(&'static str, u32, u32)> {
        let table = league.table();
        let line = |row: &Row| (row.club, row.played(), row.points());
        table.iter().map(line).collect()
    }

    #[test]
    fn the_table_fills_up_as_blaze_meet_the_others_and_ends_with_the_cup() {
        let mut league = League::default();
        assert_eq!(standing(&league)[0], ("summit", 0, 0));
        for club in ["town", "harbour", "foundry"] {
            assert!(league.record(club, [5, 1]));
        }
        // Level before the last match, and the holders are ahead.
        assert_eq!(standing(&league)[..2], [("summit", 3, 9), ("blaze", 3, 9)]);
        assert!(!league.record("summit", [2, 2]));
        assert_eq!(
            standing(&league)[..2],
            [("summit", 4, 10), ("blaze", 4, 10)]
        );
        assert!(league.record("summit", [1, 0]));
        let table = league.table();
        assert!(table[0].club == BLAZE && table[0].cup && !table[1].cup);
        assert!(table.iter().all(|row| row.played() == 4));
        assert_eq!(table.iter().map(Row::difference).sum::<i32>(), 0);
    }

    #[test]
    fn a_rematch_only_counts_if_it_went_better() {
        let mut league = League::default();
        league.record("town", [0, 2]);
        assert_eq!(league.result("town"), Some([0, 2]));
        assert!(league.record("town", [3, 1]));
        assert!(!league.record("town", [1, 4]) && !league.record("town", [2, 0]));
        assert_eq!(league.result("town"), Some([3, 1]));
        // From before results were kept.
        assert_eq!(after(&["harbour"]).result("harbour"), Some([1, 0]));
        assert_eq!(league.result("summit"), None);
    }

    #[test]
    fn a_club_that_has_lost_everybody_still_fields_five() {
        let mut league = after(&RIVALS);
        for id in villagers::club_squad(BLAZE).iter() {
            league.join(id);
        }
        assert_eq!(league.joined.len(), 12);
        for club in RIVALS {
            let sides = league.sides(club);
            for (who, starter) in sides.iter().enumerate() {
                assert_eq!(villagers::keeps_goal(&starter.id), who % FIVE == FIVE - 1);
                let twins = |other: &&Starter| other.number == starter.number;
                let side = &sides[who / FIVE * FIVE..][..FIVE];
                assert_eq!(side.iter().filter(twins).count(), 1, "{starter:?}");
                assert!(who < FIVE || !league.has(&starter.id));
                starter.portrait();
            }
        }
    }

    #[test]
    fn the_bench_comes_on_one_after_the_other_and_keepers_only_in_goal() {
        let mut league = after(&["harbour"]);
        assert!((0..PLACES).all(|place| !league.has_spare(place)));
        for id in ["finn", "marina", "boone"] {
            league.join(id);
        }
        assert_eq!(league.starts, ["finn", "marina", "back", "boone"]);
        league.swap(GOAL);
        assert_eq!(league.starts[GOAL], "keeper");
        league.swap(0);
        assert_eq!(league.starts[0], "left-wing");
        league.swap(0);
        assert_eq!(league.starts[0], "right-wing");
        league.swap(0);
        assert_eq!(league.starts[0], "finn");
    }

    #[test]
    fn a_save_that_names_strangers_is_put_right() {
        let kept = r#"{"beaten":["town","town","nobody"],"joined":["jonah","ghost","jonah"],
            "starts":["jonah","jonah","ghost","left-wing"]}"#;
        let league = serde_json::from_str::<League>(kept).unwrap().clamped();
        assert_eq!((league.beaten.len(), league.joined.len()), (1, 1));
        assert_eq!(league.starts[0], "jonah");
        assert_eq!(league.starts[GOAL], "keeper");
        let all: std::collections::HashSet<_> = league.starts.iter().collect();
        assert_eq!(all.len(), PLACES);
        assert_eq!(
            serde_json::from_str::<League>("{}").unwrap(),
            League::default()
        );
    }

    #[test]
    fn names_are_listed_as_they_are_said() {
        assert_eq!(list(&recruits("harbour")), "Marina, Finn and Boone");
        assert_eq!(list(&["Nico"]), "Nico");
    }
}
