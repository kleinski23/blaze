//! Match selection, durable results, and the common card shared by both renderers.
use super::{Asked, Card, Kickabout, Mode, Phase, Play, Profile, Reel, hud, play, settings};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Panel {
    #[default]
    Match,
    Table,
    Controls,
    Modes,
    Opponents,
}

impl Kickabout {
    pub(super) fn load_profile(&mut self) {
        self.original_profile = hud::kept(settings::key_name(true));
        if let Some(text) = &self.original_profile {
            match Profile::decode(text) {
                Some(profile) => self.profile = profile,
                None => {
                    self.profile_blocked = true;
                    self.problem = "Season progress could not be read. Choose Match; your progress has been left unchanged.";
                }
            }
        }
    }
    pub(super) fn save_profile(&mut self) {
        if !self.dirty_profile || self.profile_blocked {
            return;
        }
        if hud::kept(settings::key_name(true)) != self.original_profile {
            self.problem =
                "Another match updated your progress. Reopen football before starting a season.";
            self.profile_blocked = true;
            return;
        }
        let Ok(text) = serde_json::to_string(&self.profile) else {
            self.problem = "Progress could not be saved. Keep this game open.";
            return;
        };
        hud::keep(settings::key_name(true), &text);
        if hud::kept(settings::key_name(true)).as_deref() == Some(text.as_str()) {
            self.original_profile = Some(text);
            self.dirty_profile = false;
            if self.problem != settings::SAVE_FAILED {
                self.problem = "";
            }
        } else {
            self.problem = "Progress could not be saved. Keep this game open.";
        }
    }
    pub(super) fn result(&mut self) {
        if self.recorded || self.now.phase != Phase::Over || self.replay.is_some() {
            return;
        }
        self.recorded = true;
        let bit = 1 << self.mode as u8;
        self.dirty_profile |= self.profile.played_modes & bit == 0;
        self.profile.played_modes |= bit;
        if matches!(self.mode, Mode::Match | Mode::Coop) {
            self.profile.remember(self.now.club, self.now.goals);
            self.dirty_profile = true;
        }
        if self.mode == Mode::Season {
            self.dirty_profile |= self.profile.record(self.now.club, self.now.goals);
        } else if let Some(kind) = self.mode.drill()
            && let Some(drill) = self.now.training
        {
            let score = drill.score.min(5);
            let best = if kind == 3 {
                &mut self.profile.free_kick_best
            } else {
                &mut self.profile.best[kind]
            };
            self.dirty_profile |= *best < score;
            *best = (*best).max(score);
        } else if matches!(self.mode, Mode::Match | Mode::Coop)
            && self.now.goals[0] > self.now.goals[1]
        {
            let unlocked = (self.now.club as usize + 1).min(3);
            self.dirty_profile |= self.profile.unlocked < unlocked;
            self.profile.unlocked = self.profile.unlocked.max(unlocked);
        }
    }
    pub(super) fn prepare(&mut self, seed: u32) {
        let level = self.now.level;
        let club = if self.mode == Mode::Season {
            self.profile.opponent().unwrap_or(self.chosen_club)
        } else {
            self.chosen_club
        };
        self.now = Play::new(seed, level);
        self.now.club = club;
        if let Some(kind) = self.mode.drill() {
            self.now.start_training(kind);
        }
        if self.mode == Mode::Coop {
            self.now.two_players();
        }
        self.before = self.now.clone();
        self.reel = Reel::default();
        self.replay = None;
        self.happened.clear();
        self.trail.clear();
        self.owed = 0.0;
        self.freeze = 0.0;
        self.jolt = 0.0;
        self.recorded = false;
        self.intro = 1.4;
        self.panel = Panel::Match;
        self.card = Some(Card::Start);
    }
    pub(crate) fn player_name(&self, who: usize) -> String {
        if play::side(who) == play::AWAY {
            self.now.club.roster()[who % 5].to_owned()
        } else {
            crate::character::villagers::Costume::footballer(who)
                .name()
                .to_owned()
        }
    }
    pub(crate) fn session_text(&self) -> String {
        if let Some(drill) = self.now.training {
            return format!(
                "{}  {}/5  ·  Attempts {}/10",
                self.mode.name(),
                drill.score,
                drill.attempts
            );
        }
        if self.mode == Mode::Season {
            if self.profile.opponent().is_none() {
                return "Season complete".into();
            }
            return format!(
                "Fixture {}/4  ·  Blaze v {}",
                self.profile.round,
                self.now.club.name()
            );
        }
        if self.mode == Mode::Coop {
            "Two players · Blaze".into()
        } else {
            format!("Blaze v {}", self.now.club.name())
        }
    }
    pub(super) fn extended_answer(&mut self, asked: Asked, seed: u32) -> bool {
        match asked {
            Asked::Mode(mode) if matches!(self.card, Some(Card::Start | Card::Over)) => {
                self.mode = mode;
                self.prepare(seed);
            }
            Asked::Opponent(club)
                if matches!(self.card, Some(Card::Start | Card::Over))
                    && club as usize <= self.profile.unlocked =>
            {
                self.chosen_club = club;
                self.prepare(seed);
            }
            Asked::Mode(_) | Asked::Opponent(_) => {}
            Asked::Modes => self.panel = Panel::Modes,
            Asked::Opponents => self.panel = Panel::Opponents,
            Asked::Table => self.panel = Panel::Table,
            Asked::Controls => self.panel = Panel::Controls,
            Asked::Back => {
                self.panel = Panel::Match;
                self.remapping = None;
            }
            Asked::Bind(action) if action < settings::ACTIONS.len() => {
                self.remapping = Some(action)
            }
            Asked::NewSeason
                if self.profile.opponent().is_none()
                    && !self.profile_blocked
                    && matches!(self.card, Some(Card::Start | Card::Over)) =>
            {
                self.profile.new_season();
                self.dirty_profile = true;
                self.mode = Mode::Season;
                self.prepare(seed);
            }
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn free_kick_results_keep_a_separate_record_and_survive_a_new_season() {
        let mut game = Kickabout::new(4, play::Level::Normal);
        game.card = Some(Card::Start);
        game.answer(Asked::Mode(Mode::FreeKick), 8);
        assert_eq!(game.now.training.unwrap().kind, 3);
        game.now.training.as_mut().unwrap().score = 4;
        game.now.phase = Phase::Over;
        game.result();
        assert_eq!(game.profile.free_kick_best, 4);
        assert_eq!(game.profile.best, [0; 3]);
        assert!(game.profile.played_modes & 64 != 0);
        game.profile.new_season();
        assert_eq!(game.profile.free_kick_best, 4);
        let saved = serde_json::to_string(&game.profile).unwrap();
        assert_eq!(Profile::decode(&saved), Some(game.profile));
    }
    #[test]
    fn a_paused_match_cannot_be_discarded_by_changing_mode_or_season() {
        let mut game = Kickabout::new(4, play::Level::Normal);
        game.card = Some(Card::Paused);
        game.now.goals = [1, 0];
        game.answer(Asked::Mode(Mode::Shooting), 9);
        assert_eq!(game.mode, Mode::Match);
        assert_eq!(game.now.goals, [1, 0]);
        for club in super::super::Club::ALL {
            game.profile.record(club, [1, 0]);
        }
        let table = game.profile.clone();
        game.answer(Asked::NewSeason, 9);
        assert_eq!(game.profile, table);
    }
    #[test]
    fn fixtures_record_once_and_the_next_button_advances_the_opponent() {
        let mut game = Kickabout::new(4, play::Level::Normal);
        game.mode = Mode::Season;
        for club in super::super::Club::ALL {
            game.prepare(4);
            assert_eq!(game.now.club, club);
            game.now.phase = Phase::Over;
            game.now.goals = [2, 1];
            game.result();
            let table = game.profile.clone();
            game.result();
            assert_eq!(game.profile, table);
            game.card = Some(Card::Over);
            game.answer(Asked::Go, 5);
        }
        assert_eq!(game.panel, Panel::Table);
        assert!(game.profile.table.iter().all(|row| row.played == 4));
    }
    #[test]
    fn practice_updates_only_its_own_record_and_rematches_keep_the_record() {
        let mut game = Kickabout::new(4, play::Level::Easy);
        game.mode = Mode::Passing;
        game.prepare(4);
        let mut drill = game.now.training.unwrap();
        drill.score = 3;
        game.now.training = Some(drill);
        game.now.phase = Phase::Over;
        game.result();
        assert_eq!(game.profile.best, [0, 3, 0]);
        assert_eq!(game.profile.unlocked, 0);
        assert_eq!(game.profile.table[0].played, 0);
        game.card = Some(Card::Over);
        game.answer(Asked::Go, 4);
        assert_eq!(game.profile.best[1], 3);
        assert_eq!(game.now.training.unwrap().score, 0);
    }
}
