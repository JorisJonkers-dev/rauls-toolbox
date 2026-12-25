// SPDX-License-Identifier: GPL-3.0-only

//! What code mods keep, in a game that is played, saved and loaded.

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, ModId, Precision, Tick};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_moddata::commands::{open, remove, set};
use nvsim_moddata::{
    CameFrom, DataLimits, DataValue, Each, Field, Kind, ModDataCommand, SECTION, Schema, WRITE,
    kept,
};
use nvsim_save::{SaveError, SaveFile};
use nvsim_testkit::{Plugins, id, object, placed, schema};

const MODS: [&str; 3] = ["counter", "diary", "moods"];

fn mod_id(id: &str) -> ModId {
    id.parse().unwrap()
}

/// A game with one plugin and the mods in this order, each of which may keep data.
fn game(mods: &[&str]) -> Simulation {
    let mut records = vec![object(1)];
    records.extend((0x10..0x20).map(|local| placed(local, 1, [0.0; 3])));
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let mods: Vec<ModId> = mods.iter().map(|id| mod_id(id)).collect();
    let grants = mods.iter().fold(Grants::new(), |grants, id| {
        grants.with(CommandSource::CodeMod(id.clone()), WRITE)
    });
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [0; 32].into(),
        mods,
        grants,
        systems: Vec::new(),
    };
    Simulation::start(setup, |plugin| plugins.open(plugin))
        .unwrap()
        .0
}

/// `count` of the game, and `text` of each form.
fn declared() -> open::Command {
    let field = |name: &str, kind, each| (name.to_owned(), Field { kind, each });
    let fields = [
        field("count", Kind::Int, Each::Game),
        field("text", Kind::Text, Each::Form),
    ];
    open::Command {
        schema: Schema::new(1, fields).unwrap(),
        came_from: CameFrom {
            source: "a page".to_owned(),
            version: "1.0".to_owned(),
        },
        limits: DataLimits::DEFAULT,
        instead: None,
    }
}

fn count(value: i64) -> set::Command {
    set::Command {
        form: None,
        name: "count".to_owned(),
        value: DataValue::Int(value),
    }
}

fn about(form: FormId, text: &str) -> set::Command {
    set::Command {
        form: Some(form),
        name: "text".to_owned(),
        value: DataValue::Text(text.to_owned()),
    }
}

/// What a mod sends for the tick after `now`, which is decided by both.
fn sent_by(id: &str, now: Tick) -> Vec<ModDataCommand> {
    if now == Tick(0) {
        vec![declared().into()]
    } else {
        let number = now.0 * 7 + id.len() as u64;
        let form = self::id(0, 0x10 + u32::try_from(number % 16).unwrap());
        let name = "text".to_owned();
        vec![
            count(i64::try_from(number).unwrap()).into(),
            about(form, &format!("{id} at {number}")).into(),
            remove::Command {
                form: Some(self::id(0, 0x10 + u32::try_from(now.0 % 16).unwrap())),
                name,
            }
            .into(),
        ]
    }
}

/// Sends the commands of these mods for the next tick, in this order, and makes the tick. Gives the hash after it.
fn step(game: &mut Simulation, mods: &[&str]) -> Sha256 {
    let now = game.sim().world().tick();
    for id in mods {
        for (number, command) in (0..).zip(sent_by(id, now)) {
            send(game, id, now.0 * 10 + number, command);
        }
    }
    let mut hash = None;
    game.sim_mut().run(1, |stepped| {
        let mut answers = stepped.report.answers.iter();
        assert!(
            answers.all(|answer| matches!(answer.answer, Answer::Applied { .. })),
            "{answers:?}"
        );
        hash = Some(stepped.world.hash(Precision::Exact));
    });
    hash.unwrap()
}

fn send(game: &mut Simulation, id: &str, seq: u64, command: impl Into<ModDataCommand>) {
    let sim = game.sim_mut();
    let envelope = CommandEnvelope {
        source: CommandSource::CodeMod(mod_id(id)),
        seq,
        tick: Tick(sim.world().tick().0 + 1),
        command: Command::from(command.into()),
    };
    sim.queue(envelope).unwrap();
}

fn count_of(game: &Simulation, id: &str) -> Option<i64> {
    let kept = kept(game.sim().world().stores());
    match kept.get(&mod_id(id), None, "count").ok()?? {
        DataValue::Int(count) => Some(*count),
        other => panic!("{other:?}"),
    }
}

fn file(game: &Simulation) -> Vec<u8> {
    game.save().unwrap().to_bytes().unwrap()
}

#[test]
fn a_replay_has_the_same_hashes_whatever_the_order_of_the_mods() {
    let [counter, diary, moods] = MODS;
    let mut one = game(&[counter, diary, moods]);
    let mut other = game(&[moods, counter, diary]);
    let mut loaded = game(&[diary, moods, counter]);
    for tick in 0..20 {
        let hash = step(&mut one, &[counter, diary, moods]);
        assert_eq!(step(&mut other, &[diary, moods, counter]), hash, "{tick}");
        assert_eq!(step(&mut loaded, &[moods, diary, counter]), hash, "{tick}");
        assert_eq!(file(&other), file(&one));
        // One of them is a program that has just started, after every tick.
        loaded = game(&[diary, counter, moods]);
        let report = loaded.load(SaveFile::read(&file(&one)).unwrap()).unwrap();
        assert_eq!((report.unknown.len(), report.left_out.len()), (0, 0));
    }
    // The proof that this can fail: one mod that does something else.
    send(&mut other, diary, 1000, count(-1));
    assert_ne!(step(&mut other, &[]), step(&mut one, &[]));
}

#[test]
fn the_data_of_a_mod_that_was_away_is_there_when_it_is_back() {
    let mut with = game(&MODS);
    for _ in 0..3 {
        step(&mut with, &MODS);
    }
    let count_before = count_of(&with, "diary").unwrap();
    let data = kept(with.sim().world().stores())
        .of(&mod_id("diary"))
        .unwrap()
        .clone();

    // The player takes the mod out, plays on with the others and saves twice.
    let mut without = game(&["moods", "counter"]);
    without.load(SaveFile::read(&file(&with)).unwrap()).unwrap();
    for _ in 0..3 {
        step(&mut without, &["counter", "moods"]);
        let saved = file(&without);
        without = game(&["counter", "moods"]);
        without.load(SaveFile::read(&saved).unwrap()).unwrap();
    }

    let mut back = game(&MODS);
    back.load(SaveFile::read(&file(&without)).unwrap()).unwrap();
    let mods = kept(back.sim().world().stores());
    assert_eq!(mods.of(&mod_id("diary")), Some(&data));
    assert_ne!(count_of(&back, "counter"), count_of(&with, "counter"));
    // It declares its data again and goes on.
    send(&mut back, "diary", 1000, declared());
    step(&mut back, &[]);
    assert_eq!(count_of(&back, "diary"), Some(count_before));
}

#[test]
fn a_damaged_part_is_left_out_when_the_player_agrees() {
    let mut whole = game(&MODS);
    step(&mut whole, &MODS);
    step(&mut whole, &MODS);
    let mut bytes = file(&whole);
    // A letter in a text that only the diary has.
    let text = bytes
        .windows(8)
        .position(|window| window == b"diary at")
        .unwrap();
    bytes[text] ^= 1;

    let refused = SaveFile::read(&bytes).unwrap_err();
    assert!(matches!(&refused, SaveError::Damaged { .. }), "{refused}");
    let without = [SECTION];
    let read = || SaveFile::read_without(&bytes, &without).unwrap();
    let mut played = game(&MODS);
    assert!(played.load(read()).is_err());
    let report = played.load_without(read(), &without).unwrap();
    assert_eq!(report.left_out, without);
    assert_eq!(count_of(&played, "diary"), None);
    assert_eq!(count_of(&played, "counter"), count_of(&whole, "counter"));
    assert_eq!(count_of(&played, "moods"), count_of(&whole, "moods"));

    // The damaged bytes are in the next save, and what is played from here on counts.
    send(&mut played, "counter", 1000, count(-5));
    step(&mut played, &[]);
    let next = SaveFile::read(&file(&played)).unwrap();
    assert_eq!(next.left_out().unwrap().len(), 1);
    let mut later = game(&MODS);
    later.load(next).unwrap();
    assert_eq!(count_of(&later, "counter"), Some(-5));
    assert_eq!(count_of(&later, "diary"), None);
}
