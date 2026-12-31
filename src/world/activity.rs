//! Timed destinations and trading hours authored with a town prototype.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct Activity {
    #[serde(default)]
    routes: BTreeMap<String, Vec<Stop>>,
    #[serde(default)]
    shops: BTreeMap<String, Hours>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Stop {
    minute: u16,
    at: [f32; 2],
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Hours {
    open: u16,
    close: u16,
}

impl Activity {
    pub(crate) fn valid(&self) -> bool {
        self.routes.len() <= 64
            && self.routes.iter().all(|(id, stops)| {
                !id.is_empty()
                    && id.len() <= 64
                    && id.bytes().next().is_some_and(|c| c.is_ascii_lowercase())
                    && id.bytes().all(|c| {
                        c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_'
                    })
                    && !stops.is_empty()
                    && stops.len() <= 16
                    && stops.windows(2).all(|pair| pair[0].minute < pair[1].minute)
                    && stops.iter().all(|stop| {
                        stop.minute < 1440
                            && stop.at.iter().all(|n| n.is_finite())
                            && (-140.0..=28.0).contains(&stop.at[0])
                            && (-46.0..=58.0).contains(&stop.at[1])
                    })
            })
            && self.shops.iter().all(|(key, hours)| {
                matches!(key.as_str(), "stand" | "greenhouse")
                    && hours.open < 1440
                    && hours.close < 1440
                    && hours.open != hours.close
            })
    }

    pub(crate) fn destination(&self, id: &str, minute: u32) -> Option<(usize, Vec2)> {
        let stops = self.routes.get(id)?;
        let index = stops
            .iter()
            .rposition(|stop| u32::from(stop.minute) <= minute % 1440)
            .or_else(|| stops.len().checked_sub(1))?;
        Some((index, Vec2::from(stops[index].at)))
    }

    pub(crate) fn shop_open(&self, key: &str, minute: u32) -> bool {
        let Some(hours) = self.shops.get(key) else {
            return true;
        };
        let minute = (minute % 1440) as u16;
        if hours.open < hours.close {
            (hours.open..hours.close).contains(&minute)
        } else {
            minute >= hours.open || minute < hours.close
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_destinations_repeat_daily_and_unconfigured_villagers_keep_their_behavior() {
        let activity: Activity = serde_json::from_str(
            r#"{"routes":{"kenji":[{"minute":540,"at":[0,0]},{"minute":1080,"at":[-20,30]}]}}"#,
        )
        .unwrap();
        assert!(activity.valid());
        for minute in [0, 539, 1080, 1439, 1440] {
            assert_eq!(activity.destination("kenji", minute).unwrap().0, 1);
        }
        for minute in [540, 1079, 1980] {
            assert_eq!(activity.destination("kenji", minute).unwrap().0, 0);
        }
        assert!(activity.destination("unknown", 900).is_none());
    }

    #[test]
    fn shop_hours_include_opening_and_exclude_closing_across_midnight() {
        for (open, close, inside, outside) in [(540, 1080, 540, 1080), (1200, 360, 0, 360)] {
            let activity: Activity = serde_json::from_value(
                serde_json::json!({"shops":{"stand":{"open":open,"close":close}}}),
            )
            .unwrap();
            assert!(activity.valid());
            assert!(activity.shop_open("stand", inside));
            assert!(!activity.shop_open("stand", outside));
            assert!(activity.shop_open("greenhouse", outside));
        }
    }

    #[test]
    fn invalid_activity_is_rejected_without_changing_legacy_towns() {
        assert!(Activity::default().valid());
        for json in [
            r#"{"routes":{"a":[]}}"#,
            r#"{"routes":{"a":[{"minute":5,"at":[99,0]}]}}"#,
            r#"{"routes":{"a":[{"minute":5,"at":[0,0]},{"minute":5,"at":[1,0]}]}}"#,
            r#"{"shops":{"stand":{"open":60,"close":60}}}"#,
        ] {
            assert!(
                !serde_json::from_str::<Activity>(json).unwrap().valid(),
                "{json}"
            );
        }
    }
}
