// SPDX-License-Identifier: GPL-3.0-only

//! The table: which value each setting has in each look and step.

use std::collections::BTreeMap;
use std::fmt;

use nvengine_settings::{NotSet, SettingKey, SettingType, SettingValue, Settings};

use crate::{Look, Quality};

/// The line of one setting. The crate that declares the setting writes it beside the declaration, and hands it over with
/// [`add_line`](crate::add_line).
///
/// ```
/// # use nvengine_looks::Line;
/// # use nvengine_settings::SettingKey;
/// const GLOW: SettingKey<i64> = SettingKey::new("example.glow");
/// // For low, medium, high and very high. In the original look the setting has its default.
/// let line = Line::of(GLOW).beautiful([30, 40, 50, 50]);
/// ```
#[derive(Debug, Clone)]
pub struct Line<T> {
    key: SettingKey<T>,
    values: Values,
}

/// For each look the value in each step, in the order of [`Look::ALL`] and [`Quality::ALL`].
type Values = [Option<[SettingValue; 4]>; 2];

impl<T: SettingType> Line<T> {
    /// A line for this setting, which says nothing yet: in both looks it has its default.
    #[must_use]
    pub const fn of(key: SettingKey<T>) -> Self {
        let values = [None, None];
        Self { key, values }
    }

    /// The values in the original look, from the lowest step to the highest. An addition to the picture has none here.
    #[must_use]
    pub fn original<V: Into<T>>(self, steps: [V; 4]) -> Self {
        self.with(Look::Original, steps)
    }

    /// The values in the beautiful look, from the lowest step to the highest.
    #[must_use]
    pub fn beautiful<V: Into<T>>(self, steps: [V; 4]) -> Self {
        self.with(Look::Beautiful, steps)
    }

    /// The same values in both looks.
    #[must_use]
    pub fn both<V: Into<T> + Clone>(self, steps: [V; 4]) -> Self {
        self.original(steps.clone()).beautiful(steps)
    }

    fn with<V: Into<T>>(mut self, look: Look, steps: [V; 4]) -> Self {
        self.values[look as usize] = Some(steps.map(|step| step.into().value()));
        self
    }
}

/// Every line, by the name of its setting.
#[derive(Debug, Clone, Default)]
pub struct Table(BTreeMap<&'static str, Values>);

/// What is wrong with a line. Every one is a fault in the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// No crate declared the setting, or it does not take the value.
    NotSet {
        /// In this look.
        look: Look,
        /// In this step.
        quality: Quality,
        /// The setting and the reason.
        why: NotSet,
    },
    /// The original look puts an addition to the picture on.
    AddsToTheOriginal(&'static str),
}

impl Fault {
    /// Whether it is only that no crate of the program declared the setting.
    pub(crate) const fn is_unknown(&self) -> bool {
        matches!(
            self,
            Self::NotSet {
                why: NotSet::Unknown(_),
                ..
            }
        )
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSet { look, quality, why } => {
                write!(f, "{} at {}: {why}", look.name(), quality.name())
            }
            Self::AddsToTheOriginal(name) => {
                write!(
                    f,
                    "`{name}` adds something to the picture, so the original look has no value for it"
                )
            }
        }
    }
}

impl Table {
    /// Adds a line.
    ///
    /// # Panics
    ///
    /// Panics when there is one for the setting already, which is a fault in the code.
    pub(crate) fn add<T>(&mut self, line: Line<T>) {
        let name = line.key.name();
        let old = self.0.insert(name, line.values);
        assert!(
            old.is_none(),
            "the table of looks has two lines for `{name}`"
        );
    }

    /// Every setting that has a line, with its value. There is none where it has its default.
    pub fn of(
        &self,
        look: Look,
        quality: Quality,
    ) -> impl Iterator<Item = (&'static str, Option<&SettingValue>)> {
        self.0.iter().map(move |(name, values)| {
            let steps = values[look as usize].as_ref();
            (*name, steps.map(|steps| &steps[quality as usize]))
        })
    }

    /// Everything that is wrong with the lines in an app that has declared these settings. A test asks for it.
    #[must_use]
    pub fn faults(&self, settings: &Settings) -> Vec<Fault> {
        let mut trial = settings.clone();
        let mut faults = Vec::new();
        for (look, quality) in all() {
            for (name, value) in self.of(look, quality) {
                if let Err(why) = trial.give(name, value.cloned()) {
                    faults.push(Fault::NotSet { look, quality, why });
                }
            }
        }
        let original = Look::Original as usize;
        let named = self
            .0
            .iter()
            .filter(|(_, values)| values[original].is_some());
        let additions = named.filter(|(name, _)| {
            let def = settings.defs().get(name);
            def.is_some_and(|def| def.graphics_addition)
        });
        faults.extend(additions.map(|(name, _)| Fault::AddsToTheOriginal(name)));
        faults
    }
}

/// Every look with every step.
fn all() -> impl Iterator<Item = (Look, Quality)> {
    let steps = |look| Quality::ALL.map(|quality| (look, quality));
    Look::ALL.into_iter().flat_map(steps)
}
