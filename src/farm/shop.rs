//! The workspace and both game targets use the same append-only shop catalog.
use super::{Command, Farm, stand_at};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub(super) fn site() -> Vec2 {
    stand_at() - Vec2::Y * 2.3
}
/// Sized so the farmer fits the doorway.
pub(super) const SCALE: f32 = 1.25 * super::BUILDING_SCALE;
const PRICES: [u32; 6] = [18, 4, 3, 5, 8, 6];
const CUSTOMERS: [&str; 5] = ["Mira", "Sol", "Jun", "Bea", "Pip"];

#[derive(Deserialize)]
struct Catalog {
    shops: Vec<(String, String, String)>,
    decor: [[String; 12]; 5],
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../web/workspace/shop-catalog.json"))
        .expect("invalid shop catalog")
});

fn category(slot: usize) -> &'static str {
    if slot == 0 {
        "Storefront"
    } else {
        &CATALOG.decor[slot - 1][1]
    }
}

fn count(slot: usize) -> u8 {
    if slot == 0 {
        CATALOG.shops.len() as u8
    } else {
        10
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Preview {
    slot: usize,
    item: u8,
}

impl Preview {
    fn name(self) -> &'static str {
        if self.slot == 0 {
            &CATALOG.shops[self.item as usize - 1].0
        } else {
            &CATALOG.decor[self.slot - 1][self.item as usize + 1]
        }
    }

    fn path(self) -> String {
        let model = if self.slot == 0 {
            format!("shop-{}", CATALOG.shops[self.item as usize - 1].1)
        } else {
            format!("decor-{}-{:02}", CATALOG.decor[self.slot - 1][0], self.item)
        };
        format!("farm/upgrades/{model}.glb#Scene0")
    }
}

// One-based IDs leave zero for a vacant display. Keep UI previews out of saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Shop {
    installed: [u8; 6],
    owned: [u32; 6],
    tipped: u32,
}

impl Default for Shop {
    fn default() -> Self {
        Self {
            installed: [1, 0, 0, 0, 0, 0],
            owned: [1, 0, 0, 0, 0, 0],
            tipped: 0,
        }
    }
}

impl Shop {
    pub(super) fn valid(self, day: u32) -> bool {
        self.tipped <= day
            && self.installed[0] != 0
            && self.owned[0] & 1 == 1
            && self.installed.iter().enumerate().all(|(slot, &item)| {
                item <= count(slot)
                    && self.owned[slot] >> count(slot) == 0
                    && (item == 0 || self.owns(Preview { slot, item }))
            })
    }

    fn owns(self, p: Preview) -> bool {
        self.owned[p.slot] & (1 << (p.item - 1)) != 0
    }

    fn percent(self) -> u64 {
        self.installed[1..]
            .iter()
            .filter(|&&item| item != 0)
            .count() as u64
            * 10
    }

    fn requested(day: u32) -> usize {
        (day as usize - 1) % CUSTOMERS.len() + 1
    }

    fn qualifies(self, day: u32) -> bool {
        self.tipped != day && self.installed[Self::requested(day)] != 0
    }

    pub(super) fn bonus(self, day: u32, base: u64) -> u64 {
        base * self.percent() / 100
            + if base > 0 && self.qualifies(day) {
                3
            } else {
                0
            }
    }

    pub(super) fn claim(&mut self, day: u32) -> bool {
        if !self.qualifies(day) {
            return false;
        }
        self.tipped = day;
        true
    }

    pub(super) fn summary(self, day: u32) -> String {
        let slot = Self::requested(day);
        let name = CUSTOMERS[slot - 1];
        let request = if self.tipped == day {
            format!("{name} tipped today")
        } else if self.qualifies(day) {
            format!("{name} · +3 on next sale")
        } else {
            format!("{name} wants {} · +3 on sale", category(slot))
        };
        format!("Sales +{}% · {request}", self.percent())
    }
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Toggle,
    Category(i8),
    Item(i8),
    Install,
    Trade,
    Store,
}

impl Farm {
    pub(crate) fn designing(&self) -> bool {
        self.preview.is_some() || self.boat_preview.is_some()
    }

    /// Choosing the storefront itself, which needs a far taller view than its decor.
    pub(crate) fn choosing_storefront(&self) -> bool {
        self.preview.is_some_and(|preview| preview.slot == 0)
    }

    pub(super) fn displays(&self) -> [u8; 6] {
        let mut items = self.shop.installed;
        if let Some(p) = self.preview {
            items[p.slot] = p.item;
        }
        items
    }

    fn design_price(&self, p: Preview) -> u32 {
        if self.shop.owns(p) { 0 } else { PRICES[p.slot] }
    }

    /// Reef finds buy a decoration outright; storefronts still cost coins.
    fn tradable(&self, p: Preview) -> bool {
        p.slot != 0 && !self.shop.owns(p)
    }

    fn can_trade(&self) -> bool {
        self.finds.shells > 0 && self.finds.glass > 0
    }

    fn install_label(&self, p: Preview) -> String {
        if self.shop.installed[p.slot] == p.item {
            return "Installed".into();
        }
        match self.design_price(p) {
            0 => "Place".into(),
            cost if self.market.coins < cost => {
                format!("Need {} more coins", cost - self.market.coins)
            }
            cost => format!("Buy & place · {cost} coins"),
        }
    }

    pub(super) fn design_status(&self) -> String {
        if let Some(p) = self.boat_preview {
            return format!(
                "Boat A{} | ↑↓ {} | ←→ {} | Enter Apply · Del Reset · Esc Cancel",
                self.fleet.selected + 1,
                p.category(),
                p.label()
            );
        }
        let summary = self.shop.summary(self.day);
        if let Some(p) = self.preview {
            let trade = if self.tradable(p) && self.can_trade() {
                " · T Trade 1 shell + 1 sea glass"
            } else {
                ""
            };
            format!(
                "↑↓ {} | ←→ {} | Enter {}{trade} · Del Store · B Back | {summary}",
                category(p.slot),
                p.name(),
                self.install_label(p)
            )
        } else {
            format!("B Shop display · {summary}")
        }
    }

    pub(super) fn design_input(
        &mut self,
        web: Option<Command>,
        keys: &ButtonInput<KeyCode>,
    ) -> bool {
        use Action::*;
        let command = web.or_else(|| {
            keys.just_pressed(KeyCode::KeyB)
                .then_some(Command::Design(Toggle))
        });
        let action = match command {
            Some(Command::Design(a)) => a,
            Some(Command::Stand) if self.designing() => Toggle,
            _ if !self.designing() => return false,
            _ if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyM) => Toggle,
            _ if keys.just_pressed(KeyCode::ArrowUp) => Category(-1),
            _ if keys.just_pressed(KeyCode::ArrowDown) => Category(1),
            _ if keys.just_pressed(KeyCode::ArrowLeft) => Item(-1),
            _ if keys.just_pressed(KeyCode::ArrowRight) => Item(1),
            _ if keys.just_pressed(KeyCode::Enter) => Install,
            _ if keys.just_pressed(KeyCode::KeyT) => Trade,
            _ if keys.just_pressed(KeyCode::Delete) => Store,
            _ => return true,
        };
        if self.boat_preview.is_some() {
            self.edit_boat(action);
        } else {
            self.design(action);
        }
        true
    }

    fn design(&mut self, action: Action) {
        self.message = "";
        if matches!(action, Action::Toggle) {
            self.preview = if self.designing() {
                None
            } else {
                Some(Preview {
                    slot: 0,
                    item: self.shop.installed[0],
                })
            };
            return;
        }
        let Some(mut p) = self.preview else {
            return;
        };
        match action {
            Action::Category(step) => {
                p.slot = (p.slot as i8 + step).rem_euclid(6) as usize;
                p.item = self.shop.installed[p.slot].max(1);
            }
            Action::Item(step) => {
                p.item = (p.item as i8 - 1 + step).rem_euclid(count(p.slot) as i8) as u8 + 1;
            }
            Action::Install => {
                let Some(coins) = self.market.coins.checked_sub(self.design_price(p)) else {
                    self.message = "Sell a basket to earn more coins.";
                    return;
                };
                self.market.coins = coins;
                self.shop.owned[p.slot] |= 1 << (p.item - 1);
                self.shop.installed[p.slot] = p.item;
                self.preview = None;
                self.message = "Shop updated.";
                return;
            }
            Action::Trade if self.tradable(p) => {
                if !self.can_trade() {
                    self.message = "Dive for a shell and sea glass to trade.";
                    return;
                }
                self.finds.shells -= 1;
                self.finds.glass -= 1;
                self.shop.owned[p.slot] |= 1 << (p.item - 1);
                self.shop.installed[p.slot] = p.item;
                self.preview = None;
                self.message = "Traded. Shop updated.";
                return;
            }
            Action::Store if p.slot != 0 => {
                self.shop.installed[p.slot] = 0;
                self.preview = None;
                self.message = "Stored. Place it again for free.";
                return;
            }
            _ => return,
        }
        self.preview = Some(p);
    }

    /// The native display editor: what is shown, then each button and whether it can be pressed.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn design_card(&self) -> (String, Vec<(String, Action, bool)>) {
        if let Some(p) = self.boat_preview {
            let mut acts = vec![("Apply".into(), Action::Install, true)];
            if !p.original() {
                acts.push(("Reset".into(), Action::Store, true));
            }
            let boat = self.fleet.selected + 1;
            return (
                format!("Boat A{boat} · {} · {}", p.category(), p.label()),
                acts,
            );
        }
        let Some(p) = self.preview else {
            return default();
        };
        let ready =
            self.shop.installed[p.slot] != p.item && self.market.coins >= self.design_price(p);
        let mut acts = vec![(self.install_label(p), Action::Install, ready)];
        if self.tradable(p) {
            acts.push((
                "Trade shell + glass".into(),
                Action::Trade,
                self.can_trade(),
            ));
        }
        if p.slot != 0 && self.shop.installed[p.slot] != 0 {
            acts.push(("Put away".into(), Action::Store, true));
        }
        let title = format!(
            "{} · {} {}/{}",
            category(p.slot),
            p.name(),
            p.item,
            count(p.slot)
        );
        (title, acts)
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn shop_web(&self, doc: &web_sys::Document) {
        let text = |id: &str, value: &str| {
            if let Some(el) = doc.get_element_by_id(id) {
                el.set_text_content(Some(value));
            }
        };
        let hidden = |id: &str, hide: bool| {
            if let Some(el) = doc.get_element_by_id(id) {
                if el.has_attribute("hidden") == hide {
                    return;
                }
                if hide {
                    let _ = el.set_attribute("hidden", "");
                } else {
                    let _ = el.remove_attribute("hidden");
                }
            }
        };
        hidden("shop-trade", self.designing());
        hidden("shop-design", !self.designing());
        if let Some(p) = self.boat_preview {
            text(
                "shop-heading",
                &format!("Boat A{}", self.fleet.selected + 1),
            );
            text("shop-close", "Cancel");
            text("design-category", p.category());
            text("design-item", p.label());
            text("design-buy", "Apply");
            hidden("design-trade", true);
            text("design-store", "Reset");
            hidden("design-store", p.original());
            if let Some(el) = doc.get_element_by_id("design-buy") {
                super::scenery::set_disabled(&el, false);
            }
            return;
        }
        text("design-store", "Put away");
        text(
            "shop-heading",
            if self.designing() {
                "Shop display"
            } else {
                if self.buying_supplies {
                    "Greenhouse"
                } else {
                    "Shop"
                }
            },
        );
        text(
            "shop-close",
            if self.designing() { "Back" } else { "Close" },
        );
        text("shop-customer", &self.shop.summary(self.day));
        if let Some(p) = self.preview {
            text("design-category", category(p.slot));
            text(
                "design-item",
                &format!("{} · {}/{}", p.name(), p.item, count(p.slot)),
            );
            text("design-buy", &self.install_label(p));
            hidden("design-trade", !self.tradable(p));
            if let Some(el) = doc.get_element_by_id("design-trade") {
                super::scenery::set_disabled(&el, !self.can_trade());
            }
            hidden(
                "design-store",
                p.slot == 0 || self.shop.installed[p.slot] == 0,
            );
            if let Some(el) = doc.get_element_by_id("design-buy") {
                super::scenery::set_disabled(
                    &el,
                    self.shop.installed[p.slot] == p.item
                        || self.market.coins < self.design_price(p),
                );
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct Display(Preview);

pub(crate) fn display_shop(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    displayed: Query<(Entity, &Display)>,
    mut last: Local<Option<[u8; 6]>>,
    mut player: Query<&mut Visibility, With<crate::character::Player>>,
) {
    if !farm.is_changed() {
        return;
    }
    if let Ok(mut visibility) = player.single_mut() {
        visibility.set_if_neq(if farm.designing() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let mut items = farm.displays();
    if *last == Some(items) {
        return;
    }
    *last = Some(items);
    for (entity, display) in &displayed {
        let p = display.0;
        if items[p.slot] == p.item {
            items[p.slot] = 0;
        } else {
            commands.entity(entity).despawn();
        }
    }
    for (slot, item) in items.into_iter().enumerate() {
        if item == 0 {
            continue;
        }
        let p = Preview { slot, item };
        let (x, y, z, scale) = match slot {
            0 => (0., 0., 0., 0.47),
            1 if matches!(item, 2..=4) => (-1.08, 0.02, 1.83, 0.74),
            1 => (-1.04, 0., 1.93, if item == 7 { 0.44 } else { 0.66 }),
            2 => (0.93, 0., 1.97, 0.85),
            3 => (-1.09, 0.54, 1.43, 0.65),
            4 => (0.93, 1.04, 1.42, 0.57),
            5 if matches!(item, 2 | 7 | 8 | 9) => (0.17, 0.58, 1.87, 0.5),
            _ => (0.36, 0., 2.35, 0.56),
        };
        let entity = commands
            .spawn((
                Display(p),
                WorldAssetRoot(assets.load(p.path())),
                Transform::from_xyz(site().x + x * SCALE, y * SCALE, site().y + z * SCALE)
                    .with_scale(Vec3::splat(scale * SCALE)),
            ))
            .id();
        let path = p.path();
        if let Some(model) = path.strip_suffix(".glb#Scene0") {
            super::signs::attach(
                &mut commands,
                entity,
                model,
                super::signs::Owner::Fixed(model.into()),
            );
            if let Some(name) = model.strip_prefix("farm/upgrades/") {
                super::attach_chimneys(&mut commands, entity, name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_display_can_be_bought_once_and_reinstalled() {
        let mut farm = Farm::default();
        farm.market.coins = 2000;
        for (slot, price) in PRICES.iter().enumerate() {
            for item in 1..=count(slot) {
                let selection = Preview { slot, item };
                let path = selection.path();
                assert!(
                    std::path::Path::new("assets")
                        .join(path.trim_end_matches("#Scene0"))
                        .is_file(),
                    "{path}"
                );
                let before = farm.market.coins;
                let cost = if slot == 0 && item == 1 { 0 } else { *price };
                farm.preview = Some(selection);
                farm.design(Action::Install);
                assert_eq!(farm.market.coins, before - cost);
                assert!(farm.shop.valid(farm.day));
                farm.preview = Some(selection);
                farm.design(Action::Install);
                assert_eq!(farm.market.coins, before - cost);
                assert_eq!(farm.displays()[slot], item);
            }
        }
        assert_eq!(farm.shop.percent(), 50);
    }

    #[test]
    fn failed_or_empty_sales_keep_the_daily_tip_and_a_new_day_changes_the_request() {
        let mut farm = Farm {
            preview: Some(Preview { slot: 1, item: 1 }),
            ..default()
        };
        farm.design(Action::Install);
        farm.sell_basket();
        assert_eq!(farm.shop.tipped, 0);
        farm.market.coins = u32::MAX;
        farm.fruit = [2, 0];
        farm.sell_basket();
        assert_eq!(farm.basket_value(), 14);
        assert_eq!(farm.shop.tipped, 0);
        farm.market.coins = 0;
        farm.sell_basket();
        assert_eq!(farm.market.coins, 14);
        farm.sleep();
        farm.fruit = [2, 0];
        assert_eq!(farm.basket_value(), 11);
        farm.preview = Some(Preview { slot: 2, item: 1 });
        farm.design(Action::Install);
        assert_eq!(farm.basket_value(), 15);
    }

    #[test]
    fn a_shell_and_sea_glass_buy_a_decoration_but_not_a_storefront() {
        let mut farm = Farm::default();
        farm.finds.shells = 1;
        farm.finds.glass = 1;
        farm.preview = Some(Preview { slot: 0, item: 2 });
        farm.design(Action::Trade);
        assert_eq!(farm.finds.shells, 1);
        farm.preview = Some(Preview { slot: 1, item: 1 });
        farm.design(Action::Trade);
        assert_eq!((farm.finds.shells, farm.finds.glass), (0, 0));
        assert_eq!(farm.shop.installed[1], 1);
        assert_eq!(farm.market.coins, 12);
        farm.preview = Some(Preview { slot: 1, item: 2 });
        farm.design(Action::Trade);
        assert_eq!(farm.shop.installed[1], 1);
    }
}
