// SPDX-License-Identifier: GPL-3.0-only

//! The village in which somebody can play: houses in the valley of the [hills](super::Hills), without which it cannot be,
//! people who talk, a quest of three stages, a house that is open, and things to take. What is seen and what is played are
//! in one plugin. Every name and every sentence is made up. Its ids are 0x500 to 0x7ff.
//!
//! The scripts of the quest call the functions of `nvsim_testkit::village`, so a game in it starts with
//! [`MadeUpWorld::begin`](crate::MadeUpWorld::begin).

mod house;
mod solid;
pub mod talk;

pub use solid::model as solid_model;

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::math::Vec3;
use nvdata_nif::model::ModelPart;
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::Look;
use nvsim_testkit::id;
use nvsim_testkit::records::{healthy, holder};
use nvsim_testkit::script::a_global;
use nvsim_world::Space;

use super::hills::WORLD;
use super::{Hills, Place, Records, Size, Stand, street};
use crate::models::{File, model, named};
use crate::person::{self, Clothes, animations, body, skeleton};
use crate::things::{at, stands};
use crate::{MadeUpWorld, hound};

/// The first of its models.
const MODELS: u32 = 0x500;
/// The first of what stands there.
const FIRST: u32 = 0x600;
/// The global with the hour at which a new game begins.
const HOUR: u32 = 0x5f0;

/// The quest: the bell of the village has no clapper.
pub const QUEST: u32 = 0x540;
/// The stage in which the player knows what is missing.
pub const ASKED: i16 = 10;
/// The stage in which he knows where it is.
pub const FOUND: i16 = 20;
/// The stage in which it is back, and the quest is over.
pub const DONE: i16 = 30;

/// The object that the body of the player is.
pub const VISITOR: u32 = 0x550;
/// The clapper.
pub const CLAPPER: Item = Item {
    number: 0x700,
    base: 0x560,
    name: "Clapper of the bell",
    model: "clapper",
    middle: Vec3::new(12.0, 0.83, -6.0),
};
/// A coin.
pub const COIN: u32 = 0x561;
/// How many coins the player gets for the clapper.
pub const REWARD: u32 = 25;

/// Somebody who lives there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Villager {
    /// The number of the reference, and that of who it is.
    number: u32,
    base: u32,
    /// What only this one has. A line asks for it, so that everybody has their own.
    token: u32,
    /// The name.
    pub name: &'static str,
    /// Where the feet are, in metres.
    pub feet: Vec3,
    /// How they are turned as long as nobody comes near, in radians from north over the east.
    turned: f32,
    clothes: Clothes,
}

impl Villager {
    /// The reference, in a world whose plugin is the first one.
    #[must_use]
    pub fn id(self) -> FormId {
        id(0, self.number)
    }
}

/// A thing that can be taken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Item {
    number: u32,
    base: u32,
    /// The name.
    pub name: &'static str,
    model: &'static str,
    /// Where it lies, in metres.
    pub middle: Vec3,
}

impl Item {
    /// The reference, in a world whose plugin is the first one.
    #[must_use]
    pub fn id(self) -> FormId {
        id(0, self.number)
    }

    /// The object, by its number in the plugin.
    #[must_use]
    pub const fn local(self) -> u32 {
        self.base
    }
}

/// She keeps the bell, and asks for its clapper.
pub const TESSA: Villager = Villager {
    number: 0x710,
    base: 0x551,
    token: 0x571,
    name: "Tessa Rill",
    feet: Vec3::new(1.6, 0.0, -2.2),
    turned: PI,
    clothes: Clothes {
        hair: [0.42, 0.22, 0.10],
        skin: [0.80, 0.60, 0.47],
        shirt: [0.62, 0.30, 0.22],
        sleeves: [0.86, 0.80, 0.68],
        trousers: [0.30, 0.27, 0.24],
        shoes: [0.20, 0.13, 0.08],
    },
};
/// He mends things, and had the clapper last.
pub const ODO: Villager = Villager {
    number: 0x711,
    base: 0x552,
    token: 0x572,
    name: "Odo Brandt",
    feet: Vec3::new(-7.2, 0.0, -3.4),
    turned: FRAC_PI_2,
    clothes: Clothes {
        hair: [0.55, 0.53, 0.50],
        skin: [0.74, 0.55, 0.43],
        shirt: [0.24, 0.33, 0.42],
        sleeves: [0.24, 0.33, 0.42],
        trousers: [0.36, 0.30, 0.20],
        shoes: [0.14, 0.12, 0.11],
    },
};
/// She has the open house.
pub const ILSE: Villager = Villager {
    number: 0x712,
    base: 0x553,
    token: 0x573,
    name: "Ilse Varga",
    feet: Vec3::new(10.0, 0.0, -8.2),
    turned: PI,
    clothes: Clothes {
        hair: [0.10, 0.08, 0.07],
        skin: [0.58, 0.40, 0.29],
        shirt: [0.36, 0.42, 0.26],
        sleeves: [0.36, 0.42, 0.26],
        trousers: [0.22, 0.24, 0.30],
        shoes: [0.18, 0.12, 0.08],
    },
};
/// He stands at the fire with [`MARA`].
pub const PIET: Villager = Villager {
    number: 0x713,
    base: 0x554,
    token: 0x574,
    name: "Piet Holm",
    feet: Vec3::new(-2.75, 0.0, 5.5),
    turned: FRAC_PI_2,
    clothes: Clothes {
        hair: [0.70, 0.55, 0.30],
        skin: [0.84, 0.66, 0.53],
        shirt: [0.70, 0.62, 0.45],
        sleeves: [0.84, 0.66, 0.53],
        trousers: [0.26, 0.30, 0.38],
        shoes: [0.22, 0.15, 0.10],
    },
};
/// She stands at the fire with [`PIET`].
pub const MARA: Villager = Villager {
    number: 0x714,
    base: 0x555,
    token: 0x575,
    name: "Mara Quill",
    feet: Vec3::new(-0.65, 0.0, 5.7),
    turned: -FRAC_PI_2,
    clothes: Clothes {
        hair: [0.24, 0.14, 0.09],
        skin: [0.70, 0.50, 0.38],
        shirt: [0.48, 0.24, 0.36],
        sleeves: [0.48, 0.24, 0.36],
        trousers: [0.34, 0.33, 0.32],
        shoes: [0.12, 0.10, 0.10],
    },
};

/// Everybody who lives there.
pub const VILLAGERS: [Villager; 5] = [TESSA, ODO, ILSE, PIET, MARA];

/// The hound of the village. It stands on the meadow behind the fire.
pub const RUSK: Animal = Animal {
    number: 0x715,
    base: 0x556,
    name: "Rusk",
    feet: Vec3::new(1.6, 0.0, 7.0),
    turned: -FRAC_PI_2,
};

/// An animal that lives there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Animal {
    number: u32,
    base: u32,
    /// The name.
    pub name: &'static str,
    /// Where it stands, in metres.
    pub feet: Vec3,
    /// How it is turned, like [`Villager`].
    turned: f32,
}

impl Animal {
    /// The reference, in a world whose plugin is the first one.
    #[must_use]
    pub fn id(self) -> FormId {
        id(0, self.number)
    }
}

/// Everything that can be taken.
pub const ITEMS: [Item; 5] = [
    CLAPPER,
    Item {
        number: 0x701,
        base: 0x562,
        name: "Water flask",
        model: "flask",
        middle: Vec3::new(5.0, 1.32, 3.0),
    },
    Item {
        number: 0x702,
        base: 0x563,
        name: "Tin of beans",
        model: "tin",
        middle: Vec3::new(6.5, 1.26, 2.5),
    },
    Item {
        number: 0x703,
        base: 0x563,
        name: "Tin of beans",
        model: "tin",
        middle: Vec3::new(11.3, 0.84, -5.8),
    },
    Item {
        number: 0x704,
        base: 0x564,
        name: "Bent wrench",
        model: "wrench",
        middle: Vec3::new(-6.0, 1.22, -5.0),
    },
];

/// The place.
#[derive(Debug, Clone, Copy)]
pub struct Village;

impl Village {
    /// The hour at which a new game begins, when no [`other`](Self::hour) one is chosen.
    pub const MORNING: f32 = 9.0;

    /// A plugin after that of the world, with which a new game begins at another hour of the day, from 0 to 24.
    #[must_use]
    pub fn hour(hour: f32) -> PluginFile {
        let globals = GroupSpec::top(b"GLOB").record(begins_at(hour));
        PluginFile::new().master(MadeUpWorld::PLUGIN).group(globals)
    }

    /// Where a player comes in: south of the well, and he looks at it.
    #[must_use]
    pub fn gate() -> Stand {
        Stand {
            feet: Vec3::new(3.6, 0.0, 9.0),
            look: Look::level(0),
            sees: Vec::new(),
        }
    }

    /// What things and people are called, by the object.
    #[must_use]
    pub fn names() -> BTreeMap<FormId, String> {
        let people = VILLAGERS.iter().map(|one| (one.base, one.name));
        let items = ITEMS.iter().map(|item| (item.base, item.name));
        let others = [(COIN, "Coin"), (RUSK.base, RUSK.name)];
        let all = people.chain(items).chain(others);
        all.map(|(local, name)| (id(0, local), name.to_owned()))
            .collect()
    }

    /// The model of the body of everybody, by the reference.
    #[must_use]
    pub fn bodies() -> BTreeMap<FormId, String> {
        let model = |one: &Villager| format!("meshes/made/{}.nif", model_of(one));
        VILLAGERS.iter().map(|one| (one.id(), model(one))).collect()
    }
}

/// The name of the model of a body.
fn model_of(villager: &Villager) -> String {
    format!("villager-{:x}", villager.number)
}

impl Place for Village {
    fn space(&self) -> Space {
        Hills.space()
    }

    fn stands(&self) -> Vec<Stand> {
        vec![Self::gate()]
    }

    fn records(&self, _: Size) -> Records {
        let scenery = scenery();
        let base = |name: &str| {
            let numbered = (0..).zip(&scenery).find(|(_, piece)| piece.name == name);
            numbered.expect("the model is there").0
        };
        let placed = placed();
        let mut outside: Vec<_> = (0..)
            .zip(&placed)
            .map(|(number, (name, place))| at(FIRST + number, MODELS + base(name), *place))
            .collect();
        outside.extend(
            ITEMS
                .iter()
                .map(|item| at(item.number, item.base, item.middle)),
        );
        let people = VILLAGERS.iter();
        let people = people.map(|one| (one.number, one.base, one.feet, one.turned));
        let rusk = (RUSK.number, RUSK.base, RUSK.feet, RUSK.turned);
        outside.extend(people.chain([rusk]).map(|(number, base, feet, turned)| {
            RecordSpec::new(b"ACHR", number)
                .sub(b"NAME", &base.to_le_bytes())
                .sub(b"DATA", &stands(feet, [0.0, 0.0, turned]))
        }));
        let mut top = vec![
            begins_at(Self::MORNING),
            healthy(RecordSpec::new(b"NPC_", VISITOR), 100),
            item(COIN, "Coin", "coin"),
            talk::quest(),
        ];
        for one in VILLAGERS {
            let person = holder(*b"NPC_", one.base, one.token, 1);
            top.push(healthy(on_bones(person, person::SKELETON), 50));
            top.push(RecordSpec::new(b"MISC", one.token));
        }
        let rusk = RecordSpec::new(b"NPC_", RUSK.base);
        top.push(healthy(on_bones(rusk, hound::SKELETON), 30));
        let mut objects = BTreeMap::new();
        for one in ITEMS {
            objects.insert(one.base, item(one.base, one.name, one.model));
        }
        top.extend(objects.into_values());
        for (number, piece) in (0..).zip(&scenery) {
            top.push(named(MODELS + number, piece.name));
        }
        Records {
            top,
            outside: vec![(WORLD, outside)],
            groups: vec![talk::conversations()],
            ..Records::default()
        }
    }

    fn files(&self, size: Size) -> Vec<File> {
        let mut files = Vec::new();
        for piece in scenery() {
            files.push(solid::model(piece.name, piece.parts, &piece.bumps));
        }
        files.extend(house::things().map(|(name, parts)| model(name, parts)));
        files.extend(house::textures(size.pixels));
        files.push(skeleton());
        files.extend(animations());
        files.extend(hound::files());
        files.extend(
            VILLAGERS
                .iter()
                .map(|one| body(&model_of(one), &one.clothes)),
        );
        files
    }
}

/// The hour at which the clock of a new game stands. The day is that of a world to which nobody gave one.
fn begins_at(hour: f32) -> RecordSpec {
    a_global(HOUR, b'f', hour).sub(b"EDID", b"GameHour\0")
}

/// Somebody with the bones of this file. The simulation takes from it what holds them together when they fall.
fn on_bones(person: RecordSpec, path: &str) -> RecordSpec {
    let path = path.strip_prefix("meshes/").unwrap_or(path);
    person.sub(b"MODL", format!("{}\0", path.replace('/', "\\")).as_bytes())
}

/// A thing that can be carried.
fn item(number: u32, name: &str, model: &str) -> RecordSpec {
    RecordSpec::new(b"MISC", number)
        .sub(b"FULL", format!("{name}\0").as_bytes())
        .sub(b"MODL", format!("made\\{model}.nif\0").as_bytes())
}

/// Something that stands in the village: how it looks, and the blocks that a body bumps into, each between two corners.
struct Piece {
    name: &'static str,
    parts: Vec<ModelPart>,
    bumps: Vec<[Vec3; 2]>,
}

/// Everything that stands there, each kind once.
fn scenery() -> Vec<Piece> {
    let mut all = house::pieces();
    all.extend(street::models().map(|(name, parts)| Piece {
        name,
        parts,
        bumps: street::bumps(name),
    }));
    all
}

/// What stands where, in metres to the east, up and to the south.
fn placed() -> Vec<(&'static str, Vec3)> {
    let around = street::THINGS
        .iter()
        .map(|(name, east, south)| (*name, Vec3::new(*east, 0.0, *south)));
    let own = house::PLACES
        .iter()
        .map(|(name, east, south)| (*name, Vec3::new(*east, 0.0, *south)));
    around.chain(own).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_and_everything_has_a_name_and_nothing_stands_where_people_walk() {
        let names = Village::names();
        for one in VILLAGERS {
            assert_eq!(names[&id(0, one.base)], one.name);
        }
        for item in ITEMS {
            assert_eq!(names[&id(0, item.base)], item.name);
        }
        let scenery = scenery();
        for piece in &scenery {
            assert!(!piece.bumps.is_empty(), "{} holds nobody", piece.name);
        }
        for (name, place) in placed() {
            let piece = scenery.iter().find(|piece| piece.name == name).unwrap();
            for [from, to] in piece.bumps.iter().map(|bump| bump.map(|end| end + place)) {
                for feet in VILLAGERS
                    .map(|one| one.feet)
                    .into_iter()
                    .chain([Village::gate().feet])
                {
                    let chest = feet + Vec3::Y;
                    let is_in = chest.cmpge(from).all() && chest.cmple(to).all();
                    assert!(!is_in, "{name} at {place} is around {feet}");
                }
            }
        }
    }
}
