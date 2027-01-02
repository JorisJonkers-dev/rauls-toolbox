// SPDX-License-Identifier: GPL-3.0-only

//! The quests of the plugins in a game, part 1 of #793: they go into `nvsim-quests` when a game begins or is
//! loaded, and those that start with the game run. Made-up plugins from the testkit only, and no text of a quest
//! or a note in a test.
//!
//! The claims are those of `specs/quests/stages-and-objectives.md`: C2 (Start Game Enabled runs from the start of
//! a new game and in a saved game that did not hold the quest), C4 (a quest the save has not met takes its marks
//! from the plugin, also when the save is old) and C5 (a stage starts a quest); and those of
//! `specs/records/record-winner.md`: C1 (the later plugin counts), C2 (the version counts as a whole) and C6 (a
//! deleted version hides the record). Who a reward is for is P9 and P17 of `docs/design/README.md`.

mod place;

use nvdata_resolve::{FormId, PluginKey};
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{CommandSource, EventSeq, PeerId};
use nvsim_game::Event;
use nvsim_quests::commands::{player, set_stage};
use nvsim_quests::stores::progress::QUESTS;
use nvsim_quests::{Mark, Progress, QuestCommand, Seat};
use nvsim_save::SectionId;
use nvsim_script::ScriptEvent;
use nvsim_testkit::records::{quest, stage};
use nvsim_testkit::script::{Arg, On, Script};
use nvsim_testkit::village::{call, functions};
use nvsim_testkit::{Plugins, id, object};
use place::Played;

/// The quests of these tests, and a quest that only the second plugin has.
const STARTS: u32 = 0x40;
const WAITS: u32 = 0x41;
const GONE: u32 = 0x42;
/// Two characters that play, and the message that a stage shows. They are forms without text.
const ANN: u32 = 0x50;
const BOB: u32 = 0x51;
const MESSAGE: u32 = 0x52;

/// A game of these plugins, with the functions that the scripts of the tests call.
fn game(plugins: &Plugins) -> Played {
    Played::start(plugins, functions())
}

/// How far a quest is in a game. One the game has not met is as its plugin has it.
fn progress(game: &Played, quest: FormId) -> Progress {
    let quests = game.stores().get(QUESTS);
    quests.get(quest).cloned().unwrap_or_default()
}

/// Sets a stage of a quest of the first plugin, and says what was refused.
fn sets(game: &mut Played, quest: u32, number: i16) -> Vec<String> {
    let command = set_stage::Command {
        quest: id(0, quest),
        stage: number,
        acting: None,
    };
    game.send(CommandSource::Lab, QuestCommand::from(command));
    game.tick()
}

#[test]
fn a_quest_that_starts_with_the_game_runs_and_another_waits_for_a_stage() {
    // Three stages each. The first has Start Game Enabled (claim C2), the second does not.
    let starts = stage(stage(stage(quest(STARTS, true), 10), 20), 30);
    let waits = stage(stage(stage(quest(WAITS, false), 10), 20), 30);
    let plugins = Plugins::new(&[("Base.esm", &[][..], &[starts, waits][..])]);
    let mut game = game(&plugins);
    let now = progress(&game, id(0, STARTS));
    assert!(now.marks.has(Mark::Running) && now.marks.has(Mark::StartsAtReset));
    assert_eq!(now.stage(), None, "no stage is reached yet");
    assert_eq!(
        game.stores().get(QUESTS).get(id(0, WAITS)),
        None,
        "the game has not met it"
    );
    // A stage starts the one that waits (claim C5).
    assert_eq!(sets(&mut game, WAITS, 10), Vec::<String>::new());
    let now = progress(&game, id(0, WAITS));
    assert!(now.is_running());
    assert_eq!(now.stage(), Some(10));
}

#[test]
fn a_later_plugin_changes_a_quest_and_one_that_is_deleted_is_gone() {
    // The second plugin holds the first quest as a whole (claims C1 and C2 of record-winner.md): it does not start
    // with the game, and it has one stage instead of three. A record marked deleted hides the second quest (C6).
    let first = stage(stage(stage(quest(STARTS, true), 10), 20), 30);
    let later = stage(quest(STARTS, false), 10);
    let mut deleted = RecordSpec::new(b"QUST", GONE);
    deleted.flags = 0x20;
    let plugins = Plugins::new(&[
        ("Base.esm", &[][..], &[first, quest(GONE, true)][..]),
        ("Mod.esp", &["Base.esm"][..], &[later, deleted][..]),
    ]);
    let mut game = game(&plugins);
    assert_eq!(
        game.stores().get(QUESTS).len(),
        0,
        "the later plugin says the quest does not start"
    );
    // The later version is the whole quest: a stage of the first plugin is not there.
    let refused = sets(&mut game, STARTS, 20);
    assert!(refused[0].contains("has no stage 20"), "{refused:?}");
    assert_eq!(sets(&mut game, STARTS, 10), Vec::<String>::new());
    assert!(
        progress(&game, id(0, STARTS)).is_running(),
        "a stage starts it"
    );
    // The deleted quest is gone: no form, and a command that names it is refused.
    assert_eq!(game.stores().forms().kind(id(0, GONE)), None);
    let refused = sets(&mut game, GONE, 10);
    assert!(refused[0].contains("there is no quest"), "{refused:?}");
}

#[test]
fn a_save_in_the_middle_loaded_again_gives_the_same() {
    let starts = stage(stage(stage(quest(STARTS, true), 10), 20), 30);
    let plugins = Plugins::new(&[("Base.esm", &[][..], &[starts][..])]);
    let mut first = game(&plugins);
    assert_eq!(sets(&mut first, STARTS, 10), Vec::<String>::new());
    first.ticks(2);
    let digests = first.digests();
    let mut second = first.loaded(game(&plugins));
    assert_eq!(second.digests(), digests, "the same state after the load");
    first.ticks(3);
    second.ticks(3);
    assert_eq!(second.digests(), first.digests(), "and the same after");
}

#[test]
fn a_save_from_before_the_quests_loads_them_as_they_begin() {
    // A save without the section `quests`, as a program that did not keep it would write one. A quest the save has
    // not met takes its marks from the plugin, also when the save is old (claim C4, with C2).
    let starts = stage(quest(STARTS, true), 10);
    let plugins = Plugins::new(&[("Base.esm", &[][..], &[starts][..])]);
    let mut played = game(&plugins);
    played.ticks(2);
    let mut save = played.game.save().unwrap();
    save.take(&SectionId::new("quests"));
    let mut again = game(&plugins);
    again.game.load(save).unwrap();
    let now = progress(&again, id(0, STARTS));
    assert!(now.is_running(), "it begins as its plugin has it");
    assert_eq!(now.stage(), None);
}

#[test]
fn a_quest_whose_plugin_is_gone_is_left_out_and_named() {
    // A new record of the second plugin carries its own slot in the top byte of its id, as the file stores it.
    let own = stage(quest(0x0100_0000 | GONE, true), 10);
    let two = Plugins::new(&[
        ("Base.esm", &[][..], &[quest(STARTS, true)][..]),
        ("Mod.esp", &["Base.esm"][..], &[own][..]),
    ]);
    let mut whole = game(&two);
    let command = set_stage::Command {
        quest: id(1, GONE),
        stage: 10,
        acting: None,
    };
    whole.lab(QuestCommand::from(command));
    let save = whole.game.save().unwrap();

    // Without the plugin the quest is left out of the game, and the load names the plugin with its number.
    let base = Plugins::new(&[("Base.esm", &[][..], &[quest(STARTS, true)][..])]);
    let mut without = game(&base);
    let report = without.game.load(save).unwrap();
    let keys: Vec<_> = without
        .stores()
        .get(QUESTS)
        .iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(keys, [id(0, STARTS)]);
    let gone = PluginKey::new("Mod.esp").unwrap();
    assert_eq!(report.missing.get(&gone), Some(&1));

    // It sleeps in the save, and comes back with what it had when the plugin is back.
    let slept = without.game.save().unwrap();
    let mut back = game(&two);
    back.game.load(slept).unwrap();
    assert_eq!(progress(&back, id(1, GONE)).stage(), Some(10));
}

#[test]
fn two_players_a_stage_counts_for_both() {
    // A quest is shared: what the entry of a stage gives goes to everyone who is here (P9 and P17 of
    // docs/design/README.md), so the message of the entry goes to both players.
    let message = RecordSpec::new(b"MESG", MESSAGE);
    let greets = Script::new().result([call(
        On::Own,
        "ShowMessage",
        &[Arg::Ref(On::Form(MESSAGE)), Arg::Float(1.5)],
    )]);
    let starts = greets.add_to(stage(quest(STARTS, true), 10));
    let records = [starts, message, object(ANN), object(BOB)];
    let plugins = Plugins::new(&[("Base.esm", &[][..], &records[..])]);
    let mut game = game(&plugins);
    for (character, seat) in [(ANN, Seat::Here), (BOB, Seat::Peer(PeerId(2)))] {
        let command = player::Command {
            character: id(0, character),
            seat: Some(seat),
        };
        game.lab(QuestCommand::from(command));
    }
    assert_eq!(sets(&mut game, STARTS, 10), Vec::<String>::new());
    let events = game.game.sim().world().events().since(EventSeq(0)).unwrap();
    let shown: Vec<_> = events
        .filter_map(|record| match &record.event {
            Event::Script(ScriptEvent::MessageShown(shown)) => Some(shown),
            _ => None,
        })
        .collect();
    assert_eq!(shown.len(), 1, "one message from the one entry");
    assert_eq!(shown[0].to, [id(0, ANN), id(0, BOB)]);
    assert_eq!(shown[0].message, id(0, MESSAGE));
}
