// SPDX-License-Identifier: GPL-3.0-only

//! Saves of which a section is damaged, in a game with two made-up parts: it can go on without the hints and not
//! without the tasks.

use nvsim_core::{Answer, Precision};
use nvsim_save::{Damage, Part, SaveError, SaveFile, SaveSection, Section, SectionId};
use nvsim_testkit::{Plugins, id};
use nvsim_world::WorldSection;

use crate::made_up::{Counts, HINTS, TASKS, counted, counting};
use crate::testing::{lab, two_places};
use crate::{LoadReport, Simulation};

const HINTS_ID: SectionId = Counts::<HINTS>::ID;
const TASKS_ID: SectionId = Counts::<TASKS>::ID;
const WEATHER: SectionId = SectionId::new("weather-of-a-mod");

/// The file of a game after 5 ticks, with a section that nobody knows.
fn played() -> SaveFile {
    let mut save = counting(&two_places(), 5).save().unwrap();
    save.insert(Section::new(WEATHER, 1, b"rain".to_vec()));
    save
}

/// The file with one changed bit in the body of this section.
fn spoiled(save: &SaveFile, id: &SectionId) -> Vec<u8> {
    let mut bytes = save.to_bytes().unwrap();
    spoil(&mut bytes, save, id);
    bytes
}

/// Changes one bit in the body of this section in the file of this save.
fn spoil(bytes: &mut [u8], save: &SaveFile, id: &SectionId) {
    let after = save.sections().skip_while(|section| section.owner() != id);
    let after: usize = after.map(|section| section.body().len()).sum();
    let at = bytes.len() - after;
    bytes[at] ^= 1;
}

/// The save in which this section has a right digest and one byte too many.
fn too_long(save: &SaveFile, id: &SectionId) -> SaveFile {
    let mut save = save.clone();
    let section = save.section(id).unwrap();
    let body = [section.body(), &[0]].concat();
    save.insert(Section::new(id.clone(), section.version(), body));
    save
}

/// Reads the file and goes on from it, both without these sections when they are damaged.
fn load(
    game: &mut Simulation,
    file: &[u8],
    without: &[SectionId],
) -> Result<LoadReport, SaveError> {
    game.load_without(SaveFile::read_without(file, without)?, without)
}

/// The section that the error is about, and what is wrong with it.
fn refused(done: Result<LoadReport, SaveError>) -> (SectionId, Damage) {
    match done {
        Err(SaveError::Damaged {
            part: Part::Section(id),
            damage,
        }) => (id, damage),
        other => panic!("{other:?}"),
    }
}

/// Everything that a load could change.
fn state(game: &Simulation) -> (Vec<u8>, String) {
    let bytes = game.save().unwrap().to_bytes().unwrap();
    (bytes, game.sim().world().hash(Precision::Exact).to_string())
}

#[test]
fn a_damaged_section_is_left_out_when_its_part_can_start_empty() {
    let save = played();
    let mut game = counting(&two_places(), 2);
    let before = state(&game);
    let file = spoiled(&save, &HINTS_ID);
    // First it is refused by its name.
    let refusal = refused(load(&mut game, &file, &[]));
    assert_eq!(refusal, (HINTS_ID, Damage::Digest));
    assert_eq!(state(&game), before);
    assert!(game.can_load_without(&HINTS_ID));

    let report = load(&mut game, &file, &[HINTS_ID]).unwrap();
    assert_eq!(report.left_out, [HINTS_ID]);
    assert_eq!(report.unknown, [WEATHER], "the damaged one is not unknown");
    let line = report.lines().next().unwrap();
    let told =
        "the section `hints` is damaged: the game goes on without it, and its bytes are kept";
    assert_eq!(line, told);
    assert_eq!(counted(&game), (None, Some(5)));

    // The bytes are in every later save, beside what was played since, and no later load asks again.
    let damaged = {
        let mut body = save.section(&HINTS_ID).unwrap().body().to_vec();
        body[0] ^= 1;
        body
    };
    for ticks in 1..3 {
        game.sim_mut().run(1, |_| ());
        let file = game.save().unwrap().to_bytes().unwrap();
        let kept = SaveFile::read(&file).unwrap().left_out().unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].owner(), kept[0].body()), (&HINTS_ID, &damaged[..]));
        game = counting(&two_places(), 0);
        let report = load(&mut game, &file, &[]).unwrap();
        assert_eq!(report.left_out, []);
        assert_eq!(counted(&game), (Some(ticks), Some(5 + ticks)));
    }
    // Until somebody cleans up.
    let mut clean = game.save().unwrap();
    clean.take(&SectionId::DAMAGED).unwrap();
    game.load(clean).unwrap();
    assert_eq!(game.save().unwrap().section(&SectionId::DAMAGED), None);
}

#[test]
fn a_section_that_its_part_cannot_read_is_left_out_like_one_with_a_wrong_digest() {
    let save = played();
    let mut game = counting(&two_places(), 2);
    let long = too_long(&save, &HINTS_ID);
    let refusal = refused(game.load(long.clone()));
    assert_eq!(refusal, (HINTS_ID, Damage::TooMuch(1)));
    let report = game.load_without(long, &[HINTS_ID]).unwrap();
    assert_eq!(report.left_out, [HINTS_ID]);
    assert_eq!(counted(&game), (None, Some(5)));
    let kept = game.save().unwrap().left_out().unwrap();
    let body = save.section(&HINTS_ID).unwrap().body().len() + 1;
    assert_eq!((kept.len(), kept[0].body().len()), (1, body));
}

#[test]
fn a_part_that_cannot_start_empty_refuses_the_save_whoever_asks() {
    let save = played();
    let mut game = counting(&two_places(), 2);
    let before = state(&game);
    for id in [SectionId::CORE, TASKS_ID, WorldSection::ID] {
        assert!(!game.can_load_without(&id));
        let without = [id.clone(), HINTS_ID];
        let refusal = refused(load(&mut game, &spoiled(&save, &id), &without));
        assert_eq!(refusal, (id.clone(), Damage::Digest));
        let long = too_long(&save, &id);
        let refusal = refused(game.load_without(long, &without));
        assert_eq!(refusal, (id.clone(), Damage::TooMuch(1)));
        assert_eq!(state(&game), before);
    }
    // A section of a newer program is not damaged, so it is not left out.
    let mut newer = save.clone();
    let body = save.section(&HINTS_ID).unwrap().body().to_vec();
    newer.insert(Section::new(HINTS_ID, 99, body));
    let error = game.load_without(newer, &[HINTS_ID]).unwrap_err();
    assert!(matches!(error, SaveError::Version { .. }), "{error}");
    assert_eq!(state(&game), before);
}

#[test]
fn a_whole_section_is_loaded_also_when_it_could_be_left_out() {
    let mut game = counting(&two_places(), 2);
    let file = played().to_bytes().unwrap();
    let everything = [HINTS_ID, TASKS_ID, SectionId::CORE, WEATHER];
    let report = load(&mut game, &file, &everything).unwrap();
    assert_eq!(report.left_out, []);
    assert_eq!(counted(&game), (Some(5), Some(5)));
}

#[test]
fn a_damaged_section_of_a_part_that_is_not_here_waits_for_that_part() {
    // This program has neither the hints nor the tasks, and both are damaged.
    let save = played();
    let mut other = crate::testing::simulation(&two_places());
    let mut file = spoiled(&save, &HINTS_ID);
    let without = [HINTS_ID, TASKS_ID];
    spoil(&mut file, &save, &TASKS_ID);
    assert_eq!(refused(load(&mut other, &file, &[])).0, HINTS_ID);
    assert!(without.iter().all(|id| other.can_load_without(id)));
    let report = load(&mut other, &file, &without).unwrap();
    assert_eq!(report.left_out, without);
    // The next load of this program has nothing to say about them.
    let save = other.save().unwrap();
    let report = other.load(save.clone()).unwrap();
    assert_eq!((report.left_out, report.unknown), (vec![], vec![WEATHER]));

    // The program that has the parts asks about the first and refuses for the second.
    let mut game = counting(&two_places(), 2);
    assert_eq!(refused(game.load(save.clone())).0, HINTS_ID);
    let refusal = refused(game.load_without(save, &without));
    assert_eq!(refusal, (TASKS_ID, Damage::Digest));
}

#[test]
fn an_id_that_a_damaged_section_could_name_is_not_free() {
    let mut game = counting(
        &Plugins::new(&[(
            "Base.esm",
            &[],
            &[
                crate::testing::room(),
                nvsim_testkit::object(7),
                nvsim_testkit::placed(0x10, 7, [1.0; 3]),
            ],
        )]),
        0,
    );
    let mut save = game.save().unwrap();
    // The numbers 0 to 4 are spent, and nothing in the save names a form of them.
    let core = save.section(&SectionId::CORE).unwrap();
    let body = core.body().strip_suffix(&[0; 8]).unwrap();
    let spent: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0];
    let core = Section::new(SectionId::CORE, core.version(), [body, spent].concat());
    save.insert(core);
    for (save, number) in [(save.clone(), 0), (too_long(&save, &HINTS_ID), 5)] {
        game.load_without(save, &[HINTS_ID]).unwrap();
        lab::send(&mut game, 1, lab::made(id(0, 7), [1.0; 3]));
        game.sim_mut().run(1, |stepped| {
            let Answer::Applied { created, .. } = stepped.report.answers[0].answer else {
                panic!("{:?}", stepped.report)
            };
            assert_eq!(created, Some(id(255, number)));
        });
    }
}
