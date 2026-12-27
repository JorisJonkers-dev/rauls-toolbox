// SPDX-License-Identifier: GPL-3.0-only

//! The records of clothes: one for each garment in a colour, a weight and a state that somebody of the town has. Each names its
//! slots, its model for a man and its model for a woman, and its picture in the list of things.

use nvdata_testkit::plugin_file::RecordSpec;

use super::outfits::{Cut, GARMENTS, OUTFITS};
use crate::kit::{Covers, Name, State};

/// The first id of the kit.
pub(super) const IDS: u32 = 0x07_0000;
/// The ids of the pieces come first, so records begin at the middle of the ids of the kit.
const FIRST: u32 = IDS + 0x8000;

/// Every garment that somebody has, each once: the names of the pieces of whom it was made for first.
pub(super) fn all_names() -> Vec<&'static str> {
    let mut all: Vec<&'static str> = Vec::new();
    for name in OUTFITS.iter().copied().flatten().copied() {
        if !all
            .iter()
            .any(|other| twin(other).as_deref() == Some(name) || *other == name)
        {
            all.push(name);
        }
    }
    all
}

/// The same garment for the other sex.
pub(super) fn twin(name: &str) -> Option<String> {
    let mut words: Vec<&str> = name.split('_').collect();
    let sex = words
        .iter_mut()
        .find(|word| ["man", "woman"].contains(*word))?;
    *sex = if *sex == "man" { "woman" } else { "man" };
    Some(words.join("_"))
}

/// The id of the record for a piece, whoever it is made for.
#[must_use]
pub fn id(piece: &str) -> Option<u32> {
    let other = twin(piece)?;
    let place = all_names()
        .iter()
        .position(|name| *name == piece || *name == other)?;
    Some(FIRST + u32::try_from(place).ok()?)
}

/// Where the picture of a garment is, below `textures`.
pub(super) fn picture(name: &str) -> String {
    format!(r"town\clothes\{name}.dds")
}

/// What it is called in the list of things: `boots_brown` is `Brown boots`.
fn says(word: &str) -> String {
    if word == "shoes_socks" {
        return "Shoes and socks".to_owned();
    }
    let words: Vec<&str> = word.rsplit('_').collect();
    let text = words.join(" ");
    let (first, rest) = text.split_at(1);
    first.to_ascii_uppercase() + rest
}

fn text(text: &str) -> Vec<u8> {
    [text.as_bytes(), &[0]].concat()
}

/// Everything.
pub(in crate::kits) fn all() -> Vec<RecordSpec> {
    let cuts = all_names()
        .into_iter()
        .filter_map(|name| Cut::named(name).map(|cut| (name, cut)));
    cuts.zip(FIRST..)
        .map(|((name, cut), id)| record(id, name, &cut))
        .collect()
}

fn record(id: u32, name: &str, cut: &Cut) -> RecordSpec {
    let garment = cut.garment;
    let covers = garment.covers;
    // The models of a record are below `meshes`.
    let model = |female: bool| {
        let file = Name::new("clothes", &Cut { female, ..*cut }.piece(), cut.state).file();
        text(file.trim_start_matches(r"meshes\"))
    };
    // What the lists of the games sort by: worn on the body, on the head, or on the hands.
    let kind: i32 = if covers.meets(Covers::LEFT_HAND) {
        9
    } else if covers.meets(Covers::HAT.and(Covers::HEADBAND)) {
        8
    } else {
        7
    };
    let health = match cut.state {
        State::Kept => 100_i32,
        State::Worn => 60,
        State::Broken | State::Ruined => 25,
    };
    // Whoever has more cloth on him carries more; a thousand triangles are about half a kilogram, and a pound is a unit.
    let (value, weight) = worth(garment.most);
    let editor_id = Name::new(
        "clothes",
        &format!("{}_{}", garment.word, super::WEIGHTS[cut.weight].0),
        cut.state,
    )
    .editor_id();
    let hides = [&covers.0.to_le_bytes()[..], &[0; 4]].concat();
    let numbers = [
        value.to_le_bytes(),
        health.to_le_bytes(),
        weight.to_le_bytes(),
    ]
    .concat();
    RecordSpec::new(b"ARMO", id)
        .sub(b"EDID", &text(&editor_id))
        .sub(b"FULL", &text(&says(garment.word)))
        .sub(b"BMDT", &hides)
        .sub(b"MODL", &model(false))
        .sub(b"ICON", &text(&picture(name)))
        .sub(b"MOD3", &model(true))
        .sub(b"ICO2", &text(&picture(name)))
        .sub(b"ETYP", &kind.to_le_bytes())
        .sub(b"DATA", &numbers)
        .sub(b"DNAM", &[0; 12])
}

/// What it costs and weighs.
const fn worth(triangles: usize) -> (i32, f32) {
    match triangles {
        0..1_600 => (4, 0.5),
        1_600..2_500 => (8, 1.5),
        2_500..3_500 => (12, 2.0),
        _ => (25, 4.0),
    }
}

/// Whether two garments of the list have one name, which no list can hold.
const _: () = assert!(GARMENTS.len() < 0x8000);
