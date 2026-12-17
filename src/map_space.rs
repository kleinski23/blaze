//! Coordinate conversion for Horde's native map catalog and GAT grid.

use bevy::math::{UVec2, Vec2, Vec3};

/// One native map cell spans one Bevy world meter.
pub const HORDE_PIXELS_PER_METER: f32 = 35.0;
/// Native GLB and raw GAT height coordinates use five source units per cell.
pub const NATIVE_MODEL_SCALE: f32 = 0.2;

/// Horde's planar X/Y becomes Bevy X/Z. Elevation is already in Y-up meters.
pub fn horde_pixels_to_world(pixels: Vec2, elevation: f32) -> Vec3 {
    Vec3::new(
        pixels.x / HORDE_PIXELS_PER_METER,
        elevation,
        pixels.y / HORDE_PIXELS_PER_METER,
    )
}

#[derive(Clone, Copy)]
pub struct NativeMapSpace {
    size: UVec2,
}

impl NativeMapSpace {
    pub fn new(size: UVec2) -> Option<Self> {
        (size.min_element() > 0).then_some(Self { size })
    }

    /// Returns the center of a raw GAT cell on the horizontal world plane as X/Z.
    /// GAT rows increase northward. Bevy Z increases southward.
    pub fn gat_cell_center(self, cell: UVec2) -> Option<Vec2> {
        if cell.x >= self.size.x || cell.y >= self.size.y {
            return None;
        }
        let southward_row = self.size.y - 1 - cell.y;
        Some(
            Vec2::new(cell.x as f32, southward_row as f32) + Vec2::splat(0.5)
                - self.size.as_vec2() * 0.5,
        )
    }

    /// Returns the raw GAT cell containing world X/Z, including north and west
    /// edges and excluding south and east edges.
    pub fn gat_cell_at(self, horizontal: Vec2) -> Option<UVec2> {
        let grid = (horizontal + self.size.as_vec2() * 0.5).floor();
        if !grid.is_finite()
            || grid.min_element() < 0.0
            || grid.x >= self.size.x as f32
            || grid.y >= self.size.y as f32
        {
            return None;
        }
        let grid = grid.as_uvec2();
        Some(UVec2::new(grid.x, self.size.y - 1 - grid.y))
    }
}

/// Converts stored GAT heights to Y-up meters in NW, NE, SW, SE order.
pub fn gat_corner_elevations(raw: [f32; 4]) -> Option<[f32; 4]> {
    if !raw.iter().all(|height| height.is_finite()) {
        return None;
    }
    let [sw, se, nw, ne] = raw;
    Some([nw, ne, sw, se].map(|height| -height * NATIVE_MODEL_SCALE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_with_current_prontera_cells_and_horde_render_positions() {
        // Values from Horde's parseNativeGat and nativeCellPosition for catalog v1.
        let map = NativeMapSpace::new(UVec2::new(312, 392)).unwrap();
        for (raw, pixel, raw_heights, elevation) in [
            ([156, 195], [17.5, 17.5], [1.0; 4], [-0.2; 4]),
            ([157, 195], [52.5, 17.5], [1.0; 4], [-0.2; 4]),
            ([156, 196], [17.5, -17.5], [1.0; 4], [-0.2; 4]),
            (
                [214, 340],
                [2047.5, -5057.5],
                [0.0, -1.0, 0.0, 0.0],
                [0.0, 0.0, 0.0, 0.2],
            ),
            ([0, 391], [-5442.5, -6842.5], [0.0; 4], [0.0; 4]),
            ([311, 0], [5442.5, 6842.5], [0.0; 4], [0.0; 4]),
        ] {
            let cell = UVec2::from(raw);
            let horizontal = map.gat_cell_center(cell).unwrap();
            assert_eq!(map.gat_cell_at(horizontal), Some(cell));
            let world = horde_pixels_to_world(Vec2::from(pixel), elevation[3]);
            assert_eq!(Vec2::new(world.x, world.z), horizontal);
            assert_eq!(world.y, elevation[3]);
            assert_eq!(gat_corner_elevations(raw_heights), Some(elevation));
        }
    }

    #[test]
    fn treats_map_edges_as_half_open_and_rejects_invalid_coordinates() {
        let map = NativeMapSpace::new(UVec2::new(3, 5)).unwrap();
        assert_eq!(map.gat_cell_center(UVec2::new(1, 2)), Some(Vec2::ZERO));
        assert_eq!(
            map.gat_cell_at(Vec2::new(-1.5, -2.5)),
            Some(UVec2::new(0, 4))
        );
        assert_eq!(
            map.gat_cell_at(Vec2::new(1.499, 2.499)),
            Some(UVec2::new(2, 0))
        );
        for outside in [
            Vec2::new(1.5, 0.0),
            Vec2::new(0.0, 2.5),
            Vec2::new(-1.501, 0.0),
            Vec2::new(0.0, -2.501),
            Vec2::new(f32::NAN, 0.0),
            Vec2::splat(f32::INFINITY),
        ] {
            assert_eq!(map.gat_cell_at(outside), None);
        }
        assert_eq!(map.gat_cell_center(UVec2::new(3, 0)), None);
        assert_eq!(map.gat_cell_center(UVec2::new(0, 5)), None);
        assert!(NativeMapSpace::new(UVec2::new(0, 5)).is_none());
        assert_eq!(gat_corner_elevations([f32::NAN; 4]), None);
    }
}
