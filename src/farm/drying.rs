//! The drying shed: loose harvest hangs overnight and sells for more once cured.

use serde::{Deserialize, Serialize};

use super::{Crop, Farm};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Shed {
    #[serde(deserialize_with = "super::save::every_strain")]
    pub(super) hung: [u32; Crop::COUNT],
    /// Whether what hangs has had its night.
    pub(super) ready: bool,
    /// Taken down and waiting in the basket.
    #[serde(deserialize_with = "super::save::every_strain")]
    pub(super) cured: [u32; Crop::COUNT],
}

impl Shed {
    pub(super) fn is_empty(self) -> bool {
        self.hung == [0; Crop::COUNT]
    }

    pub(super) fn next_day(&mut self) {
        self.ready = !self.is_empty();
    }
}

impl Farm {
    /// What pressing F at the shed would do now.
    pub(super) fn shed_label(&self) -> &'static str {
        if self.shed.ready {
            "Collect cured"
        } else if self.harvest != [0; Crop::COUNT] {
            "Hang harvest"
        } else if !self.shed.is_empty() {
            "Curing overnight"
        } else {
            "Nothing to dry"
        }
    }

    pub(super) fn tend_shed(&mut self) {
        let ready = self.shed.ready;
        let (from, into) = if ready {
            (&mut self.shed.hung, &mut self.shed.cured)
        } else {
            (&mut self.harvest, &mut self.shed.hung)
        };
        if *from == [0; Crop::COUNT] {
            self.message = if self.shed.is_empty() {
                "Harvest a crop to hang here."
            } else {
                "Curing. Come back tomorrow."
            };
            return;
        }
        for (from, into) in from.iter_mut().zip(into) {
            // Anything that would overflow stays where it was.
            if let Some(total) = into.checked_add(*from) {
                *into = total;
                *from = 0;
            }
        }
        self.shed.ready = false;
        self.message = if ready {
            "Cured harvest added to basket."
        } else {
            "Harvest hung to cure overnight."
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harvest_cures_overnight_and_sells_for_half_as_much_again() {
        let mut farm = Farm::default();
        farm.harvest[0] = 2;
        let fresh = farm.basket_value();
        farm.tend_shed();
        assert_eq!((farm.harvest[0], farm.shed.hung[0]), (0, 2));
        // Still wet: nothing comes down and nothing can be sold.
        farm.tend_shed();
        assert_eq!((farm.shed.cured[0], farm.basket_value()), (0, 0));
        farm.sleep();
        farm.tend_shed();
        assert_eq!((farm.shed.cured[0], farm.shed.is_empty()), (2, true));
        assert_eq!(farm.basket_value(), fresh * 3 / 2);
        farm.sell_basket();
        assert_eq!(farm.shed, Shed::default());
    }

    #[test]
    fn an_empty_shed_does_not_turn_ready() {
        let mut farm = Farm::default();
        farm.sleep();
        assert!(!farm.shed.ready);
        assert_eq!(farm.shed_label(), "Nothing to dry");
    }
}
