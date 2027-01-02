// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};

use super::*;
use crate::testing::{Game, cell, id};

/// The first numbers of a record, which stand at the same place in all of them. Each is another one.
const FIRST: [f32; 14] = [
    0.9, 7.0, 3.0, 1.5, 1.4, 1.0, 2.0, 0.6, 1.1, 0.0, 0.0, 1.2, 1.5, 1.3,
];
const SKIN: f32 = 0.55;
/// The numbers of the glow without an eye, of a blow and of the sight at night.
const BETWEEN: [f32; 10] = [0.03, 0.8, 0.2, 0.5, 0.4, 0.02, 0.21, 0.51, 0.78, 2.5];
/// The colours: how strong, the middle of the contrast, the contrast, the brightness, the tint and its share.
const COLOURS: [f32; 8] = [1.1, 0.25, 1.3, 1.05, 1.0, 0.5, 0.25, 0.4];

/// The data of an image space, in one of the three lengths that the files of the games have.
fn data(bytes: usize) -> Vec<u8> {
    let skin: &[f32] = if bytes == 152 { &[SKIN] } else { &[] };
    let unused: &[f32] = if bytes == 132 { &[] } else { &[0.0; 4] };
    let numbers = [&FIRST as &[f32], skin, &BETWEEN, &COLOURS, unused].concat();
    let mut data: Vec<u8> = numbers.into_iter().flat_map(f32::to_le_bytes).collect();
    data.extend([15, 0, 0, 0]);
    assert_eq!(data.len(), bytes);
    data
}

fn image_space(local: u32, data: &[u8]) -> RecordSpec {
    RecordSpec::new(b"IMGS", local).sub(b"DNAM", data)
}

/// The subrecords of a modifier, each with its rows of a moment and what counts then.
type Parts<'a> = &'a [(&'a [u8; 4], &'a [&'a [f32]])];

/// A modifier that goes on for so many seconds, or all the time.
fn modifier(local: u32, seconds: Option<f32>, parts: Parts<'_>) -> RecordSpec {
    let is_animated = u32::from(seconds.is_some());
    let head = [
        is_animated.to_le_bytes(),
        seconds.unwrap_or(1.0).to_le_bytes(),
    ];
    let record = RecordSpec::new(b"IMAD", local).sub(b"DNAM", &head.concat());
    parts.iter().fold(record, |record, (name, rows)| {
        let numbers = rows.iter().copied().flatten().copied();
        let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
        record.sub(name, &bytes)
    })
}

const BASE: u32 = 0x10;
const DAY: u32 = 0x20;
const EVENING: u32 = 0x21;
const EMPTY: u32 = 0x22;
const FLASH: u32 = 0x23;

/// Modifiers as a weather has them, whose second moments are those of no change, and one with an end.
fn modifiers() -> [RecordSpec; 4] {
    let orange: &[f32] = &[0.0, 1.0, 0.75, 0.0, 0.4];
    let blue: &[f32] = &[1.0, 0.0, 0.0, 1.0, 1.0];
    let day: Parts<'_> = &[
        (b"\x14IAD", &[&[0.0, 0.0], &[1.0, 1.0]]),
        (b"TIAD", &[&[0.0, 1.2], &[1.0, 0.0]]),
        (b"\x13IAD", &[&[0.0, 2.0], &[1.0, 1.0]]),
        (b"RIAD", &[&[0.0, 0.5], &[1.0, 0.0]]),
        (b"TNAM", &[orange, blue]),
    ];
    let flash: Parts<'_> = &[
        (
            b"NAM3",
            &[&[0.0, 1.0, 1.0, 1.0, 1.0], &[0.5, 1.0, 0.0, 1.0, 0.0]],
        ),
        (b"\x11IAD", &[&[1.0, 0.0], &[0.0, 1.0]]),
    ];
    [
        modifier(DAY, None, day),
        modifier(EVENING, None, &[(b"TNAM", &[&[0.0, 1.0, 0.25, 0.5, 0.2]])]),
        modifier(EMPTY, None, &[]),
        modifier(FLASH, Some(2.0), flash),
    ]
}

/// A game with an image space of each length and a damaged one, the modifiers, two rooms and three worldspaces.
fn game() -> Game {
    let spaces = [
        image_space(BASE, &data(152)),
        image_space(0x11, &data(148)),
        image_space(0x12, &data(132)),
        image_space(0x13, &data(152)[..140]),
    ];
    let names =
        |record: RecordSpec, name: &[u8; 4], form: u32| record.sub(name, &form.to_le_bytes());
    let bare = |record| CellSpec::new(record, Vec::new());
    let rooms = [names(cell(0x30, None), b"XCIM", BASE), cell(0x31, None)];
    let world = |local: u32| RecordSpec::new(b"WRLD", local);
    let whole = |local: u32, record: RecordSpec| {
        let cell = RecordSpec::new(b"CELL", local + 8);
        worldspace(record, bare(cell), Vec::new())
    };
    let own = names(world(0x40), b"INAM", BASE);
    let child = names(names(world(0x41), b"INAM", 0x11), b"WNAM", 0x40);
    let takes = names(world(0x42), b"WNAM", 0x40).sub(b"PNAM", &[0x20, 0]);
    let group = |name, records: &[RecordSpec]| {
        let records = records.iter().cloned();
        records.fold(GroupSpec::top(name), GroupSpec::record)
    };
    let file = PluginFile::new()
        .group(group(b"IMGS", &spaces))
        .group(group(b"IMAD", &modifiers()))
        .group(inner_cells(rooms.into_iter().map(bare).collect()))
        .group(whole(0x40, own))
        .group(whole(0x41, child))
        .group(whole(0x42, takes));
    Game::new(&Plugins::from_files(&[("Base.esm", file)]))
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 1e-5
}

#[test]
fn an_image_space_says_the_same_in_each_of_the_three_lengths() {
    let game = game();
    let said = |local| {
        let space = game.table.get::<ImageSpace>(id(0, local));
        space.map(|space| space.0)
    };
    let look = said(BASE).unwrap();
    // In the order of `Number`.
    let expected = [0.9, 1.4, 1.0, 7.0, 2.0, 0.6, 1.2, 1.1, 0.25, 1.3, 1.05];
    for (number, expected) in look.numbers.into_iter().zip(expected) {
        assert!(near(number, expected), "{:?}", look.numbers);
    }
    let tint = Cover {
        colour: [1.0, 0.5, 0.25],
        share: 0.4,
    };
    assert_eq!((look.tint, look.fade), (tint, Cover::default()));
    assert_eq!([said(0x11), said(0x12)], [Some(look); 2]);
    // Of another length nobody knows which number is which.
    assert_eq!(said(0x13), None);
    let told = game.told();
    assert_eq!(told.len(), 1, "{told:?}");
    let expected = "IMGS Base.esm:000013 is left out: DNAM has 84 bytes";
    assert!(told[0].contains(expected), "{told:?}");
}

#[test]
fn a_modifier_multiplies_adds_and_brings_a_tint_in_the_place_of_the_old_one() {
    let game = game();
    let stores = game.stores();
    let look = |modifiers: &[(Option<u32>, f32)]| {
        let modifiers = modifiers
            .iter()
            .map(|(local, share)| (local.map(|local| id(0, local)), *share));
        let room = Space::Inside(id(0, 0x30));
        look_in(stores.forms(), room, &modifiers.collect::<Vec<_>>()).unwrap()
    };
    let own = look(&[]);
    let day = look(&[(Some(DAY), 1.0)]);
    // Times 0 and plus a number is that number, whatever the place says.
    assert!(near(day.number(Number::Brightness), 1.2));
    assert!(near(day.number(Number::Contrast), 2.6), "that is 0x13");
    let middle = day.number(Number::ContrastMiddle);
    assert!(near(middle, 0.75), "that is 0x12: {middle}");
    assert!(near(day.number(Number::Saturation), 1.1));
    let orange = Cover {
        colour: [1.0, 0.75, 0.0],
        share: 0.4,
    };
    assert_eq!(day.tint, orange, "that of its first moment alone");

    assert_eq!(look(&[(Some(EMPTY), 1.0)]), own);
    assert_eq!(look(&[(None, 1.0)]), own);
    assert_eq!(look(&[(Some(0x99), 1.0)]), own, "it is not there");

    // Half of the way from the day to the evening.
    let both = look(&[(Some(DAY), 0.5), (Some(EVENING), 0.5)]);
    let brightness = both.number(Number::Brightness);
    assert!(near(brightness, f32::midpoint(1.2, 1.05)), "{brightness}");
    assert!(near(both.tint.share, 0.3));
    let expected = [1.0, (0.4 * 0.75 + 0.2 * 0.25) / 0.6, 0.2 * 0.5 / 0.6];
    for (is, expected) in both.tint.colour.into_iter().zip(expected) {
        assert!(near(is, expected), "{:?}", both.tint);
    }
}

#[test]
fn of_several_modifiers_the_strongest_tint_gives_the_share_and_all_give_the_colour() {
    let change = |colour, share| Change {
        tint: Cover { colour, share },
        ..Change::NONE
    };
    let look = Look {
        numbers: [1.0; NUMBERS],
        tint: Cover {
            colour: [0.0, 1.0, 0.0],
            share: 0.9,
        },
        fade: Cover::default(),
    };
    let red = change([1.0, 0.0, 0.0], 0.6);
    let both = look.changed(&[red, change([0.0, 0.0, 1.0], 0.2)]);
    let Cover { colour, share } = both.tint;
    assert!(near(share, 0.6));
    for (is, expected) in colour.into_iter().zip([0.75, 0.0, 0.25]) {
        assert!(near(is, expected), "{colour:?}");
    }
    assert_eq!(look.changed(&[Change::NONE; 2]), look);
}

#[test]
fn a_modifier_with_an_end_follows_its_moments() {
    let game = game();
    let said = |local| game.table.get::<ImageSpaceModifier>(id(0, local)).unwrap();
    let flash = said(FLASH);
    assert_eq!(flash.seconds, Some(2.0));
    for (moment, expected) in [(0.0, 1.0), (0.25, 0.5), (0.5, 0.0), (1.0, 0.0)] {
        let share = flash.at(moment).fade.share;
        assert!(near(share, expected), "{share} at {moment}");
    }
    // Its moments stand in the file the other way round.
    for (moment, expected) in [(0.0, 1.0), (0.75, 0.25), (1.0, 0.0)] {
        let (times, plus) = flash.at(moment).numbers[Number::Saturation as usize];
        assert!(
            near(times, expected) && near(plus, 0.0),
            "{times} at {moment}"
        );
    }
    let day = said(DAY);
    assert_eq!(day.at(1.0), day.at(0.0), "one of a weather has no end");
}

#[test]
fn a_room_and_a_worldspace_name_a_look_and_one_can_take_that_of_its_parent() {
    let game = game();
    let stores = game.stores();
    let look = |space| look_in(stores.forms(), space, &[]);
    let whole = look(Space::Inside(id(0, 0x30)));
    assert!(whole.is_some());
    assert_eq!(look(Space::Inside(id(0, 0x31))), None);
    for world in [0x40, 0x41, 0x42] {
        assert_eq!(look(Space::World(id(0, world))), whole, "{world:x}");
    }
    let of = |world| WorldScreen::image_space(stores.forms(), id(0, world));
    let expected = [0x10, 0x11, 0x10].map(|local| Some(id(0, local)));
    assert_eq!([of(0x40), of(0x41), of(0x42)], expected);
    assert_eq!(of(0x43), None);
}

/// A look with numbers, a tint and a fade that are all their own.
fn tinted_and_faded() -> Look {
    Look {
        numbers: [0.5; NUMBERS],
        tint: Cover {
            colour: [0.1, 0.2, 0.3],
            share: 0.4,
        },
        fade: Cover {
            colour: [0.5, 0.25, 1.0],
            share: 0.75,
        },
    }
}

#[test]
fn a_change_that_brings_no_fade_leaves_the_fade_as_it_was() {
    assert_eq!(
        tinted_and_faded().changed(&[Change::NONE]),
        tinted_and_faded()
    );
}

#[test]
fn a_change_with_a_fade_lays_its_colour_on_the_picture() {
    let change = Change {
        fade: Cover {
            colour: [1.0, 0.0, 0.0],
            share: 0.5,
        },
        ..Change::NONE
    };
    let changed = tinted_and_faded().changed(&[change]);
    assert_eq!(
        changed.fade,
        Cover {
            colour: [1.0, 0.0, 0.0],
            share: 0.5,
        }
    );
    assert_eq!(changed.tint, tinted_and_faded().tint);
    assert_eq!(changed.numbers, tinted_and_faded().numbers);
}
