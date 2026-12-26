// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: made-up rooms and lamps, and a game that starts from them.

use std::sync::Arc;

use nvdata_records::{Game as Layouts, Schema};
use nvdata_resolve::LoadOrder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{
    Change, EventLog, EventSeq, FormKinds, FormProblem, FormTable, Origin, Start, Stores, SystemId,
    Tick,
};
use nvsim_save::{SaveHeader, SessionKeys};
use nvsim_testkit::Plugins;
pub use nvsim_testkit::{cell, id, placed};

use crate::{Lamp, Marks, RoomLight};

/// A light whose numbers count from this one, so that each of them is another.
pub fn light(first: u8) -> RoomLight {
    let number = |more: u8| f32::from(first + more);
    RoomLight {
        ambient: [first, first + 1, first + 2],
        directional: [first + 3, first + 4, first + 5],
        fog: [first + 6, first + 7, first + 8],
        fog_near: number(9),
        fog_far: number(10),
        rotation_xy: i32::from(first + 11),
        rotation_z: i32::from(first + 12),
        directional_fade: Some(number(13)),
        clip_distance: Some(number(14)),
        fog_power: Some(number(15)),
    }
}

/// The bytes of a light, for `XCLL` of a cell and `DATA` of a template.
pub fn bytes(light: &RoomLight) -> Vec<u8> {
    let colours = [light.ambient, light.directional, light.fog];
    let colours = colours.into_iter().flat_map(|[r, g, b]| [r, g, b, 0]);
    let fog = [light.fog_near, light.fog_far].map(f32::to_le_bytes);
    let turn = [light.rotation_xy, light.rotation_z].map(i32::to_le_bytes);
    let last = [light.directional_fade, light.clip_distance, light.fog_power];
    let last = last.into_iter().flatten().map(f32::to_le_bytes);
    let numbers = fog.into_iter().chain(turn).chain(last).flatten();
    colours.chain(numbers).collect()
}

/// The record of a room with this light, without a template.
pub fn room(local: u32, own: &RoomLight) -> RecordSpec {
    cell(local, None).sub(b"XCLL", &bytes(own))
}

/// The same record with this template, from which these marks take their values.
pub fn like(record: RecordSpec, template: u32, marks: u32) -> RecordSpec {
    let record = record.sub(b"LTMP", &template.to_le_bytes());
    record.sub(b"LNAM", &marks.to_le_bytes())
}

/// The record of a template with this light.
pub fn template(local: u32, light: &RoomLight) -> RecordSpec {
    RecordSpec::new(b"LGTM", local).sub(b"DATA", &bytes(light))
}

/// A lamp with this radius that has every other number too.
pub fn shines(radius: f32) -> Lamp {
    Lamp {
        radius,
        colour: [250, 200, 150],
        marks: Marks(1),
        falloff_exponent: 1.5,
        field_of_view: 90.0,
        fade: 0.75,
    }
}

/// The record of a lamp.
pub fn lamp(local: u32, lamp: &Lamp) -> RecordSpec {
    let [r, g, b] = lamp.colour;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let radius = lamp.radius as u32;
    let data = [
        (-1_i32).to_le_bytes(),
        radius.to_le_bytes(),
        [r, g, b, 0],
        lamp.marks.0.to_le_bytes(),
        lamp.falloff_exponent.to_le_bytes(),
        lamp.field_of_view.to_le_bytes(),
        10_u32.to_le_bytes(),
        0.5_f32.to_le_bytes(),
    ];
    let record = RecordSpec::new(b"LIGH", local).sub(b"DATA", &data.concat());
    record.sub(b"FNAM", &lamp.fade.to_le_bytes())
}

/// The forms of generated plugins.
pub struct Game {
    order: LoadOrder,
    pub table: Arc<FormTable>,
    pub problems: Vec<FormProblem>,
}

impl Game {
    /// The game of these plugins, with the layouts of New Vegas.
    pub fn new(plugins: &Plugins) -> Self {
        Self::of(plugins, Layouts::FalloutNewVegas)
    }

    pub fn of(plugins: &Plugins, layouts: Layouts) -> Self {
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        nvsim_world::forms::register(&mut kinds);
        let schema = Schema::builtin(layouts).unwrap();
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), &schema, open).unwrap();
        Self {
            order: plugins.order().clone(),
            table: Arc::new(table),
            problems,
        }
    }

    /// What is wrong with the plugins, in words.
    pub fn told(&self) -> Vec<String> {
        self.problems.iter().map(ToString::to_string).collect()
    }

    /// The stores of this game when it starts.
    pub fn stores(&self) -> Stores {
        let mut start = Start::new(&self.table);
        crate::stores::register(&mut start);
        nvsim_world::stores::register(&mut start);
        start.finish().unwrap()
    }

    /// The head of a save of this game.
    pub fn header(&self) -> SaveHeader {
        SaveHeader {
            plan_digest: [0; 32].into(),
            plugins: self.order.iter().cloned().collect(),
            tick: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(&self.order)
    }
}

/// Lets a rule read and change the world in this tick.
pub fn at<T>(stores: &mut Stores, tick: u64, rule: impl FnOnce(&mut Change<'_, ()>) -> T) -> T {
    let mut events = EventLog::new(1, EventSeq(0));
    let origin = Origin::System(SystemId("a rule"));
    rule(&mut Change::new(stores, &mut events, Tick(tick), origin))
}
