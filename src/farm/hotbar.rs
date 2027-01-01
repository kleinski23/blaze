use super::{TOOL_KEYS, Tool};
use bevy::prelude::KeyCode;

/// The row on the screen, as the page keeps it on its bar.
#[cfg(not(target_arch = "wasm32"))]
static SHOWN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn show(row: [Option<usize>; 10]) {
    // Tests each have a farm of their own, and share this.
    if cfg!(test) {
        return;
    }
    let row = row.map(|tool| tool.map_or(String::new(), |tool| tool.to_string()));
    if let Ok(mut shown) = SHOWN.lock() {
        *shown = Some(row.join(","));
    }
}

pub(super) fn tool(key: KeyCode, fallback: Tool) -> Option<usize> {
    #[cfg(target_arch = "wasm32")]
    let row = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.get_element_by_id("seeds"))
        .and_then(|bar| bar.get_attribute("data-hotbar"));
    #[cfg(not(target_arch = "wasm32"))]
    let row = SHOWN.lock().ok().and_then(|row| row.clone());
    mapped_tool(key, fallback, row.as_deref())
}

fn mapped_tool(key: KeyCode, fallback: Tool, row: Option<&str>) -> Option<usize> {
    if let Some(row) = row
        && let Some(slot) = TOOL_KEYS[..10].iter().position(|(code, _)| *code == key)
    {
        return row
            .split(',')
            .nth(slot)?
            .parse::<usize>()
            .ok()
            .filter(|index| *index < Tool::ALL.len());
    }
    Some(Tool::index(fallback))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_select_from_the_visible_row() {
        let row = Some("8,11,12,13,14,,,,,0");
        assert_eq!(mapped_tool(KeyCode::Digit1, Tool::Hoe, row), Some(8));
        assert_eq!(mapped_tool(KeyCode::Digit0, Tool::Hoe, row), Some(0));
        assert_eq!(mapped_tool(KeyCode::Digit6, Tool::Hoe, row), None);
    }

    #[test]
    fn missing_layout_preserves_native_shortcuts() {
        assert_eq!(mapped_tool(KeyCode::Digit2, Tool::Water, None), Some(9));
        assert_eq!(mapped_tool(KeyCode::KeyJ, Tool::Hedge, Some("")), Some(14));
    }

    #[test]
    fn invalid_and_missing_slots_do_not_select_a_tool() {
        for row in ["999", "-1", "bad", ""] {
            assert_eq!(mapped_tool(KeyCode::Digit1, Tool::Hoe, Some(row)), None);
        }
        assert_eq!(mapped_tool(KeyCode::Digit0, Tool::Hoe, Some("1")), None);
    }
}
