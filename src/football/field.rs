//! The pitch's measurements, shared by the rules, the ball and the scenery. X runs along the
//! pitch toward the goal, Z across it toward the camera.

use bevy::math::Vec2;

/// From the middle of the pitch to the goal line, and to the boards along each side.
pub(crate) const HALF: Vec2 = Vec2::new(14.0, 9.0);
/// How much of each corner the boards cut off, so neither the ball nor a player is stuck there.
pub(crate) const CORNER: f32 = 2.4;
/// How high the boards stand. Any ball lower than this comes back into play.
pub(crate) const BOARDS: f32 = 0.55;
/// How high the wire over them goes. A ball that hits it is out, and drops.
pub(crate) const FENCE: f32 = 2.7;
/// Half the width of the goal, inside the posts.
pub(crate) const MOUTH: f32 = 2.1;
/// The underside of the crossbar.
pub(crate) const BAR: f32 = 1.95;
/// How far the net hangs behind the goal line, at the ground and at the crossbar.
pub(crate) const DEPTH: f32 = 1.3;
pub(crate) const ROOF: f32 = 0.7;
/// Half the thickness of the posts and the crossbar.
pub(crate) const POST: f32 = 0.06;

/// The middle of the goal line.
pub(crate) fn goal() -> Vec2 {
    Vec2::new(HALF.x, 0.0)
}

/// The boards, each as the way it faces and how far it stands from the middle. The first is the
/// one the goal is let into.
pub(crate) fn boards() -> [(Vec2, f32); 8] {
    let slant = std::f32::consts::FRAC_1_SQRT_2;
    let cut = (HALF.x + HALF.y - CORNER) * slant;
    [
        (Vec2::NEG_X, HALF.x),
        (Vec2::X, HALF.x),
        (Vec2::NEG_Y, HALF.y),
        (Vec2::Y, HALF.y),
        (Vec2::new(-slant, -slant), cut),
        (Vec2::new(-slant, slant), cut),
        (Vec2::new(slant, -slant), cut),
        (Vec2::new(slant, slant), cut),
    ]
}

/// Whether the boards that face this way are on the camera's side. There is no wire over those.
pub(crate) fn is_near(faces: Vec2) -> bool {
    faces.y < -0.1
}

/// Where someone at `at` stands once the boards have stopped them, `girth` from their middle.
pub(crate) fn keep_in(mut at: Vec2, girth: f32) -> Vec2 {
    for (faces, reach) in boards() {
        let gap = at.dot(faces) + reach - girth;
        if gap < 0.0 {
            at -= faces * gap;
        }
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boards_stop_a_walker_on_every_side() {
        for turn in 0..64 {
            let way = Vec2::from_angle(turn as f32 / 64.0 * std::f32::consts::TAU);
            let at = keep_in(way * 50.0, 0.3);
            for (faces, reach) in boards() {
                assert!(at.dot(faces) + reach > 0.299, "{at} is through a board");
            }
        }
        assert_eq!(keep_in(Vec2::new(3.0, -4.0), 0.3), Vec2::new(3.0, -4.0));
    }
}
