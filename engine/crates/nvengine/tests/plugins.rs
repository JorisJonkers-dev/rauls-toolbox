// SPDX-License-Identifier: GPL-3.0-only

//! What the built program says about the plugins of a launch plan.

use std::fs;
use std::process::Command;

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::{TempDir, write_file};
use nvplay_contract::events::{Event, Level, parse_line};
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::{ExitCode, Verb};
use nvplay_ownership::Ownership;

/// The answer of the engine: its exit code, and what it says at each level.
struct Answer {
    code: Option<ExitCode>,
    warnings: Vec<String>,
    errors: Vec<String>,
}

/// Asks the engine about a plan with the folders `game` and `mod` of `root`.
fn ask(verb: Verb, root: &TempDir, plugins: &[String]) -> Answer {
    let path = |name: &str| root.path().join(name).to_str().unwrap().to_owned();
    for folder in ["game", "mod"] {
        fs::create_dir_all(root.path().join(folder)).unwrap();
    }
    let document = LaunchPlan {
        data_folders: vec![path("game"), path("mod")],
        plugins: plugins.to_vec(),
        saves_folder: path("saves"),
        overwrite_folder: path("overwrite"),
        ownership_record: path("record.json"),
        ..LaunchPlan::default()
    };
    let plan = root.path().join("plan.json");
    fs::write(&plan, document.sealed().to_json()).unwrap();
    fs::write(path("record.json"), Ownership::for_tests().to_json()).unwrap();
    let invocation = match verb {
        Verb::Play => Invocation::Play {
            plan,
            stop_file: None,
        },
        _ => Invocation::Check { plan },
    };
    let output = Command::new(env!("CARGO_BIN_EXE_nvengine"))
        .args(invocation.args())
        // The log of this run is not for the person whose machine this is.
        .env("NVMOD_STATE_DIR", root.path().join("state"))
        .output()
        .unwrap();
    let code = output.status.code().and_then(|code| code.try_into().ok());
    let mut answer = Answer {
        code: code.and_then(ExitCode::from_code),
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    for line in String::from_utf8(output.stdout).unwrap().lines() {
        match parse_line(line).unwrap() {
            Some(Event::Log {
                level: Level::Warning,
                message,
            }) => answer.warnings.push(message),
            Some(Event::Log { message, .. }) => answer.errors.push(message),
            _ => {}
        }
    }
    answer
}

/// A plugin with one master and these records.
fn plugin(records: impl IntoIterator<Item = RecordSpec>) -> Vec<u8> {
    let group = GroupSpec::top(b"CELL");
    PluginFile::new()
        .master("Base.esm")
        .group(records.into_iter().fold(group, GroupSpec::record))
        .build()
}

/// A reference to the object 7 of the master, with this many bytes for its place.
fn reference(form_id: u32, place: usize) -> RecordSpec {
    RecordSpec::new(b"REFR", form_id)
        .sub(b"NAME", &7_u32.to_le_bytes())
        .sub(b"DATA", &vec![0; place])
}

#[test]
fn a_damaged_record_is_named_with_its_plugin() {
    let root = TempDir::new("engine-check-damaged");
    write_file(root.path(), "game/Base.esm", &PluginFile::new().build());
    // The first one is whole, and the place of the second one is cut.
    let records = [reference(0x0100_0010, 24), reference(0x0100_0011, 5)];
    write_file(root.path(), "mod/Lamps.esp", &plugin(records));
    let plugins = ["Base.esm", "Lamps.esp"].map(str::to_owned);

    let answer = ask(Verb::Check, &root, &plugins);
    let [warning] = &answer.warnings[..] else {
        panic!("{:?}", answer.warnings)
    };
    let named = "Lamps.esp: REFR Lamps.esp:000011 is left out: DATA does not fit its layout";
    assert!(warning.starts_with(named), "{warning}");
    // The check ends as it does with a plugin that is whole.
    assert_eq!(answer.code, Some(ExitCode::Ok));
    assert_eq!(answer.errors.len(), 0);

    // `play` starts no game yet, so it reads no plugin.
    let answer = ask(Verb::Play, &root, &plugins);
    assert_eq!(answer.code, Some(ExitCode::Failed));
    assert_eq!((answer.warnings.len(), answer.errors.len()), (0, 1));
}

#[test]
fn three_hundred_plugins_are_read() {
    let root = TempDir::new("engine-check-many");
    write_file(root.path(), "game/Base.esm", &PluginFile::new().build());
    let mut plugins = vec!["Base.esm".to_owned()];
    for number in 1..=300 {
        let name = format!("Lamps {number}.esp");
        // Every one has a record that is damaged, so each says that it was read.
        let bytes = plugin([reference(0x0100_0010, 5)]);
        write_file(root.path(), &format!("mod/{name}"), &bytes);
        plugins.push(name);
    }
    let answer = ask(Verb::Check, &root, &plugins);
    assert_eq!(answer.code, Some(ExitCode::Ok));
    assert_eq!(answer.warnings.len(), 300);
    for (warning, name) in answer.warnings.iter().zip(&plugins[1..]) {
        let named = format!("{name}: REFR {name}:000010 is left out: ");
        assert!(warning.starts_with(&named), "{warning}");
    }
}

#[test]
fn a_plugin_that_is_gone_makes_the_plan_stale() {
    let root = TempDir::new("engine-check-gone");
    write_file(root.path(), "game/Base.esm", &PluginFile::new().build());
    let plugins = ["Base.esm", "Lamps.esp"].map(str::to_owned);
    for verb in [Verb::Check, Verb::Play] {
        let answer = ask(verb, &root, &plugins);
        assert_eq!(answer.code, Some(ExitCode::StalePlan));
        assert_eq!(answer.errors, ["Lamps.esp is not there any more"]);
    }
}
