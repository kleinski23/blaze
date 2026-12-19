//! The optional frame monitor in the browser HUD. The page owns the switch (F3, the
//! Settings box, or `?stats`); this keeps the visible panel fed with real game frames.

#[cfg(target_arch = "wasm32")]
use bevy::{prelude::*, time::Real};

/// How often the readout refreshes, in seconds.
#[cfg(target_arch = "wasm32")]
const REFRESH: f64 = 0.5;
/// Frames kept for the 1% low: about two seconds at 60 fps.
#[cfg(any(target_arch = "wasm32", test))]
const HISTORY: usize = 120;

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
pub(crate) struct Monitor {
    frames: u32,
    seconds: f64,
    history: std::collections::VecDeque<f64>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Monitor {
    fn record(&mut self, delta: f64) {
        if !delta.is_finite() || delta <= 0.0 {
            return;
        }
        self.frames += 1;
        self.seconds += delta;
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back(delta);
    }

    fn low_fps(&self) -> f64 {
        let mut sorted: Vec<_> = self.history.iter().copied().collect();
        let slow_count = sorted.len().div_ceil(100);
        sorted.sort_unstable_by(|a, b| b.total_cmp(a));
        slow_count as f64 / sorted[..slow_count].iter().sum::<f64>()
    }
}

/// Counts real frames (not display refreshes) and writes the readout a few times a second.
#[cfg(target_arch = "wasm32")]
pub(crate) fn monitor(real: Res<Time<Real>>, mut state: Local<Monitor>) {
    let Some(doc) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(panel) = doc.get_element_by_id("farm-stats") else {
        return;
    };
    if doc.hidden() || panel.has_attribute("hidden") || panel.has_attribute("data-reset") {
        let _ = panel.remove_attribute("data-reset");
        *state = Monitor::default();
        return;
    }
    state.record(real.delta_secs_f64());
    if state.seconds < REFRESH {
        return;
    }
    let fps = f64::from(state.frames) / state.seconds;
    let frame_ms = state.seconds * 1000.0 / f64::from(state.frames);
    // The slowest 1% of the recent frames: a low number here means stutter, even at good FPS.
    let low_fps = state.low_fps();
    let level = if fps >= 50.0 {
        "good"
    } else if fps >= 30.0 {
        "ok"
    } else {
        "low"
    };
    if panel.get_attribute("data-level").as_deref() != Some(level) {
        let _ = panel.set_attribute("data-level", level);
    }
    for (id, text) in [
        ("stats-fps", format!("{fps:.0}")),
        ("stats-frame", format!("{frame_ms:.1} ms")),
        ("stats-low", format!("{low_fps:.0} fps")),
    ] {
        set(&doc, id, &text);
    }
    if let Some(canvas) = doc.get_element_by_id("yard")
        && let (Some(width), Some(height)) = (
            canvas.get_attribute("width"),
            canvas.get_attribute("height"),
        )
    {
        set(&doc, "stats-resolution", &format!("{width} × {height}"));
    }
    state.frames = 0;
    state.seconds = 0.0;
}

#[cfg(target_arch = "wasm32")]
fn set(doc: &web_sys::Document, id: &str, text: &str) {
    if let Some(element) = doc.get_element_by_id(id)
        && element.text_content().as_deref() != Some(text)
    {
        element.set_text_content(Some(text));
    }
}

/// Native runs have no page HUD to feed.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn monitor() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_retires_old_frames_after_the_window_is_full() {
        let mut state = Monitor::default();
        state.record(2.0);
        for _ in 0..HISTORY {
            state.record(0.02);
        }
        assert_eq!(state.history.len(), HISTORY);
        assert!((state.low_fps() - 50.0).abs() < 0.001);
    }

    #[test]
    fn foreground_stall_contributes_to_average_and_one_percent_low() {
        let mut state = Monitor::default();
        for _ in 0..119 {
            state.record(0.02);
        }
        state.record(2.0);
        assert_eq!(state.frames, 120);
        assert!(state.seconds > 4.0);
        assert!(state.low_fps() < 1.0);
    }
}
