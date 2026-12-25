// SPDX-License-Identifier: GPL-3.0-only

//! Saves of older programs, in a game whose made-up parts write version 3 of their sections.

use nvsim_core::Precision;
use nvsim_save::{SaveFile, SaveSection, Section, SectionId};

use crate::Simulation;
use crate::made_up::{Counts, HINTS, TASKS, counted, counting, older};
use crate::testing::two_places;

const HINTS_ID: SectionId = Counts::<HINTS>::ID;
const TASKS_ID: SectionId = Counts::<TASKS>::ID;

/// A save after 5 ticks whose hints are the bytes of this older version.
fn saved_with(version: u32, body: Vec<u8>) -> SaveFile {
    let mut save = counting(&two_places(), 5).save().unwrap();
    save.insert(Section::new(HINTS_ID, version, body));
    save
}

/// Everything that a load could change.
fn state(game: &Simulation) -> (Vec<u8>, String) {
    let bytes = game.save().unwrap().to_bytes().unwrap();
    (bytes, game.sim().world().hash(Precision::Exact).to_string())
}

#[test]
fn an_older_section_is_brought_up_and_the_load_says_from_which_version() {
    for version in [1, 2] {
        // One of the forms is of a plugin that is not there. It comes through the steps too, and sleeps.
        let counts = [("Base.esm", 0x10, 9), ("Lamps.esp", 0x20, 4)];
        let save = saved_with(version, older(version, &counts));
        let mut game = counting(&two_places(), 2);
        let report = game.load(save).unwrap();
        assert_eq!(report.brought_up, [(HINTS_ID, version)].into());
        assert_eq!(report.missing.values().copied().collect::<Vec<_>>(), [1]);
        let line = format!("the section `hints` was brought up from version {version}");
        assert_eq!(report.lines().last(), Some(line));
        assert_eq!(counted(&game), (Some(9), Some(5)));

        // The next save has the present version, and what sleeps is in it.
        let save = game.save().unwrap();
        assert_eq!(save.section(&HINTS_ID).unwrap().version(), 3);
        let report = game.load(save).unwrap();
        assert_eq!((report.brought_up.len(), report.missing.len()), (0, 1));
    }
}

#[test]
fn a_chain_that_fails_in_its_last_step_leaves_everything_as_it_was() {
    let mut game = counting(&two_places(), 2);
    let before = state(&game);
    // The first step reads it. The second one refuses the last count, when it has written the others.
    let bytes = older(1, &[("Base.esm", 0x10, 9), ("Lamps.esp", 0x20, 0)]);
    let save = saved_with(1, bytes.clone());
    let error = game.load(save.clone()).unwrap_err().to_string();
    let told =
        "the section `hints` of the save cannot be read: Lamps.esp:000020 is counted zero times";
    assert!(error.starts_with(told), "{error}");
    assert_eq!(state(&game), before);

    // It is left out like any other damaged section, and kept as the older program wrote it.
    let report = game.load_without(save, &[HINTS_ID]).unwrap();
    assert_eq!(report.left_out, [HINTS_ID]);
    assert!(report.brought_up.is_empty(), "{report:?}");
    assert_eq!(counted(&game), (None, Some(5)));
    let kept = game.save().unwrap().left_out().unwrap();
    assert_eq!((kept[0].version(), kept[0].body()), (1, &bytes[..]));
}

#[test]
fn a_part_that_cannot_start_empty_needs_the_whole_chain() {
    let mut game = counting(&two_places(), 2);
    let before = state(&game);
    let mut save = counting(&two_places(), 5).save().unwrap();
    let bytes = older(1, &[("Base.esm", 0x10, 0)]);
    save.insert(Section::new(TASKS_ID, 1, bytes));
    game.load_without(save.clone(), &[TASKS_ID]).unwrap_err();
    assert_eq!(state(&game), before);
    let bytes = older(1, &[("Base.esm", 0x10, 1)]);
    save.insert(Section::new(TASKS_ID, 1, bytes));
    game.load(save).unwrap();
    assert_eq!(counted(&game), (Some(5), Some(1)));
}
