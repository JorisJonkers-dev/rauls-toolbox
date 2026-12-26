// SPDX-License-Identifier: GPL-3.0-only

//! What the built program says at a start for every state that the record of the last ownership check can be in.
//!
//! The record has the real form here, and not that for tests, which allows everything.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use nvdata_testkit::plugin_file::PluginFile;
use nvdata_testkit::{TempDir, write_file};
use nvplay_contract::events::{Event, Level, parse_line};
use nvplay_contract::game::Game;
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::{ExitCode, Verb};
use nvplay_ownership::{Ownership, OwnershipRecord, RecordFile, SCHEMA_VERSION, Store, copy_id};

const DAY: u64 = 24 * 60 * 60;
const RECORD: &str = "ownership.json";
/// What a check with a good record says about the archive of the made-up game, which is none.
const NO_ARCHIVE: &str = "an archive cannot be read";

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// What the program did.
struct Answer {
    code: Option<ExitCode>,
    warnings: Vec<String>,
    errors: Vec<String>,
    /// The lines for a person.
    log: String,
}

/// A made-up game with one mod. Its archive holds nonsense, so whoever opens it says so.
struct World {
    root: TempDir,
    /// The time of this test.
    now: u64,
}

impl World {
    fn new(name: &str) -> Self {
        let root = TempDir::new(name);
        let main = PluginFile::new().build();
        write_file(root.path(), "game/FalloutNV.esm", &main);
        write_file(root.path(), "game/Lamps.bsa", b"made-up nonsense");
        let lamps = PluginFile::new().master("FalloutNV.esm").build();
        write_file(root.path(), "mod/Lamps.esp", &lamps);
        Self { root, now: now() }
    }

    fn path(&self, name: &str) -> PathBuf {
        name.split('/')
            .fold(self.root.path().to_owned(), |path, part| path.join(part))
    }

    /// The identity of this copy of the game.
    fn copy(&self) -> String {
        copy_id(&self.path("game"), Game::NewVegas).unwrap()
    }

    /// A record of a check at this time, for the copy with this identity.
    fn record(&self, checked_at: u64, copy: String) -> Ownership {
        let record = OwnershipRecord {
            store: Store::Gog,
            account_hash: "made-up-hash".to_owned(),
            checked_at,
            data_folder_id: copy,
            games: vec![Game::NewVegas],
        };
        let mut ownership = Ownership::default();
        ownership.checked(Store::Gog, checked_at, vec![record]);
        ownership.latest_time_seen = self.now.min(checked_at);
        ownership
    }

    /// A good record that was made so many days ago.
    fn checked(&self, days: u64) -> Ownership {
        self.record(self.now - days * DAY, self.copy())
    }

    fn write(&self, ownership: &Ownership) {
        fs::write(self.path(RECORD), ownership.to_json()).unwrap();
    }

    fn plan(&self, plugins: &[&str]) -> LaunchPlan {
        let text = |name: &str| self.path(name).to_str().unwrap().to_owned();
        LaunchPlan {
            data_folders: vec![text("game"), text("mod")],
            plugins: plugins.iter().map(|&name| name.to_owned()).collect(),
            archives: vec![text("game/Lamps.bsa")],
            saves_folder: text("saves"),
            overwrite_folder: text("overwrite"),
            ownership_record: text(RECORD),
            ..LaunchPlan::default()
        }
    }

    fn ask(&self, verb: Verb) -> Answer {
        self.ask_with(verb, self.plan(&["FalloutNV.esm", "Lamps.esp"]))
    }

    /// Starts the program, and looks that its events begin and end as they must.
    fn ask_with(&self, verb: Verb, document: LaunchPlan) -> Answer {
        let plan = self.path("plan.json");
        fs::write(&plan, document.sealed().to_json()).unwrap();
        let invocation = match verb {
            Verb::Play => Invocation::Play {
                plan,
                stop_file: None,
            },
            _ => Invocation::Check { plan },
        };
        let output = Command::new(env!("CARGO_BIN_EXE_nvengine"))
            .args(invocation.args())
            .env("NVMOD_STATE_DIR", self.path("state"))
            .env("NVENGINE_NO_WINDOW", "1")
            .env_remove("NVMOD_LOG")
            .output()
            .unwrap();
        let code = output.status.code().and_then(|code| code.try_into().ok());
        let code = code.and_then(ExitCode::from_code);
        let events = String::from_utf8(output.stdout).unwrap();
        let events: Vec<_> = events
            .lines()
            .map(|line| parse_line(line).unwrap().unwrap())
            .collect();
        assert_eq!(events.first(), Some(&Event::started(verb)));
        let exit_code = code.unwrap().code();
        assert_eq!(events.last(), Some(&Event::Finished { exit_code }));
        let mut answer = Answer {
            code,
            warnings: Vec::new(),
            errors: Vec::new(),
            log: String::from_utf8(output.stderr).unwrap(),
        };
        for event in events {
            match event {
                Event::Log {
                    level: Level::Warning,
                    message,
                } => answer.warnings.push(message),
                Event::Log { message, .. } => answer.errors.push(message),
                _ => {}
            }
        }
        answer
    }

    /// Both verbs refuse with this reason and this help, and open no archive for it.
    fn is_refused(&self, state: &str, why: &str, help: &str) {
        for verb in [Verb::Check, Verb::Play] {
            let answer = self.ask(verb);
            let said = &answer.errors;
            assert_eq!(answer.code, Some(ExitCode::NotOwned), "{state}: {said:?}");
            assert_eq!((said.len(), answer.warnings.len()), (1, 0), "{state}");
            assert!(said[0].starts_with(why), "{state}: {said:?}");
            assert!(said[0].contains(help), "{state}: {said:?}");
            assert!(!answer.log.contains(NO_ARCHIVE), "{state}: {}", answer.log);
        }
    }
}

#[test]
fn a_record_that_counts_lets_the_check_go_on() {
    let world = World::new("engine-owned-yes");
    world.write(&world.checked(2));
    let answer = world.ask(Verb::Check);
    assert_eq!(answer.code, Some(ExitCode::Ok), "{:?}", answer.errors);
    assert_eq!((answer.errors.len(), answer.warnings.len()), (0, 0));
    assert!(answer.log.contains(NO_ARCHIVE), "{}", answer.log);
    assert_eq!(
        RecordFile::at(world.path(RECORD)).load().unwrap(),
        world.checked(2),
        "a check changes nothing"
    );

    // The reason is another one now: there is no game to start yet.
    let answer = world.ask(Verb::Play);
    assert_eq!(answer.code, Some(ExitCode::Failed), "{:?}", answer.errors);
    assert_eq!((answer.errors.len(), answer.warnings.len()), (1, 0));
    assert!(
        answer.errors[0].contains("cannot start a game yet"),
        "{:?}",
        answer.errors
    );
}

#[test]
fn a_record_that_is_soon_too_old_says_until_when_it_counts() {
    let world = World::new("engine-owned-soon");
    world.write(&world.checked(25));
    for (verb, code) in [(Verb::Check, ExitCode::Ok), (Verb::Play, ExitCode::Failed)] {
        let answer = world.ask(verb);
        assert_eq!(answer.code, Some(code), "{:?}", answer.errors);
        let [notice] = &answer.warnings[..] else {
            panic!("{:?}", answer.warnings)
        };
        assert!(notice.contains("The engine starts it until 20"), "{notice}");
        assert!(notice.contains("`raul account renew`"), "{notice}");
    }
}

#[test]
fn every_record_that_does_not_count_has_its_own_reason() {
    const LOGIN: &str = "`raul account login --steam` or `raul account login --gog`";
    const RENEW: &str = "`raul account renew`";
    let world = World::new("engine-owned-no");
    let nobody = "nobody has checked yet that you own the game";
    world.is_refused("missing", nobody, LOGIN);
    world.write(&Ownership::default());
    world.is_refused("without a check", nobody, LOGIN);

    let good = world.checked(2).to_json();
    let version = format!("\"schema_version\": {SCHEMA_VERSION}");
    let later = good.replace(&version, "\"schema_version\": 999");
    assert_ne!(later, good);
    let cut = good[..good.len() / 2].to_owned();
    let damaged = "the last check that you own the game cannot be read";
    for text in ["", "made-up nonsense", "{}", &cut, &later] {
        fs::write(world.path(RECORD), text).unwrap();
        world.is_refused("damaged", damaged, LOGIN);
        let kept = fs::read_to_string(world.path(RECORD)).unwrap();
        assert_eq!(kept, text, "nobody writes over it");
    }
    fs::remove_file(world.path(RECORD)).unwrap();
    fs::create_dir(world.path(RECORD)).unwrap();
    world.is_refused("a folder", damaged, LOGIN);
    fs::remove_dir(world.path(RECORD)).unwrap();

    world.write(&world.checked(31));
    let old = "the last check that you own the game is more than 30 days old";
    world.is_refused("out of date", old, RENEW);

    world.write(&world.record(world.now - DAY, "made-up-copy".to_owned()));
    let other = "the check was made for another copy of the game";
    world.is_refused("another folder", other, RENEW);

    let mut back = world.checked(2);
    back.latest_time_seen = world.now + 10 * DAY;
    world.write(&back);
    let earlier = "the clock of this computer is earlier than at the last start";
    world.is_refused("a clock that was set back", earlier, RENEW);

    world.write(&world.record(world.now + 10 * DAY, world.copy()));
    let ahead = "the last check that you own the game has a time in the future";
    world.is_refused("from the future", ahead, RENEW);

    let mut other = world.checked(2);
    other.records[0].games = vec![Game::Fallout3];
    world.write(&other);
    let not_this = "the account that was checked does not own the game (Fallout: New Vegas)";
    world.is_refused("another game", not_this, LOGIN);
}

/// Tale of Two Wastelands needs both games, and one may come from Steam and the other from GOG.
#[test]
fn two_games_in_one_need_a_check_for_each() {
    let world = World::new("engine-owned-both");
    let mut document = world.plan(&["FalloutNV.esm", "Lamps.esp"]);
    document.games = vec![Game::NewVegas, Game::Fallout3];
    let mut both = world.checked(2);
    world.write(&both);
    let answer = world.ask_with(Verb::Check, document.clone());
    assert_eq!(answer.code, Some(ExitCode::NotOwned));
    let said = &answer.errors[0];
    assert!(said.contains("does not own the game (Fallout 3)"), "{said}");

    let other = OwnershipRecord {
        store: Store::Steam,
        games: vec![Game::Fallout3],
        ..both.records[0].clone()
    };
    both.records.push(other);
    world.write(&both);
    let answer = world.ask_with(Verb::Check, document);
    assert_eq!(answer.code, Some(ExitCode::Ok), "{:?}", answer.errors);
}

#[test]
fn a_game_without_its_main_file_is_nobodys_copy() {
    let world = World::new("engine-owned-no-main-file");
    world.write(&world.checked(2));
    fs::remove_file(world.path("game/FalloutNV.esm")).unwrap();
    let answer = world.ask_with(Verb::Play, world.plan(&["Lamps.esp"]));
    assert_eq!(answer.code, Some(ExitCode::NotOwned));
    let [why] = &answer.errors[..] else {
        panic!("{:?}", answer.errors)
    };
    assert!(why.starts_with("there is no FalloutNV.esm in "), "{why}");
}

#[test]
fn a_plan_that_is_out_of_date_is_told_before_the_record() {
    let world = World::new("engine-owned-stale");
    let document = world.plan(&["FalloutNV.esm", "Lamps.esp", "Doors.esp"]);
    for verb in [Verb::Check, Verb::Play] {
        let answer = world.ask_with(verb, document.clone());
        assert_eq!(answer.code, Some(ExitCode::StalePlan));
        assert_eq!(answer.errors, ["Doors.esp is not there any more"]);
        assert!(!answer.log.contains(NO_ARCHIVE), "{}", answer.log);
    }
}

#[test]
fn a_start_is_remembered_so_that_the_clock_cannot_be_set_back_after_it() {
    let world = World::new("engine-owned-seen");
    let file = RecordFile::at(world.path(RECORD));
    // A check that is too old is remembered too: setting the clock back must not make it young again.
    for days in [2, 31] {
        world.write(&world.checked(days));
        world.ask(Verb::Check);
        assert_eq!(file.load().unwrap(), world.checked(days));
        world.ask(Verb::Play);
        let seen = file.load().unwrap();
        assert!(seen.latest_time_seen >= world.now, "{days}: {seen:?}");
        assert_eq!(seen.records, world.checked(days).records);
    }
}

#[test]
fn a_record_that_nobody_can_write_stops_no_start() {
    let world = World::new("engine-owned-not-written");
    let file = RecordFile::at(world.path(RECORD));
    let starts = |state: &str| {
        let answer = world.ask(Verb::Play);
        // The game would start: the one thing that is missing is the game.
        assert_eq!(answer.code, Some(ExitCode::Failed), "{state}");
        let said = &answer.errors;
        assert!(said[0].contains("cannot start a game yet"), "{said:?}");
        assert_eq!(file.load().unwrap(), world.checked(2), "{state}");
        answer.log
    };
    world.write(&world.checked(2));

    // Raul is at work on it.
    let held = file.lock(std::time::Duration::ZERO).unwrap().unwrap();
    starts("another program at work");
    drop(held);

    // Nobody can make the lock where a folder has its name, on any system and for every user.
    let lock = world.path(RECORD).with_extension("lock");
    let _ = fs::remove_file(&lock);
    fs::create_dir(&lock).unwrap();
    fs::write(lock.join("made-up"), "").unwrap();
    let log = starts("no lock");
    assert!(log.contains("the time of this start is not kept"), "{log}");
}

#[cfg(unix)]
mod closed {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn close(path: &std::path::Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn a_folder_that_is_read_only_stops_no_start() {
        let world = World::new("engine-owned-read-only");
        let folder = world.path("raul");
        fs::create_dir(&folder).unwrap();
        let record = folder.join(RECORD);
        fs::write(&record, world.checked(2).to_json()).unwrap();
        close(&folder, 0o555);
        // Whoever may do everything writes there all the same, and there is nothing to see then.
        let is_closed = fs::write(folder.join("made-up"), "").is_err();
        let mut document = world.plan(&["FalloutNV.esm", "Lamps.esp"]);
        document.ownership_record = record.to_str().unwrap().to_owned();
        let answer = world.ask_with(Verb::Play, document);
        close(&folder, 0o755);
        assert_eq!(answer.code, Some(ExitCode::Failed), "{:?}", answer.errors);
        if is_closed {
            let kept = RecordFile::at(&record).load().unwrap();
            assert_eq!(kept, world.checked(2));
            assert!(answer.log.contains("is not kept"), "{}", answer.log);
        }
    }

    /// Without a yes the answer is the same when no file of the game can be opened at all.
    #[test]
    fn no_file_of_the_game_is_opened_before_the_yes() {
        let world = World::new("engine-owned-closed");
        let good = world.checked(2);
        let files = ["game/FalloutNV.esm", "game/Lamps.bsa", "mod/Lamps.esp"];
        let files = files.map(|name| world.path(name));
        for file in &files {
            close(file, 0);
        }
        world.is_refused("missing", "nobody has checked yet", "raul account login");
        let mut back = good.clone();
        back.latest_time_seen = world.now + 10 * DAY;
        world.write(&back);
        world.is_refused(
            "set back",
            "the clock of this computer",
            "raul account renew",
        );

        let mut old = good.clone();
        old.records[0].checked_at -= 30 * DAY;
        world.write(&old);
        world.is_refused("out of date", "the last check", "raul account renew");

        // Which copy it is stands in the start of the main file, and that is all that is read for a record that may count.
        close(&files[0], 0o644);
        let mut other = good.clone();
        other.records[0].data_folder_id = "made-up-copy".to_owned();
        world.write(&other);
        world.is_refused("another copy", "the check was made", "raul account renew");

        // With a yes they are opened: this is what the test would see.
        if fs::File::open(&files[2]).is_err() {
            world.write(&good);
            let answer = world.ask(Verb::Check);
            assert!(answer.log.contains(NO_ARCHIVE), "{}", answer.log);
            let said = [answer.errors, answer.warnings].concat().join("\n");
            assert!(said.contains("Lamps.esp"), "{said}");
        }
    }
}
