use super::*;
use crate::still::{Place, Still};
use scenery::Layer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Obstacle {
    Tree,
    Stump,
    /// A felled tree lying where it fell, still to be cut up.
    Trunk,
    Weeds,
    Rock,
    Log,
    TallGrass,
    Thicket,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Materials {
    pub wood: u32,
    pub stone: u32,
    pub fiber: u32,
}

impl Materials {
    pub(super) fn gather(&mut self, obstacle: Obstacle) -> &'static str {
        use Obstacle::*;
        let (stock, amount, message) = match obstacle {
            Tree => (&mut self.wood, 1, "+1 wood"),
            Trunk => (&mut self.wood, 3, "+3 wood"),
            Log => (&mut self.wood, 3, "+3 wood"),
            Stump => (&mut self.wood, 2, "+2 wood"),
            Rock => (&mut self.stone, 3, "+3 stone"),
            Thicket => (&mut self.fiber, 3, "+3 fiber"),
            TallGrass => (&mut self.fiber, 2, "+2 fiber"),
            Weeds => (&mut self.fiber, 1, "+1 fiber"),
        };
        *stock = stock.saturating_add(amount);
        message
    }
}

impl Obstacle {
    pub(super) fn action(self) -> &'static str {
        match self {
            Self::Tree => "Fell tree",
            Self::Trunk => "Cut trunk",
            Self::Stump => "Dig stump",
            Self::Weeds => "Pull weeds",
            Self::Rock => "Break rock",
            Self::Log => "Remove log",
            Self::TallGrass => "Cut tall grass",
            Self::Thicket => "Clear thicket",
        }
    }

    /// How near a walker can pass its middle; growth underfoot can be walked through.
    /// Kept short of `work::REACH` from the next bed, so its neighbours stay workable.
    pub(super) fn girth(self) -> Option<f32> {
        match self {
            Self::Tree | Self::Rock | Self::Log | Self::Trunk => Some(0.26),
            Self::Stump => Some(0.23),
            Self::Weeds | Self::TallGrass | Self::Thicket => None,
        }
    }

    /// What is left in the bed after one go at it.
    pub(super) fn leaves(self) -> Option<Self> {
        match self {
            Self::Tree => Some(Self::Trunk),
            Self::Trunk => Some(Self::Stump),
            Self::Thicket => Some(Self::Weeds),
            _ => None,
        }
    }
}

/// The field grown around the first one, a row of beds to a line. `.` is the first field.
/// T tree, S stump, W weeds, R rock, L log, G tall grass, K thicket.
const OUTER: [&[u8; 14]; 10] = [
    b"GGRGW........G",
    b"GGGLG........G",
    b"RGKKG........W",
    b"GKKKG........G",
    b"SKKKW........K",
    b"GGKGR........K",
    b"TGGGGRGGWGLGKK",
    b"KKKSGKKGGRGKKK",
    b"KKKGGKKKGGTGKK",
    b"TKKKRKKKKGGSKT",
];

fn outer(index: usize) -> Obstacle {
    use Obstacle::*;
    let at = plot_cell(index) - FIELD_LOW;
    match OUTER[at.y as usize][at.x as usize] {
        b'T' => Tree,
        b'S' => Stump,
        b'W' => Weeds,
        b'R' => Rock,
        b'L' => Log,
        b'K' => Thicket,
        _ => TallGrass,
    }
}

pub(super) fn new_plots() -> Vec<Plot> {
    use Obstacle::*;
    (0..super::bed_count())
        .map(|i| {
            if i >= BEDS {
                return Plot::default();
            }
            let obstacle = match i {
                4 | FIELD_BEDS..BASE_BEDS => None,
                12 | 17 | 29 | 39 | 44 | 50 | 57 => Some(Tree),
                0 | 15 | 26 | 31 | 42 | 55 => Some(Stump),
                2 | 14 | 24 | 33 | 37 | 46 | 53 => Some(Log),
                6 | 8 | 13 | 19 | 23 | 28 | 34 | 40 | 47 | 52 | 58 => Some(Rock),
                // The south meadow lies wild from fence to fence.
                _ if i >= HOME_BEDS => match (i * 71 + i / 5 * 29) % 41 {
                    0 => Some(Tree),
                    1 => Some(Log),
                    2 => Some(Stump),
                    3 => Some(Rock),
                    4..=7 => Some(Weeds),
                    8..=19 => Some(TallGrass),
                    _ => None,
                },
                _ if i >= LEGACY_BEDS => {
                    let at = plot_cell(i) - CORNER;
                    if let Some(wild) = fringe(at, i) {
                        wild
                    } else {
                        match (i * 71 + i / 7 * 23) % 53 {
                            0 | 1 => Some(Tree),
                            2 => Some(Log),
                            3 => Some(Stump),
                            4 | 5 => Some(Rock),
                            6..=7 => Some(Weeds),
                            8..=11 => Some(TallGrass),
                            _ => None,
                        }
                    }
                }
                _ if i >= BASE_BEDS + FIRST_FIELD => Some(outer(i)),
                _ if i % 3 != 2 => Some(TallGrass),
                _ => Some(Weeds),
            };
            Plot {
                obstacle,
                ..default()
            }
        })
        .collect()
}

/// The wild ring around the home field. The cleared ground is a rounded, uneven shape rather
/// than a square, so the outside creeps in at the corners and thins out along the sides.
/// `None` is inside the shape, to be left to the usual scatter; `Some` is what is set outside it, or on the rings.
fn fringe(at: IVec2, i: usize) -> Option<Option<Obstacle>> {
    use Obstacle::*;
    // The two outer rings stay clear for fences and lights.
    if at.min_element() < 2 || at.max_element() >= SIDE as i32 - 2 {
        return Some(None);
    }
    let middle = (SIDE as f32 - 1.0) / 2.0;
    let across = (at.as_vec2() - Vec2::splat(middle)) / (middle + 0.5);
    // A squircle: square enough to keep the beds, soft enough to lose the corners.
    let shape = across.x.abs().powf(3.0) + across.y.abs().powf(3.0);
    let wobble = ((i * 37 + i / SIDE * 11) % 17) as f32 / 17.0 - 0.5;
    let wave = (across.x * 4.3).sin() * (across.y * 3.1).cos() * 0.09;
    let reach = shape.powf(1.0 / 3.0) + wobble * 0.16 + wave;
    if reach < 0.8 {
        return None;
    }
    Some(match (i * 53 + i / 5 * 17) % 11 {
        0 => Some(Tree),
        1 | 2 => Some(Rock),
        3 | 4 => Some(Thicket),
        5..=8 => Some(TallGrass),
        9 => Some(Weeds),
        _ => None,
    })
}

/// Model, where it sits from the middle of the bed, and its size.
type Clump = (&'static str, f32, f32, f32);

/// A few mixes, so a field of long grass is not one plant stamped out.
const TALL_GRASS: [[Clump; 5]; 3] = [
    [
        ("tuft", -0.20, -0.18, 2.1),
        ("tuft", 0.20, -0.22, 2.4),
        ("fern", 0.18, 0.19, 0.9),
        ("tuft", -0.21, 0.21, 1.9),
        ("seed-grass", 0.0, 0.0, 1.9),
    ],
    [
        ("tuft", -0.18, -0.20, 2.3),
        ("fern", 0.21, -0.17, 1.0),
        ("tuft", 0.17, 0.21, 2.0),
        ("buttercup", -0.22, 0.20, 0.8),
        ("tuft", 0.02, -0.02, 2.5),
    ],
    [
        ("tuft", -0.21, -0.17, 1.9),
        ("seed-grass", 0.19, -0.20, 1.6),
        ("tuft", 0.20, 0.18, 2.4),
        ("daisy", -0.19, 0.22, 0.75),
        ("tuft", 0.0, 0.03, 2.2),
    ],
];

const THICKET_GROWTH: [Clump; 5] = [
    ("berry-bush", -0.17, -0.13, 1.55),
    ("fern", 0.20, -0.18, 1.35),
    ("bloom-bush", 0.16, 0.18, 1.25),
    ("seed-grass", -0.22, 0.23, 2.3),
    ("fern", 0.0, 0.02, 1.5),
];

pub(super) fn scatter(farm: &Farm, assets: &AssetServer, commands: &mut Commands) {
    use Obstacle::*;
    for (i, plot) in farm.plots.iter().enumerate() {
        if !farm.has_bed(i) {
            continue;
        }
        let at = plot_center(i);
        let turn = i as f32 * 2.4;
        let pose = Transform::from_xyz(at.x, 0.0, at.y)
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::splat(0.92 + 0.08 * turn.sin()));
        // What is left behind stands ready, hidden until the first go lands.
        let mut stage = plot.obstacle;
        while let Some(kind) = stage {
            let root = commands
                .spawn((Layer::Debris(i, kind), pose, Visibility::Hidden))
                .id();
            let low = crate::quality::low();
            let mut model = |path: String, place: Transform| {
                if low && kind != Tree {
                    let still = Still::model(path).on(Place::On(root));
                    commands.spawn((still, place)).id()
                } else {
                    crate::visual::scene(commands, assets, path, place, Some(root))
                }
            };
            let whole = |size: f32| Transform::from_scale(Vec3::splat(size));
            let world = |name: &str| format!("farm/world/{name}.glb#Scene0");
            match kind {
                Tree => {
                    model(
                        crate::world::belt_tree(i).into(),
                        whole(0.95 * super::TREE_SCALE),
                    );
                }
                Trunk => {
                    // The trunk lies along the way the tree fell.
                    model(
                        world("log"),
                        whole(1.5).with_rotation(Quat::from_rotation_y(0.5)),
                    );
                }
                Stump => {
                    model(world("stump"), whole(1.0));
                }
                Log => {
                    model(world("log"), whole(0.9));
                }
                Rock => {
                    model("farm/flora/boulder.glb#Scene0".into(), whole(1.05));
                }
                Weeds => {
                    model(world("weeds"), whole(if i % 2 == 0 { 1.0 } else { 0.78 }));
                }
                TallGrass | Thicket => {
                    let clumps = if kind == Thicket {
                        THICKET_GROWTH
                    } else {
                        TALL_GRASS[(i * 7 + i / 5) % TALL_GRASS.len()]
                    };
                    let mut grass = Vec::new();
                    for (n, (name, x, z, size)) in clumps.into_iter().enumerate() {
                        // In low graphics beds share a few clumps, and only the bed is turned.
                        let spin = if low { 0.0 } else { turn } + n as f32 * 1.9;
                        let place = whole(size)
                            .with_translation(Vec3::new(x, 0.0, z))
                            .with_rotation(Quat::from_rotation_y(spin));
                        let clump = model(format!("farm/flora/{name}.glb#Scene0"), place);
                        grass.push((clump, pose.transform_point(place.translation), spin));
                    }
                    // Grass parts around the farmer; a thicket is too dense to give.
                    if kind == TallGrass && !low {
                        for (clump, foot, spin) in grass {
                            commands
                                .entity(clump)
                                .insert(crate::world::Sway::plant(foot, spin));
                        }
                    }
                }
            }
            stage = kind.leaves();
        }
    }
}

#[test]
fn reclaim_before_tilling_and_planting() {
    let mut farm = Farm {
        target: BASE_BEDS,
        ..default()
    };
    assert!(!farm.has_bed(FIELD_BEDS));
    for i in BASE_BEDS..super::bed_count() {
        assert!(farm.has_bed(i));
        assert_eq!(plot_at(plot_center(i)), Some(i));
    }
    farm.tool = 1;
    let seeds = farm.market.seeds;
    farm.use_plot();
    assert_eq!(farm.market.seeds, seeds);
    assert_eq!(farm.materials, Materials::default());
    farm.tool = Tool::index(Tool::Hoe);
    for action in ["Fell tree", "Cut trunk", "Dig stump", "Till bed"] {
        assert_eq!(farm.work_label(), action);
        farm.use_plot();
    }
    farm.tool = 1;
    farm.use_plot();
    assert!(farm.plots[BASE_BEDS].crop.is_some());
    assert_eq!((farm.materials.wood, farm.xp), (6, 5));
}

#[test]
fn clearing_supplies_mulch_and_materials_that_survive_sales() {
    use Obstacle::*;
    let mut farm = Farm {
        target: 4,
        ..default()
    };
    for kind in [Log, Rock, TallGrass, Thicket] {
        farm.plots[4].obstacle = Some(kind);
        farm.tend_area(Tool::Hoe);
    }
    assert_eq!(farm.plots[4].obstacle, Some(Weeds));
    farm.tend_area(Tool::Hoe);
    assert_eq!(
        farm.materials,
        Materials {
            wood: 3,
            stone: 3,
            fiber: 6
        }
    );
    farm.apply(Tool::Hoe);
    farm.apply(Tool::Mulch);
    farm.apply(Tool::Mulch);
    assert!(farm.plots[4].mulched);
    farm.harvest[0] = 1;
    farm.sell_basket();
    assert_eq!(
        farm.materials,
        Materials {
            wood: 3,
            stone: 3,
            fiber: 5
        }
    );
}
