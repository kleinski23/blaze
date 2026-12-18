//! The hex floor of custom worlds built in the workspace editor: pointy-top cells in rows,
//! odd rows shifted half a cell east. The farm itself is on [`super::grid`].

use bevy::math::{IVec2, Vec2};

/// Across the flats, which is also the step between cells of a row.
pub(crate) const WIDTH: f32 = 0.92;
/// The step between rows.
const ROW: f32 = WIDTH * 0.866_025_4;
/// Ways from a cell's middle to the middles of its six sides.
const SIDES: [Vec2; 6] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(0.5, 0.866_025_4),
    Vec2::new(-0.5, 0.866_025_4),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-0.5, -0.866_025_4),
    Vec2::new(0.5, -0.866_025_4),
];

/// The middle of the cell at `(column, row)`, cell zero being at the origin.
pub(crate) fn center(cell: IVec2) -> Vec2 {
    let shift = 0.5 * cell.y.rem_euclid(2) as f32;
    Vec2::new((cell.x as f32 + shift) * WIDTH, cell.y as f32 * ROW)
}

/// The cell holding `at`, measured from the middle of cell zero.
pub(crate) fn cell_at(at: Vec2) -> IVec2 {
    let guess = (at.y / ROW).round() as i32;
    let nearest = |row: i32| {
        let shift = 0.5 * row.rem_euclid(2) as f32;
        IVec2::new((at.x / WIDTH - shift).round() as i32, row)
    };
    [guess - 1, guess, guess + 1]
        .map(nearest)
        .into_iter()
        .min_by(|a, b| {
            center(*a)
                .distance_squared(at)
                .total_cmp(&center(*b).distance_squared(at))
        })
        .unwrap_or_default()
}

/// The cell across side `side` of `cell`.
pub(crate) fn beside(cell: IVec2, side: usize) -> IVec2 {
    cell_at(center(cell) + SIDES[side % 6] * WIDTH)
}
