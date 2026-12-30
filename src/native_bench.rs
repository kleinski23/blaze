//! Repeatable desktop counterpart to scripts/bench-farm.py, restricted to the dev save.
use bevy::{
    diagnostic::DiagnosticsStore, prelude::*, render::diagnostic::RenderDiagnosticsPlugin,
    window::PresentMode, winit::WinitSettings,
};

use crate::{farm::Farm, startup::Curtain};

pub(super) fn install(app: &mut App) {
    let has = |flag| std::env::args().any(|arg| arg == flag);
    if !has("--dev") || !has("--bench") {
        return;
    }
    let world = app.world_mut();
    let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
    let height = if has("--864p") { 864 } else { 1080 };
    window
        .resolution
        .set_physical_resolution(height * 16 / 9, height);
    window.present_mode = PresentMode::AutoNoVsync;
    window.focused = false;
    window.decorations = false;
    window.window_level = bevy::window::WindowLevel::AlwaysOnBottom;
    if has("--gpu-timings") && !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    app.insert_resource(WinitSettings::continuous())
        .add_systems(PreUpdate, benchmark_input.after(bevy::input::InputSystems))
        .add_systems(
            Last,
            sample
                .run_if(crate::startup::playing)
                .run_if(resource_exists::<Farm>),
        );
}

fn benchmark_input(
    curtain: Option<Res<Curtain>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
) {
    // A stray movement or camera shortcut would invalidate the timed scene.
    keys.reset_all();
    mouse.reset_all();
    if curtain.is_some() {
        keys.press(KeyCode::Enter);
    }
}

#[derive(Default)]
struct Run {
    elapsed: f64,
    frames: Vec<f64>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct SceneStats<'w, 's> {
    meshes: Query<'w, 's, Ref<'static, GlobalTransform>, With<Mesh3d>>,
    plants: Query<'w, 's, Ref<'static, Transform>, With<crate::world::Sway>>,
    diagnostics: Res<'w, DiagnosticsStore>,
}

fn sample(
    time: Res<Time<Real>>,
    mut farm: ResMut<Farm>,
    window: Single<&Window>,
    mut run: Local<Run>,
    mut exit: MessageWriter<AppExit>,
    stats: SceneStats,
) {
    let dt = time.delta_secs_f64();
    let warmup = if farm.close_view { 5.0 } else { 15.0 };
    if run.elapsed < warmup && run.elapsed + dt >= warmup {
        info!(
            "BENCH moving meshes {}/{}, swaying plants {}/{}",
            stats.meshes.iter().filter(|at| at.is_changed()).count(),
            stats.meshes.iter().len(),
            stats.plants.iter().filter(|at| at.is_changed()).count(),
            stats.plants.iter().len()
        );
    }
    if run.elapsed >= warmup {
        run.frames.push(dt * 1000.0);
    }
    run.elapsed += dt;
    if run.elapsed < warmup + 60.0 || run.frames.is_empty() {
        return;
    }
    let frames = &mut run.frames;
    frames.sort_unstable_by(f64::total_cmp);
    let fps = frames.len() as f64 * 1000.0 / frames.iter().sum::<f64>();
    let view = if farm.close_view { "close" } else { "wide" };
    info!(
        "BENCH {view} {}x{} {fps:.1} fps p50 {:.2} p95 {:.2} p99 {:.2} ms",
        window.physical_width(),
        window.physical_height(),
        percentile(frames, 50),
        percentile(frames, 95),
        percentile(frames, 99)
    );
    let mut passes: Vec<_> = stats
        .diagnostics
        .iter()
        .filter(|d| d.path().as_str().ends_with("elapsed_gpu"))
        .filter_map(|d| Some((d.path(), d.average()?)))
        .collect();
    passes.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
    for (path, ms) in passes.into_iter().take(5) {
        info!("BENCH {view} {} {ms:.2} ms", path.as_str());
    }
    if farm.close_view {
        exit.write(AppExit::Success);
    } else {
        farm.close_view = true;
        *run = Run::default();
    }
}

fn percentile(sorted: &[f64], percent: usize) -> f64 {
    sorted[(sorted.len() * percent).div_ceil(100) - 1]
}

#[cfg(test)]
mod tests {
    #[test]
    fn nearest_rank_matches_the_browser_probe() {
        let frames: Vec<_> = (1..=101).map(f64::from).collect();
        assert_eq!(super::percentile(&frames, 95), 96.0);
        assert_eq!(super::percentile(&frames, 99), 100.0);
    }
}
