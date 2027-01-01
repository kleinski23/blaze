//! What the farmer says: action messages and "+3 Sour Diesel".

use bevy::prelude::*;

use super::{Burst, Farm, Tool};
use crate::{character::Player, world::YardCamera};

/// Metres from the farmer's feet to the clear air above their hat where words float.
const OVERHEAD: f32 = 2.45 * crate::character::SIZE;
/// The same, over a fish held up.
const OVER_CATCH: f32 = 2.8 * crate::character::SIZE;

pub(crate) fn announce(farm: Res<Farm>, burst: Res<Burst>) {
    let text = if let Some(coins) = burst.sale {
        format!("+{coins} coins")
    } else if let Some((tool, bed)) = burst.job {
        match tool {
            Tool::Hoe if !farm.plots[bed].tilled => farm.message.into(),
            Tool::Irrigator | Tool::Mulch | Tool::Flowers | Tool::Hedge => farm.message.into(),
            Tool::Hoe => "Tilled".into(),
            Tool::Seed(_) => "Planted".into(),
            Tool::Water => "Watered".into(),
            Tool::Harvest => format!("+{} {}", farm.picked_plants, farm.picked_crop.name()),
        }
    } else {
        return;
    };
    show(&text);
}

/// Keeps the speech bubble over the farmer's head.
pub(crate) fn follow_farmer(
    farm: Res<Farm>,
    time: Res<Time>,
    farmer: Query<&GlobalTransform, With<Player>>,
    cameras: Query<(&Camera, &GlobalTransform), With<YardCamera>>,
) {
    let (Ok(farmer), Ok((camera, camera_transform))) = (farmer.single(), cameras.single()) else {
        return;
    };
    let height = if farm.showing_catch(time.elapsed_secs()) {
        OVER_CATCH
    } else {
        OVERHEAD
    };
    let head = farmer.translation() + Vec3::Y * height;
    // A share of the view rather than pixels, which the page may scale differently.
    if let Ok(screen) = camera.world_to_viewport(camera_transform, head)
        && let Some(view) = camera.logical_viewport_size()
    {
        place(screen / view * 100.0);
    }
}

/// Floats a line in the bubble over the farmer.
pub(crate) fn say(text: &str) {
    show(text);
}

#[cfg(target_arch = "wasm32")]
fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
}

#[cfg(target_arch = "wasm32")]
fn show(text: &str) {
    if let Some(element) = element("farm-reward") {
        // A fresh element each time, so the rise animation starts over. The text is made of
        // strain names, numbers and game messages, never anything typed by a player.
        element.set_inner_html(&format!("<span class=\"reward\">{text}</span>"));
    }
}

#[cfg(target_arch = "wasm32")]
fn place(at: Vec2) {
    // The page keeps the bubble on screen; see `#farm-speech`.
    if let Some(element) = element("farm-speech") {
        let _ = element.set_attribute("style", &format!("--x:{:.2}%;--y:{:.2}%", at.x, at.y));
    }
}

/// What is still to be put in the corner log, and where over the farmer their words go, as
/// shares of the view.
#[cfg(not(target_arch = "wasm32"))]
static SAID: std::sync::Mutex<(Vec<String>, Vec2)> =
    std::sync::Mutex::new((Vec::new(), Vec2::ZERO));

#[cfg(not(target_arch = "wasm32"))]
fn show(text: &str) {
    if let Ok(mut said) = SAID.lock() {
        said.0.push(text.to_owned());
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn place(at: Vec2) {
    if let Ok(mut said) = SAID.lock() {
        said.1 = at;
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn said() -> Vec<String> {
    SAID.lock()
        .map(|mut said| std::mem::take(&mut said.0))
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn over() -> Vec2 {
    SAID.lock().map(|said| said.1).unwrap_or_default()
}
