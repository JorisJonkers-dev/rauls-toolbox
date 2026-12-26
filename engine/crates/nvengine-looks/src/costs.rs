// SPDX-License-Identifier: GPL-3.0-only

//! What each effect costs.

use std::collections::BTreeMap;
use std::fmt;
use std::iter::Sum;
use std::time::Duration;

use bevy::ecs::resource::Resource;

/// The time that something takes on the graphics card in one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cost {
    /// So long, as the card itself measured it.
    Measured(Duration),
    /// Nothing measured it: the driver has no clock for it, or no measurement is in yet. That is not the same as no time.
    NotMeasured,
}

/// As the page of settings shows it. A time is never shown as nothing, and one that was not measured is never shown as a time.
impl fmt::Display for Cost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Measured(time) if *time < Duration::from_micros(10) => {
                f.write_str("less than 0.01 ms")
            }
            Self::Measured(time) => write!(f, "{:.2} ms", time.as_secs_f64() * 1000.0),
            Self::NotMeasured => f.write_str("not measured"),
        }
    }
}

/// Several together. It is not measured when one of them is not, because the sum would be too small.
impl Sum for Cost {
    fn sum<I: Iterator<Item = Self>>(costs: I) -> Self {
        costs.fold(Self::Measured(Duration::ZERO), |sum, cost| {
            match (sum, cost) {
                (Self::Measured(sum), Self::Measured(cost)) => Self::Measured(sum + cost),
                _ => Self::NotMeasured,
            }
        })
    }
}

/// What the effects cost that are drawn now. Whoever draws them writes it, and the page of settings can show it.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Costs(BTreeMap<String, BTreeMap<String, Cost>>);

impl Costs {
    /// Takes the costs of the effects of one part of the picture that are on, each with the name of the setting that switches
    /// it. They take the place of what was known of the part. Without any the part is not listed. A setting that switches
    /// several has the cost of all of them.
    pub fn set<'a>(&mut self, part: &str, effects: impl IntoIterator<Item = (&'a str, Cost)>) {
        let mut costs = BTreeMap::new();
        for (setting, cost) in effects {
            let sum = costs.entry(setting.to_owned());
            let sum = sum.or_insert(Cost::Measured(Duration::ZERO));
            *sum = [*sum, cost].into_iter().sum();
        }
        if costs.is_empty() {
            self.0.remove(part);
        } else {
            self.0.insert(part.to_owned(), costs);
        }
    }

    /// Every part of the picture of which something is on, by its name, with all its effects together.
    pub fn parts(&self) -> impl Iterator<Item = (&str, Cost)> {
        let parts = self.0.iter();
        parts.map(|(part, effects)| (part.as_str(), effects.values().copied().sum()))
    }

    /// What to show beside a setting: the cost of everything that it switches, in every part. There is nothing when it switches
    /// no effect, and when its effects are off.
    #[must_use]
    pub fn beside(&self, setting: &str) -> Option<Cost> {
        let costs = self.0.values().filter_map(|effects| effects.get(setting));
        let mut costs = costs.copied().peekable();
        costs.peek()?;
        Some(costs.sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn time(micros: u64) -> Cost {
        Cost::Measured(Duration::from_micros(micros))
    }

    #[test]
    fn a_time_is_never_nothing_and_what_was_not_measured_is_no_time() {
        let shown = [time(1234), time(10), time(9), time(0), Cost::NotMeasured];
        let shown = shown.map(|cost| cost.to_string());
        let want = [
            "1.23 ms",
            "0.01 ms",
            "less than 0.01 ms",
            "less than 0.01 ms",
            "not measured",
        ];
        assert_eq!(shown, want);
    }

    #[test]
    fn a_part_costs_what_its_effects_cost_together_and_goes_with_the_last_one() {
        let mut costs = Costs::default();
        costs.set(
            "eye",
            [("eye.glow", time(300)), ("eye.adapting", time(100))],
        );
        costs.set(
            "air",
            [("air.sun-rays", Cost::NotMeasured), ("air.mist", time(5))],
        );
        let parts: Vec<_> = costs.parts().collect();
        assert_eq!(parts, [("air", Cost::NotMeasured), ("eye", time(400))]);
        assert_eq!(costs.beside("eye.glow"), Some(time(300)));
        assert_eq!(costs.beside("air.sun-rays"), Some(Cost::NotMeasured));
        assert_eq!(costs.beside("eye"), None);

        costs.set("eye", [("eye.adapting", time(100))]);
        assert_eq!(costs.beside("eye.glow"), None);
        costs.set("eye", []);
        assert_eq!(costs.parts().count(), 1);
    }

    #[test]
    fn a_setting_that_switches_several_effects_has_the_cost_of_all() {
        let mut costs = Costs::default();
        costs.set("eye", [("light", time(300)), ("light", time(100))]);
        assert_eq!(costs.beside("light"), Some(time(400)));
        costs.set("air", [("light", time(5))]);
        assert_eq!(costs.beside("light"), Some(time(405)));
        costs.set("air", [("light", Cost::NotMeasured)]);
        assert_eq!(costs.beside("light"), Some(Cost::NotMeasured));
    }
}
