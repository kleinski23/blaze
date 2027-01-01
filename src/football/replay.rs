//! The goal once more: the last moments of play are kept as they go by, wound back once the
//! celebration is over, and shown slowly before the next kick-off.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::play::{Event, Phase, Play, STEP};

/// How much is kept: this many steps, and so long after the ball goes in.
const KEPT: usize = 240;
const AFTER: f32 = 0.42;
/// How many steps before the shot it starts.
const LEAD_UP: usize = 46;
/// How long winding back takes, which is how long `football-replay.js` and `screen.rs` turn to the
/// screen for, and how long the last picture stands.
const REWIND: f32 = 2.4;
const STANDS: f32 = 0.35;
/// How fast it is played up to the shot, and from there on.
pub(crate) const PACE: (f32, f32) = (0.5, 0.25);

/// The steps just played, the newest last.
#[derive(Default)]
pub(crate) struct Reel(VecDeque<Play>);

impl Reel {
    pub(crate) fn keep(&mut self, play: &Play) {
        let worth = match play.phase {
            // Everybody back in place for a kick-off is no part of what came before.
            Phase::Play => !play.fresh,
            Phase::Goal(_, since) => since < AFTER,
            _ => false,
        };
        if !worth {
            return;
        }
        // The oldest makes room, and is written over.
        let mut next = if self.0.len() == KEPT {
            self.0.pop_front().unwrap_or_else(|| play.clone())
        } else {
            play.clone()
        };
        next.clone_from(play);
        self.0.push_back(next);
    }

    /// Everything from just before the shot. None if no goal is on it.
    fn cut(&mut self) -> Option<(Vec<Play>, usize)> {
        let mut steps: Vec<Play> = self.0.drain(..).collect();
        let is = |wanted: fn(&Event) -> bool| move |step: &Play| step.events.iter().any(wanted);
        let goal = steps
            .iter()
            .rposition(is(|event| matches!(event, Event::Goal(_))))?;
        let shot = steps[..goal]
            .iter()
            .rposition(is(|event| matches!(event, Event::Shot(_))))
            .unwrap_or(goal.saturating_sub(30));
        let from = shot.saturating_sub(LEAD_UP);
        steps.drain(..from);
        Some((steps, shot - from))
    }
}

/// A goal being shown again.
pub(crate) struct Replay {
    steps: Vec<Play>,
    /// Which of them the ball was struck in.
    shot: usize,
    /// How far along them it is, and how long it has been going.
    at: f32,
    since: f32,
    /// How long the last picture has stood.
    stood: f32,
    /// What play goes on from afterwards.
    pub(crate) live: Play,
}

impl Replay {
    pub(crate) fn of(reel: &mut Reel, live: &Play) -> Option<Self> {
        let (steps, shot) = reel.cut()?;
        Some(Self {
            at: steps.len().checked_sub(2)? as f32,
            steps,
            shot,
            since: 0.0,
            stood: 0.0,
            live: live.clone(),
        })
    }

    /// How long it has been going, and how much of the way in that is: past one, it is over.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn since(&self) -> f32 {
        self.since
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn turned(&self) -> f32 {
        self.since / REWIND
    }

    pub(crate) fn rewinds(&self) -> bool {
        self.since < REWIND
    }

    /// How fast what is on the pitch moves, against how it was played.
    pub(crate) fn pace(&self) -> f32 {
        if self.rewinds() || self.stood > 0.0 {
            0.0
        } else if self.at < self.shot as f32 {
            PACE.0
        } else {
            PACE.1
        }
    }

    /// How far into it this is as it was played, in seconds.
    pub(crate) fn time(&self) -> f32 {
        self.at * STEP
    }

    /// How much of it has been shown, from none to one.
    pub(crate) fn share(&self) -> f32 {
        self.at / self.last().max(1.0)
    }

    /// How far whoever films it has zoomed in, from none to one: slowly, from the shot on.
    pub(crate) fn zoom(&self) -> f32 {
        if self.rewinds() {
            return 0.0;
        }
        let shot = self.shot as f32;
        let share = ((self.at - shot) / (self.last() - shot).max(1.0)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    }

    /// Where the ball ends up.
    pub(crate) fn ends(&self) -> Vec3 {
        self.steps[self.steps.len() - 1].ball.at
    }

    fn last(&self) -> f32 {
        self.steps.len() as f32 - 2.0
    }

    /// Goes on for `dt` seconds. The steps newly come to, or none once it is over.
    pub(crate) fn run(&mut self, dt: f32) -> Option<std::ops::Range<usize>> {
        let was = self.at;
        self.since += dt;
        if self.rewinds() {
            let left = 1.0 - self.since / REWIND;
            self.at = self.last() * left * left;
            return Some(0..0);
        }
        if was >= self.last() && self.since > REWIND + dt {
            self.stood += dt;
            return (self.stood < STANDS).then_some(0..0);
        }
        // Back at the start for the first picture after winding.
        let from = if self.since - dt < REWIND { 0.0 } else { was };
        self.at = from;
        self.at = (from + dt / STEP * self.pace()).min(self.last());
        Some(from as usize + 1..self.at as usize + 1)
    }

    /// The step before, the one after, and how far between them it is.
    pub(crate) fn between(&self) -> (&Play, &Play, f32) {
        let first = (self.at as usize).min(self.steps.len() - 2);
        let share = (self.at - first as f32).clamp(0.0, 1.0);
        (&self.steps[first], &self.steps[first + 1], share)
    }

    pub(crate) fn step(&self, index: usize) -> &Play {
        &self.steps[index]
    }
}
