// SPDX-License-Identifier: GPL-3.0-only

//! The water of a game: in how many cells it is, of how many kinds, and what its records say that the engine does not use
//! (`specs/observations/water-of-the-files.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;

use nvdata_records::Value;
use nvdata_records::table::LoadedTable;
use nvdata_resolve::LoadOrder;
use nvengine_assets::AssetSource;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, FormTable, Forms};
use nvsim_scenery::water::WaterForm;
use nvsim_testkit::schema;
use nvsim_world::CellPlace;
use nvsim_world::forms::land::LandForm;
use nvsim_world::forms::worldspace::WorldspaceForm;
use nvsim_world::water::{
    CellWaterForm, Height, WaterKindForm, cells_with_water, far_water, water_of_cell,
};

use super::Part;
use super::start::Numbers;

/// The numbers of a look that nothing in the engine asks for, each with its line in the report.
const UNUSED: &[(&str, &str)] = &[
    (
        "unknown_0",
        "kinds of water with a first number that nobody knows",
    ),
    (
        "unknown_1",
        "kinds of water with a second number that nobody knows",
    ),
    (
        "unknown_2",
        "kinds of water with a third number that nobody knows",
    ),
    (
        "unknown_3",
        "kinds of water with a fourth number that nobody knows",
    ),
    ("rain_force", "kinds of water with an unused force of rain"),
    (
        "displacement_force",
        "kinds of water with an unused force of what falls in",
    ),
    (
        "noise_depth_falloff_start",
        "kinds of water with an unused depth at which waves get weaker",
    ),
    (
        "noise_depth_falloff_end",
        "kinds of water with an unused depth at which waves end",
    ),
    (
        "distortion_amount",
        "kinds of water with an unused distortion",
    ),
    ("shininess", "kinds of water with an unused shininess"),
    (
        "reflection_hdr_multiplier",
        "kinds of water with an unused multiplier of the mirror image",
    ),
    (
        "light_radius",
        "kinds of water with an unused radius of lights",
    ),
    (
        "light_brightness",
        "kinds of water with an unused brightness of lights",
    ),
];

/// Which of these numbers a record sets.
struct Unused(Vec<&'static str>);

impl Form for Unused {
    const KIND: FormKind = FormKind::new(*b"WATR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let look = match record.value(*b"DNAM")? {
            Some(look) => Some(look),
            None => record.value(*b"DATA")?,
        };
        let is_set = |name| match look.as_ref().and_then(|look| look.field(name)) {
            Some(Value::Float32(number)) => *number != 0.0 && number.abs() < 1.0e6,
            _ => false,
        };
        let set = UNUSED.iter().filter(|(name, _)| is_set(name));
        Ok(Self(set.map(|(_, line)| *line).collect()))
    }
}

/// Counts the numbers of all kinds of water that nothing asks for.
pub fn unused(numbers: &mut Numbers<'_>, part: &Part, order: &LoadOrder, all: &LoadedTable) {
    let mut kinds = FormKinds::new();
    kinds.add::<Unused>();
    let open = |plugin: &nvdata_resolve::PluginKey| File::open(part.folder.join(plugin.as_str()));
    let (table, _) =
        FormTable::build(&kinds, order, all, schema(), open).expect("there is one form");
    let kinds = table.ids_of::<Unused>();
    for unused in kinds.filter_map(|kind| table.get::<Unused>(kind)) {
        for line in &unused.0 {
            numbers.is(line, 1);
        }
    }
}

/// Asks for the water of every cell, as the engine does when somebody comes near.
pub fn water(numbers: &mut Numbers<'_>, source: &AssetSource, forms: Forms<'_>) {
    let kinds: Vec<_> = forms.ids_of::<WaterKindForm>().collect();
    numbers.is("kinds of water", kinds.len());
    let looks = kinds
        .iter()
        .filter(|kind| forms.get::<WaterForm>(**kind).is_some());
    numbers.is("kinds of water whose look is read", looks.count());
    let (mut used, mut pictures) = (BTreeSet::new(), BTreeSet::new());
    let lands = forms.ids_of::<LandForm>().filter_map(|id| {
        let land = forms.get::<LandForm>(id)?;
        let heights = land.ground.heights().as_slice().iter();
        Some((land.cell?, heights.copied().fold(f32::INFINITY, f32::min)))
    });
    let lowest: BTreeMap<_, _> = lands.collect();
    for (place, cell) in cells_with_water(forms) {
        let is_room = matches!(place, CellPlace::Room(_));
        numbers.is("cells that are marked as having water", 1);
        let form = forms.get::<CellWaterForm>(cell).expect("it was just found");
        if form
            .kind
            .is_some_and(|kind| forms.get::<WaterKindForm>(kind).is_none())
        {
            numbers.is("cells that name a kind of water that is not there", 1);
        }
        if matches!(form.height, Height::At(_)) {
            numbers.is("cells that say themselves how high their water stands", 1);
        }
        let Some(water) = water_of_cell(forms, cell) else {
            let row = if is_room {
                "marked rooms without water"
            } else {
                "marked cells outside without water"
            };
            numbers.is(row, 1);
            continue;
        };
        numbers.is(
            if is_room {
                "rooms with water"
            } else {
                "cells outside with water"
            },
            1,
        );
        if lowest
            .get(&cell)
            .is_some_and(|lowest| *lowest >= water.height)
        {
            numbers.is("cells whose water lies below all their land", 1);
        }
        let of_kind = water.kind.and_then(|kind| forms.get::<WaterForm>(kind));
        pictures.extend(water.noise(of_kind.and_then(|kind| kind.noise.as_ref())));
        used.extend(water.kind);
    }
    numbers.is("kinds of water that some cell has", used.len());
    let far = forms
        .ids_of::<WorldspaceForm>()
        .filter(|world| far_water(forms, *world).is_some());
    numbers.is("worldspaces with water far away", far.count());
    numbers.is("pictures of waves in cells", pictures.len());
    let missing = pictures
        .iter()
        .filter(|path| source.provider(path).is_none());
    numbers.is(
        "pictures of waves that no file of the game has",
        missing.count(),
    );
}
