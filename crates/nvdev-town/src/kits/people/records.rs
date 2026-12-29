// SPDX-License-Identifier: GPL-3.0-only

//! The records of people: two races, what is on a head, and the twelve. The order of the parts in each record is that of the
//! layouts of `nvdata-records`.

use nvdata_testkit::plugin_file::RecordSpec;

use super::cast::{Picture, RACES};
use super::eyes;
use super::files::{self, of_hair, of_race, of_sex, pieces};
use super::folk::{FOLK, Folk};
use super::hair;
use crate::kit::Face;
use crate::kits::clothes::records;

/// The first id of the kit.
pub const IDS: u32 = 0x06_0000;
/// The ids of the pieces come first, so records begin at the middle of the ids of the kit.
const FIRST: u32 = IDS + 0x8000;
const RACE: u32 = FIRST;
const EYES: u32 = FIRST + 0x10;
const LASHES: u32 = FIRST + 0x20;
const HAIR: u32 = FIRST + 0x100;
const PERSON: u32 = FIRST + 0x400;

fn number(n: usize) -> u32 {
    u32::try_from(n).expect("a kit has few records")
}

/// Text with the zero at its end.
fn text(text: &str) -> Vec<u8> {
    [text.as_bytes(), &[0]].concat()
}

fn known(kind: [u8; 4], id: u32, name: &str) -> RecordSpec {
    RecordSpec::new(&kind, id).sub(b"EDID", &text(name))
}

fn face(record: RecordSpec, face: &Face) -> RecordSpec {
    let [shape, sides, colour] = files::numbers(face);
    record
        .sub(b"FGGS", &shape)
        .sub(b"FGGA", &sides)
        .sub(b"FGTS", &colour)
}

/// `hair_ring` of the old men is `TownOldManHairRing`.
fn piece_name(piece: &str, race: usize, female: bool) -> String {
    let words = [files::age(race), files::sex(female)]
        .into_iter()
        .chain(piece.split('_'));
    words.fold("Town".to_owned(), |name, word| {
        let (first, rest) = word.split_at(1);
        name + &first.to_ascii_uppercase() + rest
    })
}

/// The id of a piece of hair, a beard or brows for a race and a sex.
fn piece_id(piece: &str, race: usize, female: bool) -> u32 {
    let place = hair::PIECES.iter().position(|(name, _)| *name == piece);
    let place = place.unwrap_or_else(|| panic!("no piece is called {piece}"));
    HAIR + (number(race) * 2 + u32::from(female)) * 0x40 + number(place)
}

fn lashes(race: usize, female: bool) -> u32 {
    LASHES + number(race) * 2 + u32::from(female)
}

/// Everything, in the order in which one names the next.
pub fn all() -> Vec<RecordSpec> {
    let mut all: Vec<RecordSpec> = (0..RACES.len()).map(race).collect();
    for (place, (name, ..)) in eyes::COLOURS.into_iter().enumerate() {
        let id = EYES + number(place);
        let name = format!("Town{}", name.replace("eyes_", "Eyes"));
        let record = known(*b"EYES", id, &name).sub(b"FULL", &text(&name));
        all.push(
            record
                .sub(b"ICON", &text(&files::picture(Picture::Eyes(place))))
                .sub(b"DATA", &[1]),
        );
    }
    for race in 0..RACES.len() {
        for female in [false, true] {
            let part = |kind, id, piece: &str, model: &str, of| {
                let name = piece_name(piece, race, female);
                known(kind, id, &name)
                    .sub(b"FULL", &text(&name))
                    .sub(b"MODL", &text(model))
                    .sub(b"ICON", &text(&files::picture(of)))
                    .sub(b"DATA", &[1])
            };
            let model = of_race(race, female, "lashes.nif");
            all.push(bare(part(
                *b"HDPT",
                lashes(race, female),
                "lashes",
                &model,
                Picture::Lashes,
            )));
            for (piece, style) in pieces(race, female) {
                let of = if style.curled() {
                    Picture::Curled
                } else {
                    Picture::Straight
                };
                let model = of_hair(piece, race, female);
                let id = piece_id(piece, race, female);
                all.push(if style.on_the_head() {
                    part(*b"HAIR", id, piece, &model, of)
                } else {
                    bare(part(*b"HDPT", id, piece, &model, of))
                });
            }
        }
    }
    all.extend(
        FOLK.iter()
            .enumerate()
            .map(|(place, who)| person(PERSON + number(place), who)),
    );
    all
}

/// A part of the head has no picture of its own: that of the model holds.
fn bare(mut record: RecordSpec) -> RecordSpec {
    record.subs.retain(|sub| sub.sig != *b"ICON");
    record
}

/// A race with its men and women.
fn race(race: usize) -> RecordSpec {
    let (name, _) = RACES[race];
    let heights = [1.0_f32, 1.0, 1.0, 1.0].map(f32::to_le_bytes);
    let data = [&[0; 16][..], heights.as_flattened(), &[1, 0, 0, 0]].concat();
    let mut record = known(*b"RACE", RACE + number(race), name)
        .sub(b"FULL", &text(name))
        .sub(b"DATA", &data);
    let part = |record: RecordSpec, number: u32, model: &str, picture: &str| {
        let record = record.sub(b"INDX", &number.to_le_bytes());
        let with = |record: RecordSpec, kind, path: &str| {
            if path.is_empty() {
                record
            } else {
                record.sub(kind, &text(path))
            }
        };
        with(with(record, b"MODL", model), b"ICON", picture)
    };
    let sexes = [(false, b"MNAM"), (true, b"FNAM")];
    record = record.sub(b"NAM0", &[]);
    for (female, marker) in sexes {
        record = record.sub(marker, &[]);
        let skin = files::picture(Picture::Head { race, female });
        let [teeth, tongue, eye] =
            [Picture::Teeth, Picture::Tongue, Picture::Eyes(0)].map(files::picture);
        for (number, name, picture) in [
            (0, "head.nif", &skin),
            (3, "lower_teeth.nif", &teeth),
            (4, "upper_teeth.nif", &teeth),
            (5, "tongue.nif", &tongue),
            (6, "left_eye.nif", &eye),
            (7, "right_eye.nif", &eye),
        ] {
            record = part(record, number, &of_race(race, female, name), picture);
        }
    }
    record = record.sub(b"NAM1", &[]);
    for (female, marker) in sexes {
        record = record.sub(marker, &[]);
        let hands = files::picture(Picture::Hands { race, female });
        let body = files::picture(Picture::Body { female });
        for (number, model, picture) in [
            (0, of_sex(female, "body.nif"), &body),
            (1, of_race(race, female, "left_hand.nif"), &hands),
            (2, of_race(race, female, "right_hand.nif"), &hands),
            (3, of_sex(female, "body.egt"), &String::new()),
        ] {
            record = part(record, number, &model, picture);
        }
    }
    record = record.sub(b"NAM2", &[]);
    for (_, marker) in sexes {
        record = face(record.sub(marker, &[]), &Face::default());
    }
    record
}

/// One of the twelve.
fn person(id: u32, who: &Folk) -> RecordSpec {
    let mut configuration = [0; 24];
    configuration[0] = u8::from(who.female);
    configuration[14..16].copy_from_slice(&100_u16.to_le_bytes());
    let skeleton = files::of_all(&format!(r"{}\skeleton.nif", who.file()));
    let mut record = known(*b"NPC_", id, &who.editor_id())
        .sub(b"FULL", &text(who.name))
        .sub(b"MODL", &text(&skeleton))
        .sub(b"ACBS", &configuration)
        .sub(b"RNAM", &(RACE + number(who.race)).to_le_bytes());
    for piece in who.wears {
        let item = records::id(piece).unwrap_or_else(|| panic!("no garment is called {piece}"));
        record = record.sub(b"CNTO", &[item.to_le_bytes(), 1_u32.to_le_bytes()].concat());
    }
    record = record.sub(b"DATA", &health(50));
    record = record.sub(b"PNAM", &lashes(who.race, who.female).to_le_bytes());
    for piece in who.beside {
        record = record.sub(
            b"PNAM",
            &piece_id(piece, who.race, who.female).to_le_bytes(),
        );
    }
    let eyes = eyes::COLOURS
        .iter()
        .position(|(name, ..)| *name == who.eyes);
    let eyes = eyes.unwrap_or_else(|| panic!("no eyes are called {}", who.eyes));
    let [red, green, blue] = who.hair_colour;
    record = record
        .sub(
            b"HNAM",
            &piece_id(who.hair, who.race, who.female).to_le_bytes(),
        )
        .sub(b"ENAM", &(EYES + number(eyes)).to_le_bytes())
        .sub(b"HCLR", &[red, green, blue, 0]);
    face(record, &who.face()).sub(b"NAM6", &who.height.to_le_bytes())
}

/// How much somebody can take, and seven middling numbers.
fn health(points: i32) -> Vec<u8> {
    [&points.to_le_bytes()[..], &[5; 7]].concat()
}
