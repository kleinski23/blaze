//! Match selection, durable results, and the common card shared by both renderers.
use super::{Asked, Card, Kickabout, Mode, Phase, Play, Profile, Reel, hud, settings};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Panel {
    #[default]
    Match,
    Table,
    Controls,
    Modes,
}

impl Kickabout {
    pub(super) fn load_profile(&mut self) {
        self.original_profile = hud::kept(settings::key_name(true));
        if let Some(text) = &self.original_profile {
            match Profile::decode(text) {
                Some(profile) => self.profile = profile,
                None => {
                    self.profile_blocked = true;
                    self.problem =
                        "Practice records could not be read. New ones will not be saved.";
                }
            }
        }
    }
    pub(super) fn save_profile(&mut self) {
        if !self.dirty_profile || self.profile_blocked {
            return;
        }
        if hud::kept(settings::key_name(true)) != self.original_profile {
            self.problem = "Another match updated your records. Reopen football to save new ones.";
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
    pub(super) fn result(&mut self, club: &str) {
        if self.recorded || self.now.phase != Phase::Over || self.replay.is_some() {
            return;
        }
        self.recorded = true;
        let bit = 1 << self.mode as u8;
        self.dirty_profile |= self.profile.played_modes & bit == 0;
        self.profile.played_modes |= bit;
        let Some(kind) = self.mode.drill() else {
            self.profile.remember(club, self.now.goals);
            self.dirty_profile = true;
            return;
        };
        if let Some(drill) = self.now.training {
            let score = drill.score.min(5);
            let best = if kind == 3 {
                &mut self.profile.free_kick_best
            } else {
                &mut self.profile.best[kind]
            };
            self.dirty_profile |= *best < score;
            *best = (*best).max(score);
        }
    }
    pub(super) fn prepare(&mut self, seed: u32) {
        let level = self.now.level;
        self.now = Play::new(seed, level);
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
    pub(crate) fn session_text(&self) -> String {
        self.now.training.map_or_else(String::new, |drill| {
            format!(
                "{}  {}/5  ·  Attempts {}/10",
                self.mode.name(),
                drill.score,
                drill.attempts
            )
        })
    }
    pub(super) fn extended_answer(&mut self, asked: Asked, seed: u32) -> bool {
        match asked {
            Asked::Mode(mode) if matches!(self.card, Some(Card::Start | Card::Over)) => {
                self.mode = mode;
                self.prepare(seed);
            }
            Asked::Mode(_) => {}
            Asked::Modes => self.panel = Panel::Modes,
            Asked::Table => self.panel = Panel::Table,
            Asked::Controls => self.panel = Panel::Controls,
            Asked::Back => {
                self.panel = Panel::Match;
                self.remapping = None;
            }
            Asked::Bind(action) if action < settings::ACTIONS.len() => {
                self.remapping = Some(action)
            }
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::play::Level;
    use super::*;

    fn drilled(mode: Mode, score: u8) -> Kickabout {
        let mut game = Kickabout::new(4, Level::Easy);
        game.card = Some(Card::Start);
        game.answer(Asked::Mode(mode), 8);
        game.now.training.as_mut().unwrap().score = score;
        game.now.phase = Phase::Over;
        game.result("town");
        game
    }
    #[test]
    fn free_kick_results_keep_a_separate_record() {
        let game = drilled(Mode::FreeKick, 4);
        assert_eq!(game.now.training.unwrap().kind, 3);
        assert_eq!(game.profile.free_kick_best, 4);
        assert_eq!(game.profile.best, [0; 3]);
        assert!(game.profile.played_modes & 64 != 0);
    }
    #[test]
    fn a_paused_match_cannot_be_discarded_by_changing_mode() {
        let mut game = Kickabout::new(4, Level::Normal);
        game.card = Some(Card::Paused);
        game.now.goals = [1, 0];
        game.answer(Asked::Mode(Mode::Shooting), 9);
        assert_eq!(game.mode, Mode::Season);
        assert_eq!(game.now.goals, [1, 0]);
    }
    #[test]
    fn a_match_is_remembered_once_and_against_the_club_it_was() {
        let mut game = Kickabout::new(4, Level::Normal);
        game.now.phase = Phase::Over;
        game.now.goals = [2, 1];
        game.result("harbour");
        game.result("harbour");
        let row = game.profile.rivalry("harbour");
        assert_eq!((row.played, row.won, row.last), (1, 1, [2, 1]));
        assert_eq!(game.profile.rivalry("town").played, 0);
    }
    #[test]
    fn practice_updates_only_its_own_record_and_another_go_keeps_it() {
        let mut game = drilled(Mode::Passing, 3);
        assert_eq!(game.profile.best, [0, 3, 0]);
        assert_eq!(game.profile.rivalry("town").played, 0);
        game.card = Some(Card::Over);
        game.answer(Asked::Go, 4);
        assert_eq!(game.profile.best[1], 3);
        assert_eq!(game.now.training.unwrap().score, 0);
    }
}
