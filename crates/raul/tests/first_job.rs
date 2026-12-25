// SPDX-License-Identifier: GPL-3.0-only
//! A refusal ends with a command to do first: the line works as it is printed, when a shell gets it.
//!
//! What the line says is shown in `raul-job` and `raul-jobs`. Only the program and a shell show that it works.
#![cfg(unix)]
// This test starts the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use lodwright_testkit::plugin::PluginBuilder;
use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec};

/// The order of the made-up rules, which is not the one of the Profile.
const RULES: &str = "plugins:\n  - {name: Patch.esp, after: [Base.esp]}\n";

/// `raul`, or a shell that finds it by that name, with nothing of the environment of this machine.
fn command(program: &str, home: &Path) -> Command {
    let raul = Path::new(env!("CARGO_BIN_EXE_raul"));
    let path = format!(
        "{}:/usr/bin:/bin",
        raul.parent().expect("a folder").display()
    );
    let mut command = Command::new(program);
    command
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("RAUL_CONFIG_DIR", home.join("config"))
        .env("NVMOD_STATE_DIR", home.join("state"));
    command
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// An Instance with the Profile `Raul's long way`, which was never put together. The words after `raul sort` that sort it.
fn never_staged(home: &Path) -> [PathBuf; 2] {
    let at = |name: &str| home.join(name);
    BaseBuilder::steam().write(&at("game"));
    let plugin = PluginBuilder::new().build();
    std::fs::write(at("game/Data/FalloutNV.esm"), &plugin).expect("a master");
    let core = ["Patch.esp", "Base.esp"].iter();
    Mo2Builder::new(&at("game"))
        .mod_dir(core.fold(ModSpec::new("Core"), |core, name| core.file(name, &plugin)))
        .profile(
            "Raul's long way",
            &["+Core"],
            &["FalloutNV.esm", "Patch.esp", "Base.esp"],
        )
        .write(&at("mo2"));
    let folder = serde_json::json!(at("main"));
    let settings = format!(
        "schema_version = 1\n[instances]\ncurrent = \"main\"\n[instances.folders]\nmain = {folder}\n"
    );
    std::fs::create_dir_all(at("config")).expect("config folder");
    std::fs::write(at("config/config.toml"), settings).expect("settings");
    std::fs::write(at("rules.yaml"), RULES).expect("rules");
    let out = command(env!("CARGO_BIN_EXE_raul"), home)
        .args(["instance", "import-mo2", "--instance", "main", "--yes"])
        .arg("--mo2")
        .arg(at("mo2"))
        .arg("--game")
        .arg(at("game"))
        .output()
        .expect("raul runs");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    ["--masterlist".into(), at("rules.yaml")]
}

#[test]
fn the_line_that_a_refused_sort_ends_with_makes_the_sort_work() {
    let temp = tempfile::tempdir().expect("temp dir");
    let home = temp.path();
    let rules = never_staged(home);
    let sort = || {
        command(env!("CARGO_BIN_EXE_raul"), home)
            .args(["sort", "--yes"])
            .args(&rules)
            .output()
            .expect("raul runs")
    };
    let refused = sort();
    let says = said(&refused);
    assert_eq!(refused.status.code(), Some(2), "{says}");
    let line = says.trim_end().lines().last().expect("a last line").trim();
    assert!(line.starts_with("raul profile stage "), "{says}");

    // The question of the command is answered here, as a player answers it.
    let pasted = command("sh", home)
        .arg("-c")
        .arg(format!("{line} --yes"))
        .output()
        .expect("a shell");
    assert_eq!(pasted.status.code(), Some(0), "{line}: {}", said(&pasted));
    let sorted = sort();
    assert_eq!(sorted.status.code(), Some(0), "{}", said(&sorted));
    let order = home.join("main/profiles/Raul's long way/loadorder.txt");
    let order = std::fs::read_to_string(order).expect("the Load order");
    let place = |name: &str| order.find(name).expect("in the Load order");
    assert!(place("Base.esp") < place("Patch.esp"), "{order}");
}
