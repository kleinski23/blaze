//! Sunken floors in the farmhouse: where their steps and built-in benches are, how far down the
//! farmer stands in one, and the hole cut in the boards for it.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};

use super::{
    Farm,
    catalogue::Layer,
    home::{FARM, Layout, Piece, TILE},
};

/// How far down the floor of one lies, as in `scripts/model-rooms.py`.
pub(super) const DEPTH: f32 = 0.5;
/// How high the cushions of a built-in bench are above that.
const BENCH: f32 = 0.37;
/// The one without benches, to be furnished.
const BARE: &str = "sunken-floor";

/// A sunken floor, set down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pit {
    corner: IVec2,
    span: IVec2,
    /// The side its steps come down from.
    front: IVec2,
    benches: bool,
}

impl Pit {
    pub(super) fn of(piece: Piece) -> Option<Self> {
        let entry = piece.item.entry();
        (entry.layer == Layer::Pit).then(|| Self {
            corner: piece.cell(),
            span: piece.span(),
            front: [IVec2::Y, IVec2::X, IVec2::NEG_Y, IVec2::NEG_X]
                [usize::from(piece.quarter() % 4)],
            benches: entry.key != BARE,
        })
    }

    pub(super) fn holds(self, cell: IVec2) -> bool {
        let at = cell - self.corner;
        at.cmpge(IVec2::ZERO).all() && at.cmplt(self.span).all()
    }

    fn cells(self) -> impl Iterator<Item = IVec2> {
        (0..self.span.y)
            .flat_map(move |z| (0..self.span.x).map(move |x| self.corner + IVec2::new(x, z)))
    }

    /// How far a tile is toward the front and to the side of the middle, in half tiles, and how
    /// far the outermost ones are.
    fn off(self, cell: IVec2) -> (IVec2, IVec2) {
        let side = self.front.perp();
        let from = (cell - self.corner) * 2 + 1 - self.span;
        let reach = |way: IVec2| self.span.dot(way).abs() - 1;
        (
            IVec2::new(from.dot(self.front), from.dot(side)),
            IVec2::new(reach(self.front), reach(side)),
        )
    }

    /// Whether the steps are on this tile: the middle one of the front row, or the middle two.
    pub(super) fn steps(self, cell: IVec2) -> bool {
        let (off, reach) = self.off(cell);
        self.holds(cell) && off.x == reach.x && off.y.abs() <= 1
    }

    /// The tiles its steps are gone down from.
    pub(super) fn before_steps(self) -> impl Iterator<Item = IVec2> {
        self.cells()
            .filter(move |cell| self.steps(*cell))
            .map(move |cell| cell + self.front)
    }

    /// Whether a built-in bench stands on this tile: along the back and both sides.
    pub(super) fn bench(self, cell: IVec2) -> bool {
        let (off, reach) = self.off(cell);
        self.benches && self.holds(cell) && (off.x == -reach.x || off.y.abs() == reach.y)
    }

    /// The places to sit, about the middle of the piece as it is modelled. The corners are left
    /// out, since there is no way to walk up to one.
    pub(super) fn seats(self) -> Vec<Transform> {
        self.cells()
            .filter(|cell| self.bench(*cell))
            .filter_map(|cell| {
                let (off, reach) = self.off(cell);
                let (back, beside) = (off.x == -reach.x, off.y.abs() == reach.y);
                // `perp` of the front is to the left of the model.
                let at = Vec3::new(-off.y as f32, 0.0, off.x as f32) * (TILE / 2.0);
                let look = if back {
                    Vec3::Z
                } else {
                    Vec3::NEG_X * at.x.signum()
                };
                (back != beside).then(|| {
                    Transform::from_translation(at.with_y(-DEPTH))
                        .with_rotation(Quat::from_rotation_y(look.x.atan2(look.z)))
                })
            })
            .collect()
    }

    /// Whether a drop, or the side of the steps, is in the way from one tile to the next.
    pub(super) fn bars(self, from: IVec2, to: IVec2) -> bool {
        let way = to - from;
        match (self.holds(from), self.holds(to)) {
            (false, false) => false,
            (true, false) => !(self.steps(from) && way == self.front),
            (false, true) => !(self.steps(to) && way == -self.front),
            (true, true) => self.steps(from) != self.steps(to) && way.dot(self.front) == 0,
        }
    }

    /// Whether something standing on `cells` is wholly in it or wholly out of it, and clear of
    /// the steps and benches.
    pub(super) fn allows(self, cells: impl Iterator<Item = IVec2>) -> bool {
        let (mut inside, mut outside) = (false, false);
        for cell in cells {
            if self.steps(cell) || self.bench(cell) {
                return false;
            }
            *if self.holds(cell) {
                &mut inside
            } else {
                &mut outside
            } = true;
        }
        !(inside && outside)
    }

    pub(super) fn overlaps(self, other: Self) -> bool {
        self.cells().any(|cell| other.holds(cell))
    }

    /// The height of its floor at a spot over it, measured in tiles from the room's corner.
    pub(super) fn height(self, at: Vec2) -> f32 {
        if !self.steps(at.floor().as_ivec2()) {
            return -DEPTH;
        }
        let middle = self.corner.as_vec2() + self.span.as_vec2() / 2.0;
        let front = self.front.as_vec2();
        let half = self.span.as_vec2().dot(front).abs() / 2.0;
        -DEPTH * (half - (at - middle).dot(front)).clamp(0.0, 1.0)
    }

    /// The corners of its hole, measured from the corner of the room.
    fn hole(self) -> Rect {
        let corner = self.corner.as_vec2() * TILE;
        Rect::from_corners(corner, corner + self.span.as_vec2() * TILE)
    }
}

/// A seat of a built-in bench.
pub(super) const SEAT: crate::visual::Seat = crate::visual::Seat {
    height: BENCH,
    half: 0.28,
    bed: None,
};

/// A part of the farmhouse that a sunken floor cuts through.
#[derive(Component)]
pub(crate) struct Boards;

/// The hole for a sunken floor still in hand, where it fits.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) struct Sinking(pub(super) Option<Pit>);

/// A mesh as it was before anything was cut out of it, and what has been.
#[derive(Component)]
pub(crate) struct Whole {
    mesh: Handle<Mesh>,
    holes: Vec<Rect>,
}

/// Opens the floor over each sunken one and closes it again behind them.
pub(crate) fn cut_floor(
    mut commands: Commands,
    farm: Res<Farm>,
    mut meshes: ResMut<Assets<Mesh>>,
    boards: Query<Entity, With<Boards>>,
    children: Query<&Children>,
    sinking: Query<&Sinking>,
    mut parts: Query<(&mut Mesh3d, &GlobalTransform, Option<&mut Whole>)>,
) {
    let mut holes: Vec<Rect> = Vec::new();
    if farm.layout() == FARM {
        let in_hand = sinking.iter().filter_map(|sinking| sinking.0);
        holes.extend(farm.room_home().pits().chain(in_hand).map(Pit::hole));
    }
    for part in boards
        .iter()
        .flat_map(|root| children.iter_descendants(root))
    {
        let Ok((mut mesh, at, whole)) = parts.get_mut(part) else {
            continue;
        };
        if whole
            .as_ref()
            .map_or(holes.is_empty(), |whole| whole.holes == holes)
        {
            continue;
        }
        let before = whole.as_ref().map_or(&mesh.0, |whole| &whole.mesh).clone();
        let next = if holes.is_empty() {
            before.clone()
        } else {
            // It stands level and unturned, so its place in the room is a shift.
            let shift = local(at.translation(), FARM);
            let own: Vec<Rect> = holes
                .iter()
                .map(|hole| Rect::from_corners(hole.min - shift, hole.max - shift))
                .collect();
            let Some(cut) = meshes.get(&before).and_then(|mesh| cut(mesh, &own)) else {
                continue;
            };
            meshes.add(cut)
        };
        mesh.0 = next;
        match whole {
            Some(mut whole) => whole.holes = holes.clone(),
            None => {
                commands.entity(part).insert(Whole {
                    mesh: before,
                    holes: holes.clone(),
                });
            }
        }
    }
}

fn local(at: Vec3, room: Layout) -> Vec2 {
    Vec2::new(at.x, at.z) - room.origin
}

/// Whatever reaches higher than this is not floor, and stays.
const FLOOR_TOP: f32 = 0.03;

/// The corner of a triangle: everything its mesh says of it, one value after another.
type Corner = Vec<f32>;

/// `mesh` without what lies on the floor inside `holes`. None if it holds something other than
/// plain triangles of plain numbers.
fn cut(mesh: &Mesh, holes: &[Rect]) -> Option<Mesh> {
    let count = mesh.count_vertices();
    let mut kinds = Vec::new();
    let mut corners: Vec<Corner> = vec![Vec::new(); count];
    let mut place = None;
    for (attribute, values) in mesh.attributes() {
        if attribute.id == Mesh::ATTRIBUTE_POSITION.id {
            place = Some(corners.first().map_or(0, Vec::len));
        }
        let mut lay = |rows: &mut dyn Iterator<Item = &[f32]>| {
            for (corner, row) in corners.iter_mut().zip(rows) {
                corner.extend_from_slice(row);
            }
        };
        let width = match values {
            VertexAttributeValues::Float32x2(rows) => {
                lay(&mut rows.iter().map(<[f32; 2]>::as_slice));
                2
            }
            VertexAttributeValues::Float32x3(rows) => {
                lay(&mut rows.iter().map(<[f32; 3]>::as_slice));
                3
            }
            VertexAttributeValues::Float32x4(rows) => {
                lay(&mut rows.iter().map(<[f32; 4]>::as_slice));
                4
            }
            _ => return None,
        };
        kinds.push((*attribute, width));
    }
    let place = place?;
    let order: Vec<usize> = match mesh.indices() {
        Some(indices) => indices.iter().collect(),
        None => (0..count).collect(),
    };
    let mut out: Vec<Corner> = Vec::new();
    for triangle in order.as_chunks::<3>().0 {
        let whole = triangle.map(|i| corners[i].clone()).to_vec();
        if whole.iter().any(|corner| corner[place + 1] > FLOOR_TOP) {
            out.extend(whole);
            continue;
        }
        let mut pieces = vec![whole];
        for hole in holes {
            pieces = pieces
                .into_iter()
                .flat_map(|piece| around(piece, place, *hole))
                .collect();
        }
        for piece in pieces {
            for i in 2..piece.len() {
                out.extend([0, i - 1, i].map(|n| piece[n].clone()));
            }
        }
    }
    let mut result = Mesh::new(mesh.primitive_topology(), RenderAssetUsages::default());
    let mut from = 0;
    for (attribute, width) in kinds {
        let span = from..from + width;
        from += width;
        let values = match width {
            2 => VertexAttributeValues::Float32x2(columns(&out, span)),
            3 => VertexAttributeValues::Float32x3(columns(&out, span)),
            _ => VertexAttributeValues::Float32x4(columns(&out, span)),
        };
        result.insert_attribute(attribute, values);
    }
    result.insert_indices(Indices::U32((0..out.len() as u32).collect()));
    Some(result)
}

fn columns<const N: usize>(corners: &[Corner], span: std::ops::Range<usize>) -> Vec<[f32; N]> {
    corners
        .iter()
        .map(|corner| std::array::from_fn(|i| corner[span.start + i]))
        .collect()
}

/// The parts of a flat shape that lie outside `hole`, seen from above.
fn around(mut shape: Vec<Corner>, place: usize, hole: Rect) -> Vec<Vec<Corner>> {
    let mut out = Vec::new();
    for (axis, line, sign) in [
        (place, hole.min.x, 1.0),
        (place, hole.max.x, -1.0),
        (place + 2, hole.min.y, 1.0),
        (place + 2, hole.max.y, -1.0),
    ] {
        // How far inside this edge of the hole a corner is.
        let inside = |corner: &Corner| (corner[axis] - line) * sign;
        out.push(side(&shape, |corner| -inside(corner)));
        shape = side(&shape, inside);
    }
    out.retain(|piece| piece.len() > 2);
    out
}

/// The part of a shape where `keep` is not negative.
fn side(shape: &[Corner], keep: impl Fn(&Corner) -> f32) -> Vec<Corner> {
    let mut out = Vec::new();
    for (i, a) in shape.iter().enumerate() {
        let b = &shape[(i + 1) % shape.len()];
        let (from, to) = (keep(a), keep(b));
        if from >= 0.0 {
            out.push(a.clone());
        }
        if (from > 0.0 && to < 0.0) || (from < 0.0 && to > 0.0) {
            let t = from / (from - to);
            out.push(a.iter().zip(b).map(|(a, b)| a.lerp(*b, t)).collect());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(mesh: &Mesh) -> f32 {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions")
        };
        let order: Vec<usize> = mesh.indices().unwrap().iter().collect();
        order
            .as_chunks::<3>()
            .0
            .iter()
            .map(|three| {
                let [a, b, c] = three.map(|i| Vec3::from(at[i]));
                (b - a).cross(c - a).length() / 2.0
            })
            .sum()
    }

    #[test]
    fn a_hole_takes_its_own_size_out_of_the_floor_and_no_more() {
        let floor = Plane3d::new(Vec3::Y, Vec2::new(5.0, 4.0)).mesh().build();
        let hole = |x: f32, z: f32, w: f32, d: f32| Rect::new(x, z, x + w, z + d);
        assert!((area(&floor) - 80.0).abs() < 0.001);
        let one = cut(&floor, &[hole(-2.0, -1.0, 5.0, 4.0)]).unwrap();
        assert!((area(&one) - 60.0).abs() < 0.001, "{}", area(&one));
        let two = cut(
            &floor,
            &[hole(-5.0, -4.0, 4.0, 3.0), hole(0.0, 0.0, 2.0, 2.0)],
        )
        .unwrap();
        assert!((area(&two) - 64.0).abs() < 0.001, "{}", area(&two));
        // Walls and sills are left alone.
        let raised = floor.translated_by(Vec3::Y * 0.4);
        let same = cut(&raised, &[hole(-2.0, -1.0, 5.0, 4.0)]).unwrap();
        assert!((area(&same) - 80.0).abs() < 0.001);
    }

    #[test]
    fn the_way_down_is_by_the_steps() {
        let pit = Pit {
            corner: IVec2::new(3, 2),
            span: IVec2::new(5, 4),
            front: IVec2::Y,
            benches: true,
        };
        let step = IVec2::new(5, 5);
        assert_eq!(
            pit.cells()
                .filter(|cell| pit.steps(*cell))
                .collect::<Vec<_>>(),
            [step]
        );
        assert!(!pit.bars(step + IVec2::Y, step) && !pit.bars(step, step - IVec2::Y));
        assert!(pit.bars(step, step + IVec2::X), "off the side of the steps");
        assert!(pit.bars(step + IVec2::ONE, step + IVec2::X), "over the rim");
        assert!(pit.height(Vec2::new(5.5, 5.999)).abs() < 0.001);
        assert!((pit.height(Vec2::new(5.5, 5.5)) + DEPTH / 2.0).abs() < 0.001);
        assert_eq!(pit.height(Vec2::new(5.5, 4.5)), -DEPTH);
        // The bench: five along the back, three more down either side, two of them corners.
        assert_eq!(pit.cells().filter(|cell| pit.bench(*cell)).count(), 11);
        assert_eq!(pit.seats().len(), 9);
        for seat in pit.seats() {
            let look = seat.rotation * Vec3::Z;
            assert!(
                look.dot(seat.translation) < 0.0,
                "a seat looks inward: {seat:?}"
            );
        }
    }
}
