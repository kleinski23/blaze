//! The rows of ten items along the foot of the screen, as the page's `hotbar.js` keeps them.
use super::*;
use crate::{desktop_settings as desk, farm::hotbar};
use serde::{Deserialize, Serialize};

const SLOTS: usize = 10;
const MAX_ROWS: usize = 20;
const STEP: f32 = 61.;
const KEPT: &str = "hotbar";

type Row = [Option<usize>; SLOTS];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Turn {
    Up,
    Down,
    Add,
    Remove,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub(super) struct Belt {
    rows: Vec<Row>,
    current: usize,
    /// Bred seeds join the rows when the first ones are had, once each.
    placed: Vec<usize>,
    /// Rows taken off this session, so that adding one brings the last back.
    #[serde(skip)]
    removed: Vec<Row>,
    /// The slot something is being picked for.
    #[serde(skip)]
    editing: Option<usize>,
    #[serde(skip)]
    held: usize,
}

/// What a slot shows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Slot {
    tool: usize,
    count: Option<u32>,
    gone: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub(super) struct Look {
    row: [Option<Slot>; SLOTS],
    current: usize,
    rows: usize,
    picks: Option<(usize, Vec<Slot>)>,
}

/// How many are left of what runs out.
fn stock(farm: &Farm, tool: Tool) -> Option<u32> {
    Some(match tool {
        Tool::Hoe | Tool::Harvest => return None,
        Tool::Water => farm.can.into(),
        Tool::Seed(crop) => farm.market.seeds[crop as usize],
        Tool::Irrigator => farm.irrigators.into(),
        Tool::Mulch => farm.mulch_stock(),
        Tool::Flowers => farm.flowers.into(),
        Tool::Hedge => farm.hedges.into(),
    })
}

fn bred(tool: Tool) -> bool {
    matches!(tool, Tool::Seed(crop) if crop as usize >= Crop::SOLD)
}

fn slot(farm: &Farm, index: usize) -> Slot {
    let tool = Tool::ALL[index];
    let count = stock(farm, tool);
    let runs_out = bred(tool)
        || matches!(
            tool,
            Tool::Irrigator | Tool::Mulch | Tool::Flowers | Tool::Hedge
        );
    Slot {
        tool: index,
        count,
        gone: runs_out && count == Some(0),
    }
}

impl Default for Belt {
    fn default() -> Self {
        let mut tools = TOOL_KEYS.iter().map(|(_, tool)| Tool::index(*tool));
        let rows = (0..TOOL_KEYS.len().div_ceil(SLOTS))
            .map(|_| std::array::from_fn(|_| tools.next()))
            .collect();
        Self {
            rows,
            current: 0,
            placed: vec![],
            removed: vec![],
            editing: None,
            held: 0,
        }
    }
}

impl Belt {
    pub(super) fn load() -> Self {
        desk::kept(KEPT)
            .and_then(|kept| serde_json::from_str::<Self>(&kept).ok())
            .filter(Self::valid)
            .unwrap_or_default()
    }

    fn valid(&self) -> bool {
        (1..=MAX_ROWS).contains(&self.rows.len())
            && self.current < self.rows.len()
            && self
                .rows
                .iter()
                .flatten()
                .flatten()
                .chain(&self.placed)
                .all(|tool| *tool < Tool::ALL.len())
    }

    fn save(&self) {
        if let Ok(kept) = serde_json::to_string(self) {
            desk::keep(KEPT, &kept);
        }
    }

    /// Puts it in the first empty slot, or in a new row. Returns whether it is in the rows.
    fn place(&mut self, tool: usize) -> bool {
        if self.rows.iter().flatten().any(|at| *at == Some(tool)) {
            return true;
        }
        if let Some(free) = self.rows.iter_mut().flatten().find(|at| at.is_none()) {
            *free = Some(tool);
            return true;
        }
        if self.rows.len() == MAX_ROWS {
            return false;
        }
        let mut row = [None; SLOTS];
        row[0] = Some(tool);
        self.rows.push(row);
        true
    }

    /// Takes in new bred seeds, turns to what was put in hand, and tells the number keys.
    pub(super) fn refresh(&mut self, farm: &Farm) -> Look {
        for (index, tool) in Tool::ALL.into_iter().enumerate() {
            if bred(tool)
                && stock(farm, tool) != Some(0)
                && !self.placed.contains(&index)
                && self.place(index)
            {
                self.placed.push(index);
                self.save();
            }
        }
        if self.held != farm.tool {
            self.held = farm.tool;
            let holds = |row: &Row| row.contains(&Some(farm.tool));
            if !holds(&self.rows[self.current])
                && let Some(at) = self.rows.iter().position(holds)
            {
                self.current = at;
            }
        }
        let row = self.rows[self.current].map(|tool| tool.map(|tool| slot(farm, tool)));
        hotbar::show(row.map(|slot| slot.filter(|slot| !slot.gone).map(|slot| slot.tool)));
        let picks = self.editing.map(|at| {
            let all = (0..Tool::ALL.len()).map(|tool| slot(farm, tool));
            let known = |slot: &Slot| {
                !slot.gone || !bred(Tool::ALL[slot.tool]) || self.placed.contains(&slot.tool)
            };
            (at, all.filter(known).collect())
        });
        Look {
            row,
            current: self.current,
            rows: self.rows.len(),
            picks,
        }
    }

    pub(super) fn turn(&mut self, turn: Turn) {
        match turn {
            Turn::Up => self.current = self.current.saturating_sub(1),
            Turn::Down => self.current = (self.current + 1).min(self.rows.len() - 1),
            Turn::Add if self.rows.len() < MAX_ROWS => {
                self.rows.push(self.removed.pop().unwrap_or_default());
                self.current = self.rows.len() - 1;
            }
            Turn::Remove if self.rows.len() > 1 => {
                self.removed.push(self.rows.remove(self.current));
                self.current = self.current.min(self.rows.len() - 1);
            }
            Turn::Add | Turn::Remove => return,
        }
        self.editing = None;
        self.save();
    }

    pub(super) fn edit(&mut self, slot: usize) {
        self.editing = (self.editing != Some(slot)).then_some(slot);
    }

    pub(super) fn editing(&self) -> bool {
        self.editing.is_some()
    }

    pub(super) fn leave(&mut self) {
        self.editing = None;
    }

    /// Puts it in the slot being edited, out of any other in the row.
    pub(super) fn assign(&mut self, tool: Option<usize>) {
        let Some(slot) = self.editing.take() else {
            return;
        };
        let row = &mut self.rows[self.current];
        for at in row.iter_mut().filter(|at| tool.is_some() && **at == tool) {
            *at = None;
        }
        row[slot] = tool;
        self.save();
    }
}

pub(super) fn named(name: &str) -> Option<Hit> {
    match name {
        "Next row" => Some(Hit::Row(Turn::Down)),
        "Add row" => Some(Hit::Row(Turn::Add)),
        "Remove row" => Some(Hit::Row(Turn::Remove)),
        _ => name
            .strip_prefix("Slot ")
            .and_then(|slot| slot.parse().ok())
            .map(Hit::Slot),
    }
}

fn picture(tool: Tool) -> String {
    match tool {
        Tool::Hoe => item_path("t31"),
        Tool::Harvest => item_path("t45"),
        Tool::Water => item_path("t35"),
        Tool::Seed(crop) => {
            let (row, col) = crop.seed_art();
            item_path(&format!("k{row}{col}"))
        }
        Tool::Irrigator => item_path("c42"),
        Tool::Mulch => item_path("c11"),
        Tool::Flowers => item_path("c24"),
        Tool::Hedge => item_path("c36"),
    }
}

fn tag(cmd: &mut Commands, parent: Entity, node: Node, text: String, size: f32) {
    let (Val::Px(wide), Val::Px(tall)) = (node.width, node.height) else {
        return;
    };
    let mut node = node;
    node.border_radius = BorderRadius::all(px(3.));
    let id = cmd
        .spawn((ChildOf(parent), node, BackgroundColor(PAPER)))
        .id();
    label(cmd, id, rect(0., 0., wide, tall), text, size, INK);
}

fn item(cmd: &mut Commands, id: Entity, assets: &AssetServer, side: f32, slot: Slot) {
    let inset = side * 0.2;
    let mut image = ImageNode::new(assets.load(picture(Tool::ALL[slot.tool])));
    if slot.gone {
        image.color = Color::srgba(1., 1., 1., 0.35);
    }
    let node = rect(inset, inset, side - inset * 2., side - inset * 2.);
    cmd.spawn((ChildOf(id), node, image));
    if let Some(count) = slot.count.filter(|_| !slot.gone) {
        let text = count.to_string();
        let wide = 8. + text.len() as f32 * 8.;
        let node = rect(side - wide - 2., side - 19., wide, 17.);
        tag(cmd, id, node, text, 13.);
    }
}

impl Look {
    pub(super) fn draw(
        &self,
        cmd: &mut Commands,
        root: Entity,
        room: Vec2,
        assets: &AssetServer,
        art: &Art,
        held: usize,
    ) {
        let top = room.y - 80.;
        for (at, slot) in self.row.iter().enumerate() {
            let side = 66.;
            let node = rect(14. + at as f32 * STEP, top + 2., side, side);
            let hit = match slot {
                Some(slot) if slot.gone => Hit::Panel,
                Some(slot) => Hit::Tool(slot.tool),
                None => Hit::Slot(at),
            };
            let id = button(cmd, root, node, hit);
            cmd.entity(id).insert(Place(at));
            let lit = slot.is_some_and(|slot| slot.tool == held);
            let mut back = sprite(&art.hud, if lit { 5 } else { 4 }, 313.5, 4);
            if slot.is_none() {
                back.color = Color::srgba(1., 1., 1., 0.55);
            }
            cmd.entity(id).insert(back);
            if let Some(slot) = slot {
                item(cmd, id, assets, side, *slot);
            }
            let key = ((at + 1) % SLOTS).to_string();
            tag(cmd, id, rect(1., 0., 18., 18.), key, 14.);
        }
        let left = 14. + SLOTS as f32 * STEP + 8.;
        let count = format!("{}/{}", self.current + 1, self.rows);
        tag(cmd, root, rect(left + 2., top - 18., 30., 17.), count, 13.);
        for (i, (turn, key, open)) in [
            (Turn::Up, 8, self.current > 0),
            (Turn::Add, 5, self.rows < MAX_ROWS),
            (Turn::Down, 9, self.current + 1 < self.rows),
            (Turn::Remove, 4, self.rows > 1),
        ]
        .into_iter()
        .enumerate()
        {
            let node = rect(
                left + (i % 2) as f32 * 34.,
                top + 2. + (i / 2) as f32 * 34.,
                32.,
                32.,
            );
            let id = button(cmd, root, node, Hit::Row(turn));
            let mut image = sprite(&art.keys, key, 312., 4);
            image.color = Color::srgba(1., 1., 1., if open { 1. } else { 0.5 });
            cmd.entity(id).insert(image);
        }
        let Some((at, picks)) = &self.picks else {
            return;
        };
        // The whole row of picks over the slot, with nothing in hand as the last.
        let (cols, side) = (8, 56.);
        let rows = (picks.len() + 1).div_ceil(cols);
        let (wide, tall) = (cols as f32 * side + 44., rows as f32 * side + 40.);
        let x = (14. + *at as f32 * STEP + 33. - wide / 2.).clamp(10., room.x - wide - 10.);
        let page = button(cmd, root, rect(x, top - tall - 22., wide, tall), Hit::Panel);
        cmd.entity(page).insert((
            GlobalZIndex(2),
            ImageNode {
                image: assets.load("farm/ui/paper/page.webp"),
                visual_box: VisualBox::BorderBox,
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::all(90.),
                    max_corner_scale: 0.3,
                    ..default()
                }),
                ..default()
            },
        ));
        for (i, pick) in picks.iter().map(Some).chain([None]).enumerate() {
            let node = rect(
                22. + (i % cols) as f32 * side,
                20. + (i / cols) as f32 * side,
                side - 4.,
                side - 4.,
            );
            let id = button(cmd, page, node, Hit::Assign(pick.map(|pick| pick.tool)));
            let lit = self.row[*at].map(|slot| slot.tool) == pick.map(|pick| pick.tool);
            let cell = if lit { 5 } else { 4 };
            cmd.entity(id).insert(sprite(&art.hud, cell, 313.5, 4));
            if let Some(pick) = pick {
                item(cmd, id, assets, side - 4., *pick);
            }
        }
    }
}

/// Which slot of the row a button is, for the right mouse button.
#[derive(Component)]
pub(super) struct Place(pub(super) usize);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_start_as_the_number_keys_and_hide_what_has_run_out() {
        let farm = Farm::default();
        let mut belt = Belt::default();
        let look = belt.refresh(&farm);
        assert_eq!((look.current, look.rows), (0, 2));
        assert!(
            look.row
                .iter()
                .all(|slot| slot.is_some_and(|slot| !slot.gone))
        );
        belt.turn(Turn::Down);
        let look = belt.refresh(&farm);
        let hedge = Tool::index(Tool::Hedge);
        assert!(
            look.row
                .iter()
                .flatten()
                .any(|slot| slot.tool == hedge && slot.gone)
        );
    }

    #[test]
    fn a_slot_takes_an_item_from_the_rest_of_the_row() {
        let mut belt = Belt::default();
        belt.edit(1);
        belt.assign(Some(0));
        assert_eq!(belt.rows[0][..2], [None, Some(0)]);
        belt.edit(1);
        belt.assign(None);
        assert_eq!(belt.rows[0][1], None);
        assert!(!belt.editing());
    }

    #[test]
    fn a_removed_row_comes_back_and_the_last_one_stays() {
        let mut belt = Belt::default();
        let rows = belt.rows.clone();
        belt.turn(Turn::Down);
        belt.turn(Turn::Remove);
        belt.turn(Turn::Remove);
        assert_eq!(belt.rows, rows[..1]);
        belt.turn(Turn::Add);
        assert_eq!(belt.rows, rows);
    }

    #[test]
    fn bred_seeds_join_once_and_a_saved_row_comes_back() {
        let mut farm = Farm::default();
        farm.market.seeds[Crop::SOLD] = 3;
        let seed = Tool::index(Tool::Seed(Crop::ALL[Crop::SOLD]));
        let mut belt = Belt::default();
        belt.refresh(&farm);
        assert!(belt.rows[1].contains(&Some(seed)));
        for at in belt
            .rows
            .iter_mut()
            .flatten()
            .filter(|at| **at == Some(seed))
        {
            *at = None;
        }
        belt.refresh(&farm);
        assert!(!belt.rows.iter().flatten().any(|at| *at == Some(seed)));
        let kept: Belt = serde_json::from_str(&serde_json::to_string(&belt).unwrap()).unwrap();
        assert!(kept.valid());
        assert_eq!(kept.rows, belt.rows);
    }
}
