//! Four visible rows. Extra rows reserve space without restricting farm production.
use super::*;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Category {
    #[default]
    All,
    Tools,
    Seeds,
    Harvest,
    Fish,
    Materials,
}
impl Category {
    const LIST: [Self; 6] = [
        Self::All,
        Self::Tools,
        Self::Seeds,
        Self::Harvest,
        Self::Fish,
        Self::Materials,
    ];
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Tools => "Tools",
            Self::Seeds => "Seeds",
            Self::Harvest => "Harvest",
            Self::Fish => "Fish",
            Self::Materials => "Materials",
        }
    }
}

#[derive(Default)]
pub(super) struct Bag {
    pub(super) tab: Category,
    pub(super) row: usize,
    pub(super) total: usize,
    pub(super) capacity: usize,
    dragging: bool,
    remainder: f32,
    turn: i8,
}
impl Bag {
    fn last(&self) -> usize {
        (self.capacity - PAGE) / 6
    }
    pub(super) fn reveal(&mut self, index: usize) {
        let row = index / 6;
        self.row = self.row.clamp(row.saturating_sub(3), row);
    }
    fn scroll(&mut self, delta: isize) {
        self.row = self.row.saturating_add_signed(delta).min(self.last());
    }
}

impl Hud {
    pub(super) fn filter(&mut self, farm: &Farm, tab: Category) {
        let mut entries = contents(farm);
        self.bag.total = entries.len();
        self.bag.capacity =
            (PAGE + usize::from(farm.extra_bag_rows) * 6).max(entries.len().next_multiple_of(6));
        if tab != Category::All {
            entries.retain(|i| i.category == tab);
        }
        self.items = entries;
        self.focus = 0;
        self.bag.tab = tab;
        self.bag.row = 0;
        self.bag.remainder = 0.;
        self.bag.dragging = false;
    }
    pub(super) fn switch(&mut self, farm: &Farm, tab: Category) {
        if self.bag.tab != tab {
            self.bag.turn = if (tab as usize) > (self.bag.tab as usize) {
                1
            } else {
                -1
            };
            self.filter(farm, tab);
        }
    }
    pub(super) fn expand(&mut self, farm: &mut Farm) {
        if let Ok(rows) = u8::try_from(self.bag.last() + 1) {
            farm.extra_bag_rows = rows;
            self.bag.capacity += 6;
            self.bag.row = self.bag.last();
        }
    }
    pub(super) fn navigate(
        &mut self,
        farm: &Farm,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
        hits: &Query<(&Hit, &RelativeCursorPosition)>,
        wheel: Option<ResMut<AccumulatedMouseScroll>>,
    ) {
        self.bag.turn = 0;
        let dir = isize::from(keys.just_pressed(KeyCode::BracketRight))
            - isize::from(keys.just_pressed(KeyCode::BracketLeft));
        if dir != 0 {
            let index = (self.bag.tab as isize + dir).rem_euclid(Category::LIST.len() as isize);
            self.switch(farm, Category::LIST[index as usize]);
        }
        if keys.just_pressed(KeyCode::PageDown) {
            self.bag.scroll(4);
        }
        if keys.just_pressed(KeyCode::PageUp) {
            self.bag.scroll(-4);
        }
        if let Some(mut scroll) = wheel
            && scroll.delta.y != 0.
        {
            let delta = match scroll.unit {
                MouseScrollUnit::Line => scroll.delta.y,
                MouseScrollUnit::Pixel => scroll.delta.y / 48.,
            };
            scroll.delta.y = 0.;
            self.bag.remainder -= delta;
            let rows = self.bag.remainder.trunc() as isize;
            self.bag.remainder = self.bag.remainder.fract();
            self.bag.scroll(rows);
        }
        if !mouse.pressed(MouseButton::Left) {
            self.bag.dragging = false;
            return;
        }
        if let Some((_, cursor)) = hits.iter().find(|(hit, _)| **hit == Hit::Scroll) {
            if mouse.just_pressed(MouseButton::Left) {
                self.bag.dragging = cursor.cursor_over;
            }
            if self.bag.dragging
                && let Some(pos) = cursor.normalized
            {
                let last = self.bag.last();
                let travel = 1. - thumb_height(last) / 251.;
                self.bag.row =
                    ((pos.y / travel + 0.5).clamp(0., 1.) * last as f32).round() as usize;
            }
        }
    }
}

#[derive(Component)]
pub(super) struct Hot(bool);
pub(super) fn highlight(cmd: &mut Commands, id: Entity, selected: bool) {
    cmd.entity(id).insert((
        Hot(selected),
        BackgroundColor(if selected {
            RED
        } else {
            Color::srgba(0.45, 0.25, 0.07, 0.28)
        }),
    ));
}
fn thumb_height(last: usize) -> f32 {
    (251. * 4. / (last + 4) as f32).max(28.)
}

pub(super) fn controls(cmd: &mut Commands, page: Entity, hud: &Hud) {
    let bag = &hud.bag;
    let mut x = 587.;
    for (tab, w) in Category::LIST
        .into_iter()
        .zip([49., 68., 68., 90., 57., 104.])
    {
        let id = button(cmd, page, rect(x, 43., w, 44.), Hit::Category(tab));
        highlight(cmd, id, tab == bag.tab);
        cmd.spawn((
            ChildOf(id),
            rect(1., 1., w - 2., if tab == bag.tab { 39. } else { 42. }),
            BackgroundColor(PAPER),
        ));
        label(
            cmd,
            id,
            rect(0., 12., w, 24.),
            tab.title(),
            16.,
            if tab == bag.tab { RED } else { INK },
        );
        x += w + 2.;
    }
    label(
        cmd,
        page,
        rect(74., 366., 203., 27.),
        format!("{} / {} slots", bag.total, bag.capacity),
        17.,
        INK,
    );
    if bag.last() < usize::from(u8::MAX) {
        let id = button(cmd, page, rect(339., 354., 157., 44.), Hit::Expand);
        highlight(cmd, id, false);
        cmd.spawn((ChildOf(id), rect(2., 2., 153., 40.), BackgroundColor(PAPER)));
        label(cmd, id, rect(0., 11., 157., 24.), "+ 6 slots", 17., INK);
    }
    let last = bag.last();
    if last > 0 {
        let rail = button(cmd, page, rect(498., 92., 44., 251.), Hit::Scroll);
        cmd.spawn((
            ChildOf(rail),
            rect(20., 0., 4., 251.),
            BackgroundColor(Color::srgba(0.35, 0.2, 0.08, 0.2)),
        ));
        let h = thumb_height(last);
        let mut node = rect(18., (251. - h) * bag.row as f32 / last as f32, 8., h);
        node.border_radius = BorderRadius::MAX;
        cmd.spawn((ChildOf(rail), node, BackgroundColor(INK)));
    }
}

#[derive(Component)]
pub(super) struct Leaf {
    elapsed: f32,
    dir: f32,
}

#[cfg(windows)]
fn reduce_motion() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, output: *mut i32, flags: u32) -> i32;
    }
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut enabled = 1;
    // SAFETY: this GET operation writes one Win32 BOOL to a live, aligned i32.
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut enabled, 0) };
    crate::farm::calm() || (ok != 0 && enabled == 0)
}

#[cfg(not(windows))]
fn reduce_motion() -> bool {
    crate::farm::calm()
}

pub(super) fn turn(cmd: &mut Commands, page: Entity, hud: &Hud, art: &Art) {
    if hud.bag.turn == 0 || reduce_motion() {
        return;
    }
    let mut image = ImageNode::new(art.book.clone());
    image.rect = Some(Rect::new(1060., 100., 1810., 700.));
    cmd.spawn((
        ChildOf(page),
        Leaf {
            elapsed: 0.,
            dir: f32::from(hud.bag.turn),
        },
        rect(0., 0., 0., 0.),
        image,
    ));
}
pub(super) fn animate(
    mut cmd: Commands,
    time: Res<Time>,
    mut hot: Query<(&Hot, &RelativeCursorPosition, &mut BackgroundColor)>,
    mut leaves: Query<(Entity, &mut Leaf, &mut Node, &mut ImageNode)>,
) {
    for (hot, cursor, mut bg) in &mut hot {
        let target = if hot.0 {
            RED
        } else if cursor.cursor_over {
            Color::srgb(0.72, 0.42, 0.10)
        } else {
            Color::srgba(0.45, 0.25, 0.07, 0.28)
        };
        if bg.0 != target {
            bg.0 = target;
        }
    }
    for (id, mut leaf, mut node, mut image) in &mut leaves {
        leaf.elapsed += time.delta_secs();
        let t = leaf.elapsed / 0.24;
        if t >= 1. {
            cmd.entity(id).despawn();
            continue;
        }
        let projected = (t * std::f32::consts::PI).cos() * leaf.dir;
        let width = projected.abs() * 460.;
        let rise = 12. * (1. - projected.abs());
        *node = rect(
            if projected < 0. { 555. - width } else { 555. },
            41. - rise,
            width,
            357.,
        );
        image.rect = Some(Rect::new(1040., 80., 1040. + width * 1.767, 711.));
        image.color = Color::srgb(1. - rise * 0.012, 1. - rise * 0.013, 1. - rise * 0.014);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expansion_scroll_and_keyboard_focus_respect_row_bounds() {
        let mut bag = Bag {
            capacity: 36,
            ..default()
        };
        bag.scroll(10);
        assert_eq!(bag.row, 2);
        bag.reveal(0);
        assert_eq!(bag.row, 0);
        bag.reveal(24);
        assert_eq!(bag.row, 1);
        bag.scroll(-5);
        assert_eq!(bag.row, 0);
    }
}
