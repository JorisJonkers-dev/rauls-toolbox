// SPDX-License-Identifier: GPL-3.0-only

//! Which values follow from others, and what the rest begin with.

use crate::ActorValue;

/// The values that follow from an attribute and two settings of the game: the value, the setting that is added, the
/// setting that is the factor, and the attribute.
///
/// The settings are `[documented]` in claim C33, and the attributes in C4. That each value is the one setting plus the
/// attribute times the other is C34, a `[hypothesis]`, which the request `actor-value-derived-formulas` decides.
const LINES: [(ActorValue, &str, &str, ActorValue); 4] = [
    (
        ActorValue::ACTION_POINTS,
        "fAVDActionPointsBase",
        "fAVDActionPointsMult",
        ActorValue::AGILITY,
    ),
    (
        ActorValue::CARRY_WEIGHT,
        "fAVDCarryWeightsBase",
        "fAVDCarryWeightMult",
        ActorValue::STRENGTH,
    ),
    (
        ActorValue::CRITICAL_CHANCE,
        "fAVDCritLuckBase",
        "fAVDCritLuckMult",
        ActorValue::LUCK,
    ),
    (
        ActorValue::MELEE_DAMAGE,
        "fAVDMeleeDamageStrengthOffset",
        "fAVDMeleeDamageStrengthMult",
        ActorValue::STRENGTH,
    ),
];

/// This setting as the code writes it, when a value follows from it.
pub fn setting(name: &str) -> Option<&'static str> {
    let mut settings = LINES
        .iter()
        .flat_map(|(_, base, factor, _)| [*base, *factor]);
    settings.find(|setting| setting.eq_ignore_ascii_case(name))
}

/// Where the base of a value comes from that has no field in the record of a person.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// It is the same for everybody.
    Same(f32),
    /// It is the setting `base` plus the attribute `of` times the setting `factor`.
    Line {
        base: &'static str,
        factor: &'static str,
        of: ActorValue,
    },
    /// It follows from other values, and no source says how.
    Unknown,
}

/// Where the base of this value comes from.
pub fn origin(value: ActorValue) -> Origin {
    if let Some(&(_, base, factor, of)) = LINES.iter().find(|(line, ..)| *line == value) {
        return Origin::Line { base, factor, of };
    }
    match value {
        // C7 `[documented]`: each part of the body begins with 100.
        _ if (ActorValue::PERCEPTION_CONDITION..=ActorValue::BRAIN_CONDITION).contains(&value) => {
            Origin::Same(100.0)
        }
        // C4 names the attribute that the first three follow from, and no page the numbers. C33 names the settings of
        // the fourth, and no page the value that they belong to. The last is the load.
        ActorValue::HEAL_RATE
        | ActorValue::POISON_RESISTANCE
        | ActorValue::RAD_RESISTANCE
        | ActorValue::UNARMED_DAMAGE
        | ActorValue::INVENTORY_WEIGHT => Origin::Unknown,
        // `[hypothesis]`: no page says with what a counter, a switch or a resistance begins. Reading the base of every
        // value of a person whom nothing has touched would decide it.
        _ => Origin::Same(0.0),
    }
}
