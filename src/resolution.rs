//! Optional window render scale. Browser UI stays at its CSS size.
#[cfg(target_arch = "wasm32")]
use bevy::window::PrimaryWindow;
use bevy::{anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening, prelude::*};

/// Apply to every farm camera, including cameras created when changing areas.
/// Removing the component while disabled avoids running the sharpening pass.
pub(crate) fn sharpen(
    #[cfg(not(target_arch = "wasm32"))] settings: Res<crate::desktop_settings::Settings>,
    mut commands: Commands,
    cameras: Query<(Entity, Has<ContrastAdaptiveSharpening>), With<crate::world::YardCamera>>,
) {
    #[cfg(target_arch = "wasm32")]
    let enabled = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|root| root.get_attribute("data-sharpen"))
        .is_some_and(|value| value == "on");
    #[cfg(not(target_arch = "wasm32"))]
    let enabled = settings.sharpen;
    for (entity, present) in &cameras {
        if enabled && !present {
            commands.entity(entity).insert(ContrastAdaptiveSharpening {
                sharpening_strength: 0.35,
                ..default()
            });
        } else if !enabled && present {
            commands
                .entity(entity)
                .remove::<ContrastAdaptiveSharpening>();
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
pub(crate) struct Adaptive {
    seconds: f32,
    frames: u32,
    scale: f32,
    /// Whether the last frame took longer than a tenth of a second.
    slow: bool,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Adaptive {
    fn sample(&mut self, dt: f32) -> f32 {
        if self.scale == 0.0 {
            self.scale = 1.0;
        }
        // Ignore suspended tabs and loading stalls. Changes are intentionally slow.
        if !dt.is_finite() || dt <= 0.0 || dt > 1.0 {
            return self.scale;
        }
        // One long frame is a stall. One after another is a device that needs the help most.
        let stall = dt > 0.1 && !self.slow;
        self.slow = dt > 0.1;
        if stall {
            return self.scale;
        }
        self.seconds += dt;
        self.frames += 1;
        if self.seconds >= 3.0 {
            let average = self.seconds / self.frames as f32;
            if average > 0.050 {
                // Far too slow: get there in half the time.
                self.scale = (self.scale - 0.10).max(0.5);
            } else if average > 0.020 {
                self.scale = (self.scale - 0.05).max(0.5);
            } else if average < 0.017 {
                self.scale = (self.scale + 0.05).min(1.0);
            }
            self.seconds = 0.0;
            self.frames = 0;
        }
        self.scale
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn apply(
    time: Res<Time<bevy::time::Real>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut adaptive: Local<Adaptive>,
    mut previous: Local<String>,
    mut warmup: Local<f32>,
) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if document.hidden() {
        *adaptive = Adaptive::default();
        *warmup = 5.0;
        return;
    }
    let Some(root) = document.document_element() else {
        return;
    };
    let mode = root
        .get_attribute("data-render-scale")
        .unwrap_or_else(|| "1".into());
    if *previous != mode {
        *adaptive = Adaptive::default();
        *warmup = 5.0;
        *previous = mode.clone();
    }
    let scale = if mode == "auto" {
        *warmup = (*warmup - time.delta_secs().min(0.1)).max(0.0);
        if *warmup > 0.0 {
            1.0
        } else {
            adaptive.sample(time.delta_secs())
        }
    } else {
        mode.parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
            .unwrap_or(1.0)
            .clamp(0.5, 1.0)
    };
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let actual_scale = format!("{scale:.3}");
    if root.get_attribute("data-effective-render-scale").as_deref() != Some(&actual_scale) {
        let _ = root.set_attribute("data-effective-render-scale", &actual_scale);
    }
    let desired = window.resolution.base_scale_factor() * scale;
    if (window.resolution.scale_factor() - desired).abs() > 0.001 {
        let width = window.width();
        let height = window.height();
        window.resolution.set_scale_factor_override(Some(desired));
        window.resolution.set(width, height);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_deltas_do_not_poison_the_sampling_window() {
        let mut state = Adaptive::default();
        for dt in [f32::NAN, f32::INFINITY, -1.0, 0.0, 0.2] {
            assert_eq!(state.sample(dt), 1.0);
        }
        assert_eq!(state.frames, 0);
        assert_eq!(state.seconds, 0.0);
        for _ in 0..125 {
            state.sample(0.025);
        }
        assert!((state.scale - 0.95).abs() < 0.001);
    }

    #[test]
    fn a_device_below_ten_frames_a_second_gets_a_lower_scale() {
        let mut state = Adaptive::default();
        for _ in 0..60 {
            state.sample(0.4);
        }
        assert_eq!(state.scale, 0.5);
        // Stalls between smooth frames still change nothing.
        let mut state = Adaptive::default();
        for _ in 0..1000 {
            state.sample(0.016);
            assert_eq!(state.sample(0.4), 1.0);
        }
    }

    #[test]
    fn steady_frames_in_the_neutral_band_do_not_change_scale() {
        let mut state = Adaptive {
            scale: 0.75,
            ..default()
        };
        for _ in 0..1000 {
            assert_eq!(state.sample(0.0185), 0.75);
        }
    }
    #[test]
    fn slow_frames_reduce_scale_but_stalls_are_ignored() {
        let mut state = Adaptive::default();
        assert_eq!(state.sample(2.0), 1.0);
        for _ in 0..125 {
            state.sample(0.025);
        }
        assert!((state.scale - 0.95).abs() < 0.001);
        for _ in 0..10000 {
            state.sample(0.025);
        }
        assert_eq!(state.scale, 0.5);
        for _ in 0..10000 {
            state.sample(0.016);
        }
        assert_eq!(state.scale, 1.0);
    }
}
