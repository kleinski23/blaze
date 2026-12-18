//! The square grid: cells in straight rows and columns, joined along sides and corners.
//!
//! Rows keep the pitch the earlier hex grid had, so nothing saved by cell moves more than a
//! quarter of a cell.

use bevy::math::{IVec2, Vec2};

/// The step between cells of a row.
pub(crate) const WIDTH: f32 = 0.92;
/// The step between rows.
pub(crate) const ROW: f32 = WIDTH * 0.866_025_4;
/// The step to the next cell, across and down.
pub(crate) const SIZE: Vec2 = Vec2::new(WIDTH, ROW);
/// Ways from a cell's middle to the middles of its four sides: east, south, west, north.
pub(crate) const SIDES: [Vec2; 4] = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y];
/// The eight neighbours, clockwise from the east: sides even, corners odd.
const STEPS: [IVec2; 8] = [
    IVec2::new(1, 0),
    IVec2::new(1, 1),
    IVec2::new(0, 1),
    IVec2::new(-1, 1),
    IVec2::new(-1, 0),
    IVec2::new(-1, -1),
    IVec2::new(0, -1),
    IVec2::new(1, -1),
];
/// Cell zero stands a quarter in from the origin, between where hex rows used to shift.
const INSET: f32 = 0.25;

/// The middle of the cell at `(column, row)`.
pub(crate) fn center(cell: IVec2) -> Vec2 {
    (cell.as_vec2() + Vec2::new(INSET, 0.0)) * SIZE
}

/// The cell holding `at`.
pub(crate) fn cell_at(at: Vec2) -> IVec2 {
    (at / SIZE - Vec2::new(INSET, 0.0)).round().as_ivec2()
}

/// The cell across side `side` of `cell`, counted as [`SIDES`] are.
pub(crate) fn beside(cell: IVec2, side: usize) -> IVec2 {
    cell + STEPS[side % 4 * 2]
}

/// The cells touching `cell`, along its sides and at its corners.
pub(crate) fn around(cell: IVec2) -> [IVec2; 8] {
    STEPS.map(|step| cell + step)
}

/// The neighbour in one of the eight directions.
pub(crate) fn toward(cell: IVec2, direction: usize) -> IVec2 {
    cell + STEPS[direction % 8]
}

/// The way from a cell to its neighbour in `direction`.
pub(crate) fn run(direction: usize) -> Vec2 {
    STEPS[direction % 8].as_vec2() * SIZE
}

/// The directions, one bit each, in which the fence on `cell` has another to join. It only
/// cuts a corner where neither side of that corner is fenced, or a turn would be doubled.
pub(crate) fn links(cell: IVec2, fenced: impl Fn(IVec2) -> bool) -> u16 {
    (0..8)
        .filter(|&direction| {
            let side = direction / 2;
            fenced(toward(cell, direction))
                && (direction.is_multiple_of(2)
                    || !fenced(beside(cell, side)) && !fenced(beside(cell, side + 1)))
        })
        .fold(0, |all, direction| all | 1 << direction)
}

/// The directions a fence shows rails in, given its links. An end runs straight on, and a
/// lone fence runs through side `lone`.
pub(crate) fn arms(links: u16, lone: usize) -> u16 {
    let through = |direction: usize| 1 << (direction % 8) | 1 << ((direction + 4) % 8);
    match links.count_ones() {
        0 => through(lone * 2),
        1 => through(links.trailing_zeros() as usize),
        _ => links,
    }
}

/// The cells of a straight run from `from` towards `to`, in whichever of the eight
/// directions comes closest.
pub(crate) fn line(from: IVec2, to: IVec2) -> Vec<IVec2> {
    let way = center(to) - center(from);
    let along = |direction: &usize| way.dot(run(*direction).normalize());
    let direction = (0..8)
        .max_by(|a, b| along(a).total_cmp(&along(b)))
        .unwrap_or_default();
    let steps = (along(&direction) / run(direction).length())
        .round()
        .max(0.0) as usize;
    std::iter::successors(Some(from), |&cell| Some(toward(cell, direction)))
        .take(steps.min(48) + 1)
        .collect()
}

/// How far `offset` is from a middle: the half width of the smallest cell that holds it.
pub(crate) fn reach(offset: Vec2) -> f32 {
    offset.x.abs().max(offset.y.abs() * WIDTH / ROW)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_belongs_to_the_cell_it_is_in() {
        for row in -5..=13 {
            for column in -11..=5 {
                let cell = IVec2::new(column, row);
                assert_eq!(cell_at(center(cell)), cell);
                for side in SIDES {
                    let edge = center(cell) + side * SIZE / 2.0;
                    assert_eq!(cell_at(edge - side * 0.01), cell);
                    assert_ne!(cell_at(edge + side * 0.01), cell);
                }
            }
        }
    }

    #[test]
    fn a_fence_reaches_for_its_neighbours() {
        assert_eq!(arms(0, 0), 1 | 1 << 4);
        assert_eq!(arms(1 << 3, 0), 1 << 3 | 1 << 7);
        assert_eq!(arms(1 | 1 << 2, 0), 1 | 1 << 2);
        for direction in 0..8 {
            let from = IVec2::new(-3, 5);
            let next = toward(from, direction);
            assert_eq!(toward(next, (direction + 4) % 8), from);
            assert!(center(next).abs_diff_eq(center(from) + run(direction), 1e-4));
        }
    }

    #[test]
    fn a_corner_is_cut_only_where_nothing_fills_it() {
        let corner = IVec2::ZERO;
        let turn = [corner, IVec2::new(1, 0), IVec2::new(0, 1)];
        assert_eq!(links(corner, |cell| turn.contains(&cell)), 1 | 1 << 2);
        assert_eq!(links(turn[1], |cell| turn.contains(&cell)), 1 << 4);
        let slant = [corner, IVec2::new(1, 1)];
        assert_eq!(links(corner, |cell| slant.contains(&cell)), 1 << 1);
    }
}
