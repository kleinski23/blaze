//! What a pitch is made of: turf with its chalk lines, the long grass round it, the goal with
//! its net, and the ball. All of it is built here, as few meshes as can be.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    ball::RADIUS,
    field::{self, BAR, BOARDS, DEPTH, FENCE, HALF, MOUTH, POST, ROOF},
    play::Power,
    stage,
};
use crate::world::mottle;

/// How wide a strip the mower cuts.
const SWATHE: f32 = 2.0;
/// Half the width of a chalk line, and how far in from the boards the touchlines run.
const CHALK: f32 = 0.045;
const INSET: f32 = 0.4;
/// The longest piece a chalk line is laid in.
const PIECE: f32 = 0.25;
/// How far the penalty area comes out from the goal line, and how far it reaches to each side.
const BOX: Vec2 = Vec2::new(5.0, 5.0);
const SMALL: Vec2 = Vec2::new(1.9, 3.3);
/// The lane that runs past the far side, by its middle and half its width.
const LANE: (f32, f32) = (-13.4, 1.05);

/// Points, colours and faces on their way to becoming a mesh.
#[derive(Default)]
pub(super) struct Work {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Work {
    fn point(&mut self, at: Vec3, normal: Vec3, color: Vec3) -> u32 {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colors.push(color.extend(1.0).to_array());
        self.positions.len() as u32 - 1
    }

    /// A flat face, its corners in turn as seen from in front, leftward round.
    fn face(&mut self, corners: [Vec3; 4], color: Vec3) {
        let [a, b, c, _] = corners;
        let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let [a, b, c, d] = corners.map(|at| self.point(at, normal, color));
        self.indices.extend([a, b, c, a, c, d]);
    }

    /// A box this big, `half` its size each way.
    pub(super) fn slab(&mut self, at: Transform, half: Vec3, color: Vec3) {
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let out = Vec3::AXES[axis] * side;
                let (u, v) = (Vec3::AXES[(axis + 1) % 3], Vec3::AXES[(axis + 2) % 3]);
                let v = v * side;
                let corners = [-u - v, u - v, u + v, v - u].map(|c| at * ((c + out) * half));
                self.face(corners, color);
            }
        }
    }

    /// A round bar from one point to another.
    fn pole(&mut self, from: Vec3, to: Vec3, radius: f32, color: Vec3) {
        const SIDES: u32 = 10;
        let along = (to - from).normalize_or(Vec3::Y);
        let (u, v) = along.any_orthonormal_pair();
        let first = self.positions.len() as u32;
        for index in 0..SIDES {
            let angle = index as f32 / SIDES as f32 * std::f32::consts::TAU;
            let out = u * angle.cos() + v * angle.sin();
            self.point(from + out * radius, out, color);
            self.point(to + out * radius, out, color);
        }
        for index in 0..SIDES {
            let (a, b) = (first + index * 2, first + (index + 1) % SIDES * 2);
            self.indices.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }

    pub(super) fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

pub(super) fn paint(red: f32, green: f32, blue: f32) -> Vec3 {
    let color = Color::srgb(red, green, blue).to_linear();
    Vec3::new(color.red, color.green, color.blue)
}

/// The colour of the open ground, wherever it is not mown.
pub(crate) fn meadow(at: Vec2) -> Vec3 {
    let drift = mottle(at.x * 0.23 + 19.0, at.y * 0.23) - 0.5;
    let patch = mottle(at.x * 0.9, at.y * 0.9) - 0.5;
    let green = paint(0.33, 0.55, 0.19);
    green * (1.0 + drift * 0.35 + patch * 0.14) * Vec3::new(1.0 + drift * 0.3, 1.0, 1.0)
}

/// How much of the lane shows at `at`, from none to one.
fn lane(at: Vec2) -> f32 {
    let bend = LANE.0 + (at.x * 0.19).sin() * 0.35;
    let frayed = (mottle(at.x * 1.9 + 5.0, at.y * 1.9) - 0.5) * 0.7;
    ((LANE.1 + frayed - (at.y - bend).abs()) * 2.2).clamp(0.0, 1.0)
}

/// How high the grass grows: short on the pitch, and long all round it, which is what turns the
/// ball back there.
pub(crate) fn growth(at: Vec2) -> f32 {
    let out = -field::boards()
        .iter()
        .map(|(faces, reach)| at.dot(*faces) + reach)
        .fold(f32::MAX, f32::min);
    // Behind the goals it starts where the net ends.
    let net =
        at.x.abs() > HALF.x - 0.3 && at.x.abs() < HALF.x + DEPTH + 0.1 && at.y.abs() < MOUTH + 0.25;
    if net {
        return 0.0;
    }
    let patch = mottle(at.x * 0.7 + 4.0, at.y * 0.7);
    if out < -0.15 {
        let trodden = bare(at) > 0.1 || lined(at);
        return if trodden { 0.0 } else { 0.095 + 0.095 * patch };
    }
    // Nothing grows through the boards, and it is trodden down where people sit and stand.
    if out < 0.12 {
        return 0.0;
    }
    if out < 0.75 {
        let near = if at.y > 0.0 { 1.0 } else { 0.4 };
        return (0.18 + 0.16 * patch) * near;
    }
    let edge = (1.0 - (out - 0.1) / 3.4).clamp(0.0, 1.0);
    let tall = (0.16 + 0.14 * patch) * (edge + 0.35 * patch).min(1.0);
    tall * (1.0 - lane(at) * 1.6).max(0.0) * f32::from(edge > 0.0)
}

/// Whether a chalk line runs by here.
fn lined(at: Vec2) -> bool {
    const BY: f32 = 0.11;
    let (x, y) = (HALF.x - at.x.abs(), at.y.abs());
    let boxed = |reach: Vec2| {
        (x - reach.x).abs() < BY && y < reach.y || (y - reach.y).abs() < BY && x < reach.x
    };
    let spot = Vec2::new(4.0 - x, at.y);
    at.x.abs() < BY
        || (at.length() - 3.2).abs() < BY
        || (y - (HALF.y - INSET)).abs() < BY
        || boxed(BOX)
        || boxed(SMALL)
        || x > BOX.x && (spot.length() - 2.0).abs() < BY
}

/// The colour of the ground wherever grass is sown.
pub(crate) fn soil(at: Vec2) -> Vec3 {
    let mown = (HALF - at.abs()).min_element() > 0.0;
    if mown { lawn(at) } else { meadow(at) }
}

/// How far the grass is worn through, from none to one, where most feet go.
fn bare(at: Vec2) -> f32 {
    // Both ends alike.
    let at = Vec2::new(at.x.abs(), at.y);
    let goal = field::goal();
    let mouth = 1.0 - ((at - goal + Vec2::X * 0.5) / Vec2::new(1.5, 2.3)).length();
    let spot = 1.0 - at.distance(goal - Vec2::X * 5.6) / 0.45;
    let middle = 1.0 - at.length() / 0.7;
    let worn = mouth.max(spot).max(middle);
    if worn <= 0.0 {
        return 0.0;
    }
    (worn * 1.3 + mottle(at.x * 2.3, at.y * 2.3) - 0.62).clamp(0.0, 0.72)
}

/// The green of the pitch, and the earth where it is worn through.
fn turf(at: Vec2) -> Vec3 {
    let fine = mottle(at.x * 3.7 + 11.0, at.y * 3.7) - 0.5;
    lawn(at).lerp(paint(0.60, 0.47, 0.28) * (1.0 + fine * 0.2), bare(at))
}

/// Grass in the sun, yellower here and greener there.
fn lawn(at: Vec2) -> Vec3 {
    let drift = mottle(at.x * 0.31 + 3.0, at.y * 0.31);
    let fine = mottle(at.x * 2.9 + 11.0, at.y * 2.9) - 0.5;
    paint(0.25, 0.54, 0.22).lerp(paint(0.51, 0.71, 0.26), drift) * (1.0 + fine * 0.12)
}

/// The green of one strip, with what drifts over it at `at`.
pub(super) fn mown(strip: i32, at: Vec2) -> Vec3 {
    let green = if strip.rem_euclid(2) == 0 {
        paint(0.45, 0.60, 0.27)
    } else {
        paint(0.36, 0.52, 0.23)
    };
    let drift = mottle(at.x * 0.6 + 3.0, at.y * 0.6) - 0.5;
    let fine = mottle(at.x * 3.7 + 11.0, at.y * 3.7) - 0.5;
    green * (1.0 + drift * 0.12 + fine * 0.10)
}

/// Where to put the corners of a sheet: each stretch from where it starts, in steps of its own.
pub(super) fn marks(stretches: &[(f32, f32)], end: f32) -> Vec<f32> {
    let mut marks = Vec::new();
    for (index, &(from, step)) in stretches.iter().enumerate() {
        let to = stretches.get(index + 1).map_or(end, |next| next.0);
        let count = ((to - from) / step).round().max(1.0) as u32;
        marks.extend((0..count).map(|k| from + (to - from) * k as f32 / count as f32));
    }
    marks.push(end);
    marks
}

/// Level ground in one sheet with its corners where `xs` and `zs` cross, coloured by where it is.
/// Whatever lies wholly inside `hole` is left out.
pub(super) fn sheet(
    [xs, zs]: [&[f32]; 2],
    y: f32,
    hole: Option<Rect>,
    color: impl Fn(Vec2) -> Vec3,
) -> Work {
    let mut work = Work::default();
    for &z in zs {
        for &x in xs {
            work.point(Vec3::new(x, y, z), Vec3::Y, color(Vec2::new(x, z)));
        }
    }
    let wide = xs.len();
    for row in 1..zs.len() {
        for column in 1..wide {
            let covered = hole.is_some_and(|hole| {
                hole.contains(Vec2::new(xs[column - 1], zs[row - 1]))
                    && hole.contains(Vec2::new(xs[column], zs[row]))
            });
            if covered {
                continue;
            }
            let c = (row * wide + column) as u32;
            let (d, b) = (c - wide as u32, c - 1);
            work.indices.extend([d - 1, b, c, d - 1, c, d]);
        }
    }
    work
}

/// How far the turf runs on under the boards.
const EDGE: f32 = 0.5;
/// How far the open ground comes toward the camera, which draws far back in a narrow window.
pub(crate) const NEAR: f32 = 36.0;

/// The open ground all round, as far as the picture behind it. It lies just under the turf, and
/// stops soon after it.
pub(crate) fn surroundings() -> Mesh {
    // Toward the picture it takes the green that is at the foot of it.
    let foot = paint(0.24, 0.40, 0.14);
    let far = |at: Vec2| {
        let sand = paint(0.68, 0.56, 0.39) * (0.92 + 0.16 * mottle(at.x * 1.3, at.y * 1.3));
        let left = stage::HILLS.0 - at.distance(Vec2::new(0.0, stage::MIDDLE));
        let ground = meadow(at).lerp(sand, lane(at));
        ground.lerp(foot, (1.0 - left / 30.0).clamp(0.0, 1.0))
    };
    // Finest where the lane runs, and coarse in the distance.
    let xs = marks(&[(-62.0, 3.0), (-24.0, 0.75), (24.0, 3.0)], 62.0);
    let zs = marks(
        &[(-44.0, 3.0), (-22.0, 1.0), (-15.5, 0.4), (-11.5, 1.0)],
        NEAR,
    );
    let hole = Rect::from_center_half_size(Vec2::ZERO, HALF + EDGE);
    sheet([&xs, &zs], -0.02, Some(hole), far).mesh()
}

/// The mown pitch with its lines chalked on.
pub(crate) fn grass() -> Mesh {
    // Fine across the edge of each strip, where the green changes, and coarse along it.
    let strips = (HALF.x * 2.0 / SWATHE).round() as i32;
    let xs: Vec<f32> = std::iter::once(-HALF.x - EDGE)
        .chain((0..strips).flat_map(|strip| {
            let from = strip as f32 * SWATHE - HALF.x;
            [-0.05, 0.05, 0.68, 1.32].map(|on| from + on)
        }))
        .chain([HALF.x, HALF.x + EDGE])
        .collect();
    let zs = marks(&[(-HALF.y - EDGE, 0.4)], HALF.y + EDGE);
    let mut work = sheet([&xs, &zs], 0.0, None, turf);
    let mut chalk = |path| self::chalk(&mut work, path, |at| (turf(at), bare(at)));
    let (out, side) = (HALF.x, HALF.y - INSET);
    let cut = field::CORNER;
    // Round the whole pitch, following the boards. The goal lines run under the bars.
    let outline = [
        Vec2::new(out, cut - side),
        Vec2::new(out, side - cut),
        Vec2::new(out - cut, side),
        Vec2::new(cut - out, side),
        Vec2::new(-out, side - cut),
        Vec2::new(-out, cut - side),
        Vec2::new(cut - out, -side),
        Vec2::new(out - cut, -side),
    ];
    for index in 0..outline.len() {
        chalk(straight(outline[index], outline[(index + 1) % 8]));
    }
    chalk(straight(Vec2::new(0.0, -side), Vec2::new(0.0, side)));
    chalk(arc(Vec2::ZERO, 3.2, -180.0, 180.0));
    for end in [1.0, -1.0] {
        let mut chalk = |path: Vec<Vec2>| chalk(path.into_iter().map(|at| at * end).collect());
        for reach in [BOX, SMALL] {
            let (near, far) = (Vec2::new(out, reach.y), Vec2::new(out - reach.x, reach.y));
            let flip = |at: Vec2| Vec2::new(at.x, -at.y);
            chalk(straight(near, far));
            chalk(straight(far, flip(far)));
            chalk(straight(flip(far), flip(near)));
        }
        // The spot, and the arc of the D outside the box.
        let spot = field::goal() - Vec2::X * 4.0;
        chalk(straight(spot - Vec2::X * 0.06, spot + Vec2::X * 0.06));
        let open = (1.0_f32 / 2.0).acos().to_degrees();
        chalk(arc(spot, 2.0, 180.0 - open, 180.0 + open));
    }
    work.mesh()
}

pub(super) fn straight(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let steps = (from.distance(to) / PIECE).ceil().max(1.0) as u32;
    (0..=steps)
        .map(|step| from.lerp(to, step as f32 / steps as f32))
        .collect()
}

pub(super) fn arc(middle: Vec2, radius: f32, from: f32, to: f32) -> Vec<Vec2> {
    let steps = ((to - from).to_radians() * radius / 0.16).ceil() as u32;
    (0..=steps)
        .map(|step| {
            let turn = from + (to - from) * step as f32 / steps as f32;
            middle + Vec2::from_angle(turn.to_radians()) * radius
        })
        .collect()
}

/// Lays a line along `path`, thin in places where the grass shows through. `ground` is the colour
/// under it, and how far that is worn.
pub(super) fn chalk(work: &mut Work, path: Vec<Vec2>, ground: impl Fn(Vec2) -> (Vec3, f32)) {
    let white = paint(0.95, 0.94, 0.86);
    let mut last: Option<[u32; 2]> = None;
    for (index, &at) in path.iter().enumerate() {
        let (before, after) = (
            path[index.saturating_sub(1)],
            path[(index + 1).min(path.len() - 1)],
        );
        let wide = CHALK * (0.9 + 0.3 * mottle(at.x * 7.0, at.y * 7.0));
        let side = (after - before).normalize_or(Vec2::X).perp() * wide;
        let thick = 0.62 + 0.36 * mottle(at.x * 4.1 + 2.0, at.y * 4.1);
        let (under, worn) = ground(at);
        let color = under.lerp(white, thick * (1.0 - worn * 0.6));
        let pair = [at - side, at + side]
            .map(|at| work.point(Vec3::new(at.x, 0.007, at.y), Vec3::Y, color));
        if let Some([a, b]) = last {
            let [d, c] = pair;
            work.indices.extend([a, b, c, a, c, d]);
        }
        last = Some(pair);
    }
}

/// The frames of the goals.
pub(crate) fn goals() -> Mesh {
    let mut work = Work::default();
    frame(&mut work);
    let first = work.positions.len();
    frame(&mut work);
    // The other goal is the same one, turned half round.
    let far = work.positions[first..].iter_mut();
    for at in far.chain(&mut work.normals[first..]) {
        *at = [-at[0], at[1], -at[2]];
    }
    work.mesh()
}

/// Two bars between posts.
pub(super) fn rails(work: &mut Work, from: Vec2, to: Vec2) {
    let (pale, wood) = (paint(0.74, 0.58, 0.40), paint(0.47, 0.33, 0.21));
    let run = to - from;
    let count = (run.length() / 2.1).round().max(1.0);
    let along = run / count;
    let turn = Quat::from_rotation_y(-along.y.atan2(along.x));
    for index in 0..count as u32 {
        let middle = from + along * (index as f32 + 0.5);
        for up in [0.24, BOARDS - 0.03] {
            work.slab(
                Transform::from_xyz(middle.x, up, middle.y).with_rotation(turn),
                Vec3::new(along.length() / 2.0 + 0.02, 0.028, 0.022),
                pale,
            );
        }
    }
    for index in 0..=count as u32 {
        let post = from + along * index as f32;
        work.slab(
            Transform::from_xyz(post.x, 0.3, post.y).with_rotation(turn),
            Vec3::new(0.045, 0.31, 0.045),
            wood,
        );
    }
}

/// From end to end of the boards on one side, as whoever plays there sees them, left to right.
fn ends(side: usize) -> [Vec2; 2] {
    let all = field::boards();
    let (faces, reach) = all[side];
    // Every pair of sides meets somewhere, but only where no third cuts that corner off.
    let mut corners = all.iter().filter_map(|&(other, far)| {
        let cross = faces.perp_dot(other);
        if cross.abs() < 0.1 {
            return None;
        }
        let at = Vec2::new(
            faces.y * far - other.y * reach,
            other.x * reach - faces.x * far,
        ) / cross;
        all.iter()
            .all(|(third, room)| at.dot(*third) + room > -0.001)
            .then_some(at)
    });
    let (Some(a), Some(b)) = (corners.next(), corners.next()) else {
        unreachable!("the boards close on every side");
    };
    // To the right of someone who looks at them.
    let right = -faces.perp();
    if (b - a).dot(right) > 0.0 {
        [a, b]
    } else {
        [b, a]
    }
}

/// How long the picture on the boards is before it comes round again, and one mesh of wire.
const SIGNS: f32 = (BOARDS - 0.05) * 12.0;
const LINK: f32 = 0.15;
/// How far behind the line that the ball bounces off the boards stand.
const BEHIND: f32 = 0.03;

/// One side of the cage round the pitch: its frame, the painted boards, and the wire over them,
/// which the near side does without.
pub(crate) fn cage(side: usize) -> [Mesh; 3] {
    let (faces, _) = field::boards()[side];
    let [from, to] = ends(side).map(|at| at - faces * BEHIND);
    let (steel, green) = (paint(0.17, 0.33, 0.31), paint(0.20, 0.42, 0.38));
    let inward = Vec3::new(faces.x, 0.0, faces.y);
    let (mut frame, mut boards, mut wire) = (Work::default(), Panels::default(), Panels::default());
    // The goal is let into the ends.
    let stretches = if side < 2 {
        let half = (to - from).normalize() * (MOUTH + POST * 2.0);
        let middle = from.midpoint(to);
        vec![(from, middle - half), (middle + half, to)]
    } else {
        vec![(from, to)]
    };
    let fenced = !field::is_near(faces);
    let at = |spot: Vec2, up: f32| Vec3::new(spot.x, up, spot.y);
    for &(a, b) in &stretches {
        let run = b - a;
        let turn = Quat::from_rotation_y(-run.y.atan2(run.x));
        let middle = a.midpoint(b) - faces * 0.03;
        frame.slab(
            Transform::from_translation(at(middle, BOARDS / 2.0)).with_rotation(turn),
            Vec3::new(run.length() / 2.0, BOARDS / 2.0, 0.025),
            green,
        );
        frame.slab(
            Transform::from_translation(at(middle, BOARDS + 0.02)).with_rotation(turn),
            Vec3::new(run.length() / 2.0 + 0.02, 0.025, 0.045),
            steel,
        );
        let along = |spot: Vec2| (spot - from).length() / SIGNS + side as f32 * 0.29;
        boards.add(
            [
                at(a, 0.04),
                at(b, 0.04),
                at(b, BOARDS - 0.01),
                at(a, BOARDS - 0.01),
            ],
            [
                [along(a), 1.0],
                [along(b), 1.0],
                [along(b), 0.0],
                [along(a), 0.0],
            ],
            inward,
        );
        if !fenced {
            continue;
        }
        let back = faces * 0.04;
        let count = (run.length() / 2.4).round().max(1.0) as u32;
        for post in 0..=count {
            let foot = a.lerp(b, post as f32 / count as f32) - back;
            frame.pole(at(foot, 0.0), at(foot, FENCE), 0.035, steel);
        }
        frame.pole(at(a - back, FENCE), at(b - back, FENCE), 0.03, steel);
        wire.stretch([at(a - back, BOARDS), at(b - back, FENCE)], from, inward);
    }
    if fenced && let [(_, a), (b, _)] = stretches[..] {
        let back = faces * 0.04;
        let bar = BAR + POST * 2.0;
        frame.pole(at(a - back, FENCE), at(b - back, FENCE), 0.03, steel);
        wire.stretch([at(a - back, bar), at(b - back, FENCE)], from, inward);
    }
    [frame.mesh(), boards.mesh(), wire.mesh()]
}

/// Flat sheets with a picture on them.
#[derive(Default)]
struct Panels {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Panels {
    fn add(&mut self, corners: [Vec3; 4], uvs: [[f32; 2]; 4], normal: Vec3) {
        let first = self.positions.len() as u32;
        self.positions.extend(corners.map(|at| at.to_array()));
        self.normals.extend([normal.to_array(); 4]);
        self.uvs.extend(uvs);
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// Wire between two corners that lie across from each other.
    fn stretch(&mut self, [low, high]: [Vec3; 2], from: Vec2, normal: Vec3) {
        let across = |at: Vec3| (at.xz() - from).length() / (LINK * HOLES as f32);
        let up = |at: Vec3| at.y / (LINK * HOLES as f32);
        let (u, v) = ([across(low), across(high)], [up(low), up(high)]);
        self.add(
            [low, high.with_y(low.y), high, low.with_y(high.y)],
            [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]],
            normal,
        );
    }

    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

/// What the wire is made of.
pub(super) fn wire(images: &mut Assets<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.20, 0.33, 0.31, 0.50),
        base_color_texture: Some(images.add(woven(|x, y, hole| {
            let (a, b) = ((x + y) % hole, (x + hole * HOLES - y) % hole);
            a.min(b) < 3
        }))),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        perceptual_roughness: 0.8,
        reflectance: 0.1,
        ..default()
    }
}

/// Flags on a line that sags from pole to pole behind the stand.
pub(crate) fn bunting() -> Mesh {
    const POLES: usize = 6;
    let mut work = Work::default();
    let (gap, high, back) = (5.4, 3.9, -HALF.y - 4.6);
    let first = -gap * (POLES - 1) as f32 / 2.0;
    let foot = |index: usize| Vec3::new(first + gap * index as f32, 0.0, back);
    for index in 0..POLES {
        pole(&mut work, foot(index), high);
        if index + 1 < POLES {
            flags(&mut work, [foot(index), foot(index + 1)], high, 13, index);
        }
    }
    work.mesh()
}

/// A pole for flags, with its foot at `foot`.
pub(super) fn pole(work: &mut Work, foot: Vec3, high: f32) {
    let wood = paint(0.52, 0.37, 0.24);
    work.pole(foot, foot + Vec3::Y * high, 0.04, wood);
}

/// One line of flags between the feet of two poles. `first` is the colour it starts with.
pub(super) fn flags(work: &mut Work, feet: [Vec3; 2], high: f32, count: usize, first: usize) {
    let colors = [
        paint(0.89, 0.47, 0.22),
        paint(0.95, 0.90, 0.76),
        paint(0.27, 0.52, 0.50),
        paint(0.92, 0.71, 0.29),
    ];
    let cord = paint(0.80, 0.74, 0.62);
    let line = |share: f32| {
        let sag = 0.55 * (1.0 - (share * 2.0 - 1.0).powi(2));
        feet[0].lerp(feet[1], share) + Vec3::Y * (high - 0.04 - sag)
    };
    for flag in 0..count {
        let [a, b] = [0.06, 0.94].map(|t| line((flag as f32 + t) / count as f32));
        let [from, to] = [0.0, 1.0].map(|t| line((flag as f32 + t) / count as f32));
        work.pole(from, to, 0.008, cord);
        let tip = a.midpoint(b) - Vec3::Y * 0.30 + Vec3::Z * 0.05;
        let color = colors[(flag + first) % colors.len()];
        // Seen from both sides.
        work.face([a, tip, b, b], color);
        work.face([b, tip, a, a], color);
    }
}

/// The posts and bar, and the thin stays that hold the net up behind.
pub(super) fn frame(work: &mut Work) {
    let white = paint(0.96, 0.95, 0.91);
    let stay = paint(0.62, 0.64, 0.64);
    let (side, top) = (MOUTH + POST, BAR + POST);
    for z in [-side, side] {
        work.pole(
            Vec3::new(HALF.x, 0.0, z),
            Vec3::new(HALF.x, top, z),
            POST,
            white,
        );
        let roof = Vec3::new(HALF.x + ROOF, top, z);
        let foot = Vec3::new(HALF.x + DEPTH, 0.02, z);
        work.pole(Vec3::new(HALF.x, top, z), roof, 0.022, stay);
        work.pole(roof, foot, 0.022, stay);
        work.pole(Vec3::new(HALF.x, 0.02, z), foot, 0.022, stay);
    }
    work.pole(
        Vec3::new(HALF.x, top, -side - POST),
        Vec3::new(HALF.x, top, side + POST),
        POST,
        white,
    );
    for (x, y) in [(ROOF, top), (DEPTH, 0.02)] {
        work.pole(
            Vec3::new(HALF.x + x, y, -side),
            Vec3::new(HALF.x + x, y, side),
            0.022,
            stay,
        );
    }
}

/// The net as it hangs at rest: its mesh, and the way out through it at every point.
pub(crate) fn net() -> (Mesh, Vec<Vec3>) {
    /// The width of a hole, and how many the picture on the net holds.
    const HOLE: f32 = 0.15;
    let (side, top) = (MOUTH + POST * 0.5, BAR + POST);
    let (mut positions, mut outs, mut uvs) = (Vec::new(), Vec::new(), Vec::new());
    let mut indices = Vec::new();
    // Each panel by its corners in turn, and how finely it is cut.
    let mut panel = |corners: [Vec3; 4], across: u32, down: u32| {
        let [a, b, c, d] = corners;
        let out = (b - a).cross(d - a).normalize();
        let first = positions.len() as u32;
        for row in 0..=down {
            for column in 0..=across {
                let (u, v) = (column as f32 / across as f32, row as f32 / down as f32);
                let at = a.lerp(b, u).lerp(d.lerp(c, u), v);
                positions.push(at.to_array());
                outs.push(out);
                let flat = if out.z.abs() > 0.9 {
                    Vec2::new(at.x, at.y)
                } else {
                    Vec2::new(at.z, a.distance(d) * v)
                };
                uvs.push((flat / (HOLE * HOLES as f32)).to_array());
            }
        }
        let wide = across + 1;
        for row in 0..down {
            for column in 0..across {
                let a = first + row * wide + column;
                indices.extend([a, a + 1, a + wide + 1, a, a + wide + 1, a + wide]);
            }
        }
    };
    let at = |x: f32, y: f32, z: f32| Vec3::new(HALF.x + x, y, z);
    let (roof, foot) = (ROOF, DEPTH);
    // The roof, the back, then the two sides. Each is wound so that out is out.
    panel(
        [
            at(0.0, top, -side),
            at(0.0, top, side),
            at(roof, top, side),
            at(roof, top, -side),
        ],
        20,
        4,
    );
    panel(
        [
            at(roof, top, -side),
            at(roof, top, side),
            at(foot, 0.0, side),
            at(foot, 0.0, -side),
        ],
        24,
        12,
    );
    panel(
        [
            at(0.0, 0.0, side),
            at(foot, 0.0, side),
            at(roof, top, side),
            at(0.0, top, side),
        ],
        7,
        10,
    );
    panel(
        [
            at(foot, 0.0, -side),
            at(0.0, 0.0, -side),
            at(0.0, top, -side),
            at(roof, top, -side),
        ],
        7,
        10,
    );
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        outs.iter().map(|out| out.to_array()).collect::<Vec<_>>(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    (mesh, outs)
}

/// What the net is made of.
pub(super) fn string(images: &mut Assets<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(0.97, 0.96, 0.92, 0.85),
        base_color_texture: Some(images.add(woven(|x, y, hole| (x % hole).min(y % hole) < 4))),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        ..default()
    }
}

/// How many holes of the net its picture shows, each way.
const HOLES: u32 = 4;

/// String on clear air. Far off it fades to a haze instead of flickering.
fn woven(is_string: impl Fn(u32, u32, u32) -> bool) -> Image {
    const SIZE: u32 = 128;
    const HOLE: u32 = SIZE / HOLES;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            pixels.extend([255, 255, 255, if is_string(x, y, HOLE) { 235 } else { 0 }]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

/// Twelve dark panels of five sides among twenty pale ones of six, stitched at the edges.
pub(crate) fn ball() -> Mesh {
    let gold = (1.0 + 5.0_f32.sqrt()) / 2.0;
    let mut tips = Vec::new();
    for one in [-1.0, 1.0] {
        for other in [-gold, gold] {
            tips.extend([
                Vec3::new(0.0, one, other),
                Vec3::new(one, other, 0.0),
                Vec3::new(other, 0.0, one),
            ]);
        }
    }
    let near = |a: Vec3, b: Vec3| (a.distance(b) - 2.0).abs() < 0.01;
    let mut work = Work::default();
    let (dark, pale) = (paint(0.20, 0.15, 0.15), paint(0.97, 0.95, 0.89));
    for &tip in &tips {
        // Where the edges from this tip are cut, a third of the way along.
        let cuts: Vec<Vec3> = tips
            .iter()
            .filter(|&&other| near(tip, other))
            .map(|&other| tip.lerp(other, 1.0 / 3.0))
            .collect();
        patch(&mut work, cuts, dark);
    }
    for (a, &one) in tips.iter().enumerate() {
        for (b, &two) in tips.iter().enumerate().skip(a + 1) {
            for &three in tips.iter().skip(b + 1) {
                if near(one, two) && near(two, three) && near(three, one) {
                    let cuts = [(one, two), (two, three), (three, one)]
                        .iter()
                        .flat_map(|(from, to)| {
                            [from.lerp(*to, 1.0 / 3.0), from.lerp(*to, 2.0 / 3.0)]
                        })
                        .collect();
                    patch(&mut work, cuts, pale);
                }
            }
        }
    }
    work.mesh()
}

/// One panel of the ball: its corners pushed out to the round, with a stitched rim.
fn patch(work: &mut Work, mut corners: Vec<Vec3>, color: Vec3) {
    const CUTS: usize = 3;
    let middle = corners.iter().sum::<Vec3>() / corners.len() as f32;
    let (u, v) = middle.normalize().any_orthonormal_pair();
    let angle = |at: &Vec3| (*at - middle).dot(v).atan2((*at - middle).dot(u));
    corners.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    let count = corners.len();
    let rim: Vec<Vec3> = (0..count * CUTS)
        .map(|step| {
            let (from, to) = (corners[step / CUTS], corners[(step / CUTS + 1) % count]);
            from.lerp(to, (step % CUTS) as f32 / CUTS as f32)
        })
        .collect();
    let seam = paint(0.42, 0.36, 0.33);
    let hub = {
        let out = middle.normalize();
        work.point(out * RADIUS, out, color)
    };
    let mut inner: Option<Vec<u32>> = None;
    for (share, low, color) in [(0.5, 0.0, color), (0.9, 0.0, color), (1.0, 0.03, seam)] {
        let ring: Vec<u32> = rim
            .iter()
            .map(|&at| {
                let out = middle.lerp(at, share).normalize();
                work.point(out * RADIUS * (1.0 - low), out, color)
            })
            .collect();
        for index in 0..ring.len() {
            let next = (index + 1) % ring.len();
            match &inner {
                None => work.indices.extend([hub, ring[index], ring[next]]),
                Some(inner) => work.indices.extend([
                    inner[index],
                    ring[index],
                    ring[next],
                    inner[index],
                    ring[next],
                    inner[next],
                ]),
            }
        }
        inner = Some(ring);
    }
}

/// A flat ring on the ground, or in the air facing +Z, `radius` to its middle line.
pub(crate) fn ring(radius: f32, wide: f32, gaps: u32) -> Mesh {
    let mut work = Work::default();
    const STEPS: u32 = 48;
    let part = std::f32::consts::TAU / STEPS as f32;
    let mut last: Option<[u32; 2]> = None;
    for step in 0..=STEPS {
        let way = Vec2::from_angle(step as f32 * part);
        let pair = [radius - wide / 2.0, radius + wide / 2.0]
            .map(|reach| work.point((way * reach).extend(0.0), Vec3::Z, Vec3::ONE));
        // Cut into dashes where asked to be.
        let gap = gaps > 0 && step * gaps * 2 / STEPS % 2 == 1;
        if let (Some([a, b]), false) = (last, gap) {
            let [d, c] = pair;
            work.indices.extend([a, b, c, a, c, d]);
        }
        last = Some(pair);
    }
    work.mesh()
}

/// A round patch of shade facing +Z, one across: even in the middle and gone at the edge.
pub(crate) fn shade() -> Mesh {
    const STEPS: u32 = 24;
    const RINGS: [(f32, f32); 4] = [(0.0, 1.0), (0.2, 0.9), (0.33, 0.45), (0.5, 0.0)];
    let mut work = Work::default();
    for (reach, dark) in RINGS {
        for step in 0..STEPS {
            let way = Vec2::from_angle(step as f32 * std::f32::consts::TAU / STEPS as f32);
            let point = work.point((way * reach).extend(0.0), Vec3::Z, Vec3::ZERO);
            work.colors[point as usize][3] = dark;
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for step in 0..STEPS {
            let (a, b) = (ring * STEPS + step, ring * STEPS + (step + 1) % STEPS);
            work.indices
                .extend([a, a + STEPS, b + STEPS, a, b + STEPS, b]);
        }
    }
    work.mesh()
}

/// A plump star facing +Z, one across from its middle to a tip, with a pale edge that shows it up
/// against anything.
pub(crate) fn star(tips: u32, inner: f32, color: Color) -> Mesh {
    let mut work = Work::default();
    for (size, up, color) in [
        (1.0, 0.0, Vec3::new(1.0, 0.96, 0.84)),
        (0.74, 0.02, color.to_linear().to_vec3()),
    ] {
        let hub = work.point(Vec3::Z * up, Vec3::Z, color);
        let points: Vec<u32> = (0..tips * 2)
            .map(|index| {
                let turn = index as f32 * std::f32::consts::PI / tips as f32;
                let way = Vec2::from_angle(turn + std::f32::consts::FRAC_PI_2);
                let reach = if index % 2 == 0 { size } else { size * inner };
                work.point((way * reach).extend(up), Vec3::Z, color)
            })
            .collect();
        for index in 0..points.len() {
            work.indices
                .extend([hub, points[index], points[(index + 1) % points.len()]]);
        }
    }
    work.mesh()
}

/// What hangs over a power lying on the pitch, facing +Z and about one high.
pub(crate) fn emblem(power: Power) -> Mesh {
    let color = power.color().to_linear().to_vec3();
    let outline: Vec<Vec2> = match power {
        // A flame, its tip blown to one side.
        Power::Fire => [
            (0.10, 0.56),
            (0.02, 0.30),
            (0.16, 0.16),
            (0.24, 0.26),
            (0.33, 0.02),
            (0.30, -0.22),
            (0.14, -0.40),
            (-0.12, -0.41),
            (-0.30, -0.24),
            (-0.32, 0.00),
            (-0.20, 0.20),
            (-0.08, 0.34),
        ]
        .map(Vec2::from)
        .into(),
        // A bolt.
        Power::Boots => [
            (0.12, 0.54),
            (-0.30, -0.08),
            (-0.05, -0.08),
            (-0.14, -0.54),
            (0.30, 0.12),
            (0.05, 0.12),
        ]
        .map(Vec2::from)
        .into(),
        // Six points of ice.
        Power::Frost => (0..12)
            .map(|index| {
                let reach = if index % 2 == 0 { 0.52 } else { 0.17 };
                Vec2::from_angle((index as f32 * 30.0 + 90.0).to_radians()) * reach
            })
            .collect(),
        // A shield.
        Power::Wall => [
            (0.0, 0.46),
            (-0.36, 0.34),
            (-0.35, -0.04),
            (-0.21, -0.32),
            (0.0, -0.50),
            (0.21, -0.32),
            (0.35, -0.04),
            (0.36, 0.34),
        ]
        .map(Vec2::from)
        .into(),
    };
    let mut work = Work::default();
    // A pale edge, then the colour, then a lighter heart, from in front and from behind.
    for face in [1.0, -1.0] {
        for (size, up, color) in [
            (1.28, 0.02, Vec3::new(1.0, 0.96, 0.84)),
            (1.0, 0.03, color),
            (0.5, 0.04, color.lerp(Vec3::ONE, 0.45)),
        ] {
            let up = up * face;
            let hub = work.point(Vec3::Z * up, Vec3::Z * face, color);
            let points: Vec<u32> = outline
                .iter()
                .map(|&at| work.point((at * size).extend(up), Vec3::Z * face, color))
                .collect();
            for index in 0..points.len() {
                work.indices
                    .extend([hub, points[index], points[(index + 1) % points.len()]]);
            }
        }
    }
    work.mesh()
}

/// An arrowhead pointing down, to hang over someone.
pub(crate) fn pointer() -> Mesh {
    let mut work = Work::default();
    for (width, bottom, height, depth, color) in [
        (0.21, 0.0, 0.34, 0.0, Vec3::splat(0.015)),
        (0.145, 0.07, 0.30, 0.01, Vec3::ONE),
    ] {
        let tip = Vec3::new(0.0, bottom, depth);
        let left = Vec3::new(-width, height, depth);
        let right = Vec3::new(width, height, depth);
        work.face([tip, right, left, left], color);
    }
    work.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn positions(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        at.iter().map(|&at| at.into()).collect()
    }

    /// The middle of every triangle, and the way it faces.
    fn faces(mesh: &Mesh) -> Vec<(Vec3, Vec3)> {
        let at = positions(mesh);
        let corners: Vec<usize> = mesh.indices().unwrap().iter().collect();
        corners
            .as_chunks()
            .0
            .iter()
            .map(|&[a, b, c]| (at[a], at[b], at[c]))
            .map(|(a, b, c)| ((a + b + c) / 3.0, (b - a).cross(c - a)))
            .collect()
    }

    #[test]
    fn the_ground_faces_up_and_the_ball_faces_out() {
        for (_, facing) in faces(&surroundings()).into_iter().chain(faces(&grass())) {
            assert!(facing.y > 0.0, "{facing}");
        }
        for (at, facing) in faces(&ball()) {
            assert!(facing.dot(at) > 0.0, "{at} {facing}");
        }
    }

    #[test]
    fn the_open_ground_leaves_no_gap_beside_the_turf_and_is_not_drawn_under_it() {
        let (mut nearest, mut furthest) = (f32::MAX, 0.0_f32);
        for (at, _) in faces(&surroundings()) {
            let off = (at.xz().abs() - HALF).max_element();
            nearest = nearest.min(off);
            furthest = furthest.max(at.length());
        }
        assert!(nearest > -2.0, "drawn {nearest} m under the turf");
        assert!(nearest < EDGE && furthest > 50.0);
    }

    #[test]
    fn the_ball_is_round() {
        let points = positions(&ball());
        assert!(points.len() < 6_000);
        for at in points {
            assert!(
                (RADIUS * 0.96..RADIUS * 1.001).contains(&at.length()),
                "{at}"
            );
        }
    }

    #[test]
    fn the_net_closes_the_goal_behind_the_line() {
        let (mesh, outs) = net();
        let points = positions(&mesh);
        assert_eq!(points.len(), outs.len());
        for (at, out) in points.iter().zip(&outs) {
            assert!(at.x >= HALF.x - 0.001 && at.y >= 0.0 && at.y <= BAR + 0.1);
            // Out leads away from the middle of the goal.
            let inside = Vec3::new(HALF.x + 0.4, 0.9, 0.0);
            assert!((*at - inside).dot(*out) > 0.0, "{at} {out}");
        }
    }

    #[test]
    fn the_boards_leave_the_mouth_of_the_goal_open() {
        let low = |at: &Vec3| at.x > HALF.x - 0.01 && at.x < HALF.x + 0.1 && at.y < BAR - 0.1;
        let cages = (0..8).flat_map(cage).flat_map(|mesh| positions(&mesh));
        for at in positions(&goals()).into_iter().chain(cages).filter(low) {
            assert!(at.z.abs() > MOUTH - 0.05, "{at}");
        }
    }

    #[test]
    fn the_cage_stands_all_round_and_never_inside_the_pitch() {
        for side in 0..8 {
            let [a, b] = ends(side);
            assert!(a.distance(b) > 3.0, "{side}: {a} {b}");
            // The next side starts where this one ends.
            assert!(
                (0..8).any(|other| other != side && ends(other)[0].distance(b) < 0.01),
                "{side}"
            );
            let (faces, _) = field::boards()[side];
            // Left to right for someone who looks at it from inside, or its signs are mirrored.
            let (ahead, across) = (-faces.extend(0.0), (b - a).extend(0.0));
            assert!(ahead.xzy().cross(across.xzy()).y < 0.0, "{side}");
            let [frame, _, wire] = cage(side).map(|mesh| positions(&mesh));
            assert_eq!(wire.is_empty(), field::is_near(faces));
            for at in frame.into_iter().chain(wire) {
                let gap = at.xz().dot(faces) + field::boards()[side].1;
                assert!(gap < 0.02, "{side}: {at}");
            }
        }
    }
}
