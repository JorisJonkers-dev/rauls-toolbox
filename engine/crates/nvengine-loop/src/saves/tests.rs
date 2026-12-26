// SPDX-License-Identifier: GPL-3.0-only

//! No test here waits for a time: a store stands still until the test lets it go on.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvbase_files::{MemFs, Op};
use nvdata_testkit::TempDir;
use nvsim_core::Precision;
use nvsim_save::{
    Damage, Part, SaveError, SaveKind, SavedCharacter, Section, SectionId, Step, StoredFile,
};

use super::*;
use crate::LoopPlugins;
use crate::testing::{logged, simulation};

const FOLDER: &str = "/saves";

fn name(text: &str) -> SaveName {
    text.parse().unwrap()
}

fn file(name: &str) -> PathBuf {
    Path::new(FOLDER).join(name)
}

/// A file system that the test and the store share.
fn shared(files: MemFs) -> &'static MemFs {
    Box::leak(Box::new(files))
}

fn saves_in(files: &'static MemFs) -> Saves {
    Saves::new(SaveFolder::on(files, FOLDER))
}

/// A game that has made this many ticks, in each of which its reference moves.
fn played(ticks: u32) -> RunningGame {
    let mut simulation = simulation(true);
    simulation.sim_mut().run(ticks, |_| ());
    RunningGame::new(simulation)
}

fn state(game: &RunningGame) -> (u64, String) {
    let world = game.world();
    (world.tick().0, world.hash(Precision::Exact).to_string())
}

/// Saves the game and waits for the end.
fn saved<'a>(saves: &'a mut Saves, game: &RunningGame) -> &'a Result<(), NotSaved> {
    saves.save(game, name("slot-1")).unwrap();
    saves.wait();
    &saves.last().unwrap().done
}

/// The state of a new game after a load from these files.
fn loaded(files: &'static MemFs) -> (u64, String) {
    let mut game = played(0);
    let report = saves_in(files).load(&mut game, &name("slot-1"), &[]);
    assert!(report.unwrap().is_empty());
    state(&game)
}

/// A store in which every new file waits for the test.
struct Slow {
    files: SaveFolder<&'static MemFs>,
    go: Receiver<()>,
}

impl SaveStore for Slow {
    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.go.recv().map_err(io::Error::other)?;
        self.files.write(name, bytes)
    }
    fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
        self.files.rename(from, to)
    }
    fn remove(&mut self, name: &str) -> io::Result<()> {
        self.files.remove(name)
    }
    fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>> {
        self.files.read(name, most)
    }
    fn list(&self) -> io::Result<Vec<StoredFile>> {
        self.files.list()
    }
}

fn slow() -> (Saves, Sender<()>, &'static MemFs) {
    let (sender, go) = channel();
    let files = shared(MemFs::new());
    let store = Slow {
        files: SaveFolder::on(files, FOLDER),
        go,
    };
    (Saves::new(store), sender, files)
}

/// What the head of a save by this character says.
fn card(id: u64, name: &str, kind: SaveKind, saved: u64) -> SaveCard {
    SaveCard {
        characters: vec![SavedCharacter {
            id,
            name: name.to_owned(),
            level: None,
        }],
        kind,
        saved,
        ..SaveCard::default()
    }
}

/// The saves of the last list, with whether each has a picture.
fn names(saves: &Saves) -> Vec<(String, bool)> {
    let list = saves.list().unwrap().iter();
    let list = list.map(|save| (save.name.to_string(), save.has_picture));
    list.collect()
}

fn next(saves: &mut Saves, card: SaveCard, picture: Option<Draws>) {
    saves.save_next(&played(1), card, 3, true).unwrap();
    assert!(saves.is_writing() && saves.awaits_a_picture());
    saves.give_picture(picture);
    assert!(!saves.awaits_a_picture());
    saves.wait();
    saves.last().unwrap().done.as_ref().unwrap();
}

#[test]
fn each_character_has_a_folder_and_a_save_is_whole_without_its_picture() {
    let files = shared(MemFs::new());
    let mut saves = saves_in(files);
    assert!(saves.list().is_none());
    saves.look();
    saves.wait();
    assert_eq!(names(&saves), []);

    let drawn: Draws = Box::new(|| Some(b"a picture".to_vec()));
    next(
        &mut saves,
        card(0xA1, "Ada", SaveKind::ByHand, 10),
        Some(drawn),
    );
    next(&mut saves, card(0xB2, "Ben", SaveKind::Quick, 20), None);
    // It could not be drawn.
    next(
        &mut saves,
        card(0xA1, "Ada", SaveKind::Quick, 30),
        Some(Box::new(|| None)),
    );
    let [ada, ben] = ["00000000000000a1", "00000000000000b2"];
    let expected = [
        (format!("{ada}/quick-1"), false),
        (format!("{ben}/quick-1"), false),
        (format!("{ada}/save-1"), true),
    ];
    assert_eq!(names(&saves), expected);
    let picture = files.content(file(ada).join("save-1.jpg")).unwrap();
    assert_eq!(picture, b"a picture");
    // Another program reads the same.
    let mut other = saves_in(files);
    other.look();
    other.wait();
    assert_eq!(names(&other), expected);

    saves.give_title(&name(&expected[2].0), "The well").unwrap();
    let list = saves.list().unwrap();
    assert_eq!(list[2].card().unwrap().title, "The well");

    // The folder of whoever has no saves any more goes too.
    saves.delete(&[name(&expected[1].0)], 1_700).unwrap();
    assert_eq!(names(&saves), [expected[0].clone(), expected[2].clone()]);
    let left = files.paths();
    assert!(
        !left.iter().any(|path| path.starts_with(file(ben))),
        "{left:?}"
    );
    let deleted = format!("0000001700-{ben}-quick-1.nvsave");
    assert!(left.contains(&file("deleted").join(deleted)), "{left:?}");
}

#[test]
fn a_game_that_ends_waits_for_no_picture() {
    let files = shared(MemFs::new());
    let mut saves = saves_in(files);
    let card = card(7, "Ada", SaveKind::ByHand, 10);
    saves.save_next(&played(4), card, 3, true).unwrap();
    drop(saves);
    let folder = file("0000000000000007");
    assert_eq!(files.paths(), [folder.join("save-1.nvsave")]);
}

#[test]
fn the_game_goes_on_while_the_save_of_a_tick_is_written() {
    // The app is dropped after `go`, so a test that fails does not wait for the store.
    let mut app = App::new();
    let (saves, go, files) = slow();
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_millis(50));
    app.add_plugins(LoopPlugins)
        .insert_resource(frame)
        .insert_resource(played(5))
        .insert_resource(saves);
    let tick = |app: &App| app.world().resource::<RunningGame>().world().tick().0;
    let save = |app: &mut App, name: SaveName| {
        app.world_mut()
            .resource_scope(|world, mut saves: bevy::ecs::world::Mut<'_, Saves>| {
                saves.save(world.resource::<RunningGame>(), name)
            })
    };
    app.update();
    app.update();
    let at_save = state(app.world().resource::<RunningGame>());
    save(&mut app, name("slot-1")).unwrap();
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(tick(&app), at_save.0 + 30);
    // One at a time: the second one is refused.
    let refused = save(&mut app, name("slot-2")).unwrap_err();
    let told = "another save is still being written";
    assert_eq!(refused.to_string(), told);
    let saves = app.world().resource::<Saves>();
    assert!(saves.is_writing() && saves.last().is_none() && files.paths().is_empty());

    go.send(()).unwrap();
    // The frame after the end of the thread says how it went.
    while app.world().resource::<Saves>().is_writing() {
        app.update();
    }
    let last = app.world().resource::<Saves>().last().unwrap();
    let slot = name("slot-1");
    assert_eq!((last.name.as_ref(), last.tick.0), (Some(&slot), at_save.0));
    assert!(last.done.is_ok(), "{last:?}");
    assert_eq!(loaded(files), at_save);
}

#[test]
fn a_new_file_is_on_the_disk_before_it_replaces_the_old_one() {
    let files = shared(MemFs::new().file(file("slot-1.nvsave.new"), 9));
    let mut saves = saves_in(files);
    saved(&mut saves, &played(3)).as_ref().unwrap();
    let new = file("slot-1.nvsave.new");
    let steps = [
        (Op::CreateDirAll, FOLDER.into()),
        // What a crash left behind.
        (Op::RemoveFile, new.clone()),
        (Op::CreateNew, new),
        (Op::Rename, file("slot-1.nvsave")),
        (Op::SyncDir, FOLDER.into()),
        // The list has it from now on.
        (Op::Read, file("slot-1.nvsave")),
    ];
    assert_eq!(files.log(), steps);
    assert_eq!(files.paths(), [file("slot-1.nvsave")]);
    // Nothing of it is lost when the power goes now.
    assert_eq!(loaded(shared(files.power_cut())), state(&played(3)));
}

#[test]
fn whatever_goes_wrong_the_save_before_it_is_whole() {
    let old = shared(MemFs::new());
    saved(&mut saves_in(old), &played(3)).as_ref().unwrap();
    let size = old.content(file("slot-1.nvsave")).unwrap().len() as u64;
    let new = file("slot-1.nvsave.new");
    let broken = [
        // The disk has room for one save and a half.
        (old.clone().sized(size * 3 / 2), Step::Write),
        (old.clone().fail(Op::CreateNew, &new), Step::Write),
        (
            old.clone().fail(Op::Rename, file("slot-1.nvsave")),
            Step::Rename,
        ),
    ];
    for (files, failed) in broken {
        let files = shared(files);
        let mut saves = saves_in(files);
        let lines = logged(|| match saved(&mut saves, &played(8)) {
            Err(NotSaved::Store(StoreError::Store { step, .. })) => assert_eq!(*step, failed),
            other => panic!("{other:?}"),
        });
        assert_eq!(lines.len(), 1);
        let told = "message=the game was not saved;save=slot-1;tick=8;error=slot-1.nvsave.new";
        assert!(lines[0].starts_with(told), "{lines:?}");
        assert_eq!(files.paths(), [file("slot-1.nvsave")]);
        assert_eq!(loaded(files), state(&played(3)));
    }

    // When only the flush of the new name fails, the new save is there, and it is told all the same.
    let files = shared(old.clone().fail(Op::SyncDir, FOLDER));
    assert!(saved(&mut saves_in(files), &played(8)).is_err());
    assert_eq!(files.paths(), [file("slot-1.nvsave")]);
    assert_eq!(loaded(files), state(&played(8)));

    // A crash between the two steps leaves a whole new file, and one within the first step leaves a part of one.
    let half = old.clone().file(&new, size / 2);
    let files = shared(half);
    assert_eq!(loaded(files), state(&played(3)));
    let lines = logged(|| assert!(saved(&mut saves_in(files), &played(8)).is_ok()));
    assert_eq!(
        lines,
        ["message=the game was saved;save=slot-1;tick=8;"],
        "the next save goes on as ever"
    );
    assert_eq!(loaded(files), state(&played(8)));
}

#[test]
fn a_panic_of_the_thread_is_told_and_the_next_save_is_written() {
    /// Panics once.
    struct Faulty(Option<()>, SaveFolder<&'static MemFs>);
    impl SaveStore for Faulty {
        fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
            assert!(self.0.take().is_none(), "a fault on purpose");
            self.1.write(name, bytes)
        }
        fn rename(&mut self, from: &str, to: &str) -> io::Result<()> {
            self.1.rename(from, to)
        }
        fn remove(&mut self, name: &str) -> io::Result<()> {
            self.1.remove(name)
        }
        fn read(&self, name: &str, most: usize) -> io::Result<Vec<u8>> {
            self.1.read(name, most)
        }
        fn list(&self) -> io::Result<Vec<StoredFile>> {
            self.1.list()
        }
    }
    let files = shared(MemFs::new());
    let mut saves = Saves::new(Faulty(Some(()), SaveFolder::on(files, FOLDER)));
    let done = saved(&mut saves, &played(1));
    assert!(matches!(done, Err(NotSaved::Panicked)), "{done:?}");
    assert!(saved(&mut saves, &played(2)).is_ok());
    assert_eq!(loaded(files), state(&played(2)));
}

#[test]
fn a_load_and_the_end_of_the_game_wait_for_the_save() {
    let (mut saves, go, files) = slow();
    let mut game = played(4);
    saves.save(&game, name("slot-1")).unwrap();
    go.send(()).unwrap();
    // It loads the save that was still being written.
    game = played(9);
    saves.load(&mut game, &name("slot-1"), &[]).unwrap();
    assert_eq!(state(&game), state(&played(4)));

    saves.save(&played(6), name("slot-1")).unwrap();
    go.send(()).unwrap();
    drop(saves);
    assert_eq!(loaded(files), state(&played(6)));
}

#[test]
fn a_save_that_cannot_be_loaded_says_why_and_the_game_goes_on() {
    let hints = SectionId::new("hints-of-a-mod");
    let mut save = played(3).save().unwrap();
    save.insert(Section::new(hints.clone(), 1, vec![7; 9]));
    let mut bytes = save.to_bytes().unwrap();
    // The bodies are at the end of the file, in the order of the sections.
    let sections = save
        .sections()
        .skip_while(|section| *section.owner() != hints);
    let from_hints: usize = sections.map(|section| section.body().len()).sum();
    let at = bytes.len() - from_hints;
    bytes[at] ^= 1;
    let files = shared(MemFs::new().file_bytes(file("slot-1.nvsave"), bytes));
    let mut saves = saves_in(files);

    let mut game = played(5);
    let missing = saves.load(&mut game, &name("slot-2"), &[]).unwrap_err();
    assert!(
        matches!(
            missing,
            StoreError::Store {
                step: Step::Read,
                ..
            }
        ),
        "{missing}"
    );
    match saves.load(&mut game, &name("slot-1"), &[]).unwrap_err() {
        StoreError::Save(SaveError::Damaged { part, damage }) => {
            assert_eq!(part, Part::Section(hints.clone()));
            assert_eq!(damage, Damage::Digest);
        }
        other => panic!("{other}"),
    }
    assert_eq!(state(&game), state(&played(5)));
    let without = [hints.clone()];
    let report = saves.load(&mut game, &name("slot-1"), &without).unwrap();
    assert_eq!((report.left_out, state(&game).0), (vec![hints], 3));
}

#[test]
fn a_save_on_a_real_disk_comes_back_from_it() {
    let dir = TempDir::new("engine-saves");
    let folder = dir.path().join("state").join("saves");
    let mut saves = Saves::in_folder(&folder);
    for ticks in [3, 7] {
        saved(&mut saves, &played(ticks)).as_ref().unwrap();
        let mut game = played(1);
        saves.load(&mut game, &name("slot-1"), &[]).unwrap();
        assert_eq!(state(&game), state(&played(ticks)));
    }
    let there = std::fs::read_dir(&folder).unwrap();
    let there: Vec<_> = there.map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(there, ["slot-1.nvsave"]);

    // The time of the file is the only one that a save without a card has.
    let next = card(0xA1, "Ada", SaveKind::Auto, 1);
    saves.save_next(&played(2), next, 3, false).unwrap();
    saves.wait();
    let list = saves.list().unwrap();
    let there: Vec<_> = list.iter().map(|save| save.name.as_str()).collect();
    assert_eq!(there, ["slot-1", "00000000000000a1/auto-1"]);
    assert!(list[0].saved() > 1_700_000_000 && list[1].saved() == 1);
}
