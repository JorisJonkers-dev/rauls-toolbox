// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul game show|set` on a synthetic Instance: the options come from the Profile's run folder files, `set` changes only
//! the lines of the options it is given, a missing file is refused, and `--all-profiles` writes every Profile.

use raul_testkit as _;

use nvdata_testkit::TempDir;
use nvmod_testkit::BaseBuilder;
use raul_core::context::Context;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn raul(ctx: &Context, args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = raul_cli_legacy::run_in(ctx, &args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

struct Fixture {
    root: TempDir,
    ctx: Context,
}

impl Fixture {
    fn new(label: &str) -> Fixture {
        let root = TempDir::new(label);
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&root.path().join("FalloutNV"));
        let f = Fixture {
            root,
            ctx: Context::default(),
        };
        let (base, inst) = (f.path("FalloutNV"), f.path("instance"));
        for args in [
            &["init", "--base", s(&base), "--instance", s(&inst)][..],
            &["profile", "create", "--instance", s(&inst)],
        ] {
            let (code, _, err) = raul(&f.ctx, args);
            assert_eq!(code, 0, "{args:?}: {err}");
        }
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn my_games(&self) -> PathBuf {
        nvmod_plan::my_games(&self.path("instance/run/Default/userdata"))
    }

    fn game(&self, words: &[&str]) -> (u8, Value) {
        let inst = self.path("instance");
        let mut args = vec!["game"];
        args.extend_from_slice(words);
        args.extend_from_slice(&["--json", "--instance", s(&inst)]);
        let (code, out, err) = raul(&self.ctx, &args);
        let doc = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out} {err}"));
        (code, doc)
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn show_reads_the_options_and_set_changes_only_their_lines() {
    let f = Fixture::new("raul-game-set");
    let dir = f.my_games();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Fallout.ini"),
        "[Display]\r\niPresentInterval=1\r\nfGamma=1.0\r\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("FalloutPrefs.ini"),
        "[Display]\r\niSize W=1920\r\niSize H=1080\r\nbFull Screen=1\r\n",
    )
    .unwrap();

    let (code, doc) = f.game(&["show"]);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["profile"], "Default");
    assert_eq!(doc["settings"]["width"], 1920);
    assert_eq!(doc["settings"]["vsync"], true);
    assert_eq!(doc["settings"]["frame_cap"], 60);

    let values = serde_json::json!({
        "display": "Primary display", "width": 2560, "height": 1440, "window": "windowed",
        "frame_cap": 0, "vsync": false, "upscaling": false, "look": "original", "shadow": 3,
        "anisotropy": 8, "fov": 75, "subtitles": true, "volume": 80, "music": true,
        "sensitivity": 5.0, "accel": true, "vertical_match": false, "invert_y": false
    });
    let (code, doc) = f.game(&["set", "--values", &values.to_string()]);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["changed"], true);
    assert_eq!(doc["settings"]["height"], 1440);
    assert_eq!(doc["settings"]["vsync"], false);
    assert_eq!(doc["settings"]["window"], "windowed");
    let ini = std::fs::read_to_string(dir.join("Fallout.ini")).unwrap();
    assert!(ini.contains("iPresentInterval=0"), "{ini}");
    let prefs = std::fs::read_to_string(dir.join("FalloutPrefs.ini")).unwrap();
    assert!(prefs.contains("iSize W=2560"), "{prefs}");
    let (code, doc) = f.game(&["set", "--values", &values.to_string()]);
    assert_eq!((code, doc["changed"].clone()), (0, Value::Bool(false)));
}

#[test]
fn set_keeps_the_options_it_is_not_given() {
    let f = Fixture::new("raul-game-merge");
    let dir = f.my_games();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Fallout.ini"),
        "[Display]\r\niPresentInterval=1\r\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("FalloutPrefs.ini"),
        "[Display]\r\niSize W=2560\r\niSize H=1440\r\nbFull Screen=0\r\n",
    )
    .unwrap();
    let (code, doc) = f.game(&["set", "--values", r#"{"fov":90}"#]);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["settings"]["fov"], 90);
    assert_eq!(doc["settings"]["width"], 2560);
    let prefs = std::fs::read_to_string(dir.join("FalloutPrefs.ini")).unwrap();
    assert!(prefs.contains("iSize W=2560"), "{prefs}");
    assert!(prefs.contains("bFull Screen=0"), "{prefs}");
}

#[test]
fn a_missing_prefs_file_and_a_bad_value_are_refused() {
    let f = Fixture::new("raul-game-refuse");
    let values = serde_json::json!({ "width": 1280 });
    let (code, doc) = f.game(&["set", "--values", &values.to_string()]);
    assert_eq!(code, raul_cli_legacy::REFUSED, "{doc}");
    assert_eq!(doc["error"]["code"], "no-file");
    let (code, _, err) = raul(&f.ctx, &["game", "set"]);
    assert_eq!(code, raul_cli_legacy::USAGE, "{err}");
    let (code, _, err) = raul(&f.ctx, &["game", "set", "--values", "{not json"]);
    assert_eq!(code, raul_cli_legacy::USAGE, "{err}");
}

#[test]
fn all_profiles_writes_each_profile_that_has_its_files() {
    let f = Fixture::new("raul-game-all");
    let dir = f.my_games();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Fallout.ini"), "[Display]\r\n").unwrap();
    std::fs::write(
        dir.join("FalloutPrefs.ini"),
        "[Display]\r\nbFull Screen=1\r\n",
    )
    .unwrap();
    let values = serde_json::json!({ "window": "windowed" });
    let inst = f.path("instance");
    let (code, out, err) = raul(
        &f.ctx,
        &[
            "game",
            "set",
            "--values",
            &values.to_string(),
            "--all-profiles",
            "--json",
            "--instance",
            s(&inst),
        ],
    );
    assert_eq!(code, 0, "{out} {err}");
    let doc: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(doc["changed"], true);
    assert_eq!(doc["profiles"][0]["profile"], "Default");
    assert_eq!(doc["profiles"][0]["changed"], true);
    assert!(
        std::fs::read_to_string(dir.join("FalloutPrefs.ini"))
            .unwrap()
            .contains("bFull Screen=0")
    );
}

#[test]
fn the_text_answer_names_the_profile_and_a_refusal_goes_to_the_error_stream() {
    let f = Fixture::new("raul-game-text");
    let inst = f.path("instance");
    let (code, out, err) = raul(&f.ctx, &["game", "show", "--instance", s(&inst)]);
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("Game settings for Default\n"), "{out}");
    assert!(out.contains("resolution: 1920x1080"), "{out}");
    // Without FalloutPrefs.ini the game has not started from this Profile yet: the write is refused, in words.
    let (code, out, err) = raul(
        &f.ctx,
        &[
            "game",
            "set",
            "--values",
            "{\"width\":1280}",
            "--instance",
            s(&inst),
        ],
    );
    assert_eq!(code, raul_cli_legacy::REFUSED, "{out}");
    assert!(err.contains("raul game set: refused:"), "{err}");
}

#[test]
fn an_instance_or_a_profile_that_is_not_there_is_refused() {
    let f = Fixture::new("raul-game-missing");
    let (code, out, _) = raul(
        &f.ctx,
        &[
            "game",
            "show",
            "--json",
            "--instance",
            "/no/such/instance/folder",
        ],
    );
    assert_eq!(code, raul_cli_legacy::REFUSED);
    assert!(out.contains("instance-invalid"), "{out}");
    let inst = f.path("instance");
    let (code, out, _) = raul(
        &f.ctx,
        &[
            "game",
            "show",
            "--json",
            "--profile",
            "Nope",
            "--instance",
            s(&inst),
        ],
    );
    assert_eq!(code, raul_cli_legacy::REFUSED);
    assert!(out.contains("profile-missing"), "{out}");
}

#[test]
fn a_bad_flag_or_verb_is_a_usage_error_before_anything_runs() {
    let f = Fixture::new("raul-game-flags");
    let inst = f.path("instance");
    for args in [
        &["game"][..],
        &["game", "nope"][..],
        &["game", "show", "--all-profiles", "--instance", s(&inst)][..],
        &["game", "show", "--bogus", "--instance", s(&inst)][..],
        &["game", "set", "--values"][..],
        &["game", "set", "--instance", s(&inst)][..],
        &[
            "game",
            "set",
            "--values",
            "{}",
            "--all-profiles",
            "--profile",
            "Default",
        ][..],
    ] {
        let (code, _, err) = raul(&f.ctx, args);
        assert_eq!(code, raul_cli_legacy::USAGE, "{args:?}: {err}");
    }
}

#[test]
fn the_in_process_answer_is_the_document_for_show_and_set_and_none_for_anything_else() {
    let f = Fixture::new("raul-game-answer");
    let inst = f.path("instance");
    let words = ["--instance".to_owned(), s(&inst).to_owned()];
    let (doc, code) =
        raul_cli_legacy::game_answer(&f.ctx, "show", &words).expect("show is an answer");
    assert_eq!(code, raul_cli_legacy::OK, "{doc}");
    assert_eq!(doc["contract"], "raul-game");
    assert!(raul_cli_legacy::game_answer(&f.ctx, "nope", &words).is_none());
    assert!(raul_cli_legacy::game_answer(&f.ctx, "show", &["--bogus".to_owned()]).is_none());
}
