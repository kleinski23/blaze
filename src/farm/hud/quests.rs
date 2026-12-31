//! What to do next and the open orders, on the page's own journal paper below the map.
use super::*;

const WIDE: f32 = 236.;
/// The journal page's width in pixels.
const PAPER_WIDE: f32 = 544.;

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Quest {
    what: String,
    who: String,
    /// Everything asked for is in the bag.
    ready: bool,
}

pub(super) fn of(farm: &Farm) -> Vec<Quest> {
    let next = Quest {
        what: farm.objective().into(),
        who: String::new(),
        ready: false,
    };
    let lines = farm.order_lines();
    let orders = lines.lines().filter_map(|line| {
        let mut parts = line.split('|');
        let (ready, want, who) = (parts.next()?, parts.next()?, parts.next()?);
        let mut letters = want.chars();
        let first = letters.next()?.to_uppercase();
        Some(Quest {
            what: panel::plain(&first.chain(letters).collect::<String>()),
            who: panel::plain(who),
            ready: ready == "true",
        })
    });
    std::iter::once(next).chain(orders).collect()
}

/// `top` is the foot of the map, or the top of the screen where there is none.
pub(super) fn draw(
    cmd: &mut Commands,
    root: Entity,
    top: f32,
    assets: &AssetServer,
    quests: &[Quest],
) {
    let file = |name: &str| assets.load(format!("farm/ui/{name}.webp"));
    let row = |gap: f32| Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    };
    let words = |text: &str, size: f32| {
        let font = TextFont::from_font_size(size);
        (Text::new(text), font, TextColor(INK))
    };
    let page = Node {
        position_type: PositionType::Absolute,
        top: px(top),
        right: px(16.),
        width: px(WIDE),
        flex_direction: FlexDirection::Column,
        row_gap: px(5.),
        padding: UiRect::new(px(22.), px(20.), px(15.), px(20.)),
        ..default()
    };
    let paper = ImageNode {
        image: file("growers-journal-page"),
        visual_box: VisualBox::BorderBox,
        // Its torn edges keep their shape however long the list is.
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(90.),
            max_corner_scale: WIDE / PAPER_WIDE,
            ..default()
        }),
        ..default()
    };
    let page = cmd.spawn((ChildOf(root), page, paper)).id();
    let title = cmd.spawn((ChildOf(page), row(7.))).id();
    let leaf = Node {
        height: px(20.),
        ..default()
    };
    cmd.spawn((ChildOf(title), leaf, ImageNode::new(file("journal/leaf"))));
    cmd.spawn((ChildOf(title), words("Quests", 18.)));
    for quest in quests {
        let line = cmd.spawn((ChildOf(page), row(8.))).id();
        let tick = Node {
            width: px(12.),
            height: px(12.),
            flex_shrink: 0.,
            border: UiRect::all(px(1.5)),
            padding: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(2.)),
            ..default()
        };
        let tick = cmd.spawn((ChildOf(line), tick, BorderColor::all(INK))).id();
        if quest.ready {
            let fill = Node {
                width: percent(100),
                height: percent(100),
                ..default()
            };
            cmd.spawn((ChildOf(tick), fill, BackgroundColor(INK)));
        }
        let what = Node {
            flex_grow: 1.,
            flex_basis: px(0.),
            ..default()
        };
        cmd.spawn((ChildOf(line), what, words(&quest.what, 16.)));
        if !quest.who.is_empty() {
            let who = Node {
                flex_shrink: 0.,
                ..default()
            };
            cmd.spawn((ChildOf(line), who, words(&quest.who, 13.)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_step_comes_first_then_every_open_order() {
        let farm = Farm::default();
        let quests = of(&farm);
        assert_eq!(quests[0].what, farm.objective());
        assert_eq!(quests.len(), 1 + farm.order_lines().lines().count());
        assert!(quests[1..].iter().all(|quest| !quest.who.is_empty()));
    }
}
