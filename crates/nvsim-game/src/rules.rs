// SPDX-License-Identifier: GPL-3.0-only

//! The rules in which the games differ, as one value that every domain gets its part of.

use nvsim_actors::{LevelRules, ValueNames, ValueRules};
use nvsim_core::Stores;
use nvsim_time::FirstDay;
use nvsim_time::stores::rules::TimeRules;

use crate::settings::{SettingValue, Settings};

/// What somebody has to know of the game that is played beside its plugins. This crate knows no game, so whoever starts
/// one says it. By default it is a made-up world, of which nothing is known.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameTable {
    /// The day on which a new game begins.
    pub first_day: FirstDay,
    /// What the values of a person are called, and how many there are.
    pub value_names: ValueNames,
    /// The settings that a rule follows from ([`used_settings`]), each with the number that counts when no plugin holds
    /// it. One whose number nobody knows is not in it, and then its rule is left out as long as no plugin holds it.
    pub settings: Vec<(&'static str, f32)>,
}

/// The rules in which the games differ, with one member for each domain that has some.
///
/// They are made once, when a game starts: from its plugins, and from its [`GameTable`] for what they do not hold. No
/// save has them and no machine sends them, because they follow from the plugins, which are the same on every machine of a
/// session. So a mod that changes a setting changes the rule, also of a game that goes on from a save.
#[derive(Debug, Clone, PartialEq)]
pub struct GameRules {
    /// What the values of a person are called, and how some of them are worked out.
    pub values: ValueRules,
    /// When a cell expires.
    pub time: TimeRules,
    /// How much experience a level needs, and what the highest level is.
    pub levels: LevelRules,
}

impl GameRules {
    /// The rules that follow from the names of this table and from these settings, which have the plugins over the table.
    pub(crate) fn of(game: &GameTable, settings: &Settings) -> Self {
        let hours = settings.int(TimeRules::HOURS_TO_RESPAWN);
        Self {
            values: ValueRules::new(game.value_names, |name| settings.float(name)),
            time: TimeRules {
                hours_to_respawn: hours.and_then(TimeRules::hours),
            },
            levels: LevelRules::new(|name| settings.int(name)),
        }
    }

    /// Hands every domain its part. That is done for new stores before anything else is done with them.
    pub(crate) fn hand_in(&self, stores: &mut Stores) {
        nvsim_actors::stores::rules::hand_in(stores, self.values);
        nvsim_actors::stores::rules::hand_in_levels(stores, self.levels);
        nvsim_time::stores::rules::hand_in(stores, self.time);
    }
}

/// A setting that a rule follows from.
#[derive(Clone, Copy)]
pub struct Used {
    /// Its name.
    pub name: &'static str,
    /// Whether the rule can use this value.
    pub can_be: fn(SettingValue) -> bool,
}

/// Every setting that a rule follows from. No other one is read.
pub fn used() -> impl Iterator<Item = Used> {
    let values = ValueRules::settings().map(|name| Used {
        name,
        can_be: |_| true,
    });
    let hours = Used {
        name: TimeRules::HOURS_TO_RESPAWN,
        can_be: |value| match value {
            SettingValue::Int(number) => TimeRules::hours(number).is_some(),
            SettingValue::Float(_) => false,
        },
    };
    // The settings of the levels are whole numbers, and each rule says which numbers it can use.
    let levels = [
        Used {
            name: LevelRules::BASE,
            can_be: |value| match value {
                SettingValue::Int(number) => LevelRules::base(number).is_some(),
                SettingValue::Float(_) => false,
            },
        },
        Used {
            name: LevelRules::BUMP,
            can_be: |value| match value {
                SettingValue::Int(number) => LevelRules::bump(number).is_some(),
                SettingValue::Float(_) => false,
            },
        },
        Used {
            name: LevelRules::HIGHEST,
            can_be: |value| match value {
                SettingValue::Int(number) => LevelRules::highest(number).is_some(),
                SettingValue::Float(_) => false,
            },
        },
    ];
    values.chain([hours]).chain(levels)
}

/// The names of all settings that a rule of the simulation follows from, for whoever keeps the table of a game.
pub fn used_settings() -> impl Iterator<Item = &'static str> {
    used().map(|setting| setting.name)
}
