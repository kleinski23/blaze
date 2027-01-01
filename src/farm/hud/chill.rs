//! The time-off wheel: hold the right button on land, and let go on a choice.
use super::*;
use crate::farm::leisure::Leisure;

/// How far the pictures stand from the middle, how wide each is, and how near the middle
/// chooses nothing.
const REACH: f32 = 112.;
const SIDE: f32 = 88.;
const NONE: f32 = 32.;
const EDGE: f32 = 165.;

struct Way {
    name: &'static str,
    art: &'static str,
    command: Command,
    /// Only for somebody sitting down.
    sits: bool,
}

const WAYS: [Way; 6] = [
    Way {
        name: "Music",
        art: "music",
        command: Command::Chill(Leisure::Music),
        sits: false,
    },
    Way {
        name: "Lie back",
        art: "relax",
        command: Command::Chill(Leisure::Relax),
        sits: true,
    },
    Way {
        name: "Smoke joint",
        art: "joint",
        command: Command::Chill(Leisure::Joint),
        sits: false,
    },
    Way {
        name: "Roll joint",
        art: "roll",
        command: Command::Roll(usize::MAX),
        sits: false,
    },
    Way {
        name: "Smoke bong",
        art: "bong",
        command: Command::Chill(Leisure::Bong),
        sits: false,
    },
    Way {
        name: "Gravity bong",
        art: "gravity",
        command: Command::Chill(Leisure::Gravity),
        sits: true,
    },
];

/// The wheel while it is held open.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Wheel {
    /// Its middle in the window.
    at: Vec2,
    size: Vec2,
    sitting: bool,
    /// Which of what it offers the pointer is toward.
    picked: Option<usize>,
}

impl Wheel {
    pub(super) fn open(at: Option<Vec2>, size: Vec2, sitting: bool) -> Self {
        let edge = Vec2::splat(EDGE).min(size / 2.);
        Self {
            at: at.unwrap_or(size / 2.).clamp(edge, size - edge),
            size,
            sitting,
            picked: None,
        }
    }

    fn ways(self) -> impl Iterator<Item = &'static Way> {
        WAYS.iter().filter(move |way| self.sitting || !way.sits)
    }

    pub(super) fn aim(&mut self, at: Option<Vec2>) {
        let Some(off) = at.map(|at| at - self.at) else {
            return;
        };
        let ways = self.ways().count();
        let turn = off.x.atan2(-off.y).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        let near = (turn * ways as f32).round() as usize % ways;
        self.picked = (off.length() >= NONE).then_some(near);
    }

    pub(super) fn choose(&mut self, name: &str) -> bool {
        self.picked = self.ways().position(|way| way.name == name);
        self.picked.is_some()
    }

    pub(super) fn command(self) -> Option<Command> {
        let picked = self.picked?;
        self.ways().nth(picked).map(|way| way.command)
    }
}

#[derive(Component)]
pub(super) struct Rim;

pub(super) fn draw(
    mut cmd: Commands,
    hud: Res<Hud>,
    assets: Res<AssetServer>,
    camera: Query<Entity, With<YardCamera>>,
    rims: Query<Entity, With<Rim>>,
    mut last: Local<Option<Wheel>>,
    mut kept: Local<Vec<Handle<Image>>>,
) {
    if kept.is_empty() {
        // Held from the start, so the wheel never opens without its pictures.
        *kept = WAYS
            .iter()
            .map(|way| assets.load(format!("farm/ui/leisure/{}.webp", way.art)))
            .collect();
    }
    if *last == hud.chill {
        return;
    }
    *last = hud.chill;
    for rim in &rims {
        cmd.entity(rim).despawn();
    }
    let (Some(wheel), Ok(camera)) = (hud.chill, camera.single()) else {
        return;
    };
    let across = (REACH + SIDE * 0.62) * 2.;
    let dark = Color::srgb(0.094, 0.059, 0.043);
    let stops = vec![
        ColorStop::new(dark.with_alpha(0.95), percent(52)),
        ColorStop::new(dark.with_alpha(0.), percent(74)),
    ];
    let root = cmd
        .spawn((
            Rim,
            DespawnOnExit(Session::Yard),
            UiTargetCamera(camera),
            GlobalZIndex(5),
            rect(
                wheel.at.x - across / 2.,
                wheel.at.y - across / 2.,
                across,
                across,
            ),
            BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(
                UiPosition::CENTER,
                RadialGradientShape::ClosestSide,
                stops,
            ))]),
        ))
        .id();
    let ways: Vec<_> = wheel.ways().collect();
    for (i, way) in ways.iter().enumerate() {
        let turn = Vec2::from_angle(i as f32 / ways.len() as f32 * std::f32::consts::TAU);
        let middle = Vec2::splat(across / 2.) + Vec2::new(turn.y, -turn.x) * REACH;
        let lit = wheel.picked == Some(i);
        let side = if lit { SIDE * 1.2 } else { SIDE };
        let mut image = ImageNode::new(assets.load(format!("farm/ui/leisure/{}.webp", way.art)));
        if !lit {
            image.color = Color::srgb(0.72, 0.72, 0.72);
        }
        let corner = middle - Vec2::splat(side / 2.);
        cmd.spawn((ChildOf(root), rect(corner.x, corner.y, side, side), image));
    }
    if let Some(way) = wheel.picked.and_then(|picked| ways.get(picked)) {
        let node = rect(across / 2. - 55., across / 2. - 12., 110., 24.);
        label(&mut cmd, root, node, way.name, 17., PAPER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Vec2 = Vec2::new(1280., 720.);

    #[test]
    fn the_wheel_offers_only_what_can_be_done_standing() {
        assert_eq!(Wheel::open(None, SIZE, false).ways().count(), 4);
        assert_eq!(Wheel::open(None, SIZE, true).ways().count(), WAYS.len());
    }

    #[test]
    fn letting_go_toward_a_picture_chooses_it_and_in_the_middle_nothing() {
        let mut wheel = Wheel::open(Some(Vec2::new(600., 300.)), SIZE, false);
        wheel.aim(Some(Vec2::new(600., 180.)));
        assert!(matches!(
            wheel.command(),
            Some(Command::Chill(Leisure::Music))
        ));
        wheel.aim(Some(Vec2::new(600., 420.)));
        assert!(matches!(wheel.command(), Some(Command::Roll(_))));
        wheel.aim(Some(Vec2::new(605., 300.)));
        assert!(wheel.command().is_none());
    }

    #[test]
    fn the_wheel_stays_inside_the_window() {
        let wheel = Wheel::open(Some(Vec2::ZERO), SIZE, false);
        assert_eq!(wheel.at, Vec2::splat(EDGE));
        Wheel::open(Some(Vec2::ZERO), Vec2::splat(200.), false);
    }
}
