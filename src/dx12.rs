use bevy::render::{
    RenderPlugin,
    settings::{Backends, Dx12Compiler, RenderCreation, WgpuFeatures, WgpuSettings},
};
use std::path::{Path, PathBuf};

pub fn renderer() -> RenderPlugin {
    let mut plugin = RenderPlugin::default();
    let RenderCreation::Automatic(settings) = &mut plugin.render_creation else {
        return plugin;
    };
    if std::env::var_os("WGPU_SETTINGS_PRIO").is_none() {
        tune_draws(settings);
    }
    if std::env::var_os("WGPU_DX12_COMPILER").is_none()
        && matches!(settings.dx12_shader_compiler, Dx12Compiler::Fxc)
        && let Ok(exe) = std::env::current_exe()
        && let Some(path) = compiler_path(&exe, Path::is_file)
        && let Some(dxc_path) = path.to_str()
    {
        settings.dx12_shader_compiler = Dx12Compiler::DynamicDxc {
            dxc_path: dxc_path.to_owned(),
        };
    }
    plugin
}

fn tune_draws(settings: &mut WgpuSettings) {
    if settings.backends == Some(Backends::DX12) {
        // Keep full adapter limits while selecting Bevy's direct draw path.
        *settings.disabled_features.get_or_insert_default() |=
            WgpuFeatures::INDIRECT_FIRST_INSTANCE;
    }
}

fn compiler_path(exe: &Path, exists: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    let beside = exe.with_file_name("dxcompiler.dll");
    if exists(&beside) {
        return Some(beside);
    }
    // Only local Cargo builds may reuse the desktop development dependency.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !exe.starts_with(root.join("target")) {
        return None;
    }
    let local = root.join("desktop/node_modules/electron/dist/dxcompiler.dll");
    exists(&local).then_some(local)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_tune_explicit_dx12() {
        for backend in [Backends::DX12, Backends::VULKAN, Backends::PRIMARY] {
            let mut settings = WgpuSettings {
                backends: Some(backend),
                ..Default::default()
            };
            tune_draws(&mut settings);
            assert_eq!(
                settings
                    .disabled_features
                    .unwrap_or_default()
                    .contains(WgpuFeatures::INDIRECT_FIRST_INSTANCE),
                backend == Backends::DX12
            );
        }
    }

    #[test]
    fn prefer_packaged_compiler_and_limit_electron_to_local_builds() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let exe = root.join("target/release/bevy-horde.exe");
        let local = root.join("desktop/node_modules/electron/dist/dxcompiler.dll");
        assert_eq!(
            compiler_path(&exe, |_| true),
            Some(exe.with_file_name("dxcompiler.dll"))
        );
        assert_eq!(compiler_path(&exe, |p| p == local), Some(local.clone()));
        assert_eq!(compiler_path(&exe, |_| false), None);
        assert_eq!(
            compiler_path(&root.join("installed/game.exe"), |p| p == local),
            None
        );
    }
}
