//! Field Notes counters use the same location checks, prices and commands as farm interaction.
use super::*;
use crate::farm::{
    self, Crop, Package,
    habitat::{self, Cover},
    market,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sale {
    None,
    Basket,
    Products,
    Both,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Shop,
    Seeds,
    Supplies,
    Basket,
    Products,
}
use Mode::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Open,
    Back,
    Close,
    Select(usize),
    Buy(usize),
    Supplies,
    Seeds,
    Sell,
    Confirm,
    Bag,
    Jar,
    Roll,
    /// Opens the storefront editor.
    Display,
    Use,
    Previous,
    Next,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Counter {
    mode: Option<Mode>,
    nearby: Option<Mode>,
    preview: bool,
    focus: usize,
    feedback: bool,
    revision: u32,
}

pub(super) fn preview(flag: impl Fn(&str) -> bool) -> Option<Mode> {
    [
        ("--shop", Shop),
        ("--greenhouse", Seeds),
        ("--selling", Basket),
    ]
    .into_iter()
    .find_map(|(key, mode)| flag(key).then_some(mode))
}

fn nearby(farm: &Farm, at: Vec2) -> Option<Mode> {
    if farm.sailing || farm.is_diving() {
        None
    } else if farm::near_greenhouse(&farm.sites, at) {
        Some(Seeds)
    } else if at.distance(farm::stand_at()) < 1.5 {
        Some(Shop)
    } else {
        None
    }
}

fn sale_items(farm: &Farm, mode: Mode) -> Vec<Entry> {
    let kind = if mode == Products {
        Sale::Products
    } else {
        Sale::Basket
    };
    contents(farm)
        .into_iter()
        .filter(|i| i.sale == kind || i.sale == Sale::Both)
        .collect()
}

fn supply(farm: &Farm, i: usize) -> (&'static str, &'static str, u32, u32, Command) {
    match i {
        0 => (
            "Planter bed",
            "c11",
            if farm.planters_gone == 0 {
                market::PLANTER_PRICE
            } else {
                0
            },
            u32::from(farm.planters),
            Command::BuyPlanter,
        ),
        1 => (
            "Irrigator",
            "c42",
            farm::IRRIGATOR_PRICE,
            u32::from(farm.irrigators),
            Command::BuyIrrigator,
        ),
        2 => (
            "Flowers",
            "c24",
            habitat::FLOWER_PRICE,
            u32::from(farm.in_stock(Cover::Flowers)),
            Command::BuyCover(Cover::Flowers),
        ),
        _ => (
            "Hedge",
            "c36",
            habitat::HEDGE_PRICE,
            u32::from(farm.in_stock(Cover::Hedge)),
            Command::BuyCover(Cover::Hedge),
        ),
    }
}

impl Hud {
    pub(super) fn counter_input(
        &mut self,
        farm: &mut Farm,
        at: Vec2,
        keys: &ButtonInput<KeyCode>,
        click: Option<Hit>,
    ) -> bool {
        let c = &mut self.counter;
        if c.preview {
            self.captured = true;
            return true;
        }
        c.nearby = nearby(farm, at);
        let clicked = match click {
            Some(Hit::Counter(choice)) => Some(choice),
            _ => None,
        };
        if farm.shopping {
            if !matches!(c.nearby, Some(Seeds | Shop)) {
                *c = default();
                return false;
            }
            if c.mode.is_none() {
                c.mode = Some(if farm.buying_supplies { Seeds } else { Shop });
                c.feedback = false;
                c.focus = if farm.buying_supplies {
                    0
                } else {
                    farm.packing
                };
            }
            if keys.just_pressed(KeyCode::KeyB) {
                *c = default();
                return true;
            }
        } else {
            c.mode = None;
            if self.view != View::Yard || clicked != Some(Choice::Open) || c.nearby.is_none() {
                return false;
            }
            self.action = Some(Command::Stand);
            self.captured = true;
            return true;
        }
        let Some(mode) = c.mode else { return false };
        self.view = View::Yard;
        self.captured = true;
        if let Some(choice) = clicked.or_else(|| c.key(mode, keys)) {
            self.action = c.choose(farm, mode, choice);
        }
        true
    }
}

fn offered(farm: &Farm, mode: Mode, i: usize) -> bool {
    match mode {
        Supplies => i < 4,
        Seeds => i < farm::SEED_KEYS.len(),
        Shop => farm.known(Crop::ALL[i]),
        _ => false,
    }
}

impl Counter {
    pub(super) fn new(mode: Option<Mode>) -> Self {
        Self {
            mode,
            preview: mode.is_some(),
            ..default()
        }
    }
    pub(super) fn open(&self) -> bool {
        self.mode.is_some()
    }
    pub(super) fn named(self, name: &str) -> Option<Choice> {
        match (self.mode?, name) {
            (_, "Back") => Some(Choice::Back),
            (Seeds, "Supplies") => Some(Choice::Supplies),
            (Supplies, "Seeds") => Some(Choice::Seeds),
            (Seeds | Supplies, "Buy") => Some(Choice::Use),
            (Seeds | Supplies, "Sell basket") | (Shop, "Sell") => Some(Choice::Sell),
            (Products | Basket, "Sell all listed items") => Some(Choice::Confirm),
            (Shop, "Bag") => Some(Choice::Bag),
            (Shop, "Jar") => Some(Choice::Jar),
            (Shop, "Roll") => Some(Choice::Roll),
            (Basket | Products, "Next") => Some(Choice::Next),
            (Seeds | Shop, _) => Crop::ALL
                .iter()
                .position(|c| c.name() == name)
                .map(Choice::Select),
            _ => None,
        }
    }
    fn key(self, mode: Mode, keys: &ButtonInput<KeyCode>) -> Option<Choice> {
        let pressed = |key| keys.just_pressed(key);
        if pressed(KeyCode::Escape) || pressed(KeyCode::KeyM) {
            return Some(Choice::Back);
        }
        if pressed(KeyCode::Enter) {
            return Some(if matches!(mode, Products | Basket) {
                Choice::Confirm
            } else if mode == Shop {
                Choice::Sell
            } else {
                Choice::Use
            });
        }
        if matches!(mode, Products | Basket) {
            return if pressed(KeyCode::ArrowRight) {
                Some(Choice::Next)
            } else if pressed(KeyCode::ArrowLeft) {
                Some(Choice::Previous)
            } else {
                None
            };
        }
        if pressed(KeyCode::KeyX) {
            return Some(Choice::Sell);
        }
        if mode == Shop {
            if pressed(KeyCode::KeyZ) {
                return Some(Choice::Bag);
            }
            if pressed(KeyCode::KeyJ) {
                return Some(Choice::Jar);
            }
            if pressed(KeyCode::KeyR) {
                return Some(Choice::Roll);
            }
        }
        if matches!(mode, Seeds | Supplies) {
            if let Some(i) = farm::SEED_KEYS.iter().position(|k| pressed(*k)) {
                return Some(Choice::Buy(i));
            }
            if let Some(i) = [KeyCode::KeyP, KeyCode::KeyO, KeyCode::KeyF, KeyCode::KeyH]
                .iter()
                .position(|k| pressed(*k))
            {
                return Some(Choice::Buy(Crop::COUNT + i));
            }
        }
        if pressed(KeyCode::ArrowRight) || pressed(KeyCode::KeyQ) {
            return Some(Choice::Next);
        }
        if pressed(KeyCode::ArrowLeft) {
            return Some(Choice::Previous);
        }
        let len = if mode == Supplies {
            4
        } else {
            farm::SEED_KEYS.len()
        };
        farm::SEED_KEYS[..len]
            .iter()
            .position(|k| pressed(*k))
            .map(Choice::Select)
    }

    fn choose(&mut self, farm: &mut Farm, mode: Mode, choice: Choice) -> Option<Command> {
        self.feedback = false;
        let switching = match choice {
            Choice::Back if mode == Products => Some(Shop),
            Choice::Back if matches!(mode, Basket | Supplies) => Some(Seeds),
            Choice::Back | Choice::Close => {
                self.mode = None;
                return Some(Command::Stand);
            }
            Choice::Sell if mode == Shop => Some(Products),
            Choice::Sell if matches!(mode, Seeds | Supplies) => Some(Basket),
            Choice::Supplies if mode == Seeds => Some(Supplies),
            Choice::Seeds if mode == Supplies => Some(Seeds),
            _ => None,
        };
        if let Some(next) = switching {
            self.mode = Some(next);
            self.focus = if next == Shop { farm.packing } else { 0 };
            return None;
        }
        if matches!(mode, Basket | Products) {
            let n = sale_items(farm, mode).len();
            match choice {
                Choice::Previous => self.focus = (self.focus / 8).saturating_sub(1) * 8,
                Choice::Next if (self.focus / 8 + 1) * 8 < n => {
                    self.focus = (self.focus / 8 + 1) * 8
                }
                Choice::Select(i) if i < n => self.focus = i,
                Choice::Confirm if n > 0 => {
                    self.focus = 0;
                    self.feedback = true;
                    self.revision = self.revision.wrapping_add(1);
                    return Some(if mode == Products {
                        Command::SellProducts
                    } else {
                        Command::Sell
                    });
                }
                _ => {}
            }
            return None;
        }
        if matches!(choice, Choice::Previous | Choice::Next) {
            let mut indices = (0..Crop::COUNT).filter(|&i| offered(farm, mode, i));
            let target = if choice == Choice::Previous {
                indices
                    .clone()
                    .rfind(|&i| i < self.focus)
                    .or_else(|| indices.next_back())
            } else {
                indices
                    .clone()
                    .find(|&i| i > self.focus)
                    .or_else(|| indices.next())
            };
            return self.choose(farm, mode, Choice::Select(target?));
        }
        if let Choice::Select(i) = choice {
            if i >= Crop::COUNT || !offered(farm, mode, i) {
                return None;
            }
            self.focus = i;
            if mode == Shop {
                farm.packing = i;
            }
            return None;
        }
        let command = match (mode, choice) {
            (Seeds | Supplies, Choice::Buy(i)) if i < Crop::COUNT + 4 => {
                if i < Crop::COUNT {
                    self.mode = Some(Seeds);
                    self.focus = i;
                    Command::Buy(Crop::ALL[i])
                } else {
                    self.mode = Some(Supplies);
                    self.focus = i - Crop::COUNT;
                    supply(farm, self.focus).4
                }
            }
            (Seeds, Choice::Use) => Command::Buy(Crop::ALL[self.focus]),
            (Supplies, Choice::Use) => supply(farm, self.focus).4,
            (Shop, Choice::Bag) => Command::Pack(Package::Bag),
            (Shop, Choice::Jar) => Command::Pack(Package::Jar),
            (Shop, Choice::Display) => Command::Design(farm::shop::Action::Toggle),
            (Shop, Choice::Roll) => Command::Roll(self.focus),
            _ => return None,
        };
        self.feedback = true;
        self.revision = self.revision.wrapping_add(1);
        Some(command)
    }
}

fn control(
    cmd: &mut Commands,
    parent: Entity,
    node: Node,
    choice: Choice,
    text: &str,
    primary: bool,
) {
    let Val::Px(width) = node.width else {
        unreachable!()
    };
    let id = button(cmd, parent, node, Hit::Counter(choice));
    // Inset the painted button while keeping the full row clickable.
    let edge = cmd
        .spawn((
            ChildOf(id),
            rect(0., 4., width, 36.),
            RelativeCursorPosition::default(),
        ))
        .id();
    inventory::highlight(cmd, edge, false);
    let face = rect(1., 1., width - 2., 34.);
    cmd.spawn((
        ChildOf(edge),
        face,
        BackgroundColor(if primary {
            Color::srgb(0.23, 0.32, 0.15)
        } else {
            PAPER
        }),
    ));
    let mut line = rect(0., 13., 0., 22.);
    line.width = percent(100.);
    label(cmd, id, line, text, 15., if primary { PAPER } else { INK });
}

impl Counter {
    pub(super) fn prompt(&self, cmd: &mut Commands, root: Entity, room: Vec2) {
        let title = match self.nearby {
            Some(Shop) => "M  Farm shop",
            Some(Seeds) => "M  Greenhouse",
            _ => return,
        };
        control(
            cmd,
            root,
            rect(room.x / 2. - 80., room.y - 78., 160., 44.),
            Choice::Open,
            title,
            false,
        );
    }

    pub(super) fn draw(
        &self,
        cmd: &mut Commands,
        root: Entity,
        room: Vec2,
        assets: &AssetServer,
        art: &Art,
        farm: &Farm,
    ) {
        let Some(mode) = self.mode else { return };
        let (title, col, row) = match mode {
            Shop => ("Farm shop", 0., 0.),
            Seeds => ("Greenhouse", 1., 0.),
            Supplies => ("Supplies", 1., 0.),
            Products => ("Finished products", 1., 1.),
            Basket => ("Sell basket", 1., 1.),
        };
        let panel = button(
            cmd,
            root,
            rect((room.x - 544.) / 2., (room.y - 272.) / 2., 544., 272.),
            Hit::Panel,
        );
        let start = Vec2::new(col * 887., row * 443.5);
        cmd.entity(panel).insert(ImageNode {
            rect: Some(Rect::from_corners(start, start + Vec2::new(887., 443.5))),
            image: assets.load("farm/ui/field-notes/windows.png"),
            ..default()
        });
        let x = button(
            cmd,
            panel,
            rect(495., 1., 44., 44.),
            Hit::Counter(Choice::Close),
        );
        cmd.spawn((
            ChildOf(x),
            rect(5., 5., 34., 34.),
            sprite(&art.keys, 0, 312., 4),
        ));
        let top = match mode {
            Shop => 70.,
            _ => 37.,
        };
        label(cmd, panel, rect(69., top, 406., 25.), title, 19., RED);
        if self.feedback && !farm.message.is_empty() {
            let toast = cmd
                .spawn((
                    ChildOf(panel),
                    rect(4., 273., 536., 46.),
                    BackgroundColor(DARK),
                ))
                .id();
            label(
                cmd,
                toast,
                rect(8., 5., 520., 41.),
                farm.message.replace('’', "'"),
                16.,
                PAPER,
            );
        }
        if matches!(mode, Products | Basket) {
            self.sales(cmd, panel, assets, farm, mode);
            return;
        }
        let y = match mode {
            Shop => 98.,
            _ => 70.,
        };
        let options: Vec<_> = (0..Crop::COUNT)
            .filter(|&i| offered(farm, mode, i))
            .collect();
        let focus = options.iter().position(|&i| i == self.focus).unwrap_or(0);
        let start = focus / 8 * 8;
        let page = &options[start..options.len().min(start + 8)];
        if start > 0 {
            control(
                cmd,
                panel,
                rect(0., y + 6., 40., 44.),
                Choice::Previous,
                "<",
                false,
            );
        }
        if start + 8 < options.len() {
            control(
                cmd,
                panel,
                rect(504., y + 6., 40., 44.),
                Choice::Next,
                ">",
                false,
            );
        }
        for (slot_index, &i) in page.iter().enumerate() {
            let crop = Crop::ALL[i];
            let (path, count) = if mode == Supplies {
                let (_, code, _, count, _) = supply(farm, i);
                (item_path(code), count)
            } else {
                let (row, col) = crop.seed_art();
                let path = item_path(&format!("k{row}{col}"));
                (
                    path,
                    if mode == Shop {
                        farm.harvest[i]
                    } else {
                        farm.market.seeds[i]
                    },
                )
            };
            let left = 272. - page.len() as f32 * 29. + 58. * slot_index as f32;
            let selected = i == self.focus;
            slot(
                cmd,
                panel,
                Vec2::new(left, y),
                i,
                ImageNode::new(assets.load(path)),
                if mode == Seeds {
                    format!("{}c", crop.strain().seed_price)
                } else if mode == Supplies {
                    format!("{}c", supply(farm, i).2)
                } else {
                    count.to_string()
                },
                selected,
            );
        }
        let i = self.focus;
        let crop = Crop::ALL[i];
        let name = crop.name();
        match mode {
            Seeds | Supplies => {
                let (name, price) = if mode == Seeds {
                    (name, crop.strain().seed_price)
                } else {
                    let (name, _, price, _, _) = supply(farm, i);
                    (name, price)
                };
                label(cmd, panel, rect(46., 139., 452., 32.), name, 19., INK);
                label(
                    cmd,
                    panel,
                    rect(46., 165., 452., 22.),
                    format!(
                        "{} held   /   {} coins",
                        if mode == Seeds {
                            farm.market.seeds[i]
                        } else {
                            supply(farm, i).3
                        },
                        farm.market.coins
                    ),
                    15.,
                    INK,
                );
                let (choice, other) = if mode == Seeds {
                    (Choice::Supplies, "Supplies")
                } else {
                    (Choice::Seeds, "Seeds")
                };
                control(cmd, panel, rect(60., 193., 121., 44.), choice, other, false);
                control(
                    cmd,
                    panel,
                    rect(189., 193., 121., 44.),
                    Choice::Sell,
                    "Sell basket",
                    false,
                );
                let buy = if price == 0 {
                    "Restore".to_owned()
                } else {
                    format!("Buy   {price} coins")
                };
                control(
                    cmd,
                    panel,
                    rect(318., 193., 166., 44.),
                    Choice::Use,
                    &buy,
                    true,
                );
            }
            Shop => {
                label(
                    cmd,
                    panel,
                    rect(42., 158., 460., 22.),
                    format!(
                        "{name}   /   {} loose   /   {} cured",
                        farm.harvest[i], farm.shed.cured[i]
                    ),
                    17.,
                    INK,
                );
                for (index, (choice, text)) in [
                    (Choice::Bag, "Bag (1)"),
                    (Choice::Jar, "Jar (2)"),
                    (Choice::Roll, "Roll"),
                    (Choice::Display, "Display"),
                    (Choice::Sell, "Sell"),
                ]
                .into_iter()
                .enumerate()
                {
                    control(
                        cmd,
                        panel,
                        rect(39. + index as f32 * 94., 187., 90., 44.),
                        choice,
                        text,
                        index == 4,
                    );
                }
            }
            _ => {}
        }
    }

    fn sales(
        &self,
        cmd: &mut Commands,
        panel: Entity,
        assets: &AssetServer,
        farm: &Farm,
        mode: Mode,
    ) {
        let items = sale_items(farm, mode);
        if items.is_empty() {
            let msg = if mode == Products {
                "No finished products"
            } else {
                "Your basket is empty"
            };
            label(cmd, panel, rect(62., 114., 420., 28.), msg, 18., INK);
            control(
                cmd,
                panel,
                rect(193., 182., 158., 44.),
                Choice::Back,
                "Back",
                false,
            );
            return;
        }
        let start = self.focus / 8 * 8;
        for (i, item) in items.iter().enumerate().skip(start).take(8) {
            let cell = slot(
                cmd,
                panel,
                Vec2::new(40. + 58. * (i - start) as f32, 72.),
                i,
                item.picture(assets),
                item.count.to_string(),
                i == self.focus,
            );
            if let Some(index) = item.strain {
                let (row, col) = Crop::ALL[index].seed_art();
                let seed = item_path(&format!("k{row}{col}"));
                cmd.spawn((
                    ChildOf(cell),
                    rect(29., 14., 23., 23.),
                    ImageNode::new(assets.load(seed)),
                ));
            }
        }
        if let Some(item) = items.get(self.focus) {
            label(cmd, panel, rect(89., 137., 366., 24.), &item.name, 17., INK);
        }
        if start > 0 {
            control(
                cmd,
                panel,
                rect(44., 139., 46., 44.),
                Choice::Previous,
                "<",
                false,
            );
        }
        if start + 8 < items.len() {
            control(
                cmd,
                panel,
                rect(451., 139., 46., 44.),
                Choice::Next,
                ">",
                false,
            );
        }
        let price = if mode == Products {
            farm.product_value()
        } else {
            farm.basket_value()
        };
        label(
            cmd,
            panel,
            rect(92., 162., 360., 22.),
            format!(
                "{} {}   /   {price} coins",
                items.len(),
                if items.len() == 1 { "stack" } else { "stacks" }
            ),
            16.,
            INK,
        );
        control(
            cmd,
            panel,
            rect(94., 192., 114., 44.),
            Choice::Back,
            "Back",
            false,
        );
        control(
            cmd,
            panel,
            rect(217., 192., 219., 44.),
            Choice::Confirm,
            if mode == Products {
                "Sell all products"
            } else {
                "Sell whole basket"
            },
            true,
        );
    }
}

fn slot(
    cmd: &mut Commands,
    panel: Entity,
    at: Vec2,
    index: usize,
    image: ImageNode,
    count: String,
    selected: bool,
) -> Entity {
    let id = button(
        cmd,
        panel,
        rect(at.x, at.y, 54., 56.),
        Hit::Counter(Choice::Select(index)),
    );
    inventory::highlight(cmd, id, selected);
    cmd.spawn((ChildOf(id), rect(2., 2., 50., 52.), BackgroundColor(PAPER)));
    cmd.spawn((ChildOf(id), rect(8., 1., 38., 38.), image));
    label(cmd, id, rect(0., 37., 54., 18.), count, 14., INK);
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selling_lists_match_the_items_removed_by_each_sale() {
        let mut farm = Farm::default();
        farm.harvest.fill(1);
        farm.packed[0].jars = 2;
        farm.joints[0] = 4;
        farm.finds.shells = 7;
        let products = sale_items(&farm, Products);
        assert_eq!(products.iter().map(|i| i.count).sum::<u32>(), 6);
        assert_eq!(sale_items(&farm, Basket).len(), Crop::COUNT + 1);
        let mut counter = Counter {
            focus: 7,
            ..default()
        };
        counter.choose(&mut farm, Basket, Choice::Next);
        assert_eq!(counter.focus, 8);
        counter.choose(&mut farm, Basket, Choice::Previous);
        assert_eq!(counter.focus, 0);
        farm.sell_products();
        assert!(sale_items(&farm, Products).is_empty());
        assert_eq!(sale_items(&farm, Basket).len(), Crop::COUNT);
        assert_eq!(farm.finds.shells, 7);
    }

    #[test]
    fn the_shop_lists_a_bred_strain_once_it_is_known_and_the_greenhouse_never() {
        let mut farm = Farm::default();
        let bred = Crop::RubyThistle as usize;
        assert!(!offered(&farm, Shop, bred));
        farm.market.seeds[bred] = 1;
        assert!(offered(&farm, Shop, bred) && !offered(&farm, Seeds, bred));
        let mut counter = Counter {
            focus: 7,
            ..default()
        };
        counter.choose(&mut farm, Shop, Choice::Next);
        assert_eq!(farm.packing, bred);
    }
}
