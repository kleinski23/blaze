//! The colour grade over the finished picture: a handful of pastel palettes to choose from
//! in Settings. Each pulls the world's colours toward its own five, tints the shadows and
//! highlights and lifts the blacks. The HUD is the page's, and keeps its own colours.

use bevy::{
    core_pipeline::{
        Core3d, Core3dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::tonemapping,
    },
    ecs::{schedule::ScheduleConfigs, system::BoxedSystem},
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use crate::world::YardCamera;

/// A palette, deepest first: shadow, cool, leaf, warm and light; then how hard it pulls
/// hues, how rich it stays and how far the blacks are lifted.
pub(crate) struct Palette {
    /// What the page calls it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) name: &'static str,
    swatches: [u32; 5],
    pull: f32,
    saturation: f32,
    lift: f32,
}

const fn palette(
    name: &'static str,
    swatches: [u32; 5],
    pull: f32,
    saturation: f32,
    lift: f32,
) -> Palette {
    Palette {
        name,
        swatches,
        pull,
        saturation,
        lift,
    }
}

/// In the order the page lists them, after "Original".
#[rustfmt::skip]
pub(crate) const PALETTES: [Palette; 10] = [
    palette("Pencil Box", [0x3C3150, 0x4C8494, 0x9FA381, 0xD35A62, 0xE3D5A8], 0.55, 0.92, 0.14),
    palette("Dusty Rose", [0x4A3044, 0x7C7A9E, 0x9DA08A, 0xC9707A, 0xF2D9D0], 0.55, 0.86, 0.17),
    palette("Sage Meadow", [0x2F3F3A, 0x6F9A94, 0x93AD7A, 0xC9A06A, 0xEEE9C8], 0.50, 0.86, 0.12),
    palette("Apricot Cream", [0x5A3A3E, 0x7FA3A8, 0xB3AD72, 0xE39A66, 0xFCE8C4], 0.50, 0.95, 0.16),
    palette("Lavender Dusk", [0x3A2F5C, 0x7C86C4, 0x8FA9A0, 0xC58BB5, 0xEFE0F2], 0.60, 0.90, 0.15),
    palette("Sea Glass", [0x1F3D4C, 0x4F9DA6, 0x8DBFA6, 0xD8967E, 0xE6F2E4], 0.55, 0.90, 0.13),
    palette("Peach Sorbet", [0x6A3F55, 0x8FB8CC, 0xB7C58A, 0xF08F84, 0xFFF0D6], 0.55, 1.00, 0.20),
    palette("Misty Blue", [0x2E3A55, 0x7C9FC0, 0x8FA79C, 0xC79C8E, 0xE4ECF2], 0.60, 0.74, 0.18),
    palette("Terracotta Clay", [0x45292C, 0x5E8287, 0x97945F, 0xBE6A4C, 0xF0D7A8], 0.55, 0.90, 0.09),
    palette("Plum Twilight", [0x2A1F3D, 0x5D5A86, 0x6E9488, 0xB0607C, 0xE8C9C0], 0.60, 0.94, 0.08),
];

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Grade {
    swatches: [Vec4; 5],
    /// x: hue pull. y: saturation. z: black lift. w: how dark the corners fall.
    mix: Vec4,
}

/// How dark the corners of the picture fall, 0 to 1. The clock sets it: light by day, deeper
/// at night, when the eye settles on the lamps.
#[derive(Resource)]
pub(crate) struct Vignette(pub(crate) f32);

impl FullscreenMaterial for Grade {
    fn fragment_shader() -> ShaderRef {
        "shaders/grade.wesl".into()
    }

    // After tone mapping, so it works on the colours as they are seen.
    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }

    fn schedule() -> impl bevy::ecs::schedule::ScheduleLabel + Clone {
        Core3d
    }
}

impl Grade {
    /// The game's own colours: greys that pull nothing, so only the vignette shows.
    fn plain() -> Self {
        Self {
            swatches: [Vec4::new(0.5, 0.5, 0.5, 1.0); 5],
            mix: Vec4::new(0.0, 1.0, 0.0, 0.0),
        }
    }

    fn of(palette: &Palette) -> Self {
        Self {
            swatches: palette.swatches.map(|rgb| {
                let channel = |shift: u32| ((rgb >> shift) & 0xFF) as f32 / 255.0;
                Vec4::new(channel(16), channel(8), channel(0), 1.0)
            }),
            mix: Vec4::new(palette.pull, palette.saturation, palette.lift, 0.0),
        }
    }
}

/// The grade picked on the page: 0 is the game's own colours.
fn chosen() -> usize {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-grade"))
        .and_then(|choice| choice.parse().ok())
        .unwrap_or(0);
    // Natively there is no Settings panel; the choice comes from the environment.
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var("ORCHARD_GRADE")
        .ok()
        .and_then(|choice| choice.parse().ok())
        .unwrap_or(0)
}

fn apply(
    mut commands: Commands,
    mut cameras: Query<(Entity, Option<&mut Grade>), With<YardCamera>>,
    vignette: Res<Vignette>,
    mut shown: Local<Option<usize>>,
) {
    let choice = chosen();
    for (camera, graded) in &mut cameras {
        let mut wanted = choice
            .checked_sub(1)
            .and_then(|index| PALETTES.get(index))
            .map_or_else(Grade::plain, Grade::of);
        wanted.mix.w = vignette.0;
        match graded {
            None => {
                commands.entity(camera).insert(wanted);
            }
            Some(mut graded) if *shown != Some(choice) || graded.mix.w != vignette.0 => {
                *graded = wanted;
            }
            Some(_) => (),
        }
    }
    *shown = Some(choice);
}

pub(crate) struct GradePlugin;

impl Plugin for GradePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Vignette(0.12))
            .add_plugins(FullscreenMaterialPlugin::<Grade>::default())
            .add_systems(Update, apply);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_panel_lists_every_palette_in_order_with_its_colours() {
        let page = std::fs::read_to_string("web/index.html").unwrap();
        let mut from = 0;
        for palette in PALETTES {
            let row = format!(
                "[\"{}\", \"{}\"]",
                palette.name,
                palette.swatches.map(|rgb| format!("{rgb:06X}")).join(" ")
            );
            from += page[from..]
                .find(&row)
                .unwrap_or_else(|| panic!("missing {row}"));
        }
    }
}
