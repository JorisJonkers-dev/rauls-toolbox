// SPDX-License-Identifier: GPL-3.0-only

//! The built program checks a made-up New Vegas, a made-up Fallout 3 and a made-up Tale of Two
//! Wastelands, each with the plan that Raul would write for it. The plugins have the names of the
//! original ones and hold nothing but what is written here.

use std::fs;
use std::process::Command;

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::{TempDir, write_file};
use nvplay_contract::events::{Event, parse_line};
use nvplay_contract::game::{Game, Played};
use nvplay_contract::invoke::Invocation;
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::ExitCode;
use nvplay_ownership::Ownership;

/// A plugin with these masters and one reference, to the object 7 of the first plugin.
fn plugin(masters: &[&str]) -> Vec<u8> {
    let own = u32::try_from(masters.len()).unwrap() << 24;
    let place = [0_f32; 6].map(f32::to_le_bytes).concat();
    let reference = RecordSpec::new(b"REFR", own | 0x10)
        .sub(b"NAME", &7_u32.to_le_bytes())
        .sub(b"DATA", &place);
    let file = masters.iter().fold(PluginFile::new(), |f, m| f.master(m));
    file.group(GroupSpec::top(b"CELL").record(reference))
        .build()
}

/// What the engine says to a check of these plugins, played with the program of `game`: its exit code,
/// its warnings and errors, and the lines for a person.
fn check(root: &TempDir, game: Game, plugins: &[&str]) -> (ExitCode, Vec<String>, String) {
    let path = |name: &str| root.path().join(name).to_str().unwrap().to_owned();
    let plugins: Vec<String> = plugins.iter().map(|&name| name.to_owned()).collect();
    let document = LaunchPlan {
        data_folders: vec![path("game"), path("mod")],
        games: Played::with(game, &plugins).games.to_vec(),
        plugins,
        saves_folder: path("saves"),
        overwrite_folder: path("overwrite"),
        ownership_record: path("record.json"),
        ..LaunchPlan::default()
    };
    let plan = root.path().join("plan.json");
    fs::write(&plan, document.sealed().to_json()).unwrap();
    fs::write(path("record.json"), Ownership::for_tests().to_json()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_nvengine"))
        .args(Invocation::Check { plan }.args())
        .env("NVMOD_STATE_DIR", root.path().join("state"))
        .env("NVMOD_LOG", "info")
        .output()
        .unwrap();
    let code = output.status.code().and_then(|code| code.try_into().ok());
    let events = String::from_utf8(output.stdout).unwrap();
    let events = events.lines().map(|line| parse_line(line).unwrap());
    let said = events.filter_map(|event| match event {
        Some(Event::Log { message, .. }) => Some(message),
        _ => None,
    });
    let code = code.and_then(ExitCode::from_code).unwrap();
    (
        code,
        said.collect(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn each_game_is_checked_as_the_game_it_is() {
    let root = TempDir::new("engine-games");
    let (nv, f3, ttw) = ("FalloutNV.esm", "Fallout3.esm", "TaleOfTwoWastelands.esm");
    for folder in ["game", "mod"] {
        fs::create_dir_all(root.path().join(folder)).unwrap();
    }
    let worlds = [
        ("Fallout: New Vegas", Game::NewVegas, vec![nv]),
        ("Fallout 3", Game::Fallout3, vec![f3]),
        ("Tale of Two Wastelands", Game::NewVegas, vec![nv, f3, ttw]),
    ];
    for (name, game, plugins) in worlds {
        write_file(root.path(), &format!("game/{}", plugins[0]), &plugin(&[]));
        // What Tale of Two Wastelands brings comes as a mod.
        for (at, own) in plugins.iter().enumerate().skip(1) {
            write_file(root.path(), &format!("mod/{own}"), &plugin(&plugins[..at]));
        }
        let (code, said, log) = check(&root, game, &plugins);
        assert_eq!(code, ExitCode::Ok, "{name}: {said:?}");
        assert_eq!(said, [""; 0], "{name}");
        let read = format!("game={name} plugins={}", plugins.len());
        assert!(log.contains(&read), "{name}: {log}");
    }
}
