// SPDX-License-Identifier: GPL-3.0-only

//! What becomes of the data of a mod when another one with its id comes: a newer version, an older one
//! or one from somewhere else.

use nvengine_codemod::{Disabled, ModStatus};
use nvsim_moddata::{Place, SECTION, kept};
use nvsim_save::SaveFile;
use nvsim_script::Value;
use nvsim_testkit::id as form;

use crate::data::{Game, Start, VALUES, keeps};
use crate::made_up::{Files, MadeUpRuntime, id, manifest};

/// Keeps a number, and a text about a form.
const FIRST: &[u8] = b"[Keep]\ncall SetModDataInt visits input\ncall SetModDataText mood calm 16";

/// What the third version declares: `visits` has another name.
const LATER: &str = "count = { kind = \"int\" }\nwords = { kind = \"text\" }\n\
                     mood = { kind = \"text\", each = \"form\" }\n";
const THIRD: &str = "[Read]\ncall ModDataInt count\ncall ModDataText mood 16\n[migrate]\n";
const MOVES: &str = "take visits count\ntake mood mood";

fn first() -> Files<'static> {
    (keeps("made-up", 1, VALUES, ""), FIRST)
}

/// A save in which the first version kept the number 5 and a text about the form 0x10 of the first
/// plugin.
pub fn played(plugins: &[&str]) -> Vec<u8> {
    let profile = [first()];
    let mut game = Game::start(&Start {
        plugins,
        ..Start::of(&profile)
    });
    assert_eq!(game.open(&[]), []);
    game.tick(&[("made-up:Keep", Value::Int(5))]);
    game.tick(&[]);
    assert_eq!(game.visits("made-up"), Some(5));
    game.save()
}

/// The part of a save with the data of the mods.
fn data(save: &[u8]) -> Vec<u8> {
    let save = SaveFile::read(save).unwrap();
    save.section(&SECTION).unwrap().body().to_vec()
}

pub fn why(game: &Game) -> String {
    match game.status("made-up") {
        ModStatus::Disabled(Disabled::Data(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_update_two_schemas_ahead_migrates_once() {
    let save = played(&["Base.esm"]);
    let program = format!("{THIRD}remember\n{MOVES}\nadd game words new");
    let profile = [(keeps("made-up", 3, LATER, ""), program.as_bytes())];
    let mut game = Game::start(&Start::of(&profile));
    game.load(&save);
    assert_eq!(game.open(&[]), []);
    assert_eq!(
        game.saw(),
        [
            "made-up: migrates from 1: game visits Int(5), 0 mood Text(\"calm\")",
            "made-up: remembers 1",
        ]
    );
    // It works on a copy: the game has the old data until the first tick.
    assert_eq!(data(&game.save()), data(&save));
    // Until then it does not see its data: that is still of the old schema.
    let read = ("made-up:Read", Value::Int(0));
    for loaded in [false, true] {
        if loaded {
            // A second time there is nothing to do.
            let save = game.save();
            game = Game::start(&Start::of(&profile));
            game.load(&save);
            assert_eq!(game.open(&[]), []);
        }
        game.tick(&[]);
        game.saw();
        game.tick(std::slice::from_ref(&read));
        let sees = [
            "made-up: ModDataInt = Int(5)",
            "made-up: ModDataText = Text(\"calm\")",
        ];
        assert_eq!(game.saw(), sees, "{loaded}");
    }
    let kept = kept(game.sim.sim().world().stores());
    let data = kept.of(&id("made-up")).unwrap();
    assert_eq!((data.schema().version(), data.used().values), (3, 3));
}

#[test]
fn what_the_old_version_had_sent_is_migrated_too() {
    let mut game = Game::start(&Start::of(&[first()]));
    game.load(&played(&["Base.esm"]));
    assert_eq!(game.open(&[]), []);
    // The command waits for the next tick when the game is saved.
    game.tick(&[("made-up:Keep", Value::Int(6))]);
    let save = game.save();

    let program = format!("{THIRD}{MOVES}");
    let profile = [(keeps("made-up", 3, LATER, ""), program.as_bytes())];
    let mut game = Game::start(&Start::of(&profile));
    game.load(&save);
    assert_eq!(game.open(&[]), []);
    assert!(game.saw()[0].contains("visits Int(6)"));
    // Somebody saves again before the first tick, so the command that brings the new data waits.
    let save = game.save();
    let mut game = Game::start(&Start::of(&profile));
    game.load(&save);
    assert_eq!(game.open(&[]), []);
    game.tick(&[]);
    assert_eq!(game.status("made-up"), ModStatus::Running);
    game.saw();
    game.tick(&[("made-up:Read", Value::Int(0))]);
    assert_eq!(game.saw()[0], "made-up: ModDataInt = Int(6)");
}

#[test]
fn the_data_of_a_form_that_is_gone_is_migrated_with_the_rest() {
    let save = played(&["Lost.esp", "Base.esm"]);
    let program = format!("{THIRD}{MOVES}");
    let profile = [(keeps("made-up", 3, LATER, ""), program.as_bytes())];
    let mut game = Game::start(&Start::of(&profile));
    game.load(&save);
    assert_eq!(game.open(&[]), []);
    assert!(game.saw()[0].contains("0 mood Text(\"calm\")"));
    game.tick(&[]);

    let save = game.save();
    let mut back = Game::start(&Start {
        plugins: &["Base.esm", "Lost.esp"],
        ..Start::of(&profile)
    });
    back.load(&save);
    let kept = kept(back.sim.sim().world().stores());
    let values = kept.of(&id("made-up")).unwrap().values();
    assert!(values[&Place::Form(form(1, 0x10))].contains_key("mood"));
}

#[test]
fn a_migration_calls_no_other_mod_because_that_one_may_still_have_old_data() {
    let program = format!("[migrate]\ncall other:Read 0\n{MOVES}");
    let needs = "[depends]\nother = \"1.0\"\n";
    let profile = [
        (keeps("other", 1, VALUES, ""), FIRST),
        (keeps("made-up", 3, LATER, needs), program.as_bytes()),
    ];
    let mut game = Game::start(&Start::of(&profile));
    game.load(&played(&["Base.esm"]));
    assert_eq!(game.open(&[]), []);
    let refused = "made-up: refused: a function of another mod cannot run here";
    assert_eq!(game.saw()[1..], [refused]);
    // It went on without, and has its data.
    game.tick(&[]);
    assert_eq!(game.status("made-up"), ModStatus::Running);
}

#[test]
fn an_older_version_of_the_mod_does_not_run_and_changes_nothing() {
    let program = format!("{THIRD}{MOVES}");
    let mut game = Game::start(&Start::of(&[(
        keeps("made-up", 3, LATER, ""),
        program.as_bytes(),
    )]));
    game.load(&played(&["Base.esm"]));
    assert_eq!(game.open(&[]), []);
    game.tick(&[]);
    let save = game.save();

    let mut older = Game::start(&Start::of(&[first()]));
    older.load(&save);
    assert_eq!(older.open(&[]), []);
    assert_eq!(
        why(&older),
        "the data in the game has version 3, and the mod has version 1"
    );
    older.tick(&[("made-up:Keep", Value::Int(9))]);
    assert_eq!(older.saw(), [""; 0]);
    assert_eq!(data(&older.save()), data(&save));
}

#[test]
fn another_mod_under_the_same_id_gets_the_data_only_when_the_player_agrees() {
    let save = played(&["Base.esm"]);
    let program = format!("{THIRD}{MOVES}");
    let first = [first()];
    let later = [(keeps("made-up", 3, LATER, ""), program.as_bytes())];
    for (profile, name) in [(&first[..], "visits"), (&later[..], "count")] {
        let start = Start {
            came_from: "else\u{7}where",
            ..Start::of(profile)
        };
        let mut game = Game::start(&start);
        game.load(&save);
        let asks = game.open(&[]);
        assert_eq!(
            asks[0].to_string(),
            "this game has data of the mod `made-up` 1.0.0 from `a page`, and the mod `made-up` 1.0.0 that is \
             installed is from `else\u{FFFD}where`; it gets the data only when you agree, and does not run otherwise"
        );
        assert_eq!((asks.len(), game.saw().len()), (1, 0));
        // Without a yes the mod does not run, and what is kept waits for the right one.
        let mut refused = Game::start(&start);
        refused.load(&save);
        assert_eq!(refused.open(&["another"]), asks);
        refused.tick(&[("made-up:Keep", Value::Int(9))]);
        assert!(why(&refused).contains("nobody agreed"), "{}", why(&refused));
        assert_eq!(data(&refused.save()), data(&save));

        assert_eq!(game.open(&["made-up"]), []);
        game.tick(&[]);
        assert_eq!(game.status("made-up"), ModStatus::Running);
        let kept = kept(game.sim.sim().world().stores());
        let count = kept.get(&id("made-up"), None, name).unwrap();
        assert_eq!(count, Some(&nvsim_moddata::DataValue::Int(5)));
        // It is of that mod now, so the first one is asked about from here on.
        let mut before = Game::start(&Start::of(&first));
        before.load(&game.save());
        assert_eq!(before.open(&[]).len(), 1);
    }
}

#[test]
fn the_player_can_remove_what_a_mod_left_behind_and_not_what_a_mod_uses() {
    let save = played(&["Base.esm"]);
    let left = "the mod `made-up` from `a page`, version `1.0.0`, keeps 2 values in 22 bytes; forms that this \
                game has: 1, forms that are not there now: 0";
    // The mod is not there any more.
    let another = [(keeps("another", 1, VALUES, ""), FIRST)];
    let mut without = Game::start(&Start::of(&another));
    without.load(&save);
    assert_eq!(without.open(&[]), []);
    assert_eq!(without.clean_up("made-up", 1), left);
    // The command waits in a save like any other.
    let saved = without.save();
    let mut without = Game::start(&Start::of(&another));
    without.load(&saved);
    assert_eq!(without.open(&[]), []);
    without.tick(&[]);
    let kept_now = kept(without.sim.sim().world().stores());
    assert_eq!(kept_now.of(&id("made-up")), None);
    assert!(kept_now.of(&id("another")).is_some());
    let none = "this game has no data of the mod `made-up`";
    assert_eq!(without.clean_up("made-up", 2), none);

    // It is there and runs.
    let first = [first()];
    let mut runs = Game::start(&Start::of(&first));
    runs.load(&save);
    let uses = "the mod `made-up` runs and uses its data, so nothing was removed; take the mod out of \
                the profile first";
    assert_eq!(runs.clean_up("made-up", 1), uses);
    assert_eq!(runs.open(&[]), []);
    runs.tick(&[]);
    assert_eq!(runs.clean_up("made-up", 1), uses);

    // Another one has its id: the player does not want that data, and it starts with none.
    let mut other = Game::start(&Start {
        came_from: "elsewhere",
        ..Start::of(&first)
    });
    other.load(&save);
    assert_eq!(other.open(&[]).len(), 1);
    assert_eq!(other.clean_up("made-up", 1), left);
    assert_eq!(other.open(&[]), []);
    other.tick(&[]);
    assert_eq!(other.status("made-up"), ModStatus::Running);
    let kept_now = kept(other.sim.sim().world().stores());
    let data = kept_now.of(&id("made-up")).unwrap();
    assert_eq!(
        (data.used().values, &*data.came_from().source),
        (0, "elsewhere")
    );
}

/// Ways to give what cannot be kept: the steps of `[migrate]` and the words for it.
const SPOILED: [(&str, &str); 7] = [
    (
        "add game other 1",
        "the mod declared no data with the name `other`",
    ),
    (
        "add game count one",
        "`count` is a whole number, and not a text",
    ),
    (
        "add 0 count 1",
        "`count` is one value for the game, and a form was named",
    ),
    ("add 1 mood calm", "nothing had the number 1"),
    ("add game count nothing", "`count` has no value"),
    (
        "add game count 1\nadd game count 2",
        "the data `count` is there twice",
    ),
    (
        "add game words xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        "the mod can keep 60 bytes, and no more",
    ),
];

#[test]
fn a_migration_that_gives_what_cannot_be_kept_leaves_the_game_as_it_was() {
    let save = played(&["Base.esm"]);
    for (steps, words) in SPOILED {
        let game = failed(&save, steps, false);
        let expected = format!(
            "it is of version 1 and not 3, and what `migrate` gave cannot be kept: {words}"
        );
        let why = why(&game).replace("what `migrate` gave cannot be kept: what", "what");
        assert!(expected.ends_with(&why) || why == expected, "{why}");
    }
}

/// A game with the third version of the mod, which fails to migrate with these steps, and with a mod
/// that needs it. The data is as it was, and neither of the two runs.
pub fn failed(save: &[u8], steps: &str, lax: bool) -> Game {
    let program = format!("[Keep]\nremember\n[migrate]\n{steps}");
    let needs = "[depends]\nmade-up = \"1.0\"\n";
    let profile = [
        (keeps("made-up", 3, LATER, ""), program.as_bytes()),
        (manifest("uses", needs), &b""[..]),
        (keeps("other", 1, VALUES, ""), FIRST),
    ];
    let mut runtime = MadeUpRuntime {
        lax,
        ..MadeUpRuntime::default()
    };
    let mut game = Game::on(&mut runtime, &Start::of(&profile));
    game.load(save);
    assert_eq!(game.open(&[]), []);
    let saw = game.saw();
    assert!(saw[0].starts_with("made-up: migrates from 1: "), "{saw:?}");
    let keep = |mod_: &str| (format!("{mod_}:Keep"), Value::Int(1));
    let (own, other) = (keep("made-up"), keep("other"));
    game.tick(&[(&own.0, own.1), (&other.0, other.1)]);
    // The mod is not called again, and another one goes on.
    let saw = game.saw();
    assert!(
        saw.iter().all(|line| line.starts_with("other: ")),
        "{saw:?}"
    );
    let needs = Disabled::Needs(id("made-up"));
    assert_eq!(game.status("uses"), ModStatus::Disabled(needs));
    assert_eq!(game.status("other"), ModStatus::Running);
    let before = SaveFile::read(save).unwrap();
    let mut old = Game::start(&Start::of(&[first()]));
    old.sim.load(before).unwrap();
    let kept_before = kept(old.sim.sim().world().stores());
    let kept_now = kept(game.sim.sim().world().stores());
    assert_eq!(kept_now.of(&id("made-up")), kept_before.of(&id("made-up")));
    game
}
