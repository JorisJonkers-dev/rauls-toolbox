// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a made-up section, saves made from it, and a store that fails on demand.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;

use nvdata_resolve::{FormId, LoadOrder, LocalId, PluginSlot};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::{
    Packed, SaveCard, SaveError, SaveFile, SaveHeader, SaveKind, SaveSection, SaveStore,
    SavedCharacter, SavedClock, Section, SectionId, SectionReader, SectionWriter, SessionKeys,
    StoredFile, Upgrade,
};

/// The plugins of the made-up game.
pub const PLUGINS: [&str; 4] = ["Base.esm", "Doors.esp", "Größe.esp", "Lamps.esp"];

pub fn order() -> LoadOrder {
    LoadOrder::from_names(PLUGINS).unwrap()
}

/// One stop of the journey, with a value of every kind that a section can hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub door: FormId,
    pub place: [f32; 3],
    pub length: f64,
    pub name: String,
    pub open: bool,
    pub level: u8,
    pub flags: u16,
    pub visits: u32,
    pub seq: u64,
    pub luck: i32,
    pub balance: i64,
    pub drawing: Vec<u8>,
    pub items: Vec<FormId>,
}

/// The made-up section. The balance of a stop came with version 2, and its items with version 3.
pub struct Journey;

/// Passes on what a stop has in every version before its balance.
fn first_half(input: &mut SectionReader<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.form(&input.form()?)?;
    for _ in 0..3 {
        out.f32(input.f32()?);
    }
    out.f64(input.f64()?);
    out.text(input.text()?)?;
    out.bool(input.bool()?);
    out.u8(input.u8()?);
    out.u16(input.u16()?);
    out.u32(input.u32()?);
    out.u64(input.u64()?);
    out.i32(input.i32()?);
    Ok(())
}

/// From version 1 to version 2: nobody owed anything.
fn add_balance(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        first_half(input, out)?;
        out.i64(0);
        out.bytes(input.bytes()?)
    })
}

/// From version 2 to version 3: a stop has no items yet.
fn add_items(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        first_half(input, out)?;
        out.i64(input.i64()?);
        out.bytes(input.bytes()?)?;
        out.list([(); 0], |_, ()| Ok(()))
    })
}

impl SaveSection for Journey {
    type State = Vec<Stop>;
    const ID: SectionId = SectionId::new("journey");
    const VERSION: u32 = 3;
    const UPGRADES: &'static [Upgrade] = &[add_balance, add_items];
    const CAN_START_EMPTY: bool = true;

    fn write(
        stops: &Vec<Stop>,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(stops, |out, stop| {
            out.form(&keys.to_stable(stop.door)?)?;
            for at in stop.place {
                out.f32(at);
            }
            out.f64(stop.length);
            out.text(&stop.name)?;
            out.bool(stop.open);
            out.u8(stop.level);
            out.u16(stop.flags);
            out.u32(stop.visits);
            out.u64(stop.seq);
            out.i32(stop.luck);
            out.i64(stop.balance);
            out.bytes(&stop.drawing)?;
            out.list(&stop.items, |out, item| out.form(&keys.to_stable(*item)?))
        })
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Vec<Stop>, SaveError> {
        let form = |input: &mut SectionReader<'_>| {
            let key = input.form()?;
            keys.from_stable(&key)
                .ok_or_else(|| input.wrong(format!("the plugin of {key} is missing")))
        };
        input.list(|input| {
            Ok(Stop {
                door: form(input)?,
                place: [input.f32()?, input.f32()?, input.f32()?],
                length: input.f64()?,
                name: input.text()?.to_owned(),
                open: input.bool()?,
                level: input.u8()?,
                flags: input.u16()?,
                visits: input.u32()?,
                seq: input.u64()?,
                luck: input.i32()?,
                balance: input.i64()?,
                drawing: input.bytes()?.to_vec(),
                items: input.list(form)?,
            })
        })
    }
}

/// A save with two sections: the journey, and one whose owner nobody knows.
pub fn sample() -> SaveFile {
    let order = order();
    let id = |slot, local| FormId::from_parts(slot, local).unwrap();
    let stop = Stop {
        door: id(1, 0x801),
        place: [1.5, -2.0, 0.0],
        length: 12.25,
        name: "Größe".to_owned(),
        open: true,
        level: 7,
        flags: 0x0102,
        visits: 3,
        seq: 1 << 40,
        luck: -1,
        balance: -500,
        drawing: vec![0xDE, 0xAD],
        items: vec![id(1, 0x802), id(255, 9), id(3, 0xFF_FFFF)],
    };
    let mut save = SaveFile::new(SaveHeader::new(order.iter().cloned().collect(), 3_600));
    save.put::<Journey>(&vec![stop], &SessionKeys::new(&order))
        .unwrap();
    save.insert(Section::new(
        SectionId::new("weather-of-a-mod"),
        9,
        b"nobody here knows what this means".to_vec(),
    ));
    save
}

/// The same one with everything that the head can say.
pub fn sample_with_card() -> SaveFile {
    let mut save = sample();
    let character = |id, name: &str, level| SavedCharacter {
        id,
        name: name.to_owned(),
        level,
    };
    save.header.card = Some(SaveCard {
        characters: vec![
            character(0x0123_4567_89AB_CDEF, "Größe", Some(7)),
            character(2, "Ada", None),
        ],
        kind: SaveKind::Quick,
        title: "Before the dam".to_owned(),
        saved: 1_798_000_000,
        played: 3_600,
        game: "made-up".to_owned(),
        place: "Saltwell".to_owned(),
        clock: Some(SavedClock {
            year: 1987,
            month: 10,
            day: 19,
            hour: 9,
            minute: 30,
        }),
    });
    save
}

/// The fuzz seeds, by target and name. The first byte of a seed picks what the target does with the rest.
pub fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    let save = sample().to_bytes().unwrap();
    // The last byte of the last section is another one, and then that section is left out.
    let mut damaged = save.clone();
    *damaged.last_mut().unwrap() ^= 1;
    let without = SaveFile::read_without(&damaged, &[SectionId::new("weather-of-a-mod")]);
    let without = without.unwrap().to_bytes().unwrap();
    // The same once more, in the list of what was left out.
    let mut twice = without.clone();
    let at = without
        .windows(8)
        .rposition(|text| text == b"weather-")
        .unwrap();
    twice[at] ^= 0x80;
    // The length of the head is in the four bytes before it, and its digest after it.
    let head_length = usize::from(save[12]) + (usize::from(save[13]) << 8);
    let (head, bodies) = (&save[16..16 + head_length], &save[16 + head_length + 32..]);
    let framed = |pick: u8, head: &[u8], bodies: &[u8]| {
        let length = u16::try_from(head.len()).unwrap().to_le_bytes();
        [&[pick], &length[..], head, bodies].concat()
    };
    // Room for four billion plugins, in a head of 17 bytes.
    let many_plugins = [&[0; 9][..], &[0xFF; 4], &[0; 4]].concat();
    // The head of version 1 has the digest of a launch plan before the rest, and no byte for a card.
    let first_version = [&[7; 32], &head[1..]].concat();
    let with_card = sample_with_card().to_bytes().unwrap();

    let order = order();
    let keys = SessionKeys::new(&order);
    let door = keys
        .to_stable(FormId::from_parts(1, 0x801).unwrap())
        .unwrap();
    let doors = |out: &mut SectionWriter| {
        out.list([&door, &door], |out, door| {
            out.u8(11);
            out.form(door)
        })
    };
    let mut values = SectionWriter::default();
    values
        .list(0_u8..14, |out, kind| {
            out.u8(kind);
            match kind {
                0 => out.u8(1),
                1 => out.u16(2),
                2 => out.u32(3),
                3 => out.u64(4),
                4 => out.i32(-5),
                5 => out.i64(-6),
                6 => out.f32(7.5),
                7 => out.f64(f64::NAN),
                8 => out.bool(true),
                9 => out.bytes(&[1, 2, 3])?,
                10 => out.text("Größe")?,
                11 => out.form(&door)?,
                12 => doors(out)?,
                _ => out.packed(&Packed::new(1, doors)?)?,
            }
            Ok(())
        })
        .unwrap();
    let values = values.into_bytes();

    vec![
        ("save_file/00", Vec::new()),
        ("save_file/01", vec![0]),
        ("save_file/02", [&[0], &save[..]].concat()),
        ("save_file/03", [&[0], &save[..save.len() / 2]].concat()),
        ("save_file/04", framed(1, head, bodies)),
        ("save_file/05", framed(1, &many_plugins, &[])),
        ("save_file/06", [&[0], &damaged[..]].concat()),
        ("save_file/07", [&[0], &without[..]].concat()),
        ("save_file/08", [&[0], &twice[..]].concat()),
        ("save_file/09", framed(3, &first_version, bodies)),
        ("save_file/10", [&[0], &with_card[..]].concat()),
        ("section/00", Vec::new()),
        ("section/01", values.clone()),
        ("section/02", values[..values.len() - 3].to_vec()),
        ("section/03", vec![0xFF; 8]),
    ]
}

fn any_form() -> impl Strategy<Value = FormId> {
    // The places of the made-up plugins, and the one of forms made in play.
    let slot = prop_oneof![
        (0..PLUGINS.len()).prop_map(|position| PluginSlot::from_position(position).unwrap()),
        Just(PluginSlot::RUN_TIME),
    ];
    (slot, 0..=LocalId::MAX.get())
        .prop_map(|(slot, local)| FormId::new(slot, LocalId::new(local).unwrap()))
}

prop_compose! {
    fn any_stop()(
        (door, place, length, name, open) in
            (any_form(), any::<[f32; 3]>(), any::<f64>(), ".{0,12}", any::<bool>()),
        (level, flags, visits, seq) in any::<(u8, u16, u32, u64)>(),
        (luck, balance) in any::<(i32, i64)>(),
        drawing in vec(any::<u8>(), 0..20),
        items in vec(any_form(), 0..6),
    ) -> Stop {
        Stop { door, place, length, name, open, level, flags, visits, seq, luck, balance, drawing, items }
    }
}

pub fn any_stops() -> impl Strategy<Value = Vec<Stop>> {
    vec(any_stop(), 0..5)
}

prop_compose! {
    fn any_card()(
        characters in vec((any::<u64>(), ".{0,8}", any::<Option<u16>>()), 0..4),
        (title, game, place) in (".{0,8}", "[a-z0-9-]{0,8}", ".{0,8}"),
        (saved, played) in any::<(u64, u64)>(),
        kind in prop_oneof![Just(SaveKind::ByHand), Just(SaveKind::Quick), Just(SaveKind::Auto)],
        clock in any::<Option<(u32, [u8; 4])>>(),
    ) -> SaveCard {
        let characters = characters.into_iter();
        SaveCard {
            characters: characters.map(|(id, name, level)| SavedCharacter { id, name, level }).collect(),
            kind,
            title,
            saved,
            played,
            game,
            place,
            clock: clock.map(|(year, [month, day, hour, minute])| {
                SavedClock { year, month, day, hour, minute }
            }),
        }
    }
}

prop_compose! {
    /// A save with any header, the journey, and any sections of others.
    pub fn any_save()(
        tick in any::<u64>(),
        card in proptest::option::of(any_card()),
        stops in any_stops(),
        others in vec(("[a-z][a-z0-9-]{0,12}", any::<u32>(), vec(any::<u8>(), 0..40)), 0..4),
    ) -> SaveFile {
        let order = order();
        let mut save = SaveFile::new(SaveHeader::new(order.iter().cloned().collect(), tick));
        save.header.card = card;
        for (owner, version, body) in others {
            save.insert(Section::new(SectionId::from_file(&owner).unwrap(), version, body));
        }
        save.put::<Journey>(&stops, &SessionKeys::new(&order)).unwrap();
        save
    }
}

/// A step of a [`FakeStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Write,
    Rename,
    Remove,
    Read,
    List,
}

/// A store in memory. The steps in `failing` fail; a write that fails leaves half of the file, like a full disk.
#[derive(Debug, Default)]
pub struct FakeStore {
    pub files: BTreeMap<String, Vec<u8>>,
    pub failing: &'static [Op],
    pub done: RefCell<Vec<(Op, String)>>,
}

impl FakeStore {
    pub fn names(&self) -> Vec<String> {
        self.files.keys().cloned().collect()
    }

    fn step(&self, op: Op, name: &str) -> io::Result<()> {
        self.done.borrow_mut().push((op, name.to_owned()));
        if self.failing.contains(&op) {
            return Err(io::Error::other(format!("{op:?} fails")));
        }
        Ok(())
    }
}

impl SaveStore for FakeStore {
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let result = self.step(Op::Write, name);
        let kept = if result.is_ok() {
            bytes.len()
        } else {
            bytes.len() / 2
        };
        self.files.insert(name.to_owned(), bytes[..kept].to_vec());
        result
    }

    fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
        self.step(Op::Rename, from)?;
        let bytes = self.files.remove(from).ok_or(io::ErrorKind::NotFound)?;
        self.files.insert(to.to_owned(), bytes);
        Ok(())
    }

    fn remove(&mut self, name: &str) -> io::Result<()> {
        self.step(Op::Remove, name)?;
        let removed = self.files.remove(name);
        removed.map(drop).ok_or(io::ErrorKind::NotFound.into())
    }

    fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>> {
        self.step(Op::Read, name)?;
        let mut bytes = (self.files.get(name).cloned()).ok_or(io::ErrorKind::NotFound)?;
        bytes.truncate(most + 1);
        Ok(bytes)
    }

    fn list(&self) -> io::Result<Vec<StoredFile>> {
        self.step(Op::List, "")?;
        let files = self.files.iter().map(|(name, bytes)| StoredFile {
            name: name.clone(),
            size: bytes.len() as u64,
            changed: None,
        });
        Ok(files.collect())
    }
}
