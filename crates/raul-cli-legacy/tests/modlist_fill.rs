// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist fill` on a synthetic Instance and a synthetic list. No game, mod or network data is used: the Nexus
//! key is either refused before any use or the wanted file is already in place, so no request leaves the test.
#![allow(clippy::disallowed_methods)] // the tests run the built binary
use raul_testkit as _;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::BaseBuilder;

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
source = { type = "nexus", game = "newvegas", mod = 200, file = 8, file_name = "Beta.7z", size = 3, md5 = "900150983cd24fb0d6963f7d28e17f72" }
[[mods]]
id = "gamma"
name = "Gamma"
source = { type = "manual", note = "ask the author" }
"#;

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    /// An Instance with the Profile `Default` and the Mod `Alpha` installed, and the list written beside it.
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

    /// Runs raul with a config folder of its own and no Nexus key unless `key` says otherwise.
    fn raul(&self, args: &[&str], key: Option<&str>) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_raul-legacy"));
        cmd.args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"));
        match key {
            Some(k) => cmd.env("NEXUS_API_KEY", k),
            None => cmd.env_remove("NEXUS_API_KEY"),
        };
        cmd.output().expect("raul runs")
    }

    fn ok(&self, args: &[&str]) -> Output {
        let out = self.raul(args, None);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn fill(f: &Fixture, extra: &[&str], key: Option<&str>) -> Output {
    let (list, inst, dl) = (f.path("tiny.toml"), f.path("instance"), f.path("Downloads"));
    let mut args = vec![
        "modlist".to_owned(),
        "fill".into(),
        s(&list).into(),
        "--instance".into(),
        s(&inst).into(),
        "--downloads".into(),
        s(&dl).into(),
    ];
    args.extend(extra.iter().map(|a| (*a).to_owned()));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    f.raul(&args, key)
}

#[test]
fn a_fill_without_a_list_says_so_and_fails() {
    let f = Fixture::new("fill-no-list");
    let out = f.raul(&["modlist", "fill"], None);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("modlist fill needs a list"),
        "{out:?}"
    );
}

#[test]
fn an_unknown_option_is_named_and_fails() {
    let f = Fixture::new("fill-unknown");
    let out = fill(&f, &["--fast"], None);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("unknown option --fast"),
        "{out:?}"
    );
}

#[test]
fn a_fill_without_an_instance_is_refused() {
    let f = Fixture::new("fill-no-instance");
    let out = f.raul(&["modlist", "fill", s(&f.path("tiny.toml"))], None);
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("no Instance"), "{out:?}");
}

#[test]
fn a_list_that_does_not_load_is_refused() {
    let f = Fixture::new("fill-bad-list");
    let out = f.raul(
        &[
            "modlist",
            "fill",
            s(&f.path("missing.toml")),
            "--instance",
            s(&f.path("instance")),
        ],
        None,
    );
    assert!(!out.status.success());
    assert!(text(&out.stderr).contains("refused"), "{out:?}");
}

#[test]
fn without_a_key_each_missing_file_is_named_with_its_page() {
    let f = Fixture::new("fill-no-key");
    let out = fill(&f, &["--no-install"], Some("bad\"key"));
    // Files left for a hand download are no failure: a caller that reads only the exit code (the window) must see success.
    assert!(out.status.success(), "{out:?}");
    let stdout = text(&out.stdout);
    assert!(stdout.contains("0 to fetch, 2 to fill by hand"), "{stdout}");
    assert!(
        stdout.contains("no Nexus key: the files are downloaded by hand"),
        "{stdout}"
    );
    assert!(stdout.contains("mods/200"), "{stdout}");
}

#[test]
fn with_a_key_a_file_already_in_place_is_not_fetched() {
    let f = Fixture::new("fill-in-place");
    let dl = f.path("Downloads");
    std::fs::create_dir_all(&dl).unwrap();
    std::fs::write(dl.join("Beta.7z"), "abc").unwrap();
    let out = fill(&f, &["--no-install"], Some("0123456789abcdef"));
    let stdout = text(&out.stdout);
    // The one matcher finds the file before the queue: it is counted as there, not as to fetch.
    assert!(stdout.contains("0 to fetch, 1 to fill by hand"), "{stdout}");
    assert!(
        stdout.contains("already and are not fetched again"),
        "{stdout}"
    );
}

#[test]
fn a_fill_that_installs_runs_the_install_after_the_fetch() {
    let f = Fixture::new("fill-install");
    let dl = f.path("Downloads");
    std::fs::create_dir_all(&dl).unwrap();
    std::fs::write(dl.join("Beta.7z"), "abc").unwrap();
    let out = fill(&f, &[], Some("0123456789abcdef"));
    let stdout = text(&out.stdout);
    assert!(
        stdout.contains("already and are not fetched again"),
        "{stdout}"
    );
    assert!(stdout.contains("Gamma"), "{stdout}");
}

#[test]
fn a_fill_with_json_streams_one_event_per_line_and_ends_with_done() {
    let f = Fixture::new("fill-json");
    let out = fill(&f, &["--json", "--no-install"], Some("bad\"key"));
    let stdout = text(&out.stdout);
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .map(|l| serde_json::from_str(l).expect("every line is one JSON event"))
        .collect();
    assert_eq!(
        lines.first().map(|l| l["event"].clone()),
        Some("start".into()),
        "{stdout}"
    );
    let done = lines.last().expect("a done line");
    assert_eq!(done["event"], "done");
    assert_eq!(done["profile"], "Default");
    assert_eq!(done["by_hand"].as_array().map(Vec::len), Some(2));
    assert!(done["install"].is_null());
    assert!(!stdout.contains("to fetch,"), "{stdout}");
}

#[test]
fn a_dry_run_fetches_nothing_and_says_so() {
    let f = Fixture::new("fill-dry-run");
    let out = fill(&f, &["--dry-run", "--no-install"], Some("0123456789abcdef"));
    let stdout = text(&out.stdout);
    assert!(stdout.contains("dry run: nothing is fetched"), "{stdout}");
    assert!(
        stdout.contains("1 to fill by hand") || stdout.contains("2 to fill by hand"),
        "{stdout}"
    );
}

#[test]
fn only_fetches_the_one_mod_it_names_and_leaves_the_rest() {
    let f = Fixture::new("fill-only");
    let dl = f.path("Downloads");
    std::fs::create_dir_all(&dl).unwrap();
    std::fs::write(dl.join("Beta.7z"), "abc").unwrap();
    let out = fill(
        &f,
        &["--no-install", "--only", "beta"],
        Some("0123456789abcdef"),
    );
    let stdout = text(&out.stdout);
    assert!(stdout.contains("0 to fetch, 0 to fill by hand"), "{stdout}");
    assert!(
        stdout.contains("already and are not fetched again"),
        "{stdout}"
    );
    assert!(!stdout.contains("Gamma"), "{stdout}");
    // A by-hand mod named alone is not fetched: it is only said to be by hand.
    let out = fill(&f, &["--no-install", "--only", "gamma"], None);
    let stdout = text(&out.stdout);
    assert!(stdout.contains("0 to fetch, 1 to fill by hand"), "{stdout}");
    assert!(!stdout.contains("Beta"), "{stdout}");
}

#[test]
fn only_a_mod_the_list_does_not_have_is_refused() {
    let f = Fixture::new("fill-only-unknown");
    let out = fill(&f, &["--only", "nope"], None);
    assert!(!out.status.success());
    assert!(
        text(&out.stderr).contains("`nope` is not a Mod of the list"),
        "{out:?}"
    );
}
