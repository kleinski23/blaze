//! The farm's level: harvests and sales earn XP, and bigger buildings ask for a level.

use super::Farm;

/// Total XP at which each level starts, the first level at none.
const LEVELS: [u32; 5] = [0, 20, 60, 140, 300];
const REACHED: [&str; 4] = [
    "Farm level 2 reached.",
    "Farm level 3 reached.",
    "Farm level 4 reached.",
    "Farm level 5 reached.",
];

/// XP at which the last level starts.
pub(super) const MAX_XP: u32 = LEVELS[LEVELS.len() - 1];

impl Farm {
    pub(super) fn level(&self) -> u8 {
        LEVELS.iter().filter(|start| self.xp >= **start).count() as u8
    }

    /// Adds XP, saying so when it brings a new level.
    pub(super) fn earn(&mut self, xp: u64) {
        let before = self.level();
        self.xp = self
            .xp
            .saturating_add(u32::try_from(xp).unwrap_or(u32::MAX));
        self.announce_level(before);
    }

    /// Says so when the level has risen past `before`.
    pub(super) fn announce_level(&mut self, before: u8) {
        let after = self.level();
        if after > before {
            self.message = REACHED[usize::from(after) - 2];
        }
    }

    pub(super) fn next_level_xp(&self) -> Option<u32> {
        LEVELS.get(usize::from(self.level())).copied()
    }

    /// How far along the next level is, such as `12/20 XP`.
    pub(super) fn level_progress(&self) -> String {
        match self.next_level_xp() {
            Some(next) => format!("{}/{next} XP", self.xp),
            None => format!("{} XP", self.xp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_raises_the_level_at_each_step() {
        let mut farm = Farm::default();
        assert_eq!(farm.level(), 1);
        farm.earn(19);
        assert_eq!(farm.level(), 1);
        farm.earn(1);
        assert_eq!((farm.level(), farm.message), (2, "Farm level 2 reached."));
        assert_eq!(farm.next_level_xp(), Some(60));
        assert_eq!(farm.level_progress(), "20/60 XP");
        farm.earn(u64::MAX);
        assert_eq!(farm.level(), 5);
        assert_eq!(farm.next_level_xp(), None);
    }
}
