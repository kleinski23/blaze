use super::*;

// The preview paints the valley at two pixels per map unit.
const SIZE: Vec2 = Vec2::new(1400., 780.);
const ORIGIN: Vec2 = Vec2::new(940., 400.);
const LOCAL: Vec2 = Vec2::splat(168.);
/// Where the small map's frame ends.
pub(super) const FOOT: f32 = 22. + LOCAL.y + 6.;
const FULL: Vec2 = Vec2::new(980., 546.);

#[derive(Resource, Default)]
pub(super) struct Waypoint(Option<Vec2>);
impl Waypoint {
    pub(super) fn toggle(&mut self, cursor: Vec2) {
        let point = (cursor + 0.5) * SIZE;
        self.0 = if self.0.is_some_and(|p| p.distance(point) < 20.) {
            None
        } else {
            Some(point)
        };
    }
}

#[derive(Component)]
pub(super) struct Chart(bool);
#[derive(Component)]
pub(super) struct Marker(bool);

pub(super) fn spawn(
    cmd: &mut Commands,
    root: Entity,
    room: Vec2,
    assets: &AssetServer,
    art: &Art,
    full: bool,
) {
    let size = if full { FULL } else { LOCAL };
    let at = if full {
        (room - size) / 2.
    } else {
        Vec2::new(room.x - size.x - 22., 22.)
    };
    let mut frame = rect(at.x - 6., at.y - 6., size.x + 12., size.y + 12.);
    frame.border = UiRect::all(px(2.));
    frame.border_radius = BorderRadius::all(px(10.));
    cmd.spawn((
        ChildOf(root),
        frame,
        BorderColor::all(PAPER),
        BackgroundColor(DARK),
    ));
    let chart = button(
        cmd,
        root,
        rect(at.x, at.y, size.x, size.y),
        if full { Hit::PlacePin } else { Hit::Map },
    );
    cmd.entity(chart).insert((
        Chart(full),
        ImageNode::new(assets.load("farm/ui/field-notes/valley.png")),
    ));
    for pin in [true, false] {
        let mut node = rect(0., 0., 16., 16.);
        node.border_radius = BorderRadius::MAX;
        node.border = UiRect::all(px(3.));
        cmd.spawn((
            ChildOf(chart),
            Marker(pin),
            node,
            BorderColor::all(if pin { PAPER } else { INK }),
            BackgroundColor(if pin { RED } else { PAPER }),
        ));
    }
    if full {
        let x = button(
            cmd,
            root,
            rect(at.x + size.x - 25., at.y - 22., 48., 48.),
            Hit::Close,
        );
        cmd.entity(x).insert(sprite(&art.keys, 0, 312., 4));
    } else {
        let north = label(cmd, chart, rect(0., 2., 26., 24.), "N", 17., INK);
        let mut badge = rect(size.x - 28., 2., 26., 26.);
        badge.border_radius = BorderRadius::MAX;
        let badge = cmd
            .spawn((ChildOf(chart), badge, BackgroundColor(PAPER)))
            .id();
        cmd.entity(north).insert(ChildOf(badge));
    }
}

fn extent(player: Vec2, full: bool) -> Rect {
    if full {
        return Rect::from_corners(Vec2::ZERO, SIZE);
    }
    let start = (player - LOCAL / 2.).clamp(Vec2::ZERO, SIZE - LOCAL);
    Rect::from_corners(start, start + LOCAL)
}

pub(super) fn track(
    farm: Res<Farm>,
    players: Query<&Transform, With<Player>>,
    pin: Res<Waypoint>,
    mut charts: Query<(&Chart, &mut ImageNode)>,
    mut markers: Query<(&Marker, &mut Node)>,
) {
    let (Ok(player), Ok((chart, mut image))) = (players.single(), charts.single_mut()) else {
        return;
    };
    let point = ORIGIN + super::super::horizontal(farm.outside(player.translation)) * 6.5;
    let bounds = extent(point, chart.0);
    let size = if chart.0 { FULL } else { LOCAL };
    let crop = Some(Rect::from_corners(bounds.min * 2., bounds.max * 2.));
    if image.rect != crop {
        image.rect = crop;
    }
    for (marker, mut node) in &mut markers {
        let pos = if marker.0 {
            pin.0
        } else {
            (!farm.is_diving()).then_some(point)
        };
        let Some(pos) = pos else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        let at = ((pos - bounds.min) / bounds.size() * size).clamp(Vec2::splat(8.), size - 8.) - 8.;
        if node.display == Display::None || node.left != px(at.x) || node.top != px(at.y) {
            node.display = Display::Flex;
            node.left = px(at.x);
            node.top = px(at.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chart_tracks_the_farm_and_stops_at_the_coast() {
        assert_eq!(extent(ORIGIN, false).center(), ORIGIN);
        assert_eq!(extent(Vec2::ZERO, false).min, Vec2::ZERO);
        assert_eq!(extent(SIZE, false).max, SIZE);
        assert_eq!(extent(ORIGIN, true).size(), SIZE);
    }
    #[test]
    fn click_sets_moves_and_removes_a_pin() {
        let mut pin = Waypoint::default();
        pin.toggle(Vec2::ZERO);
        assert_eq!(pin.0, Some(SIZE / 2.));
        pin.toggle(Vec2::splat(0.25));
        assert_eq!(pin.0, Some(SIZE * 0.75));
        pin.toggle(Vec2::splat(0.251));
        assert_eq!(pin.0, None);
    }
}
