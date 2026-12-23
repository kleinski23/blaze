//! Low graphics, for slow machines. It is chosen before the game starts and holds until it
//! closes. Everything it trims asks `low()`, so Full draws exactly what it did without it.

use std::sync::OnceLock;

/// Whether this run draws the lighter farm: `data-graphics="low"` on the page, or
/// `ORCHARD_GRAPHICS=low` for a native run.
pub(crate) fn low() -> bool {
    static LOW: OnceLock<bool> = OnceLock::new();
    *LOW.get_or_init(chosen)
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
