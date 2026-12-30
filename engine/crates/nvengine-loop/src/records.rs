// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins say about things, people and places for the player.
//!
//! The simulation has no names, because nothing in it depends on one. So they are read beside it, out of the same table of
//! records, when a game starts. Nothing of it is state: it never gets into a save and never to another machine.

use std::collections::BTreeMap;

use nvdata_records::table::LoadedTable;
use nvdata_records::{Schema, Value};
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, FormTable};

use crate::PluginFiles;

/// How wide a cell is, in the units of a plugin: as `CELL_UNITS` of `nvdata-land`.
const CELL: f32 = 4096.0;

/// The most bytes of a name, and of what a record says about something. A mod can make them as long as it likes.
const LONGEST: [usize; 2] = [256, 4096];

/// The mark of something that no player has, as the layouts call it.
const NOT_PLAYED: &str = "Non-Playable";

/// What the record of something says for the player. What it does not say is nothing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Described {
    /// The type of its record, such as `WEAP`.
    pub kind: [u8; 4],
    /// The name in the editor, for a value of a person and for a lamp: it says which one that is.
    pub id: Option<Box<str>>,
    /// Its name. It can be empty.
    pub name: Box<str>,
    /// What it is worth.
    pub value: Option<i64>,
    /// How heavy one of it is.
    pub weight: Option<f32>,
    /// Its picture for a menu, as the record has it: below the folder of textures.
    pub picture: Option<Box<str>>,
    /// What the record says about it.
    pub about: Option<Box<str>>,
    /// Whether its record says that no player has it. A mod marks what it needs for itself so.
    pub is_hidden: bool,
    /// For a worldspace: what its map shows.
    pub map: Option<WorldMap>,
    /// The worldspace whose map this one has, when it has none of its own.
    pub map_of: Option<FormId>,
}

/// What the picture of a worldspace shows of it.
///
/// That its two corners are those of the two cells, and that a place is multiplied and moved first, is a `[hypothesis]`: claim C44 of
/// `specs/menus/wrist-computer.md`, which the request `menu-layout-wrist-computer` decides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldMap {
    /// The west and the north side, and the east and the south side, in the units of a plugin.
    pub sides: [f32; 4],
    /// By what a place is multiplied.
    pub scale: f32,
    /// What comes to it after that.
    pub moved: [f32; 2],
}

impl WorldMap {
    /// Where this place is on the picture, in parts of 1 from its left and from its upper end.
    #[must_use]
    pub fn share(&self, place: [f32; 2]) -> [f32; 2] {
        let [west, north, east, south] = self.sides;
        let [x, y] = [0, 1].map(|axis| place[axis] * self.scale + self.moved[axis]);
        [(x - west) / (east - west), (north - y) / (north - south)]
    }
}

/// What the plugins say for the player, by the object.
pub type Records = BTreeMap<FormId, Described>;

/// A record of the type with this number, which are its four letters.
struct Of<const KIND: u32>(Described);

const fn number(kind: [u8; 4]) -> u32 {
    u32::from_be_bytes(kind)
}

impl<const KIND: u32> Form for Of<KIND> {
    const KIND: FormKind = FormKind::new(KIND.to_be_bytes());

    /// It refuses nothing: a mod with one broken value still has the others.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let value = |name: &[u8; 4]| record.value(*name).ok().flatten();
        let text = |name: &[u8; 4], most: usize| {
            let Some(Value::Text(text)) = value(name) else {
                return None;
            };
            let text = text.trim();
            let text = &text[..text.floor_char_boundary(most)];
            (!text.is_empty()).then(|| Box::from(text))
        };
        let data = value(b"DATA");
        let kind = KIND.to_be_bytes();
        let data = |name: &str| data.as_ref().and_then(|data| data.field(name));
        let (worth, weight) = match &kind {
            // Something to eat or to take has what it is worth beside its marks, and its weight is all of the other one.
            b"ALCH" => {
                let marks = value(b"ENIT");
                let worth = marks.as_ref().and_then(|marks| marks.field("value"));
                (
                    worth.and_then(whole),
                    value(b"DATA").as_ref().and_then(part),
                )
            }
            b"CMNY" => (value(b"DATA").as_ref().and_then(whole), None),
            _ => (data("value").and_then(whole), data("weight").and_then(part)),
        };
        let is_world = kind == *b"WRLD";
        // Whether a field, or all of the value, has this mark.
        let marks = |name: &[u8; 4], field: &str, mark: &str| {
            let value = value(name);
            let marks = value.as_ref().and_then(|value| match field {
                "" => Some(value),
                field => value.field(field),
            });
            let Some(Value::Flags { set, .. }) = marks else {
                return false;
            };
            set.iter().any(|one| one == mark)
        };
        Ok(Self(Described {
            map: is_world.then(|| map_in(&value)).flatten(),
            map_of: value(b"WNAM")
                .filter(|_| is_world && marks(b"PNAM", "", "Use Map Data"))
                .and_then(|parent| record.form_id(*b"WNAM", &parent).ok().flatten()),
            is_hidden: match &kind {
                b"ARMO" => marks(b"BMDT", "general_flags", NOT_PLAYED),
                b"WEAP" => marks(b"DNAM", "flags1", NOT_PLAYED),
                b"AMMO" => marks(b"DATA", "flags", NOT_PLAYED),
                _ => false,
            },
            kind,
            id: matches!(&kind, b"AVIF" | b"LIGH")
                .then(|| text(b"EDID", LONGEST[0]))
                .flatten(),
            name: text(b"FULL", LONGEST[0]).unwrap_or_default(),
            value: worth,
            weight,
            picture: text(b"ICON", LONGEST[0]),
            about: text(b"DESC", LONGEST[1]),
        }))
    }
}

/// What the picture of a worldspace shows. Nothing when its record has two corners that are one.
fn map_in(value: &impl Fn(&[u8; 4]) -> Option<Value>) -> Option<WorldMap> {
    let corners = value(b"MNAM")?;
    let cell = |name: &str| {
        let cell = corners.field(name).and_then(whole);
        cell.and_then(|cell| i16::try_from(cell).ok())
            .map(f32::from)
    };
    let sides = [
        cell("nw_cell_x")?,
        cell("nw_cell_y")?,
        cell("se_cell_x")?,
        cell("se_cell_y")?,
    ];
    let [west, north, east, south] = sides;
    let moved = value(b"ONAM");
    let number = |name: &str| {
        moved
            .as_ref()
            .and_then(|moved| moved.field(name))
            .and_then(part)
    };
    (west < east && south < north).then(|| WorldMap {
        sides: sides.map(|side| side * CELL),
        scale: number("world_map_scale").unwrap_or(1.0),
        moved: ["cell_x_offset", "cell_y_offset"].map(|name| number(name).unwrap_or_default()),
    })
}

fn whole(value: &Value) -> Option<i64> {
    match value {
        Value::Signed(number) => Some(*number),
        Value::Unsigned(number) => i64::try_from(*number).ok(),
        _ => None,
    }
}

fn part(value: &Value) -> Option<f32> {
    let Value::Float32(number) = value else {
        return None;
    };
    number.is_finite().then_some(*number)
}

/// Calls something with the type of each record that says something for the player: what can be carried, what can be used,
/// people, places, and the values of a person.
macro_rules! each {
    ($does:ident, $with:expr) => {
        each!(@ $does, $with, b"WEAP" b"ARMO" b"AMMO" b"ALCH" b"MISC" b"KEYM" b"BOOK" b"NOTE" b"IMOD" b"CHIP" b"CMNY" b"CCRD"
            b"ACTI" b"TACT" b"TERM" b"DOOR" b"CONT" b"LIGH" b"FURN" b"NPC_" b"CREA" b"CELL" b"WRLD" b"AVIF")
    };
    (@ $does:ident, $with:expr, $($kind:literal)+) => {
        $($does::<{ number(*$kind) }>($with);)+
    };
}

impl PluginFiles {
    /// Reads what these records say for the player. A record that cannot be read is left out: whoever starts the simulation
    /// hears of it already.
    pub(crate) fn describe(&self, records: &LoadedTable, schema: &Schema) -> Records {
        fn add<const KIND: u32>(kinds: &mut FormKinds) {
            kinds.add::<Of<KIND>>();
        }
        fn take<const KIND: u32>((table, all): &mut (FormTable, Records)) {
            let forms = table.ids_of::<Of<KIND>>().filter_map(|id| {
                let Of(described) = table.get::<Of<KIND>>(id)?;
                Some((id, described.clone()))
            });
            let says = |described: &Described| {
                !described.name.is_empty()
                    || described.id.is_some()
                    || described.weight.is_some()
                    || described.map.is_some()
                    || described.map_of.is_some()
            };
            all.extend(forms.filter(|(_, described)| says(described)));
        }
        let mut kinds = FormKinds::new();
        each!(add, &mut kinds);
        let open = |plugin: &_| self.open(plugin);
        let Ok((table, _)) = FormTable::build(&kinds, &self.order, records, schema, open) else {
            return Records::new();
        };
        let mut all = (table, Records::new());
        each!(take, &mut all);
        all.1
    }
}
