//! The stonework of the paths: flags by the house, cobbles in town and a rougher trail
//! elsewhere, edged with stones, gravel and grass, all drawn as one mesh.

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use super::{ground::Ground, height, past_turf, paths, relief, town};
use crate::farm::{Painted, Sites, dock_at, harbour, in_field, pond, turf_line};

/// The step from one course of stones to the next.
const COURSE: f32 = 0.34;

const STONES: [[f32; 3]; 6] = [
    [0.58, 0.56, 0.62],
    [0.62, 0.60, 0.66],
    [0.55, 0.54, 0.60],
    [0.66, 0.62, 0.64],
    [0.60, 0.58, 0.57],
    [0.52, 0.52, 0.58],
];
/// Full has the sky's own blue on them, so there they are cut from warmer stone.
const WARM_STONES: [[f32; 3]; 6] = [
    [0.60, 0.55, 0.47],
    [0.66, 0.61, 0.52],
    [0.54, 0.50, 0.44],
    [0.68, 0.61, 0.50],
    [0.57, 0.54, 0.50],
    [0.51, 0.47, 0.41],
];

fn stones() -> &'static [[f32; 3]; 6] {
    if crate::quality::low() {
        &STONES
    } else {
        &WARM_STONES
    }
}

const GRAVEL: [[f32; 3]; 3] = [[0.58, 0.50, 0.39], [0.44, 0.39, 0.32], [0.70, 0.62, 0.49]];
const GRASS: [[f32; 3]; 3] = [[0.36, 0.48, 0.22], [0.47, 0.56, 0.25], [0.29, 0.41, 0.20]];
const LEAVES: [[f32; 3]; 3] = [[0.72, 0.45, 0.15], [0.62, 0.27, 0.12], [0.78, 0.62, 0.22]];
const BLOOMS: [[f32; 3]; 3] = [[0.96, 0.94, 0.86], [0.96, 0.79, 0.26], [0.62, 0.55, 0.86]];

#[derive(Clone, Copy)]
enum Laid {
    Flags,
    Cobbles,
    Trail,
}

fn laid(at: Vec2) -> Laid {
    if at.y > 24.0 {
        Laid::Cobbles
    } else if at.distance(Vec2::new(-0.8, -4.5)) < 8.0 {
        Laid::Flags
    } else {
        Laid::Trail
    }
}

#[derive(Default)]
struct Paving {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    normals: Vec<[f32; 3]>,
    /// Stones already set, so that paths share their junctions.
    set: Vec<(Vec2, f32)>,
}

impl Paving {
    fn triangle(&mut self, corners: [Vec3; 3], color: [f32; 3]) {
        let [r, g, b] = color.map(|c| c.clamp(0.0, 1.0));
        let color = Color::srgb(r, g, b).to_linear();
        let normal = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .normalize_or_zero();
        for corner in corners {
            self.positions.push(corner.to_array());
            self.normals.push(normal.to_array());
            self.colors.push([color.red, color.green, color.blue, 1.0]);
        }
    }

    fn surface(&mut self, corners: [Vec3; 3], color: [f32; 3], normals: [Vec3; 3]) {
        self.triangle(corners, color);
        let start = self.normals.len() - 3;
        self.normals[start..].copy_from_slice(&normals.map(|normal| normal.to_array()));
    }

    /// A low rounded stone, with its rim buried in the terrain.
    fn stone(&mut self, at: Vec2, radius: Vec2, turn: f32, high: f32, color: [f32; 3], key: u32) {
        let sides = if crate::quality::low() { 6 } else { 12 };
        let high = high.min(radius.min_element() * 0.22);
        let ring: Vec<Vec2> = (0..sides)
            .map(|i| {
                let angle =
                    (i as f32 + random(key, 10 + i) * 0.18) / sides as f32 * std::f32::consts::TAU;
                let reach = 0.91 + random(key, 20 + i) * 0.12;
                Vec2::from_angle(turn).rotate(Vec2::from_angle(angle) * radius * reach)
            })
            .collect();
        let point = |offset: Vec2, scale: f32, lift: f32| {
            let p = at + offset * scale;
            Vec3::new(p.x, height(p.x, p.y) + lift, p.y)
        };
        let normal =
            |p: Vec2, slope: f32| Vec3::new(p.x / radius.x, slope, p.y / radius.y).normalize();
        let top = point(Vec2::ZERO, 0.0, high + 0.009);
        for i in 0..sides as usize {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let (low_a, low_b) = (point(a, 1.0, -0.004), point(b, 1.0, -0.004));
            let (cap_a, cap_b) = (
                point(a, 0.76, high * 0.88 + 0.007),
                point(b, 0.76, high * 0.88 + 0.007),
            );
            let (na, nb) = (normal(a, 2.8), normal(b, 2.8));
            self.surface([low_a, low_b, cap_a], color, [na, nb, na]);
            self.surface([low_b, cap_b, cap_a], color, [nb, nb, na]);
            self.surface([top, cap_b, cap_a], color, [Vec3::Y, nb, na]);
        }
    }

    /// Sets a stone unless one already lies there.
    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, at: Vec2, radius: Vec2, turn: f32, high: f32, color: [f32; 3], key: u32) {
        if open(at) {
            self.bed(at, radius, turn, high, color, key);
        }
    }

    /// As `lay`, but wherever it is asked, the water's edge included.
    fn bed(&mut self, at: Vec2, radius: Vec2, turn: f32, high: f32, color: [f32; 3], key: u32) {
        let size = radius.min_element();
        if self
            .set
            .iter()
            .any(|(other, reach)| other.distance(at) < (size + reach) * 0.92)
        {
            return;
        }
        self.set.push((at, size));
        self.stone(at, radius, turn, high, color, key);
    }

    /// A few blades of grass pushing in from the verge.
    fn tuft(&mut self, at: Vec2, key: u32) {
        if !open(at) {
            return;
        }
        let ground = height(at.x, at.y);
        for blade in 0..6 {
            let angle = random(key, 40 + blade) * std::f32::consts::TAU;
            let way = Vec2::from_angle(angle);
            let foot = at + way * random(key, 50 + blade) * 0.07;
            let tip = foot + way * (0.03 + random(key, 60 + blade) * 0.05);
            let tall = 0.07 + random(key, 70 + blade) * 0.09;
            let side = way.perp() * 0.004;
            let a = Vec3::new(foot.x + side.x, ground, foot.y + side.y);
            let b = Vec3::new(foot.x - side.x, ground, foot.y - side.y);
            let c = Vec3::new(tip.x, ground + tall, tip.y);
            let color = GRASS[blade as usize % GRASS.len()];
            self.triangle([a, b, c], color);
            self.triangle([b, a, c], color);
        }
        if random(key, 80) < 0.3 {
            self.bloom(at, ground, key);
        }
    }

    /// Two or three daisies among a tuft.
    fn bloom(&mut self, at: Vec2, ground: f32, key: u32) {
        let color = BLOOMS[(random(key, 81) * 3.0) as usize % 3];
        for head in 0..2 + u32::from(random(key, 82) > 0.5) {
            let p = at + Vec2::from_angle(random(key, 83 + head) * std::f32::consts::TAU) * 0.055;
            let middle = Vec3::new(p.x, ground + 0.085 + random(key, 87 + head) * 0.05, p.y);
            let petal = |i: u32| {
                let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3) * 0.03;
                middle + Vec3::new(way.x, -0.004, way.y)
            };
            for i in 0..6 {
                self.triangle([middle, petal(i + 1), petal(i)], color);
            }
        }
    }

    /// A fallen leaf lying at the verge.
    fn leaf(&mut self, at: Vec2, key: u32) {
        if !open(at) {
            return;
        }
        let ground = height(at.x, at.y) + 0.014 + random(key, 90) * 0.008;
        let way = Vec2::from_angle(random(key, 91) * std::f32::consts::TAU);
        let (long, side) = (way * 0.055, way.perp() * 0.028);
        let spot = |p: Vec2, lift: f32| Vec3::new(p.x, ground + lift, p.y);
        let color = LEAVES[(random(key, 92) * 3.0) as usize % 3];
        let [tip, stem] = [spot(at + long, 0.012), spot(at - long, 0.0)];
        self.triangle([stem, tip, spot(at + side, 0.004)], color);
        self.triangle([stem, spot(at - side, 0.004), tip], color.map(|c| c * 0.82));
    }
}

/// Dry level ground, where stones can be bedded, with no other surface on it.
fn open(at: Vec2) -> bool {
    past_turf(at.x, at.y) < -0.55 && pond::within(at) < -0.2 && town::laid().at(at).is_none()
}

/// A repeatable number in [0, 1) for one `salt` of one stone.
fn random(key: u32, salt: u32) -> f32 {
    let mut x = key.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 13;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

fn pick(colors: &[[f32; 3]], roll: f32, tone: f32) -> [f32; 3] {
    let color = colors[((roll * colors.len() as f32) as usize).min(colors.len() - 1)];
    color.map(|c| c + (tone - 0.5) * 0.09)
}

/// One course across the path at `at`, running `ahead`.
fn course(paving: &mut Paving, at: Vec2, ahead: Vec2, key: u32) {
    let across = ahead.perp();
    let turn = ahead.to_angle();
    let roll = |salt: u32| random(key, salt);
    // Each stone of the course: offset across and along, then its two radii.
    let put = |paving: &mut Paving, n: u32, side: f32, radius: Vec2, high: f32| {
        let key = key.wrapping_mul(31).wrapping_add(n);
        let at = at
            + across * (side + (random(key, 2) - 0.5) * 0.08)
            + ahead * ((random(key, 3) - 0.5) * 0.1);
        let color = pick(stones(), random(key, 4), random(key, 5));
        let turn = turn + (random(key, 6) - 0.5) * 0.9;
        paving.lay(at, radius, turn, high, color, key);
    };
    match laid(at) {
        Laid::Flags | Laid::Trail => {
            // Big irregular flagstones laid tight, each course staggered on the last,
            // with a stone now and then missing so the edge stays ragged.
            let stagger = key.is_multiple_of(2);
            let (count, first, step) = if stagger {
                (3, -0.3, 0.3)
            } else {
                (2, -0.15, 0.3)
            };
            let missing = if matches!(laid(at), Laid::Flags) {
                0.04
            } else {
                0.16
            };
            for n in 0..count {
                if roll(30 + n) < missing {
                    continue;
                }
                let radius = Vec2::new(0.15 + roll(n) * 0.06, 0.15 + roll(8 + n) * 0.05);
                let side = first + step * n as f32 + (roll(16 + n) - 0.5) * 0.04;
                put(paving, n, side, radius, 0.05 + roll(24 + n) * 0.03);
            }
        }
        Laid::Cobbles => {
            for n in 0..5 {
                let radius = Vec2::new(0.085 + roll(n) * 0.045, 0.08 + roll(8 + n) * 0.035);
                let side = (n as f32 - 2.0) * 0.185;
                put(paving, n, side, radius, 0.045 + roll(16 + n) * 0.032);
            }
        }
    }
    // Both verges: an edging stone, grit, or grass creeping over.
    for (n, sign) in [(20, -1.0), (21, 1.0)] {
        let key = key.wrapping_mul(31).wrapping_add(n);
        let edge = at + across * sign * (0.41 + random(key, 1) * 0.19);
        // Where another path crosses, the way stays open.
        if paths::distance(edge) < 0.34 {
            continue;
        }
        let what = random(key, 2);
        if what < 0.43 {
            let radius = Vec2::new(0.07 + random(key, 3) * 0.07, 0.06 + random(key, 4) * 0.035);
            let color = pick(stones(), random(key, 5), random(key, 6));
            paving.lay(
                edge,
                radius,
                turn,
                0.07 + random(key, 7) * 0.045,
                color,
                key,
            );
        } else if what < 0.80 {
            paving.tuft(edge, key);
        }
        if random(key, 14) < 0.14 {
            paving.leaf(edge - across * sign * random(key, 15) * 0.2, key);
        }
        for grit in 0..3 {
            let key = key.wrapping_mul(7).wrapping_add(grit);
            if random(key, 8) < 0.5 {
                let offset = across * sign * (random(key, 9) * 0.22 - 0.2)
                    + ahead * (random(key, 10) - 0.5) * COURSE;
                let size = 0.016 + random(key, 11) * 0.02;
                let color = pick(&GRAVEL, random(key, 12), random(key, 13));
                paving.lay(
                    edge + offset,
                    Vec2::splat(size),
                    turn,
                    size * 1.15,
                    color,
                    key,
                );
            }
        }
    }
}

/// Loose pebbles trodden into the yards and aprons, so bare earth is not one flat sheet.
fn litter(paving: &mut Paving, ground: &Ground) {
    for row in 0..160u32 {
        for column in 0..100u32 {
            let key = 1_000_000 + row * 100 + column;
            let at = Vec2::new(
                column as f32 * 0.4 - 31.0 + random(key, 1) * 0.36,
                row as f32 * 0.4 - 30.0 + random(key, 2) * 0.36,
            );
            if random(key, 3) > 0.22 || !ground.apron_at(at) || in_field(at) {
                continue;
            }
            // Mostly grit, with the odd flat stone among it.
            let size = 0.018 + random(key, 4).powi(3) * 0.085;
            let color = pick(stones(), random(key, 5), random(key, 6));
            let radius = Vec2::new(size, size * (0.65 + random(key, 7) * 0.3));
            let turn = random(key, 8) * std::f32::consts::TAU;
            paving.lay(at, radius, turn, size * 0.55, color, key);
        }
    }
}

/// Sea-worn pebbles with a knot of larger rocks here and there.
fn knot(paving: &mut Paving, at: Vec2, key: u32) {
    let roll = |salt: u32| random(key, salt);
    // Rocks come in families: a big one with smaller ones against it.
    let big = roll(1) < 0.16;
    let count = if big { 5 } else { 3 };
    for n in 0..count {
        let key = key.wrapping_mul(31).wrapping_add(n);
        let size = if big && n == 0 {
            0.15 + random(key, 2) * 0.09
        } else {
            0.022 + random(key, 2).powi(2) * if big { 0.09 } else { 0.06 }
        };
        let spread = if n == 0 {
            0.0
        } else {
            0.08 + size + random(key, 3) * 0.2
        };
        let p = at + Vec2::from_angle(random(key, 4) * std::f32::consts::TAU) * spread;
        // Darker where the water keeps them wet.
        let wet = if past_turf(p.x, p.y) > -0.3 || pond::within(p) > -0.12 {
            0.68
        } else {
            1.0
        };
        let color = pick(stones(), random(key, 5), random(key, 6)).map(|c| c * wet);
        let radius = Vec2::new(size, size * (0.62 + random(key, 7) * 0.33));
        let turn = random(key, 8) * std::f32::consts::TAU;
        paving.bed(p, radius, turn, size * 0.7, color, key);
    }
}

/// Stones strewn along the beach, round the pond and about the foot of every boulder.
fn shingle(paving: &mut Paving, ground: &Ground) {
    // The quays and landings are kept swept.
    let clear = |at: Vec2| {
        !ground.apron_at(at)
            && harbour().iter().all(|(quay, _)| quay.distance(at) > 2.6)
            && at.distance(dock_at()) > 2.0
    };
    for i in 0..260u32 {
        let key = 2_000_000 + i;
        let z = -30.0 + i as f32 * 0.34;
        let at = Vec2::new(turf_line(z) - 1.05 + random(key, 20) * 0.72, z);
        if clear(at) {
            knot(paving, at, key);
        }
    }
    for i in 0..520u32 {
        let key = 3_000_000 + i;
        let angle = (i as f32 + random(key, 20)) / 520.0 * std::f32::consts::TAU;
        let at = pond::bank(angle, random(key, 21) * 0.75 - 0.2);
        if clear(at) {
            knot(paving, at, key);
        }
    }
    for (i, &(x, z, size)) in relief::boulders().iter().enumerate() {
        for n in 0..9u32 {
            let key = 4_000_000 + i as u32 * 16 + n;
            let angle = (n as f32 + random(key, 20)) * 0.7;
            let reach = relief::BOULDER_GIRTH * size + random(key, 21) * 0.3;
            let at = Vec2::new(x, z) + Vec2::from_angle(angle) * reach;
            // Stones are kept to the level ground.
            if !relief::steep(at) && relief::lift(at.x, at.y).abs() < 0.05 {
                let radius = Vec2::splat(0.03 + random(key, 2).powi(2) * 0.09);
                let color = pick(stones(), random(key, 5), random(key, 6));
                paving.bed(at, radius, angle, radius.x * 0.7, color, key);
            }
        }
    }
}

pub(super) fn mesh(sites: &Sites, painted: &Painted) -> Mesh {
    let spurs = paths::spurs(sites);
    let mut paving = Paving::default();
    let mut key = 0u32;
    for path in paths::fixed()
        .iter()
        .map(Vec::as_slice)
        .chain(spurs.iter().map(<[_; 2]>::as_slice))
    {
        for leg in path.windows(2) {
            let (from, to) = (Vec2::from(leg[0]), Vec2::from(leg[1]));
            let ahead = (to - from).normalize_or_zero();
            let steps = (from.distance(to) / COURSE).ceil().max(1.0) as u32;
            for step in 0..steps {
                key = key.wrapping_add(1);
                let at = from.lerp(to, (step as f32 + 0.5) / steps as f32);
                course(&mut paving, at, ahead, key);
            }
        }
    }
    let ground = Ground::new(sites);
    litter(&mut paving, &ground);
    shingle(&mut paving, &ground);
    // Painted ground takes the place of whatever was laid there.
    if !painted.is_empty() {
        let under: Vec<bool> = paving
            .positions
            .chunks(3)
            .map(|face| {
                let middle = face
                    .iter()
                    .fold(Vec2::ZERO, |sum, p| sum + Vec2::new(p[0], p[2]));
                painted.at(middle / face.len() as f32).is_some()
            })
            .collect();
        let mut at = 0;
        paving.positions.retain(|_| {
            at += 1;
            !under[(at - 1) / 3]
        });
        let mut at = 0;
        paving.colors.retain(|_| {
            at += 1;
            !under[(at - 1) / 3]
        });
        let mut at = 0;
        paving.normals.retain(|_| {
            at += 1;
            !under[(at - 1) / 3]
        });
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, paving.positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, paving.colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, paving.normals);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_stones_are_buried_low_and_have_soft_upward_normals() {
        let mut paving = Paving::default();
        let at = Vec2::new(-8.5, -3.0);
        paving.stone(at, Vec2::new(0.2, 0.15), 0.3, 0.08, STONES[0], 42);
        for (point, normal) in paving.positions.iter().zip(&paving.normals) {
            let ground = height(point[0], point[2]);
            assert!((-0.005..0.05).contains(&(point[1] - ground)));
            assert!(normal[1] > 0.8);
            assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 0.001);
        }
    }

    #[test]
    fn stones_stay_low_and_off_the_beds() {
        let mesh = mesh(&Sites::default(), &Default::default());
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(positions.len() > 10_000);
        for &[x, y, z] in positions {
            assert!(y < 0.2, "{x} {y} {z}");
            assert_eq!(crate::farm::plot_at(Vec2::new(x, z)), None, "{x} {z}");
        }
    }
}
