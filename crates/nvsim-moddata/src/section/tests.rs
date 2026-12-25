// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::DataValue::{self, Float, Int, Text};
use crate::bytes::write_value;
use crate::testing::{Play, gone, id, limits, mod_id, schema, source, values};
use crate::{Schema, Values};

/// A save of this game.
fn saved(play: &Play) -> SaveFile {
    let mut file = SaveFile::new(SaveHeader {
        plan_digest: Sha256::of(b"a plan"),
        plugins: Vec::new(),
        tick: 3,
    });
    save(&mut file, &play.stores, &play.keys()).unwrap();
    file
}

/// What a load met.
#[derive(Default)]
struct Met {
    named: BTreeSet<LocalId>,
    gone: BTreeSet<FormKey>,
}

fn load_into(play: &mut Play, file: &mut SaveFile) -> Result<Met, SaveError> {
    let mut met = Met::default();
    let (stores, keys) = play.stores_and_keys();
    load(file, stores, &keys, &mut met.named, &mut met.gone).map(|()| met)
}

fn body(file: &SaveFile) -> &[u8] {
    file.section(&ID).unwrap().body()
}

/// The mods `a`, `b` and `c` in this game, each with something about the game and about a form.
fn three(play: &mut Play) {
    for mod_ in ["a", "b", "c"] {
        play.open(mod_, limits(10, 1000));
        let words = Text(format!("the words of {mod_}"));
        play.set(mod_, None, "words", words).unwrap();
        play.set(mod_, Some(0x10), "mood", Text("calm".into()))
            .unwrap();
    }
}

#[test]
fn a_game_that_was_loaded_is_the_one_that_was_saved() {
    let mut play = Play::new();
    three(&mut play);
    play.set("b", Some(0x11), "weight", Float(-2.5)).unwrap();
    play.set("b", None, "visits", Int(i64::MIN)).unwrap();
    let mut file = SaveFile::read(&saved(&play).to_bytes().unwrap()).unwrap();
    let written = body(&file).to_vec();

    let mut later = Play::new();
    let met = load_into(&mut later, &mut file).unwrap();
    assert_eq!((met.named.len(), met.gone.len()), (0, 0));
    assert!(file.section(&ID).is_none());
    assert_eq!(later.kept(), play.kept());
    assert_eq!(later.digest(), play.digest());
    assert_eq!(body(&saved(&later)), written);

    let empty = saved(&Play::new());
    assert!(empty.section(&ID).is_none());
    let before = Play::new().digest();
    let mut start = Play::new();
    load_into(&mut start, &mut SaveFile::new(empty.header)).unwrap();
    assert_eq!(start.digest(), before);
}

#[test]
fn the_data_of_a_form_sleeps_while_its_plugin_is_gone() {
    let mut play = Play::with(&["Base.esm", "Lost.esp"]);
    play.open("a", limits(10, 1000));
    let form = Some(id(1, 0x12));
    let (name, value) = ("mood".to_owned(), Text("calm".into()));
    play.by("a", crate::commands::set::Command { form, name, value })
        .unwrap();
    play.set("a", None, "visits", Int(1)).unwrap();

    let mut without = Play::with(&["Base.esm"]);
    let mut file = saved(&play);
    let part_before = body(&file).to_vec();
    let met = load_into(&mut without, &mut file).unwrap();
    let names: Vec<_> = met.gone.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["Lost.esp:000012"]);
    let forms = without.stores.forms();
    let about = without.kept().about(forms).next().unwrap();
    assert_eq!(about.forms, []);
    assert_eq!(about.gone, [gone("Lost.esp", 0x12)]);
    // Nobody touched it, so it is written as it was read.
    assert_eq!(body(&saved(&without)), part_before);

    // The mod goes on, and what sleeps stays.
    without.set("a", None, "visits", Int(2)).unwrap();
    without
        .set("a", Some(0x10), "mood", Text("low".into()))
        .unwrap();
    let mut back = Play::with(&["Lost.esp", "Base.esm"]);
    load_into(&mut back, &mut saved(&without)).unwrap();
    let low = values(&[(None, "visits", Int(2))]);
    let mut expected = low;
    let mood = |text: &str| [("mood".to_owned(), Text(text.to_owned()))].into();
    expected.insert(Place::Form(id(0, 0x12)), mood("calm"));
    expected.insert(Place::Form(id(1, 0x10)), mood("low"));
    assert_eq!(back.data("a").unwrap().values(), &expected);
}

/// What writes a section by hand.
type Writing = Box<dyn Fn(&mut SectionWriter) -> Result<(), SaveError>>;

/// A section that is written by hand, as a stranger can do it: every digest is right.
struct Forged;

impl SaveSection for Forged {
    type State = Writing;
    const ID: SectionId = ID;
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = true;

    fn write(
        write: &Writing,
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        write(out)
    }

    fn read(_: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Writing, SaveError> {
        unreachable!("it is only written")
    }
}

fn forged(write: impl Fn(&mut SectionWriter) -> Result<(), SaveError> + 'static) -> SaveFile {
    let play = Play::new();
    let mut file = SaveFile::new(SaveHeader {
        plan_digest: Sha256::of(b"a header that this program never writes"),
        plugins: Vec::new(),
        tick: 7,
    });
    file.put::<Forged>(&(Box::new(write) as Writing), &play.keys())
        .unwrap();
    file
}

/// A save with these parts.
fn with_parts(parts: Vec<(&'static str, Vec<u8>)>) -> SaveFile {
    forged(move |out| {
        out.list(&parts, |out, (id, part)| {
            out.text(id)?;
            out.bytes(part)
        })
    })
}

/// A part of the mod `id` with one number of the game, as this program would write it but for the header.
fn part_of(id: &'static str, visits: i64) -> Vec<u8> {
    let part = forged(move |out| {
        out.text(id)?;
        write_schema(&schema(1), out)?;
        write_source(&source("a page"), out)?;
        write_limits(limits(10, 1000), out);
        let values = values(&[(None, "visits", Int(visits))]);
        write_values(&values, Play::new().keys(), out)
    });
    part.to_bytes().unwrap()
}

#[test]
fn a_part_that_nobody_changed_is_written_as_it_was_read() {
    let (one, other) = (part_of("a", 1), part_of("b", 2));
    let whole = with_parts(vec![("a", one.clone()), ("b", other)]);
    let mut play = Play::new();
    load_into(&mut play, &mut whole.clone()).unwrap();
    assert_eq!(body(&saved(&play)), body(&whole));
    // Another load, another save, and another mod that plays on: its part stays byte for byte.
    let mut later = Play::new();
    load_into(&mut later, &mut saved(&play)).unwrap();
    later.set("b", None, "visits", Int(3)).unwrap();
    let after = saved(&later);
    let start = [
        &[2, 0, 0, 0, 1, 0, 0, 0, b'a'][..],
        &u32::try_from(one.len()).unwrap().to_le_bytes(),
        &one,
    ];
    let start = start.concat();
    assert_eq!(&body(&after)[..start.len()], start);
    assert_ne!(body(&after), body(&whole));
}

#[test]
fn a_game_without_data_says_so_when_a_damaged_section_was_left_out() {
    let mut play = Play::new();
    three(&mut play);
    let mut file = saved(&play);
    file.leave_out(&ID).unwrap();
    // Somebody took all data away since. What was left out does not come back.
    save(&mut file, &Play::new().stores, &play.keys()).unwrap();
    assert_eq!(body(&file), [0; 4]);
    let mut later = Play::new();
    load_into(&mut later, &mut file).unwrap();
    assert_eq!(later.kept().all().len(), 0);
}

/// Loads what is left of the save `bytes` after a program could not read its section, and gives the mods that are
/// there. The data of each has to be as it was.
fn salvaged(bytes: &[u8], before: &Play) -> Vec<String> {
    let mut file = SaveFile::read_without(bytes, &[ID]).unwrap();
    let mut play = Play::new();
    load_into(&mut play, &mut file).unwrap();
    let mods = play.kept().all().map(|(id, data)| {
        assert_eq!(before.data(id.as_str()), Some(&**data));
        id.to_string()
    });
    mods.collect()
}

#[test]
fn a_byte_that_changed_costs_one_mod_its_data() {
    let mut play = Play::new();
    three(&mut play);
    let file = saved(&play);
    let bytes = file.to_bytes().unwrap();
    let start = bytes.len() - body(&file).len();
    // The count, then for every mod the length of its id, the id, the length of the part and the part.
    let part = part(
        &mod_id("a"),
        &play.kept().all().next().unwrap().1.clone(),
        play.keys(),
    );
    let each = 4 + 1 + 4 + part.unwrap().len();
    assert_eq!(body(&file).len(), 4 + 3 * each);
    for at in 0..3 * each {
        let mut changed = bytes.clone();
        changed[start + 4 + at] ^= 0x10;
        let left = salvaged(&changed, &play);
        let (hit, within) = (at / each, at % each);
        let others = ["a", "b", "c"]
            .iter()
            .enumerate()
            .filter(|(place, _)| *place != hit);
        let others: Vec<_> = others.map(|(_, id)| *id).collect();
        match within {
            // The name is only there to be shown.
            4 => assert_eq!(left, ["a", "b", "c"]),
            // Without a length nobody knows where the next one begins.
            0..4 | 5..9 => assert_eq!(left, ["a", "b", "c"][..hit], "{at}"),
            _ => assert_eq!(left, others, "{at}"),
        }
    }
}

#[test]
fn a_save_that_ends_early_has_the_mods_before_that() {
    let mut play = Play::new();
    three(&mut play);
    let file = saved(&play);
    let bytes = file.to_bytes().unwrap();
    let mut most = 3;
    for end in (bytes.len() - body(&file).len()..bytes.len()).rev() {
        let left = salvaged(&bytes[..end], &play).len();
        assert!(left < 3 && left <= most, "{end}");
        most = left;
    }
    assert_eq!(most, 0);
}

#[test]
fn a_part_that_cannot_be_is_damaged_and_the_others_are_read() {
    // What stands after the id and the schema of version 1 in a part.
    fn after(write: impl Fn(&mut SectionWriter) -> Result<(), SaveError> + 'static) -> Vec<u8> {
        let part = forged(move |out| {
            out.text("b")?;
            write_schema(&schema(1), out)?;
            write_source(&source("a page"), out)?;
            write_limits(DataLimits::MOST, out);
            write(out)
        });
        part.to_bytes().unwrap()
    }
    fn of(all: Values) -> Vec<u8> {
        after(move |out| write_values(&all, Play::new().keys(), out))
    }
    let one = |form, name: &str, value: DataValue| of(values(&[(form, name, value)]));
    let no_schema = |version: u32, names: u32| {
        let part = forged(move |out| {
            out.text("b")?;
            out.u32(version);
            out.list(0..names, |out, name| {
                out.text(&format!("n{name}"))?;
                out.u8(0);
                out.bool(false);
                Ok(())
            })
        });
        part.to_bytes().unwrap()
    };
    let newest = forged(|out| out.text("b"));
    let claims = after(|out| {
        out.u32(u32::MAX);
        Ok(())
    });
    let cases = [
        (b"no save".to_vec(), "is not a save"),
        (newest.to_bytes().unwrap(), "it ends too early"),
        (
            SaveFile::new(newest.header.clone()).to_bytes().unwrap(),
            "it is not there",
        ),
        (no_schema(0, 1), "the version of the data counts from 1"),
        (no_schema(1, 257), "a mod has more than 256 names"),
        (claims, "it ends too early"),
        (
            one(None, "other", Int(1)),
            "declared no data with the name `other`",
        ),
        (
            one(None, "visits", Float(1.0)),
            "`visits` is a whole number",
        ),
        (
            one(Some(0x10), "weight", Float(f64::NAN)),
            "is not a number",
        ),
        (
            one(None, "words", Text("w".repeat(65537))),
            "a text has at most 65536 bytes",
        ),
        (part_of("a", 5), "it is there twice"),
        (part_of("Not an id", 5), "this is no id of a mod"),
    ];
    for (bad, reason) in cases {
        let parts = vec![("a", part_of("a", 1)), ("b\n", bad), ("c", part_of("c", 2))];
        let mut file = with_parts(parts);
        let mut play = Play::new();
        let error = load_into(&mut play, &mut file).err().unwrap();
        let SaveError::Damaged { part, .. } = &error else {
            panic!("{error}");
        };
        assert_eq!(*part, Part::Section(ID));
        let error = error.to_string();
        assert!(
            error.contains(r"the data of the mod `b\n` is damaged"),
            "{error}"
        );
        assert!(error.contains(reason), "{reason}: {error}");
        // The others are there for a player who goes on without this one.
        let left: Vec<_> = play.kept().all().map(|(id, _)| id.to_string()).collect();
        assert_eq!(left, ["a", "c"], "{reason}");
        assert_eq!(
            play.kept().get(&mod_id("a"), None, "visits"),
            Ok(Some(&Int(1)))
        );
        assert!(file.section(&ID).is_some());
    }
}

#[test]
fn more_than_any_mod_can_have_is_damage() {
    let long: Schema = Schema::new(
        1,
        [crate::testing::field(
            "n",
            crate::Kind::Int,
            crate::Each::Form,
        )],
    )
    .unwrap();
    let part = forged(move |out| {
        out.text("b")?;
        write_schema(&long, out)?;
        write_source(&source(""), out)?;
        write_limits(
            DataLimits {
                values: u32::MAX,
                bytes: u64::MAX,
            },
            out,
        );
        out.list(0..=DataLimits::MOST.values, |out, number| {
            out.u8(1);
            out.form(&Play::key(number))?;
            out.list(["n"], |out, name| {
                out.text(name)?;
                write_value(&Int(1), out)
            })
        })
    });
    let mut file = with_parts(vec![("b", part.to_bytes().unwrap())]);
    let error = load_into(&mut Play::new(), &mut file)
        .err()
        .unwrap()
        .to_string();
    assert!(
        error.contains("the mod can keep 262144 values, and no more"),
        "{error}"
    );
}

#[test]
fn a_part_of_a_newer_program_is_refused_and_not_taken_for_damage() {
    let newer = part_of("a", 1);
    let mut file = SaveFile::read(&newer).unwrap();
    let section = file.take(&ID).unwrap();
    file.insert(Section::new(ID, 2, section.body().to_vec()));
    let mut whole = with_parts(vec![("a", file.to_bytes().unwrap())]);
    let error = load_into(&mut Play::new(), &mut whole).err().unwrap();
    assert!(matches!(error, SaveError::Version { .. }), "{error}");
}
