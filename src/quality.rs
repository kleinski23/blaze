//! Low graphics, for slow machines. It is chosen before the game starts and holds until it
//! closes. Everything it trims asks `low()`, so Full draws exactly what it did without it.

use std::sync::OnceLock;

use bevy::render::render_resource::RenderPipelineDescriptor;

/// Whether this run draws the lighter farm: `data-graphics="low"` on the page, or
/// `ORCHARD_GRAPHICS=low` for a native run.
pub(crate) fn low() -> bool {
    static LOW: OnceLock<bool> = OnceLock::new();
    *LOW.get_or_init(chosen)
}

/// Has a material's shaders built with their cheaper parts in Low. Full's are untouched.
pub(crate) fn lighten(descriptor: &mut RenderPipelineDescriptor) {
    if !low() {
        return;
    }
    descriptor.vertex.shader_defs.push("LOW_GRAPHICS".into());
    if let Some(fragment) = &mut descriptor.fragment {
        fragment.shader_defs.push("LOW_GRAPHICS".into());
    }
}

#[cfg(target_arch = "wasm32")]
fn chosen() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
        .and_then(|page| page.get_attribute("data-graphics"))
        .is_some_and(|choice| choice == "low")
}

#[cfg(not(target_arch = "wasm32"))]
fn chosen() -> bool {
    std::env::var("ORCHARD_GRAPHICS").is_ok_and(|choice| choice == "low")
}
