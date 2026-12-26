// SPDX-License-Identifier: GPL-3.0-only

//! Which values follow from others, and what the rest begin with.

use crate::ActorValue;

/// A value that follows from an attribute and two settings of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// The value.
    pub value: ActorValue,
    /// The setting that is added.
    pub base: &'static str,
    /// The setting that is the factor.
    pub factor: &'static str,
    /// The attribute.
    pub of: ActorValue,
}

/// Every such value.
///
/// The settings are `[documented]` in claim C33, and the attributes in C4. That each value is the one setting plus the
/// attribute times the other is C34, a `[hypothesis]`, which the request `actor-value-derived-formulas` decides.
pub const LINES: [Line; 4] = [
    Line {
        value: ActorValue::ACTION_POINTS,
        base: "fAVDActionPointsBase",
        factor: "fAVDActionPointsMult",
        of: ActorValue::AGILITY,
    },
    Line {
        value: ActorValue::CARRY_WEIGHT,
        base: "fAVDCarryWeightsBase",
        factor: "fAVDCarryWeightMult",
        of: ActorValue::STRENGTH,
    },
    Line {
        value: ActorValue::CRITICAL_CHANCE,
        base: "fAVDCritLuckBase",
        factor: "fAVDCritLuckMult",
        of: ActorValue::LUCK,
    },
    Line {
        value: ActorValue::MELEE_DAMAGE,
        base: "fAVDMeleeDamageStrengthOffset",
        factor: "fAVDMeleeDamageStrengthMult",
        of: ActorValue::STRENGTH,
    },
];

/// Where the base of a value comes from that has no field in the record of a person.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origin {
    /// It is the same for everybody.
    Same(f32),
    /// It is worked out as the line at this place of [`LINES`] says.
    Line(usize),
    /// It follows from other values, and no source says how.
    Unknown,
}

/// Where the base of this value comes from.
pub fn origin(value: ActorValue) -> Origin {
    if let Some(at) = LINES.iter().position(|line| line.value == value) {
        return Origin::Line(at);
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
