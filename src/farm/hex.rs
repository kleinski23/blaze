//! The hex grid: pointy-top cells in rows, odd rows shifted half a cell east.

use bevy::math::{IVec2, Vec2};

/// Across the flats, which is also the step between cells of a row.
pub(crate) const WIDTH: f32 = 0.92;
/// The step between rows.
pub(crate) const ROW: f32 = WIDTH * 0.866_025_4;
/// Ways from a cell's middle to the middles of its six sides.
pub(crate) const SIDES: [Vec2; 6] = [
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

/// The cell across side `side` of `cell`, counted as [`SIDES`] are.
pub(crate) fn beside(cell: IVec2, side: usize) -> IVec2 {
    cell_at(center(cell) + SIDES[side % 6] * WIDTH)
}

/// Fences reach in twelve directions: the six sides (even numbers), and halfway between
/// them (odd), two rows or columns off, so that a run can also go square to another.
pub(crate) fn toward(cell: IVec2, direction: usize) -> IVec2 {
    let side = direction / 2;
    let next = beside(cell, side);
    if direction.is_multiple_of(2) {
        next
    } else {
        beside(next, side + 1)
    }
}

/// The way from a fence to the next one in `direction`.
pub(crate) fn run(direction: usize) -> Vec2 {
    let angle = direction as f32 * std::f32::consts::FRAC_PI_6;
    let length = if direction.is_multiple_of(2) {
        WIDTH
    } else {
        WIDTH * 3f32.sqrt()
    };
    Vec2::from_angle(angle) * length
}

/// The directions, one bit each, in which the fence on `cell` has another to join. It
/// only leaps a hex where one end has no fence at its side, or two rows would ladder.
pub(crate) fn links(cell: IVec2, fenced: impl Fn(IVec2) -> bool) -> u16 {
    let alone = |cell| (0..6).all(|side| !fenced(beside(cell, side)));
    (0..12)
        .filter(|&direction| {
            let next = toward(cell, direction);
            if !fenced(next) {
                return false;
            }
            let side = direction / 2;
            direction.is_multiple_of(2)
                || !fenced(beside(cell, side))
                    && !fenced(beside(cell, side + 1))
                    && (alone(cell) || alone(next))
        })
        .fold(0, |all, direction| all | 1 << direction)
}

/// The directions a fence shows rails in, given its links. An end runs straight on, and a
/// lone fence runs through side `lone`.
pub(crate) fn arms(links: u16, lone: usize) -> u16 {
    let through = |direction: usize| 1 << (direction % 12) | 1 << ((direction + 6) % 12);
    match links.count_ones() {
        0 => through(lone * 2),
        1 => through(links.trailing_zeros() as usize),
        _ => links,
    }
}

/// The hexes of a straight run from `from` towards `to`, in whichever of the twelve
/// directions comes closest.
pub(crate) fn line(from: IVec2, to: IVec2) -> Vec<IVec2> {
    let way = center(to) - center(from);
    let along = |direction: &usize| way.dot(run(*direction).normalize());
    let direction = (0..12)
        .max_by(|a, b| along(a).total_cmp(&along(b)))
        .unwrap_or_default();
    let steps = (along(&direction) / run(direction).length())
        .round()
        .max(0.0) as usize;
    std::iter::successors(Some(from), |&cell| Some(toward(cell, direction)))
        .take(steps.min(48) + 1)
        .collect()
}

/// How far `offset` is from a middle, counted in hexes: the half width of the smallest
/// hex that holds it.
pub(crate) fn reach(offset: Vec2) -> f32 {
    SIDES[..3]
        .iter()
        .map(|side| offset.dot(*side).abs())
        .fold(0.0, f32::max)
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
                // Just inside every side, and just past it in the neighbour.
                for side in SIDES {
                    let edge = center(cell) + side * WIDTH * 0.5;
                    assert_eq!(cell_at(edge - side * 0.01), cell);
                    assert_ne!(cell_at(edge + side * 0.01), cell);
                }
            }
        }
    }

    #[test]
    fn a_fence_reaches_for_its_neighbours() {
        assert_eq!(arms(0, 0), 1 | 1 << 6);
        assert_eq!(arms(1 << 3, 0), 1 << 3 | 1 << 9);
        assert_eq!(arms(1 | 1 << 4, 0), 1 | 1 << 4);
        for direction in 0..12 {
            let from = IVec2::new(-3, 5);
            let next = toward(from, direction);
            assert_eq!(toward(next, (direction + 6) % 12), from);
            assert!(center(next).abs_diff_eq(center(from) + run(direction), 1e-4));
        }
    }

    #[test]
    fn runs_go_square_to_each_other_and_parallel_rows_stay_apart() {
        let corner = IVec2::new(0, 0);
        let across = line(corner, IVec2::new(3, 0));
        let up = line(corner, IVec2::new(0, 4));
        assert_eq!(up, [0, 2, 4].map(|row| IVec2::new(0, row)));
        let fenced = |cell| across.contains(&cell) || up.contains(&cell);
        assert_eq!(links(corner, fenced), 1 | 1 << 3);
        let rows = |cell: IVec2| (cell.y == 0 || cell.y == 2) && (0..4).contains(&cell.x);
        assert_eq!(links(IVec2::new(1, 0), rows), 1 | 1 << 6);
    }

    #[test]
    fn six_neighbours_stand_the_same_distance_off() {
        for cell in [IVec2::new(2, 2), IVec2::new(-3, -3)] {
            for side in SIDES {
                let beside = center(cell) + side * WIDTH;
                assert!(center(cell_at(beside)).abs_diff_eq(beside, 1e-4));
                assert!((reach(side * WIDTH) - WIDTH).abs() < 1e-4);
            }
        }
    }
}
