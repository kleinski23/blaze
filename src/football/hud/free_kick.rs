//! Browser overlay for set-piece planning and the second-touch timing window.
use super::super::play::FreeTap;
use super::*;

pub(super) fn show(
    board: &mut Board,
    game: &Kickabout,
    camera: Option<(&Camera, &Transform)>,
    feet: Option<(f32, f32)>,
) {
    let play = &game.now;
    let visible = play.is_free_kick()
        && game.card.is_none()
        && game.replay.is_none()
        && play.phase == Phase::Play;
    board.hide_unless("fb-flight", visible);
    board.hide_unless("fb-free-shots", visible);
    if !visible {
        board.hide_unless("fb-contact", false);
        return;
    }
    let progress = play.free_contact_progress();
    let touch = play.training.and_then(|drill| drill.touch);
    board.hide_unless("fb-contact", progress.is_some() || touch.is_some());
    if progress.is_some() || touch.is_some() {
        board.hide_unless("fb-meter", false);
        if let Some((x, y)) = feet {
            board.tell(
                "fb-contact",
                "style",
                format!(
                    "left:{x:.2}%;top:{y:.2}%;--contact:{:.1}%",
                    progress.unwrap_or(1.) * 100.
                ),
            );
        }
        let (state, word) = match touch {
            Some(FreeTap::Perfect) => ("perfect", "Knuckleball"),
            Some(FreeTap::Early) => ("miss", "Early tap"),
            Some(FreeTap::Late) => ("miss", "Late tap"),
            Some(FreeTap::Weak) => ("miss", "Clean release needed"),
            None if progress.is_some_and(|value| value >= 0.774) => ("ready", "Tap Shoot"),
            _ => ("wait", "Contact"),
        };
        board.tell("fb-contact", "data-state", state.into());
        board.tell("fb-contact-word", TEXT, word.into());
    }
    let chosen = play.training.map_or(Style::Curl, |drill| drill.technique);
    for (id, style) in [
        ("fb-free-normal", Style::Curl),
        ("fb-free-curve", Style::Curve),
        ("fb-free-low", Style::Drive),
    ] {
        board.tell(id, "aria-pressed", (chosen == style).to_string());
        board.tell(
            id,
            "disabled",
            if progress.is_some() || play.holder != Holder::Feet(play.lead) {
                "yes"
            } else {
                ""
            }
            .into(),
        );
    }
    let project = |point: Vec3| -> Option<Vec2> {
        let (lens, eye) = camera?;
        let ndc = lens.world_to_ndc(&GlobalTransform::from(*eye), point)?;
        ndc.is_finite()
            .then_some(Vec2::new(50. + ndc.x * 50., 50. - ndc.y * 50.))
    };
    let path = |points: &[Vec3], close: bool| -> String {
        let mut commands = points
            .iter()
            .filter_map(|&point| project(point))
            .enumerate()
            .map(|(i, point)| {
                format!(
                    "{} {:.2} {:.2}",
                    if i == 0 { "M" } else { "L" },
                    point.x,
                    point.y
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        if close && !commands.is_empty() {
            commands.push_str(" Z");
        }
        commands
    };
    let zone = play
        .free_target_zone()
        .map_or(String::new(), |points| path(&points, true));
    board.tell("fb-flight-zone", "d", zone);
    let key = play.free_flight_key();
    let mut cache = board.guide_cache.take();
    if cache.as_ref().map(|(key, _)| *key) != key {
        cache = key.and_then(|key| play.free_flight_guide().map(|guide| (key, guide)));
    }
    let guide = cache.as_ref().map(|(_, guide)| guide);
    board.hide_unless("fb-flight-path", guide.is_some());
    board.hide_unless("fb-flight-shadow", guide.is_some());
    board.hide_unless("fb-flight-aim", guide.is_some());
    board.hide_unless(
        "fb-flight-spread",
        guide
            .as_ref()
            .is_some_and(|guide| guide.style == Style::Knuckle),
    );
    board.hide_unless(
        "fb-flight-block",
        guide.as_ref().is_some_and(|guide| guide.blocked.is_some()),
    );
    if let Some(guide) = guide {
        let style = match guide.style {
            Style::Curve => "curve",
            Style::Drive => "low",
            Style::Knuckle => "knuckle",
            _ => "normal",
        };
        board.tell("fb-flight", "data-style", style.into());
        board.tell(
            "fb-flight",
            "aria-label",
            format!(
                "Possible {style} flight{}",
                if guide.blocked.is_some() {
                    "; wall in the way"
                } else {
                    ""
                }
            ),
        );
        board.tell("fb-flight-path", "d", path(&guide.points, false));
        let ground: Vec<_> = guide
            .points
            .iter()
            .map(|point| point.with_y(0.025))
            .collect();
        board.tell("fb-flight-shadow", "d", path(&ground, false));
        let ring: Vec<_> = (0..24)
            .map(|i| {
                let angle = i as f32 / 24. * std::f32::consts::TAU;
                guide.target + Vec3::new(0., angle.sin(), angle.cos()) * 0.17
            })
            .collect();
        board.tell("fb-flight-aim", "d", path(&ring, true));
        if guide.style == Style::Knuckle {
            let band: Vec<_> = guide
                .points
                .iter()
                .map(|point| *point + Vec3::Z * 0.32)
                .chain(
                    guide
                        .points
                        .iter()
                        .rev()
                        .map(|point| *point - Vec3::Z * 0.32),
                )
                .collect();
            board.tell("fb-flight-spread", "d", path(&band, true));
        }
        if let Some(point) = guide.blocked.and_then(project) {
            board.tell(
                "fb-flight-block",
                "d",
                format!(
                    "M {} {} l 1.2 1.2 M {} {} l -1.2 1.2",
                    point.x - 0.6,
                    point.y - 0.6,
                    point.x + 0.6,
                    point.y - 0.6
                ),
            );
        }
    }
    board.guide_cache = cache;
}
