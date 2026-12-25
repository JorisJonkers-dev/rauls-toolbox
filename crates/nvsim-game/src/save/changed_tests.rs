// SPDX-License-Identifier: GPL-3.0-only

//! Saves of games in which a script changed forms of plugins. The stones here are made up: a record becomes one by the
//! length of its name, which means nothing in the game.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{
    Access, Change, ChangeableForm, Form, FormError, FormKind, FormRecord, HashState,
    OverridesSection, Precision, SimSystem, StateHash, StoreKey, SystemId, read_named, write_named,
};
use nvsim_save::{
    Damage, Part, SaveError, SaveFile, SaveSection, Section, SectionId, SectionReader,
    SectionWriter, SessionKeys,
};
use nvsim_testkit::{Plugin, Plugins, id};

use crate::testing::setup;
use crate::{Event, LoadReport, Parts, Setup, Simulation};

const CHANGED: SectionId = OverridesSection::ID;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Stone {
    size: u32,
    beside: Option<FormId>,
}

const fn stone(size: u32) -> Stone {
    Stone { size, beside: None }
}

impl Form for Stone {
    const KIND: FormKind = FormKind::new(*b"DEBR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let name = record.value(*b"EDID")?;
        Ok(stone(match name {
            Some(Value::Text(name)) => name.len().try_into().unwrap(),
            _ => 0,
        }))
    }
}

impl HashState for Stone {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.size);
        hash.put(&self.beside);
    }
}

impl ChangeableForm for Stone {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u32(self.size);
        out.list(&self.beside, |out, id| write_named(*id, keys, out))
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let size = input.u32()?;
        let beside = input.list(|input| read_named(input, keys))?.pop();
        Ok(Self { size, beside })
    }
}

/// The record of a stone of this size.
fn record(form_id: u32, size: usize) -> RecordSpec {
    let name = format!("{}\0", "x".repeat(size));
    RecordSpec::new(&Stone::KIND.signature(), form_id).sub(b"EDID", name.as_bytes())
}

/// The sizes with which the game started. No section of a save has them.
const FIRST: StoreKey<u32> = StoreKey::new("test.first");
/// What a script made, under the number of its tick.
const MADE: StoreKey<FormId> = StoreKey::new("test.made");

struct Script(fn(&mut Change<'_, Event>));

impl SimSystem<Event> for Script {
    fn id(&self) -> SystemId {
        SystemId("test.script")
    }

    fn access(&self) -> Access {
        Access::new().writes(MADE).runs_scripts()
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        (self.0)(change);
    }
}

/// The game of these plugins, in which this script runs in every tick.
fn game(plugins: &[Plugin<'_>], script: fn(&mut Change<'_, Event>)) -> Simulation {
    let plugins = Plugins::new(plugins);
    let mut parts = Parts::of_every_domain();
    parts.kinds.add_changeable::<Stone>();
    parts.stores.push(|start| {
        let forms = start.forms();
        let stones = forms.ids_of::<Stone>();
        let sizes = stones.map(|id| (id, forms.get::<Stone>(id).unwrap().size));
        start.store(FIRST, sizes);
        start.store(MADE, []);
    });
    let setup = Setup {
        systems: vec![Box::new(Script(script))],
        ..setup(&plugins)
    };
    let started = Simulation::of(parts, setup, |plugin| plugins.open(plugin));
    let (game, problems) = started.unwrap();
    assert_eq!(problems, []);
    game
}

const NOTHING: fn(&mut Change<'_, Event>) = |_| ();

/// The save after a tick in which the script ran.
fn saved(plugins: &[Plugin<'_>], script: fn(&mut Change<'_, Event>)) -> SaveFile {
    let mut game = game(plugins, script);
    game.sim_mut().run(1, |_| ());
    game.save().unwrap()
}

fn loaded(plugins: &[Plugin<'_>], save: &SaveFile) -> (Simulation, LoadReport) {
    let mut game = game(plugins, NOTHING);
    let report = game.load(save.clone()).unwrap();
    (game, report)
}

fn size(game: &Simulation, id: FormId) -> u32 {
    let forms = game.sim().world().stores().forms();
    forms.get::<Stone>(id).unwrap().size
}

/// Everything that a load could change.
fn state(game: &Simulation) -> (Vec<u8>, String) {
    let bytes = game.save().unwrap().to_bytes().unwrap();
    (bytes, game.sim().world().hash(Precision::Exact).to_string())
}

#[test]
fn a_changed_form_is_there_after_a_load_and_the_parts_start_from_it() {
    let base = ("Base.esm", &[][..], &[record(7, 3), record(8, 4)][..]);
    let lamps = ("Lamps.esp", &[][..], &[record(7, 5)][..]);
    let mut first = game(&[base, lamps], |change| {
        change.change_form(id(0, 7), stone(30)).unwrap();
        change.change_form(id(1, 7), stone(50)).unwrap();
    });
    let before = first.save().unwrap();
    assert!(before.section(&CHANGED).is_none());
    first.sim_mut().run(1, |_| ());
    let save = first.save().unwrap();

    let (again, report) = loaded(&[base, lamps], &save);
    assert!(report.is_empty(), "{report:?}");
    assert_eq!(again.save().unwrap(), save);
    let (other, report) = loaded(&[lamps, base], &save);
    assert!(report.is_empty(), "{report:?}");
    let ids = [id(1, 7), id(1, 8), id(0, 7)];
    assert_eq!(ids.map(|id| size(&other, id)), [30, 4, 50]);
    let stores = other.sim().world().stores();
    let first = ids.map(|id| *stores.get(FIRST).get(id).unwrap());
    assert_eq!(first, [30, 4, 50]);

    // A save without such a section takes every change back.
    let (mut other, _) = loaded(&[base, lamps], &save);
    other.load(before.clone()).unwrap();
    assert_eq!(size(&other, id(0, 7)), 3);
    assert_eq!(other.save().unwrap(), before);
}

#[test]
fn a_change_of_a_missing_plugin_is_counted_and_comes_back_with_it() {
    let base = ("Base.esm", &[][..], &[record(7, 3)][..]);
    let lamps = ("Lamps.esp", &[][..], &[record(7, 5), record(8, 5)][..]);
    let save = saved(&[base, lamps], |change| {
        change.change_form(id(1, 7), stone(50)).unwrap();
        let beside = Some(id(1, 8));
        let size = 30;
        change
            .change_form(id(0, 7), Stone { size, beside })
            .unwrap();
    });
    let (without, report) = loaded(&[base], &save);
    let lines: Vec<_> = report.lines().collect();
    let told =
        "Lamps.esp is missing: what the save has about 2 of its forms sleeps until it is back";
    assert_eq!(lines, [told]);
    assert_eq!(size(&without, id(0, 7)), 3);
    let (whole, report) = loaded(&[lamps, base], &without.save().unwrap());
    assert!(report.is_empty(), "{report:?}");
    assert_eq!([size(&whole, id(0, 7)), size(&whole, id(1, 7))], [50, 30]);
}

#[test]
fn a_load_says_once_that_a_plugin_changed_what_play_had_changed() {
    let save = saved(&[("Base.esm", &[], &[record(7, 3)])], |change| {
        change.change_form(id(0, 7), stone(30)).unwrap();
    });
    let update = [("Base.esm", &[][..], &[record(7, 4)][..])];
    let (game, report) = loaded(&update, &save);
    let told = "Base.esm:000007 was changed in play, and its plugin has another one now: the change of play stays";
    assert_eq!(report.lines().collect::<Vec<_>>(), [told]);
    assert_eq!(size(&game, id(0, 7)), 30);
    let (game, report) = loaded(&update, &game.save().unwrap());
    assert!(report.is_empty(), "{report:?}");
    assert_eq!(size(&game, id(0, 7)), 30);
}

#[test]
fn a_number_that_only_a_change_names_is_not_given_again() {
    let base = [("Base.esm", &[][..], &[record(7, 3)][..])];
    let makes: fn(&mut Change<'_, Event>) = |change| {
        let made = change.make(stone(1)).unwrap();
        change.write(MADE).insert(id(0, 0), made);
    };
    let names = saved(&base, |change| {
        let beside = Some(change.make(stone(1)).unwrap());
        let size = 30;
        change
            .change_form(id(0, 7), Stone { size, beside })
            .unwrap();
    });
    for (save, number) in [(names, 1), (saved(&base, makes), 0)] {
        let mut game = game(&base, makes);
        game.load(save).unwrap();
        game.sim_mut().run(1, |_| ());
        let made = game.sim().world().stores().get(MADE).get(id(0, 0)).copied();
        assert_eq!(made, Some(id(255, number)));
    }
}

#[test]
fn changes_that_nobody_can_read_are_kept_and_told() {
    let base = [("Base.esm", &[][..], &[record(7, 3)][..])];
    let save = saved(&base, |change| {
        change.change_form(id(0, 7), stone(30)).unwrap();
    });
    // This game has no stones.
    let mut other = crate::testing::simulation(&Plugins::new(&base));
    let report = other.load(save.clone()).unwrap();
    let told = "no part of this program can read what play changed of the DEBR forms, which is kept as it is";
    assert_eq!(report.lines().collect::<Vec<_>>(), [told]);
    let kept = other.save().unwrap();
    assert_eq!(kept.section(&CHANGED), save.section(&CHANGED));
}

#[test]
fn a_game_goes_on_without_damaged_changes_and_keeps_their_bytes() {
    let base = [("Base.esm", &[][..], &[record(7, 3)][..])];
    let mut save = saved(&base, |change| {
        change.change_form(id(0, 7), stone(30)).unwrap();
    });
    let section = save.section(&CHANGED).unwrap();
    let bytes = section.body()[..section.body().len() - 1].to_vec();
    save.insert(Section::new(CHANGED, 1, bytes.clone()));

    let mut game = game(&base, NOTHING);
    let before = state(&game);
    let refused = SaveError::Damaged {
        part: Part::Section(CHANGED),
        damage: Damage::Short,
    };
    assert_eq!(game.load(save.clone()), Err(refused));
    assert_eq!(state(&game), before);
    assert!(game.can_load_without(&CHANGED));
    let report = game.load_without(save, &[CHANGED]).unwrap();
    assert_eq!(report.left_out, [CHANGED]);
    assert_eq!(size(&game, id(0, 7)), 3);
    // The next save is one that was played without the changes, so it needs nobody's consent.
    let next = game.save().unwrap();
    assert!(game.load(next).unwrap().is_empty());
    assert_eq!(game.save().unwrap().left_out().unwrap()[0].body(), bytes);
}
