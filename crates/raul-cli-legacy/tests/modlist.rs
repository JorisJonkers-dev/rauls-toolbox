// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist list|show|plan` on a synthetic Instance and a synthetic list. No game or mod data is used.
#![allow(clippy::disallowed_methods)] // the tests run the built binary

use raul_testkit::{covers, ids};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::{BaseBuilder, snapshot};
use serde_json::Value;

const LIST: &str = r#"
schema = "raul-modlist/1"
id = "tiny"
name = "Tiny"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "alpha"
name = "Alpha"
source = { type = "nexus", game = "newvegas", mod = 100, file = 7, file_name = "Alpha.7z" }
[[mods]]
id = "beta"
name = "Beta"
source = { type = "nexus", game = "newvegas", mod = 200, file_name = "Beta.7z", uploaded = 1700000000 }
[[mods]]
id = "gamma"
name = "Gamma"
source = { type = "manual", note = "ask the author" }
[[mods]]
id = "delta"
name = "Delta"
enabled = false
why_off = "replaced"
source = { type = "manual" }
"#;

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    /// An Instance with the Profile `Default` and the Mod `Alpha` installed.
    fn new(label: &str) -> Fixture {
        let f = Fixture {
            root: TempDir::new(label),
        };
        let base = f.path("FalloutNV");
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&base);
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let inst = f.path("instance");
        f.ok(&["init", "--base", s(&base), "--instance", s(&inst)]);
        f.ok(&["profile", "create", "--instance", s(&inst)]);
        write_file(
            &f.path("src/Alpha"),
            "Alpha.esp",
            &PluginBuilder::new().build(),
        );
        f.ok(&[
            "install",
            s(&f.path("src/Alpha")),
            "--instance",
            s(&inst),
            "--name",
            "Alpha",
        ]);
        std::fs::write(f.path("tiny.toml"), LIST).unwrap();
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn raul(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"))
            .output()
            .expect("raul runs")
    }

    fn ok(&self, args: &[&str]) -> Output {
        let out = self.raul(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out
    }

    fn plan(&self, extra: &[&str]) -> Output {
        let (list, inst) = (self.path("tiny.toml"), self.path("instance"));
        let mut args = vec!["modlist", "plan", s(&list), "--instance", s(&inst)];
        args.extend_from_slice(extra);
        self.raul(&args)
    }
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn the_plan_says_what_the_profile_has_and_where_to_get_the_rest_in_install_order() {
    covers(&[ids::mods::modlist::COMMAND_PLAN]);
    let f = Fixture::new("modlist-plan");
    let out = f.plan(&[]);
    assert!(out.status.success(), "{out:?}");
    let t = text(&out);
    assert!(
        t.starts_with("Tiny: 1 present, 2 to get, 1 switched off by the list\n"),
        "{t}"
    );
    assert!(t.contains("   2. Beta\n      Nexus: https://www.nexusmods.com/newvegas/mods/200?tab=files -> Beta.7z\n"), "{t}");
    assert!(
        t.contains("   3. Gamma\n      by hand: ask the author\n"),
        "{t}"
    );
    assert!(
        !t.contains("Alpha") && !t.contains("Delta"),
        "a present or switched-off Mod is not listed to get: {t}"
    );
    assert!(t.find("Beta").unwrap() < t.find("Gamma").unwrap());
}

#[test]
fn the_plan_as_json_carries_counts_and_each_missing_mods_page() {
    let f = Fixture::new("modlist-plan-json");
    let out = f.plan(&["--json"]);
    assert!(out.status.success(), "{out:?}");
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        doc["counts"],
        serde_json::json!({ "present": 1, "missing": 2, "skipped": 1 })
    );
    let beta = &doc["items"][1];
    assert_eq!(
        (beta["id"].as_str(), beta["state"].as_str()),
        (Some("beta"), Some("missing"))
    );
    assert_eq!(
        beta["acquire"]["page"],
        "https://www.nexusmods.com/newvegas/mods/200?tab=files"
    );
}

#[test]
fn the_plan_writes_nothing() {
    covers(&[ids::mods::modlist::COMMAND_PLAN]);
    let f = Fixture::new("modlist-plan-readonly");
    let before = snapshot(&f.path("instance"));
    assert!(f.plan(&[]).status.success());
    assert_eq!(snapshot(&f.path("instance")), before);
}

#[test]
fn the_plan_of_a_list_the_profile_has_none_of_is_every_mod_in_order() {
    let f = Fixture::new("modlist-plan-bundled");
    let inst = f.path("instance");
    let out = f.ok(&[
        "modlist",
        "plan",
        "beautiful",
        "--instance",
        s(&inst),
        "--json",
    ]);
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["counts"]["present"], 0);
    assert_eq!(doc["counts"]["missing"], 330);
    assert_eq!(doc["items"][0]["name"], "Tale of Two Wastelands");
}

#[test]
fn the_plan_of_each_subset_of_beautiful_is_its_own_mods_in_order() {
    let f = Fixture::new("modlist-plan-subsets");
    let inst = f.path("instance");
    for (id, enabled) in [
        ("essentials", 48),
        ("beautiful-lite", 76),
        ("vanilla-plus", 98),
    ] {
        let out = f.ok(&["modlist", "plan", id, "--instance", s(&inst), "--json"]);
        let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(doc["counts"]["present"], 0, "{id}");
        assert_eq!(doc["counts"]["missing"], enabled, "{id}");
        assert_eq!(doc["items"][0]["name"], "Tale of Two Wastelands", "{id}");
    }
}

#[test]
fn without_an_instance_the_plan_is_refused_and_says_how_to_name_one() {
    let f = Fixture::new("modlist-plan-no-instance");
    let list = f.path("tiny.toml");
    let out = f.raul(&["modlist", "plan", s(&list)]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("no Instance: pass --instance <dir>"),
        "{out:?}"
    );
}

#[test]
fn a_list_that_is_neither_carried_nor_a_file_is_refused() {
    let f = Fixture::new("modlist-unknown");
    let out = f.raul(&["modlist", "show", "no-such-list"]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(
            "neither a list raul carries (beautiful, essentials, beautiful-lite, vanilla-plus)"
        ),
        "{out:?}"
    );
}

#[test]
fn a_broken_list_file_is_refused_with_its_problems() {
    let f = Fixture::new("modlist-broken");
    std::fs::write(
        f.path("bad.toml"),
        LIST.replace("why_off = \"replaced\"\n", ""),
    )
    .unwrap();
    let bad = f.path("bad.toml");
    let out = f.raul(&["modlist", "show", s(&bad)]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("does not say why"),
        "{out:?}"
    );
}

#[test]
fn list_and_show_name_the_bundled_list_and_its_mods() {
    let f = Fixture::new("modlist-show");
    assert_eq!(
        text(&f.ok(&["modlist", "list"])),
        "beautiful: Beautiful, 332 Mods\n\
         essentials: Essentials, 48 Mods\n\
         beautiful-lite: Beautiful Lite, 76 Mods\n\
         vanilla-plus: Vanilla+, 98 Mods\n"
    );
    for (id, mods) in [
        ("essentials", 48),
        ("beautiful-lite", 76),
        ("vanilla-plus", 98),
    ] {
        let json: Value =
            serde_json::from_str(&text(&f.ok(&["modlist", "show", id, "--json"]))).unwrap();
        assert_eq!(json["id"], id);
        assert!(
            json["description"].as_str().is_some_and(|d| !d.is_empty()),
            "{id} has no description"
        );
        assert_eq!(json["mods"].as_array().unwrap().len(), mods, "{id}");
    }
    let listed: Value = serde_json::from_str(&text(&f.ok(&["modlist", "list", "--json"]))).unwrap();
    assert_eq!(listed["lists"].as_array().unwrap().len(), 4);
    assert!(
        listed["lists"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["bundled"] == true)
    );
    let shown = text(&f.ok(&["modlist", "show", "beautiful"]));
    assert!(
        shown.contains("Lucky 38 Exterior Remastered  [Nexus]"),
        "{shown}"
    );
    let json: Value =
        serde_json::from_str(&text(&f.ok(&["modlist", "show", "beautiful", "--json"]))).unwrap();
    assert_eq!(json["mods"].as_array().unwrap().len(), 332);
}

#[test]
fn a_command_line_that_is_not_understood_is_a_usage_error() {
    let f = Fixture::new("modlist-usage");
    assert_eq!(
        f.raul(&["modlist"]).status.code(),
        Some(i32::from(raul_cli_legacy::USAGE))
    );
    assert_eq!(
        f.raul(&["modlist", "plan"]).status.code(),
        Some(i32::from(raul_cli_legacy::USAGE))
    );
    assert_eq!(
        f.raul(&["modlist", "list", "--bogus"]).status.code(),
        Some(i32::from(raul_cli_legacy::USAGE))
    );
}

/// Write a 7z archive of `files` at `path`, making its folder.
fn make_7z(path: &Path, files: &[(&str, &[u8])]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut writer = sevenz_rust2::ArchiveWriter::create(path).unwrap();
    for (name, data) in files {
        writer
            .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(*data))
            .unwrap();
    }
    writer.finish().unwrap();
}

#[test]
fn fetch_prints_the_page_of_each_missing_mod_and_nothing_for_a_present_one() {
    let f = Fixture::new("modlist-fetch");
    let (list, inst) = (f.path("tiny.toml"), f.path("instance"));
    let out = f.ok(&["modlist", "fetch", s(&list), "--instance", s(&inst)]);
    let t = text(&out);
    assert!(
        t.contains("   2. Beta\n      https://www.nexusmods.com/newvegas/mods/200?tab=files\n"),
        "{t}"
    );
    assert!(t.contains("Gamma: by hand, ask the author"), "{t}");
    assert!(!t.contains("Alpha") && !t.contains("Delta"), "{t}");
    let all = f.ok(&["modlist", "fetch", s(&list), "--all"]);
    assert!(text(&all).contains("Alpha"), "--all needs no Instance");
}

#[cfg(unix)]
#[test]
fn fetch_open_starts_the_opener_once_per_page_up_to_the_limit() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new("modlist-fetch-open");
    let (list, inst) = (f.path("tiny.toml"), f.path("instance"));
    let log = f.path("opened.txt");
    let opener = f.path("opener.sh");
    std::fs::write(
        &opener,
        format!("#!/bin/sh\necho \"$1\" >> '{}'\n", log.display()),
    )
    .unwrap();
    std::fs::set_permissions(&opener, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = |extra: &[&str]| {
        let mut args = vec!["modlist", "fetch", s(&list), "--all", "--open"];
        args.extend_from_slice(extra);
        let _ = &inst;
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("RAUL_URL_OPENER", &opener)
            .env("RAUL_CONFIG_DIR", f.path("config"))
            .output()
            .unwrap()
    };
    let out = run(&["--limit", "2"]);
    assert!(out.status.success(), "{out:?}");
    let seen = std::fs::read_to_string(&log).unwrap();
    assert_eq!(
        seen.lines().collect::<Vec<_>>(),
        [
            "https://www.nexusmods.com/newvegas/mods/100?tab=files&file_id=7",
            "https://www.nexusmods.com/newvegas/mods/200?tab=files"
        ]
    );
    assert!(text(&out).contains("Opened 2 page(s)."), "{}", text(&out));
}

#[test]
fn fetch_open_with_an_opener_that_is_missing_fails_with_a_line_per_page() {
    let f = Fixture::new("modlist-fetch-noopener");
    let list = f.path("tiny.toml");
    let out = Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
        .args([
            "modlist",
            "fetch",
            s(&list),
            "--all",
            "--open",
            "--limit",
            "1",
        ])
        .env("RAUL_URL_OPENER", f.path("no-such-opener"))
        .env("RAUL_CONFIG_DIR", f.path("config"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
    assert!(
        text(&out).contains("could not open the page of Alpha"),
        "{}",
        text(&out)
    );
}

fn watch_once(f: &Fixture, extra: &[&str]) -> Output {
    let (list, inst, dl) = (f.path("tiny.toml"), f.path("instance"), f.path("Downloads"));
    let mut args = vec![
        "modlist",
        "watch",
        s(&list),
        "--once",
        "--instance",
        s(&inst),
        "--downloads",
        s(&dl),
    ];
    args.extend_from_slice(extra);
    f.raul(&args)
}

#[test]
fn watch_stages_the_archive_it_recognises_and_leaves_everything_else() {
    let f = Fixture::new("modlist-watch-stage");
    let dl = f.path("Downloads");
    make_7z(&dl.join("beta.7z"), &[("Beta.esp", b"x")]);
    std::fs::write(dl.join("holiday.zip"), b"not for the list").unwrap();
    std::fs::write(dl.join("Beta.7z.part"), b"half").unwrap();
    let out = watch_once(&f, &[]);
    assert!(out.status.success(), "{out:?}");
    let t = text(&out);
    assert!(t.contains("beta.7z is Beta (by name); staged in"), "{t}");
    assert!(t.contains("Imported 1; 0 still wanted."), "{t}");
    let staged = f.path("instance/downloads");
    assert!(
        staged.join("Beta.7z").is_file(),
        "kept under the list's name"
    );
    assert!(!staged.join("holiday.zip").exists());
    assert!(
        dl.join("beta.7z").is_file(),
        "the download stays where it was"
    );
}

#[test]
fn watch_json_says_what_was_taken_in_and_what_is_still_wanted() {
    let f = Fixture::new("modlist-watch-json");
    make_7z(&f.path("Downloads/beta.7z"), &[("Beta.esp", b"x")]);
    let out = watch_once(&f, &["--json"]);
    assert!(out.status.success(), "{out:?}");
    let doc: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    assert_eq!(doc["found"][0]["file"], "beta.7z");
    assert_eq!(doc["found"][0]["name"], "Beta");
    assert_eq!(doc["refused"].as_array().unwrap().len(), 0);
    assert_eq!(doc["imported"], 1);
    assert_eq!(doc["wanted"], 0);
}

#[test]
fn watch_json_names_the_mod_and_the_reason_of_a_refused_file() {
    let f = Fixture::new("modlist-watch-json-refused");
    std::fs::write(
        f.path("tiny.toml"),
        LIST.replace(
            "file_name = \"Beta.7z\", uploaded",
            "file_name = \"Beta.7z\", size = 999999, uploaded",
        ),
    )
    .unwrap();
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = watch_once(&f, &["--json"]);
    let doc: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    assert_eq!(doc["refused"][0]["id"], "beta");
    assert_eq!(doc["refused"][0]["file"], "Beta.7z");
    assert!(
        doc["refused"][0]["why"]
            .as_str()
            .unwrap()
            .contains("999999")
    );
    assert_eq!(doc["found"].as_array().unwrap().len(), 0);
}

#[test]
fn watch_install_puts_the_mod_into_the_profile_under_the_lists_name() {
    let f = Fixture::new("modlist-watch-install");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = watch_once(&f, &["--install"]);
    assert!(out.status.success(), "{out:?}");
    assert!(text(&out).contains("installed Beta"), "{}", text(&out));
    let plan = f.plan(&["--json"]);
    let doc: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(doc["counts"]["present"], 2, "Beta is now in the Instance");
}

#[test]
fn watch_refuses_a_file_with_the_listed_name_but_the_wrong_size() {
    let f = Fixture::new("modlist-watch-size");
    std::fs::write(
        f.path("tiny.toml"),
        LIST.replace(
            "file_name = \"Beta.7z\", uploaded",
            "file_name = \"Beta.7z\", size = 999999, uploaded",
        ),
    )
    .unwrap();
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = watch_once(&f, &[]);
    assert_eq!(
        out.status.code(),
        Some(i32::from(raul_cli_legacy::REFUSED)),
        "{out:?}"
    );
    assert!(
        text(&out).contains("Not importing Beta.7z"),
        "{}",
        text(&out)
    );
    assert!(!f.path("instance/downloads/Beta.7z").exists());
}

/// `pick-up` on the fixture's list, with `extra` words after the usual ones.
fn pick_up(f: &Fixture, list: &str, extra: &[&str]) -> Output {
    let (inst, dl) = (f.path("instance"), f.path("Downloads"));
    let mut args = vec![
        "modlist",
        "pick-up",
        list,
        "--instance",
        s(&inst),
        "--downloads",
        s(&dl),
        "--no-fetch",
        "--json",
    ];
    args.extend_from_slice(extra);
    f.raul(&args)
}

#[test]
fn pick_up_keeps_a_browser_copy_under_the_name_the_list_gives_and_ignores_partial_files() {
    let f = Fixture::new("modlist-pick-up");
    let dl = f.path("Downloads");
    // Browsers add " (1)" to a second copy and Safari, Chrome and Firefox leave these while a file is coming.
    make_7z(&dl.join("beta (1).7z"), &[("Beta.esp", b"x")]);
    std::fs::write(dl.join("Beta.7z.crdownload"), b"half").unwrap();
    std::fs::write(dl.join("Beta.7z.part"), b"half").unwrap();
    std::fs::write(dl.join("Beta.7z.download"), b"half").unwrap();
    let out = pick_up(&f, s(&f.path("tiny.toml")), &[]);
    assert!(out.status.success(), "{out:?}");
    let doc: Value = serde_json::from_slice(&out.stdout).expect("one JSON document");
    assert_eq!(doc["found"][0]["name"], "Beta");
    assert_eq!(doc["found"][0]["file"], "beta (1).7z");
    assert!(
        f.path("instance/downloads/Beta.7z").is_file(),
        "kept under the list's name, so the install finds it"
    );
    assert!(
        !f.path("instance/downloads/Beta.7z.part").exists(),
        "a partial download is left alone"
    );
    assert_eq!(doc["wanted"], 0);
}

#[test]
fn pick_up_takes_another_version_of_a_by_hand_file_and_says_what_is_still_waited_for() {
    let f = Fixture::new("modlist-pick-up-version");
    let list = f.path("hand.toml");
    std::fs::write(
        &list,
        LIST.replace(
            "source = { type = \"manual\", note = \"ask the author\" }",
            "source = { type = \"manual\", url = \"https://example.org/gamma\", file_name = \"Gamma_Mod_8.95.7z\" }\nhow = \"Download Gamma from the page\"",
        ),
    )
    .unwrap();
    make_7z(
        &f.path("Downloads/Gamma Mod 948.1.7z"),
        &[("Gamma.esp", b"x")],
    );
    let out = pick_up(&f, s(&list), &[]);
    assert!(out.status.success(), "{out:?}");
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["found"][0]["name"], "Gamma");
    assert!(f.path("instance/downloads/Gamma_Mod_8.95.7z").is_file());
    // Beta has no file in Downloads yet: it is still waited for, with its page.
    let waiting = doc["waiting"].as_array().unwrap();
    assert!(waiting.iter().any(|w| w["id"] == "beta"), "{doc}");
}

#[test]
fn pick_up_refuses_a_file_that_is_not_a_whole_archive() {
    let f = Fixture::new("modlist-pick-up-broken");
    std::fs::create_dir_all(f.path("Downloads")).unwrap();
    std::fs::write(
        f.path("Downloads/Beta.7z"),
        b"<html>a page, not a file</html>",
    )
    .unwrap();
    let out = pick_up(&f, s(&f.path("tiny.toml")), &[]);
    assert_eq!(
        out.status.code(),
        Some(i32::from(raul_cli_legacy::REFUSED)),
        "{out:?}"
    );
    assert!(!f.path("instance/downloads/Beta.7z").exists());
}

#[test]
fn watch_without_an_instance_is_refused() {
    let f = Fixture::new("modlist-watch-no-instance");
    let (list, dl) = (f.path("tiny.toml"), f.path("Downloads"));
    let out = f.raul(&[
        "modlist",
        "watch",
        s(&list),
        "--once",
        "--downloads",
        s(&dl),
    ]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
}
