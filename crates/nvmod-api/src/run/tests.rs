// SPDX-License-Identifier: GPL-3.0-only

//! What an engine starts from, and what goes around a start, on an Instance written as files in code.

#[cfg(test)]
use super::*;
use nvbase_process::{FakeProcesses, ProcessCheck};
use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{BsaBuilder, TempDir, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_testkit::{BaseBuilder, snapshot};

struct World {
    base: TempDir,
    dir: TempDir,
}

impl World {
    /// The Mods `High` and `Low`, enabled, and `Off`. The plugins `Low.esp` and `High.esp` are active in that order, and
    /// each has an archive of its name. The Profile keeps its own saves.
    fn new() -> Self {
        let world = Self {
            base: TempDir::new("run-base"),
            dir: TempDir::new("run-instance"),
        };
        BaseBuilder::steam().write(world.base.path());
        let archive = BsaBuilder::new().file("textures\\a.dds", 7).bytes();
        write_file(
            world.base.path(),
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        write_file(world.base.path(), "Data/FalloutNV.bsa", &archive);
        write_file(world.base.path(), "Fallout_default.ini", b"[General]\r\n");
        let root = world.root();
        let instance = NvmodInstance::create(&root, world.base.path()).unwrap();
        if !instance.profile_dir("Default").is_dir() {
            instance.create_profile("Default").unwrap();
        }
        for name in ["High", "Low", "Off"] {
            let plugin = PluginBuilder::new().build();
            write_file(&root, &format!("mods/{name}/{name}.esp"), &plugin);
            write_file(&root, &format!("mods/{name}/{name}.bsa"), &archive);
        }
        world.profile("modlist.txt", "+High\r\n+Low\r\n-Off\r\n");
        let order = "FalloutNV.esm\r\nLow.esp\r\nHigh.esp\r\n";
        world.profile("plugins.txt", order);
        world.profile("loadorder.txt", order);
        world.profile("settings.ini", "[General]\r\nLocalSaves=true\r\n");
        world.profile("fallout.ini", "[General]\r\n");
        world.profile("falloutprefs.ini", "[General]\r\n");
        world.profile("GECKCustom.ini", "[General]\r\n");
        world
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("fnv")
    }

    fn profile(&self, name: &str, text: &str) {
        let name = format!("profiles/Default/{name}");
        write_file(&self.root(), &name, text.as_bytes());
    }

    fn parts(&self) -> Result<LaunchParts, JobError> {
        let request = PartsRequest {
            instance: self.root(),
            ..PartsRequest::default()
        };
        parts(&request, &mut crate::NoProgress, &CancelToken::new())
            .map(|outcome| outcome.done().unwrap())
    }

    fn prepare(&self, request: PrepareRequest) -> Result<Prepared, JobError> {
        let request = PrepareRequest {
            instance: self.root(),
            ..request
        };
        prepare(
            &request,
            &FakeProcesses::new(),
            &mut crate::NoProgress,
            &CancelToken::new(),
        )
        .map(|outcome| outcome.done().unwrap())
    }
}

#[test]
fn the_lists_of_a_launch_plan_are_the_weakest_first() {
    let world = World::new();
    let before = snapshot(world.dir.path());
    let got = world.parts().unwrap();
    let root = world.root();
    let base = NvmodInstance::open_read_only(&root).unwrap().config.base;
    let data = base.join("Data");
    assert_eq!(got.profile, "Default");
    assert_eq!(
        got.data_folders,
        [data.clone(), root.join("mods/Low"), root.join("mods/High")]
    );
    assert_eq!(got.plugins, ["FalloutNV.esm", "Low.esp", "High.esp"]);
    assert_eq!(got.missing_plugins, <[&str; 0]>::default());
    // The archive that the game loads first wins over a later one, so it is the last here.
    assert_eq!(
        got.archives,
        [
            root.join("mods/High/High.bsa"),
            root.join("mods/Low/Low.bsa"),
            data.join("FalloutNV.bsa"),
        ]
    );
    let profile = root.join("profiles/Default");
    assert_eq!(
        got.inis,
        [
            base.join("Fallout_default.ini"),
            profile.join("fallout.ini"),
            profile.join("falloutprefs.ini"),
        ],
        "an INI of the editor or one that does not exist is not in the list"
    );
    assert_eq!(got.saves_folder, profile.join("saves"));
    assert_eq!(got.overwrite_folder, root.join("overwrite"));
    assert_eq!(got.picks, []);
    assert_eq!(snapshot(world.dir.path()), before, "reading wrote a file");
}

#[test]
fn an_active_plugin_that_nobody_provides_is_named() {
    let world = World::new();
    world.profile("plugins.txt", "FalloutNV.esm\r\nGone.esp\r\n");
    world.profile("loadorder.txt", "FalloutNV.esm\r\nGone.esp\r\n");
    let got = world.parts().unwrap();
    assert_eq!(got.plugins, ["FalloutNV.esm", "Gone.esp"]);
    assert_eq!(got.missing_plugins, ["Gone.esp"]);
}

#[test]
fn the_picks_of_enabled_mods_are_in_the_lists_with_their_folders() {
    let world = World::new();
    world.profile(
        "profile.json",
        r#"{"schema_version":2,"name":"Default","mods":[],"load_order":[],"active_plugins":[],"picks":[{"group":"roads","mod":"Low"},{"group":"sky","mod":"Off"}]}"#,
    );
    let got = world.parts().unwrap();
    // `Off` is not enabled.
    assert_eq!(
        got.picks,
        [("roads".to_owned(), world.root().join("mods/Low"))]
    );
}

#[test]
fn a_profile_that_saves_in_a_prefix_that_is_not_there_is_refused_with_the_way_out() {
    let world = World::new();
    world.profile("settings.ini", "[General]\r\nLocalSaves=false\r\n");
    let error = world.parts().unwrap_err();
    assert_eq!(error.kind, ErrorKind::Refused);
    assert!(
        error
            .to_string()
            .contains("raul profile set local-saves on"),
        "{error}"
    );
    // With a prefix the saves and the INIs are those in it, because the Profile keeps none of its own.
    let games = "compatdata/pfx/drive_c/users/steamuser/Documents/My Games/FalloutNV".split('/');
    let games: PathBuf = games.collect();
    write_file(&world.root().join(&games), "fallout.ini", b"[General]\r\n");
    let got = world.parts().unwrap();
    assert_eq!(got.saves_folder, world.root().join(&games).join("Saves"));
    assert_eq!(got.inis[1], world.root().join(&games).join("fallout.ini"));
}

#[test]
fn a_copy_of_the_game_without_its_data_folder_is_refused() {
    let world = World::new();
    std::fs::remove_dir_all(world.base.path().join("Data")).unwrap();
    let error = world.parts().unwrap_err();
    assert_eq!(error.kind, ErrorKind::Refused);
    assert!(error.summary.contains("has no `Data` folder"), "{error:?}");
}

#[test]
fn nothing_starts_while_mod_organizer_runs_or_when_nobody_can_tell() {
    assert_eq!(may_start(&ProcessCheck::NotRunning), Ok(()));
    let why = may_start(&ProcessCheck::Running("modorganizer.exe".to_owned())).unwrap_err();
    assert!(why.contains("`modorganizer.exe`") && why.contains("Close it first"));
    let why = may_start(&ProcessCheck::Unknown).unwrap_err();
    assert!(why.contains("nothing was started"), "{why}");

    let world = World::new();
    let before = snapshot(world.dir.path());
    let request = PrepareRequest {
        instance: world.root(),
        staging: Staging::WhenOld,
        back_up_saves: true,
        ..PrepareRequest::default()
    };
    for processes in [
        FakeProcesses::new().running(7, "ModOrganizer.exe"),
        FakeProcesses::blind(),
    ] {
        let error = prepare(
            &request,
            &processes,
            &mut crate::NoProgress,
            &CancelToken::new(),
        )
        .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Refused);
    }
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let outcome = prepare(
        &request,
        &FakeProcesses::new(),
        &mut crate::NoProgress,
        &cancelled,
    );
    assert!(matches!(outcome, Ok(Outcome::Cancelled)));
    assert_eq!(snapshot(world.dir.path()), before);
}

#[test]
fn the_tree_is_built_when_it_is_asked_for_and_not_there() {
    let world = World::new();
    let without = world.prepare(PrepareRequest::default()).unwrap();
    assert_eq!((without.staged, without.placed), (None, None));
    assert!(!world.root().join("staging").join("Default").exists());
    let stage = |staging| {
        world.prepare(PrepareRequest {
            staging,
            ..PrepareRequest::default()
        })
    };
    let built = stage(Staging::WhenOld).unwrap();
    assert!(built.staged.is_some_and(|files| files >= 6), "{built:?}");
    assert!(stage(Staging::Again).unwrap().staged.is_some());
}

fn saves(world: &World) -> PathBuf {
    world.root().join("profiles/Default/saves")
}

#[test]
fn the_saves_are_backed_up_once_and_a_change_is_seen_afterwards() {
    let world = World::new();
    let ask = || PrepareRequest {
        back_up_saves: true,
        ..PrepareRequest::default()
    };
    assert_eq!(world.prepare(ask()).unwrap().backup, None, "no saves yet");
    write_file(&saves(&world), "Save 1.fos", b"one");
    write_file(&saves(&world), "Save 2.fos", b"two");
    let prepared = world.prepare(ask()).unwrap();
    let id = prepared.backup.clone().unwrap();
    let copy: PathBuf = [".nvmod", "saves-backup", &id, "files", "Save 1.fos"]
        .iter()
        .collect();
    assert_eq!(std::fs::read(world.root().join(copy)).unwrap(), b"one");
    // The game writes a save, changes one and loses one.
    write_file(&saves(&world), "Save 1.fos", b"one, later");
    write_file(&saves(&world), "Save 3.fos", b"three");
    std::fs::remove_file(saves(&world).join("Save 2.fos")).unwrap();
    let finished = prepared.finish();
    let seen: Vec<(&str, &str, bool)> = finished
        .saves
        .iter()
        .map(|c| (c.name.as_str(), c.kind, c.expected))
        .collect();
    assert_eq!(
        seen,
        [
            ("Save 1.fos", "modified", true),
            ("Save 3.fos", "added", true),
            ("Save 2.fos", "removed", false),
        ]
    );
    assert_eq!(finished.collected, 0);
    assert_eq!(finished.warnings.len(), 1, "{:?}", finished.warnings);
}

#[test]
fn saves_that_the_newest_backup_holds_are_not_copied_again() {
    let world = World::new();
    let ask = || PrepareRequest {
        back_up_saves: true,
        ..PrepareRequest::default()
    };
    write_file(&saves(&world), "Save 1.fos", b"one");
    assert!(world.prepare(ask()).unwrap().backup.is_some());
    assert_eq!(world.prepare(ask()).unwrap().backup, None);
    write_file(&saves(&world), "Save 1.fos", b"one, later");
    assert!(world.prepare(ask()).unwrap().backup.is_some());
    write_file(&saves(&world), "Save 1.fos", b"again");
    assert_eq!(
        world.prepare(PrepareRequest::default()).unwrap().backup,
        None,
        "nobody asked"
    );
}

/// Puts a file where the save folder belongs, which no system can read as a folder.
fn block_the_saves(world: &World) {
    let _ = std::fs::remove_dir_all(saves(world));
    std::fs::write(saves(world), "in the way").unwrap();
}

#[test]
fn nothing_is_started_while_the_saves_cannot_be_read() {
    for back_up_saves in [true, false] {
        let world = World::new();
        block_the_saves(&world);
        let error = world
            .prepare(PrepareRequest {
                back_up_saves,
                ..PrepareRequest::default()
            })
            .unwrap_err();
        assert_eq!(error.kind, ErrorKind::Refused);
        let why = error.to_string();
        assert!(why.contains("nothing was started"), "{why}");
        assert!(why.contains("saves"), "{why}");
    }
}

#[test]
fn saves_that_cannot_be_read_after_the_game_are_a_warning_and_not_no_change() {
    let world = World::new();
    write_file(&saves(&world), "Save 1.fos", b"one");
    let prepared = world.prepare(PrepareRequest::default()).unwrap();
    block_the_saves(&world);
    let finished = prepared.finish();
    assert_eq!(finished.saves, []);
    assert!(
        finished.warnings[0].contains("nobody can say which ones changed"),
        "{:?}",
        finished.warnings
    );
}

#[test]
fn without_a_prefix_the_profile_is_not_placed_and_that_is_said() {
    let world = World::new();
    let prepared = world
        .prepare(PrepareRequest {
            place: true,
            ..PrepareRequest::default()
        })
        .unwrap();
    assert_eq!(prepared.placed, None);
    assert!(
        prepared.notes[0].starts_with("the Profile is not placed"),
        "{:?}",
        prepared.notes
    );
}

/// The folders of a prefix, and links between them, are what a Wine prefix on Linux or macOS has.
/// Cancels when it hears of the step `.0`.
#[cfg(unix)]
struct CancelsAt(&'static str, CancelToken);

#[cfg(unix)]
impl nvbase_jobs::ProgressSink<crate::Event> for CancelsAt {
    fn report(&mut self, event: &crate::Event) {
        if event.step == self.0 {
            self.1.cancel();
        }
    }
}

#[cfg(unix)]
#[test]
fn a_start_that_is_cancelled_has_placed_nothing_in_the_prefix() {
    let world = World::new();
    let prefix = world.root().join("compatdata/pfx/drive_c/users/steamuser");
    std::fs::create_dir_all(&prefix).unwrap();
    let before = snapshot(&prefix);
    let request = PrepareRequest {
        instance: world.root(),
        place: true,
        back_up_saves: true,
        ..PrepareRequest::default()
    };
    for step in ["check", "saves", "place"] {
        let cancel = CancelToken::new();
        let mut progress = CancelsAt(step, cancel.clone());
        let outcome = prepare(&request, &FakeProcesses::new(), &mut progress, &cancel).unwrap();
        assert!(cancel.is_cancelled(), "{step}");
        assert!(matches!(outcome, crate::Outcome::Cancelled), "{step}");
        assert_eq!(snapshot(&prefix), before, "{step}");
    }
}

#[cfg(unix)]
#[test]
fn the_profile_is_placed_in_the_prefix_and_what_the_game_changes_there_comes_back() {
    let world = World::new();
    world.profile(
        "settings.ini",
        "[General]\r\nLocalSaves=true\r\nLocalSettings=true\r\n",
    );
    let user = std::path::Path::new("compatdata/pfx/drive_c/users/steamuser");
    std::fs::create_dir_all(world.root().join(user)).unwrap();
    let prepared = world
        .prepare(PrepareRequest {
            place: true,
            ..PrepareRequest::default()
        })
        .unwrap();
    assert!(prepared.placed.is_some_and(|n| n > 0), "{prepared:?}");
    let prefs = world
        .root()
        .join(user)
        .join("Documents/My Games/FalloutNV/falloutprefs.ini");
    std::fs::write(&prefs, "[Display]\r\niSize W=1920\r\n").unwrap();
    let finished = prepared.finish();
    assert!(finished.collected > 0, "{finished:?}");
    assert_eq!(finished.warnings, <[&str; 0]>::default());
    let kept = world.root().join("profiles/Default/falloutprefs.ini");
    assert!(std::fs::read_to_string(kept).unwrap().contains("iSize W"));
}

#[test]
fn the_list_of_programs_changes_only_when_it_is_no_dry_run_and_the_program_exists() {
    let world = World::new();
    write_file(&world.root(), "editor.exe", b"made up");
    let binary = world.root().join("editor.exe").display().to_string();
    let program = |title: &str, binary: &str| Executable {
        title: title.to_owned(),
        binary: binary.to_owned(),
        arguments: "-d \"%DATA%\"".to_owned(),
        working_directory: None,
        steam_app_id: None,
        hidden: false,
    };
    let change = |change: &ProgramChange, dry_run| {
        change_programs(
            &world.root(),
            change,
            dry_run,
            &mut crate::NoProgress,
            &CancelToken::new(),
        )
        .map(|outcome| outcome.done().unwrap())
    };
    let listed = || {
        programs(&world.root(), &mut crate::NoProgress, &CancelToken::new())
            .unwrap()
            .done()
            .unwrap()
    };
    let add = ProgramChange::Add(program("Editor", &binary));
    let planned = change(&add, true).unwrap();
    assert_eq!(listed(), []);
    assert_eq!(change(&add, false).unwrap(), planned);
    assert_eq!(listed(), planned.after);
    let edit = ProgramChange::Edit {
        title: "EDITOR".to_owned(),
        patch: Patch {
            hidden: Some(true),
            ..Patch::default()
        },
    };
    let done = change(&edit, false).unwrap();
    assert_eq!((done.before.len(), done.after.len()), (1, 1));
    assert!(done.after[0].hidden && !done.before[0].hidden);
    for refused in [
        ProgramChange::Add(program("Editor", &binary)),
        ProgramChange::Add(program("Other", "/no/such/program")),
        ProgramChange::Add(program("Game", &binary)),
        ProgramChange::Add(program("nvengine", &binary)),
        ProgramChange::Remove {
            title: "Other".to_owned(),
        },
        ProgramChange::Import { mo2: world.root() },
    ] {
        let error = change(&refused, false).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Refused, "{refused:?}");
    }
    let remove = ProgramChange::Remove {
        title: "editor".to_owned(),
    };
    assert_eq!(change(&remove, false).unwrap().after, []);
    assert_eq!(listed(), []);
}

#[test]
fn a_plan_repairs_wrong_file_times_and_starts_the_game_as_the_verification_says() {
    let world = World::new();
    let proton = world.dir.path().join("proton");
    std::fs::write(&proton, b"made up").unwrap();
    let proton = Some(proton.display().to_string());
    let planned = || {
        let request = PlanRequest {
            instance: world.root(),
            profile: None,
            target: "game".into(),
            args: Vec::new(),
            proton: proton.clone(),
            steam_client: None,
            via_proton: false,
            viewer: None,
            restage: false,
            no_stage: false,
        };
        let plan = plan(&request, &mut crate::NoProgress, &CancelToken::new());
        plan.unwrap().done().unwrap()
    };
    world
        .prepare(PrepareRequest {
            staging: Staging::WhenOld,
            ..PrepareRequest::default()
        })
        .unwrap();
    let plan = planned();
    assert_eq!(plan.staging, StagingAction::Current);
    let instance = NvmodInstance::open_read_only(&world.root()).unwrap();
    let verified = nvmod_instance::launch_plan(&instance, proton.as_deref());
    let platform = if cfg!(windows) { "windows" } else { "linux" };
    let mut entries = verified.entries.iter();
    let entry = entries.find(|e| e.platform == platform).unwrap();
    assert_eq!(plan.command.program, entry.program);
    assert_eq!(plan.command.args, entry.args);
    assert_eq!(plan.command.working_dir, PathBuf::from(&entry.working_dir));
    for (name, value) in &entry.env {
        assert_eq!(plan.command.env.get(name), Some(value), "{name}");
    }
    if cfg!(not(windows)) {
        assert!(plan.via_proton);
        assert_eq!(Some(&plan.command.program), proton.as_ref());
        assert!(plan.command.env.contains_key("STEAM_COMPAT_DATA_PATH"));
    }

    let plugin = world.root().join("staging/Default/data/low.esp");
    let late = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_900_000_000);
    let plugin = std::fs::OpenOptions::new().write(true).open(plugin);
    plugin.unwrap().set_modified(late).unwrap();
    let StagingAction::Rebuild { reason } = planned().staging else {
        panic!("the tree is used with wrong times");
    };
    assert!(reason.contains("file times"), "{reason}");
}
