// SPDX-License-Identifier: GPL-3.0-only

//! The texts of the wrist computer.

/// What is on its pages. The short words are those for the line at the upper end, where there is little room.
#[derive(Debug, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is what its name says")]
pub struct WristTexts {
    // The three sections.
    pub stats: &'static str,
    pub items: &'static str,
    pub data: &'static str,
    // The pages of the first one, and the three of the page about the state of the body.
    pub status: &'static str,
    pub attributes: &'static str,
    pub skills: &'static str,
    pub perks: &'static str,
    pub general: &'static str,
    pub condition_short: &'static str,
    pub radiation_short: &'static str,
    pub effects_short: &'static str,
    /// Head, body, left arm, right arm, left leg, right leg.
    pub limbs: [&'static str; 6],
    pub radiation: &'static str,
    pub radiation_resistance: &'static str,
    // The lists of the things.
    pub weapons: &'static str,
    pub apparel: &'static str,
    pub aid: &'static str,
    pub misc: &'static str,
    pub ammo: &'static str,
    /// What an empty list says.
    pub nothing: &'static str,
    // The pages of the last section.
    pub local_map: &'static str,
    pub world_map: &'static str,
    pub quests: &'static str,
    pub notes: &'static str,
    pub radio: &'static str,
    // The figures at the upper end, and those of a thing.
    pub weight_short: &'static str,
    pub resistance_short: &'static str,
    pub threshold_short: &'static str,
    pub caps: &'static str,
    pub weight: &'static str,
    pub value: &'static str,
    /// By what the things are ordered.
    pub sort: &'static str,
    pub name: &'static str,
    /// The day and the clock, with the words `month`, `day`, `year` and `clock`.
    pub when: &'static str,
    /// Why nothing happens with a thing.
    pub cannot_use: &'static str,
    // Beside the keys.
    pub key_other_page: &'static str,
    pub key_drop: &'static str,
}

/// English.
pub const ENGLISH: WristTexts = WristTexts {
    stats: "Stats",
    items: "Items",
    data: "Data",
    status: "Status",
    attributes: "Attributes",
    skills: "Skills",
    perks: "Perks",
    general: "General",
    condition_short: "CND",
    radiation_short: "RAD",
    effects_short: "EFF",
    limbs: [
        "Head",
        "Torso",
        "Left arm",
        "Right arm",
        "Left leg",
        "Right leg",
    ],
    radiation: "Radiation",
    radiation_resistance: "Rad resist.",
    weapons: "Weapons",
    apparel: "Apparel",
    aid: "Aid",
    misc: "Misc",
    ammo: "Ammo",
    nothing: "Empty",
    local_map: "Local map",
    world_map: "World map",
    quests: "Quests",
    notes: "Notes",
    radio: "Radio",
    weight_short: "WG",
    resistance_short: "DR",
    threshold_short: "DT",
    caps: "Caps",
    weight: "Weight",
    value: "Value",
    sort: "Sort by",
    name: "Name",
    when: "{month}/{day}/{year}, {clock}",
    cannot_use: "Using and wearing things is not available yet.",
    key_other_page: "Page",
    key_drop: "Drop",
};
