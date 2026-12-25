// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{PeBuilder, TempDir, write_file};
use nvmod_testkit::{BaseBuilder, link_count, snapshot};

use super::*;
use crate::instance_lock::InstanceGuard;
use crate::journal;
use crate::setup::{Event, Ttw};

/// A base copy that verifies, a masterlist, and the request of a setup without Mods.
struct Scratch {
    dir: TempDir,
    request: Request,
}

impl Scratch {
    fn new(label: &str) -> Self {
        let dir = TempDir::new(label);
        let base = dir.path().join("game");
        BaseBuilder::steam().write(&base);
        write_file(&base, "nvse_1_4.dll", &PeBuilder::dll().build());
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        write_file(
            dir.path(),
            "rules.yaml",
            b"globals:\n  - {type: say, content: 'made up'}\n",
        );
        let request = Request {
            base,
            instance: dir.path().join("fnv"),
            masterlist: dir.path().join("rules.yaml"),
            profile: None,
            import_mo2: None,
            copy: false,
            engine: false,
            ttw: None,
            mods: Vec::new(),
            answers: None,
            sort: false,
            catalog: None,
            done: Vec::new(),
        };
        Self { dir, request }
    }

    /// Runs the setup and stops it when the step number `step` begins.
    fn run_to(&self, step: usize) {
        let cancel = CancelToken::new();
        let mut progress = |event: &Event| {
            if matches!(event, Event::Started { index, .. } if *index == step) {
                cancel.cancel();
            }
        };
        let ended = journal::run(&self.request, &mut progress, &cancel).unwrap();
        assert!(matches!(ended, super::super::Outcome::Cancelled(_)));
    }

    fn instance(&self) -> &Path {
        &self.request.instance
    }
}

#[test]
fn a_setup_begins_where_nothing_is_and_with_everything_there() {
    let s = Scratch::new("start-fresh");
    fresh(&s.request).unwrap();
    fs::create_dir(s.instance()).unwrap();
    fresh(&s.request).unwrap();
    let request = Request {
        masterlist: std::path::PathBuf::new(),
        ..s.request.clone()
    };
    fresh(&request).unwrap();

    let gone = s.dir.path().join("gone");
    let ttw = Ttw {
        fallout3: gone.clone(),
        newvegas: None,
        package: None,
        resume: false,
        timeout: None,
    };
    let with = |change: &dyn Fn(&mut Request)| {
        let mut request = s.request.clone();
        change(&mut request);
        fresh(&request).unwrap_err()
    };
    let why = with(&|r| r.masterlist.clone_from(&gone));
    assert!(why.starts_with("the masterlist "), "{why}");
    let why = with(&|r| r.mods.push(gone.clone()));
    assert!(why.starts_with("the archive "), "{why}");
    let why = with(&|r| r.import_mo2 = Some(gone.clone()));
    assert!(why.starts_with("the MO2 instance folder "), "{why}");
    let why = with(&|r| r.ttw = Some(ttw.clone()));
    assert!(why.starts_with("the Fallout 3 folder "), "{why}");
    let why = with(&|r| r.base.clone_from(&gone));
    assert_ne!(why, "");

    write_file(s.instance(), "mine.txt", b"mine");
    let why = fresh(&s.request).unwrap_err();
    assert!(why.contains("not an empty folder"), "{why}");
    assert!(!why.contains("--resume"), "{why}");
}

#[test]
fn a_step_that_ended_needs_its_input_no_more() {
    let s = Scratch::new("start-inputs");
    let gone = s.dir.path().join("gone.zip");
    let mut request = s.request.clone();
    request.mods.push(gone.clone());
    inputs(&request, &[]).unwrap_err();
    inputs(&request, &[Step::Mod(gone).id()]).unwrap();
}

#[test]
fn a_look_at_the_journal_writes_nothing_and_a_resume_has_the_request_of_before() {
    let s = Scratch::new("start-look");
    let why = journal(s.instance()).unwrap_err();
    assert!(why.contains("holds no unfinished setup"), "{why}");
    s.run_to(2);
    let before = snapshot(s.instance());
    let found = journal(s.instance()).unwrap();
    assert_eq!(found.finished(), ["init"]);
    assert_eq!(resumable(s.instance(), &found).unwrap(), s.request);
    let elsewhere = s.dir.path().join("other");
    let why = resumable(&elsewhere, &found).unwrap_err();
    assert!(why.contains("was started for"), "{why}");
    removable(s.instance()).unwrap();
    assert_eq!(snapshot(s.instance()), before);
}

#[test]
fn a_look_takes_the_state_of_an_older_setup_over_without_writing_it() {
    let s = Scratch::new("start-older");
    s.run_to(3);
    fs::remove_dir_all(s.instance().join(".raul")).unwrap();
    let state = serde_json::json!({
        "schema_version": 1,
        "nvmod_version": "0.9.0",
        "args": [],
        "plan": [{"step": "init", "description": "a"}, {"step": "profile", "description": "b"}],
        "completed": [{"step": "init", "witness": {}}, {"step": "profile", "witness": {}}],
        "complete": false,
    });
    write_file(
        s.instance(),
        ".nvmod/setup.json",
        state.to_string().as_bytes(),
    );
    let before = snapshot(s.instance());
    let looked = journal(s.instance()).unwrap();
    assert_eq!(looked.finished(), ["init", "profile"]);
    assert_eq!(snapshot(s.instance()), before, "a look writes nothing");
    let opened = Journal::open(s.instance()).unwrap();
    assert_eq!(looked.finished(), opened.finished());
    assert_ne!(snapshot(s.instance()), before, "an open takes it over");
}

/// Takes the last step out of the journal, as when a crash came right after its end.
fn forget_the_last_step(instance: &Path) {
    let file = Journal::file(instance);
    let mut doc: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    doc["finished"].as_array_mut().unwrap().pop().unwrap();
    fs::write(&file, doc.to_string()).unwrap();
}

#[test]
fn a_profile_that_a_crash_left_out_of_the_journal_is_the_one_of_the_setup() {
    let s = Scratch::new("start-crash");
    s.run_to(3);
    forget_the_last_step(s.instance());
    assert_eq!(journal(s.instance()).unwrap().finished(), ["init"]);
    let ended = journal::run(&s.request, &mut |_: &Event| {}, &CancelToken::new()).unwrap();
    assert!(matches!(ended, super::super::Outcome::Done(_)));
}

#[test]
fn a_restart_removes_the_whole_instance_and_only_the_names_of_hard_links() {
    let s = Scratch::new("start-remove");
    s.run_to(3);
    let mine = s.dir.path().join("mine.esp");
    fs::write(&mine, b"of the player").unwrap();
    fs::create_dir_all(s.instance().join("mods/Linked")).unwrap();
    fs::hard_link(&mine, s.instance().join("mods/Linked/mine.esp")).unwrap();
    assert_eq!(link_count(&mine), 2);
    let game = snapshot(&s.request.base);
    let guard = InstanceGuard::acquire(s.instance(), "setup").unwrap();
    remove(s.instance()).unwrap();
    drop(guard);
    assert!(!s.instance().exists());
    assert_eq!(fs::read(&mine).unwrap(), b"of the player");
    assert_eq!(link_count(&mine), 1);
    assert_eq!(snapshot(&s.request.base), game);
}

#[test]
fn a_restart_is_refused_for_what_no_setup_left_as_it_is() {
    let s = Scratch::new("start-refuse");
    let why = removable(&s.request.base).unwrap_err();
    assert!(why.contains("holds no unfinished setup"), "{why}");
    s.run_to(3);
    for name in 1..=9 {
        write_file(s.instance(), &format!("mods/Mine {name}/a.txt"), b"mine");
    }
    let why = removable(s.instance()).unwrap_err();
    assert!(why.contains("mods/Mine 1"), "{why}");
    assert!(why.contains("mods/Mine 8, 1 more. You changed it"), "{why}");
    for name in 1..=9 {
        fs::remove_dir_all(s.instance().join(format!("mods/Mine {name}"))).unwrap();
    }
    removable(s.instance()).unwrap();
    fs::remove_file(s.instance().join(".raul/setup-made.json")).unwrap();
    let why = removable(s.instance()).unwrap_err();
    assert!(
        why.contains("has no record of what its setup made"),
        "{why}"
    );

    journal::run(&s.request, &mut |_: &Event| {}, &CancelToken::new()).unwrap();
    let why = removable(s.instance()).unwrap_err();
    assert!(why.contains("is a finished Instance"), "{why}");
    assert!(remove(s.instance()).unwrap_err().contains("is a finished"));
    assert!(s.instance().join("staging").is_dir());
}

#[test]
fn a_removal_that_was_cut_off_can_be_asked_for_again() {
    let s = Scratch::new("start-half");
    s.run_to(3);
    // As a removal that stopped after its first entries leaves it.
    journal(s.instance()).unwrap().restart().unwrap();
    fs::remove_dir_all(s.instance().join("profiles")).unwrap();
    assert_eq!(journal(s.instance()).unwrap().finished(), [""; 0]);
    removable(s.instance()).unwrap();
    remove(s.instance()).unwrap();
    assert!(!s.instance().exists());
}

#[cfg(unix)]
#[test]
fn a_removal_that_fails_does_not_take_what_is_left_of_somebody_for_its_own() {
    use std::os::unix::fs::PermissionsExt;
    let s = Scratch::new("start-fails");
    s.run_to(3);
    write_file(s.instance(), "mods/Mine/a.txt", b"mine");
    let mine = s.instance().join("mods/Mine");
    let may = |mode| fs::set_permissions(&mine, fs::Permissions::from_mode(mode)).unwrap();
    may(0o555);
    let why = remove(s.instance()).unwrap_err();
    may(0o755);
    assert!(why.starts_with("cannot remove "), "{why}");
    let why = removable(s.instance()).unwrap_err();
    assert!(why.contains("mods/Mine"), "{why}");
}

#[cfg(unix)]
#[test]
fn a_link_to_an_instance_is_not_removed() {
    let s = Scratch::new("start-link");
    s.run_to(3);
    let link = s.dir.path().join("link");
    std::os::unix::fs::symlink(s.instance(), &link).unwrap();
    let why = removable(&link).unwrap_err();
    assert!(why.contains("is a link to another folder"), "{why}");
}
