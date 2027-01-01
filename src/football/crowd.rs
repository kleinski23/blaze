//! Those who watch the football from behind the fence, and what they sit on. They are pictures of
//! the villagers that turn to the camera, all in one mesh, so that a full stand costs next to
//! nothing. `scripts/render-football-crowd.py` takes the pictures.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use super::{
    Card, Kickabout, Teams, field,
    pitch::{self, Work},
    play::{self, AWAY, Event, HOME, Phase},
};
use crate::character::villagers::club_color;

/// The sheet: how many pictures it has across and down, how many of each villager, how many
/// villagers are on it, and how many of those, the first ones, sit when nothing happens.
const ACROSS: usize = 15;
const DOWN: usize = 11;
const POSES: usize = 5;
const FACES: usize = 32;
const SEATED: usize = 22;
/// How big one picture is out here, in metres, and how far their feet are up in it.
const TALL: f32 = 2.36 * crate::character::SIZE;
const WIDE: f32 = TALL * 160.0 / 208.0;
const FEET: f32 = 0.10 * crate::character::SIZE;
/// How high over their feet they sit.
const SEAT: f32 = 0.26;

/// The stand: half its length, where its first row is, and how far back and up each further one.
const STAND: f32 = 6.9;
const FRONT: f32 = -10.55;
const ROWS: [usize; 3] = [14, 13, 14];
const BACK: f32 = 0.85;
const RISE: f32 = 0.34;
/// The middles of the benches to either side of it, and half their length.
const BENCHES: [f32; 2] = [-9.4, 9.4];
const BENCH: f32 = 1.25;
/// Who stands at the fence, by where.
#[rustfmt::skip]
const STANDING: [(f32, f32); 14] = [
    (-12.7, -9.35), (-11.7, -9.9), (-7.5, -9.75), (-13.6, -8.5),
    (7.45, -9.75), (11.5, -9.8), (12.3, -9.6), (13.7, -8.5),
    (14.9, -7.6), (15.7, -6.6), (16.5, -7.4), (-14.8, -7.5), (-15.6, -6.7), (-16.5, -7.5),
];

/// Who has a flag, by how many come before them in [`places`]: some for either side.
const FLAGS: [usize; 7] = [1, 4, 8, 11, 14, 41, 47];
/// How high a flag is held, how long its pole is over that, and how big the cloth is.
const GRIP: f32 = 0.62;
const POLE: f32 = 1.15;
const CLOTH: Vec2 = Vec2::new(0.80, 0.50);
/// In how many pieces the cloth waves.
const FOLDS: usize = 8;

/// Whether this villager is here for the visitors. Their scarves are in the pictures, in a green
/// that `crowd.wesl` dyes.
fn visits(who: usize) -> bool {
    who % 3 == 1
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(crate) struct Crowd {
    /// As `crowd.wesl` has it: the moods of either side, what holds for all, and the colour of
    /// the visitors.
    #[uniform(0)]
    moods: [Vec4; 4],
    #[texture(1)]
    #[sampler(2)]
    sheet: Handle<Image>,
}

impl Crowd {
    pub(super) fn new(sheet: Handle<Image>) -> Self {
        Self {
            moods: [
                Vec4::ZERO,
                Vec4::ZERO,
                Vec4::new(1.0, 1.0 / ACROSS as f32, 0.0, 0.0),
                Vec4::ONE,
            ],
            sheet,
        }
    }
}

impl Material for Crowd {
    fn vertex_shader() -> ShaderRef {
        "shaders/crowd.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/crowd.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    // In front of the pictures of the village, and behind the fence and all that flies about.
    fn depth_bias(&self) -> f32 {
        -50.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// Where everybody's feet are, and which of the villagers it is. The furthest come first.
fn places() -> Vec<(Vec3, usize)> {
    let mut places: Vec<(Vec3, usize)> = Vec::new();
    let mut sit = |at: Vec3| {
        // Whoever is furthest from their nearest twin.
        let room = |who: usize| {
            places
                .iter()
                .filter(|(_, other)| *other == who)
                .map(|(other, _)| at.distance(*other))
                .fold(100.0, f32::min)
        };
        let who = (0..SEATED).map(|k| (k * 5 + 3) % SEATED);
        let who = who.max_by(|a, b| room(*a).total_cmp(&room(*b)));
        places.push((at, who.unwrap_or(0)));
    };
    for (row, &count) in ROWS.iter().enumerate().rev() {
        let gap = STAND * 2.0 / count as f32;
        for seat in 0..count {
            // Nobody sits in quite the same place on every row, and here and there one is empty.
            if (seat * 7 + row * 5) % 11 == 3 {
                continue;
            }
            let aside = (world(seat, row) - 0.5) * 0.22;
            let x = (seat as f32 + 0.5) * gap - STAND + aside;
            sit(row_at(row) + Vec3::new(x, 0.0, 0.20));
        }
    }
    for middle in BENCHES {
        for seat in [-0.78, 0.04, 0.80] {
            sit(Vec3::new(middle + seat, 0.0, FRONT + 0.36));
        }
    }
    for (index, (x, z)) in STANDING.into_iter().enumerate() {
        let who = SEATED + index * 3 % (FACES - SEATED);
        places.push((Vec3::new(x, 0.0, z), who));
    }
    places.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
    places
}

fn world(seat: usize, row: usize) -> f32 {
    crate::world::mottle(seat as f32 * 3.7 + 1.0, row as f32 * 5.3)
}

/// The middle of a row, where the feet of those on it are.
fn row_at(row: usize) -> Vec3 {
    let up = row as f32;
    Vec3::new(0.0, RISE * up, FRONT - BACK * up)
}

pub(super) fn people() -> Mesh {
    let (mut positions, mut normals, mut colors, mut spots) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut indices = Vec::new();
    for (number, (at, who)) in places().into_iter().enumerate() {
        let cell = who * POSES;
        let (column, row) = ((cell % ACROSS) as f32, (cell / ACROSS) as f32);
        // Every other one the other way round, as twins are easy to spot.
        let turned = number % 2 == 1;
        let own = (number as f32 * 0.618_034).fract();
        let town = f32::from(visits(who));
        let first = positions.len() as u32;
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            positions.push(at.to_array());
            normals.push([(x - 0.5) * WIDE, y * TALL - FEET, 0.0]);
            colors.push([own, town, 0.0, 1.0]);
            let u = if turned { 1.0 - x } else { x };
            spots.push([(column + u) / ACROSS as f32, (row + 1.0 - y) / DOWN as f32]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        if !FLAGS.contains(&number) {
            continue;
        }
        // The pole and the cloth on it, in strips from the pole outward.
        let hand = at + Vec3::Y * GRIP;
        let mut strip = |x: f32, low: f32, high: f32, along: f32, joined: bool| {
            let next = positions.len() as u32;
            for (y, v) in [(low, 1.0), (high, 0.0)] {
                positions.push(hand.to_array());
                normals.push([x, y, 0.0]);
                colors.push([own, town, 1.0, 1.0]);
                spots.push([along, v]);
            }
            if joined {
                indices.extend([0, 2, 3, 0, 3, 1].map(|corner| next - 2 + corner));
            }
        };
        // Under nought along is wood.
        strip(-0.02, -0.25, POLE, -1.0, false);
        strip(0.02, -0.25, POLE, -1.0, true);
        for fold in 0..=FOLDS {
            let along = fold as f32 / FOLDS as f32;
            strip(
                0.02 + along * CLOTH.x,
                POLE - CLOTH.y,
                POLE,
                along,
                fold > 0,
            );
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, spots);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// The stand and the benches, of planks on posts.
pub(super) fn seats() -> Mesh {
    let mut work = Work::default();
    let (plank, post) = (
        pitch::paint(0.70, 0.50, 0.31),
        pitch::paint(0.36, 0.25, 0.17),
    );
    let team = pitch::paint(0.18, 0.39, 0.36);
    let mut slab = |at: Vec3, half: Vec3, color| {
        work.slab(Transform::from_translation(at), half, color);
    };
    for row in 0..ROWS.len() {
        let at = row_at(row);
        slab(
            at + Vec3::Y * (SEAT - 0.03),
            Vec3::new(STAND, 0.03, 0.19),
            plank,
        );
        if row > 0 {
            slab(
                at + Vec3::new(0.0, -0.03, 0.34),
                Vec3::new(STAND, 0.03, 0.17),
                plank,
            );
        }
        for foot in 0..6 {
            let x = (foot as f32 / 5.0 * 2.0 - 1.0) * (STAND - 0.2);
            let high = at.y + SEAT - 0.06;
            slab(
                Vec3::new(x, high / 2.0, at.z),
                Vec3::new(0.05, high / 2.0, 0.05),
                post,
            );
        }
    }
    // A rail behind the last row.
    let last = row_at(ROWS.len() - 1) + Vec3::new(0.0, 0.0, -0.32);
    for up in [0.45, 0.85] {
        slab(last + Vec3::Y * up, Vec3::new(STAND, 0.04, 0.025), team);
    }
    for middle in BENCHES {
        let at = Vec3::new(middle, 0.0, FRONT + 0.16);
        slab(
            at + Vec3::Y * (SEAT - 0.03),
            Vec3::new(BENCH, 0.03, 0.19),
            plank,
        );
        slab(
            at + Vec3::new(0.0, 0.62, -0.22),
            Vec3::new(BENCH, 0.11, 0.025),
            team,
        );
        for x in [-BENCH + 0.15, BENCH - 0.15] {
            slab(
                at + Vec3::new(x, 0.11, 0.0),
                Vec3::new(0.04, 0.11, 0.16),
                post,
            );
            slab(
                at + Vec3::new(x, 0.38, -0.20),
                Vec3::new(0.035, 0.36, 0.03),
                post,
            );
        }
    }
    work.mesh()
}

/// What the two sides of the crowd make of the match, by how many seconds each has left of it.
#[derive(Default)]
pub(crate) struct Feeling {
    /// Whose shot is on its way.
    shot: Option<usize>,
    glad: [f32; 2],
    aghast: [f32; 2],
    claps: [f32; 2],
}

impl Feeling {
    /// `shooter` is the side that shot last, and `wide` whether the ball is beyond a goal line.
    fn hear(&mut self, events: &[Event], shooter: usize, wide: bool, dt: f32) {
        for left in [&mut self.glad, &mut self.aghast, &mut self.claps] {
            *left = left.map(|left| (left - dt).max(0.0));
        }
        for (index, event) in events.iter().enumerate() {
            match *event {
                Event::Shot(_) => self.shot = Some(shooter),
                Event::Goal(by) => {
                    (self.glad[by], self.aghast[by]) = (3.0, 0.0);
                    self.aghast[1 - by] = 2.2;
                    self.shot = None;
                }
                Event::Post => {
                    if let Some(side) = self.shot {
                        self.aghast[side] = 1.6;
                    }
                }
                Event::Save(_) | Event::Block => {
                    if let Some(side) = self.shot.take() {
                        self.aghast[side] = 1.2;
                        self.claps[1 - side] = 2.4;
                    }
                }
                Event::Fence => self.miss(),
                Event::Steal(side) if events[..index].contains(&Event::SlideHit) => {
                    self.claps[side] = 1.6;
                }
                Event::ShowOff(side) => self.claps[side] = 2.0,
                Event::Beaten(side) => self.claps[side] = self.claps[side].max(1.2),
                Event::Control | Event::Pass | Event::Lob | Event::Throw => self.shot = None,
                _ => {}
            }
        }
        if wide {
            self.miss();
        }
    }

    fn miss(&mut self) {
        if let Some(side) = self.shot.take() {
            self.aghast[side] = 1.5;
        }
    }

    /// How glad, aghast and full of applause a side should be.
    fn mood(&self, side: usize, phase: Phase, goals: [u32; 2]) -> Vec3 {
        let mut mood = [self.glad, self.aghast, self.claps].map(|left| left[side] > 0.0);
        match phase {
            Phase::Goal(scorer, _) => mood[0] |= play::side(scorer) == side,
            // The winners cheer, and everybody else claps them off.
            Phase::Over if goals[side] > goals[1 - side] => mood[0] = true,
            Phase::Over => mood[2] = true,
            _ => {}
        }
        Vec3::from_array(mood.map(f32::from))
    }
}

/// Gives the visitors flags and scarves in the colour of their club.
pub(crate) fn flag(
    teams: Res<Teams>,
    stands: Query<&MeshMaterial3d<Crowd>>,
    mut crowds: ResMut<Assets<Crowd>>,
) {
    let color = Srgba::hex(club_color(teams.club)).expect("the cast has hex colours");
    for stand in &stands {
        if let Some(mut crowd) = crowds.get_mut(&stand.0) {
            crowd.moods[3] = LinearRgba::from(color).to_vec4();
        }
    }
}

/// Shows how both sides feel about what has just happened, on the pitch or in a replay.
pub(crate) fn cheer(
    game: Res<Kickabout>,
    time: Res<Time>,
    stands: Query<&MeshMaterial3d<Crowd>>,
    mut crowds: ResMut<Assets<Crowd>>,
    mut feeling: Local<Feeling>,
) {
    if game.card == Some(Card::Start) {
        *feeling = Feeling::default();
    }
    let now = &game.now;
    let wide = game.replay.is_none() && now.ball.at.x.abs() > field::HALF.x;
    let shooter = play::side(now.shot.who);
    feeling.hear(&game.happened, shooter, wide, time.delta_secs());
    for stand in &stands {
        let Some(crowd) = crowds.get(&stand.0) else {
            continue;
        };
        let step = time.delta_secs() * 2.2;
        let mut moods = crowd.moods;
        for side in [HOME, AWAY] {
            let wish = feeling.mood(side, now.phase, now.goals).extend(0.0);
            moods[side] += (wish - moods[side]).clamp(Vec4::splat(-step), Vec4::splat(step));
        }
        moods[2].x = f32::from(!game.steady);
        // Writing it sends it to the graphics card again.
        if moods != crowd.moods
            && let Some(mut crowd) = crowds.get_mut(&stand.0)
        {
            crowd.moods = moods;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::play::Timing;

    #[test]
    fn everybody_watches_from_behind_the_boards_beside_someone_else() {
        let places = places();
        assert!(places.len() > 40);
        for (index, (at, who)) in places.iter().enumerate() {
            assert!(*who < FACES);
            let spot = Vec2::new(at.x, at.z);
            let out = -field::boards()
                .iter()
                .map(|(faces, reach)| spot.dot(*faces) + reach)
                .fold(f32::MAX, f32::min);
            assert!(out > 0.3, "{at}");
            for (other, twin) in &places[index + 1..] {
                let apart = at.distance(*other);
                assert!(apart > 0.45, "{at} {other}");
                assert!(who != twin || apart > 3.0, "twins at {at} {other}");
            }
        }
    }

    #[test]
    fn both_sides_have_flags_and_only_those_who_are_there_hold_one() {
        let places = places();
        let town = FLAGS.map(|number| visits(places[number].1));
        assert!(town.contains(&true) && town.contains(&false), "{town:?}");
    }

    #[test]
    fn a_save_is_clapped_by_one_side_and_mourned_by_the_other() {
        let mut feeling = Feeling::default();
        let mood = |feeling: &Feeling, side| feeling.mood(side, Phase::Play, [0, 0]);
        // Gathering a loose ball is nothing much.
        feeling.hear(&[Event::Save(true)], HOME, false, 0.02);
        assert_eq!(mood(&feeling, AWAY), Vec3::ZERO);
        feeling.hear(&[Event::Shot(Timing::Good)], HOME, false, 0.02);
        feeling.hear(&[Event::Save(true)], HOME, false, 0.02);
        assert_eq!(mood(&feeling, HOME), Vec3::Y);
        assert_eq!(mood(&feeling, AWAY), Vec3::Z);
        feeling.hear(&[], HOME, false, 3.0);
        assert_eq!(mood(&feeling, HOME) + mood(&feeling, AWAY), Vec3::ZERO);
    }

    #[test]
    fn only_a_shot_can_go_wide_and_a_goal_is_no_miss() {
        let mut feeling = Feeling::default();
        feeling.hear(&[], AWAY, true, 0.02);
        assert_eq!(feeling.aghast, [0.0; 2]);
        feeling.hear(&[Event::Shot(Timing::Late)], AWAY, false, 0.02);
        feeling.hear(&[], AWAY, true, 0.02);
        assert!(feeling.aghast[AWAY] > 0.0);
        feeling.hear(&[Event::Goal(AWAY)], AWAY, true, 0.02);
        assert!(feeling.aghast[AWAY] == 0.0 && feeling.glad[AWAY] > 0.0);
        assert!(feeling.aghast[HOME] > 0.0);
    }

    #[test]
    fn at_the_end_the_winners_cheer_and_the_rest_clap() {
        let feeling = Feeling::default();
        assert_eq!(feeling.mood(HOME, Phase::Over, [2, 1]), Vec3::X);
        assert_eq!(feeling.mood(AWAY, Phase::Over, [2, 1]), Vec3::Z);
        assert_eq!(feeling.mood(HOME, Phase::Over, [1, 1]), Vec3::Z);
    }

    #[test]
    fn every_picture_is_on_the_sheet() {
        const { assert!(FACES * POSES <= ACROSS * DOWN && ACROSS.is_multiple_of(POSES)) };
        let bytes = include_bytes!("../../assets/farm/football/crowd.png");
        let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        assert_eq!(
            (size(16), size(20)),
            (ACROSS as u32 * 160, DOWN as u32 * 208)
        );
    }
}
