// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul display show|set` on a synthetic Instance: the settings come from the Profile's run folder files, `set`
//! changes only the lines it is given, and a missing file is refused.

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

    fn display(&self, words: &[&str]) -> (u8, Value) {
        let inst = self.path("instance");
        let mut args = vec!["display"];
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
fn set_changes_only_the_given_lines_and_show_reads_them_back() {
    let f = Fixture::new("raul-display-set");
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

    let (code, doc) = f.display(&["show"]);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["profile"], "Default");
    assert_eq!(doc["settings"]["width"], 1920);
    assert_eq!(doc["settings"]["vsync"], true);
    assert_eq!(doc["settings"]["frame_rate_cap"], Value::Null);

    let (code, doc) = f.display(&[
        "set",
        "--resolution",
        "2560x1440",
        "--vsync",
        "off",
        "--frame-rate",
        "unlimited",
    ]);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["changed"], true);
    assert_eq!(doc["settings"]["height"], 1440);
    assert_eq!(doc["settings"]["vsync"], false);
    assert_eq!(doc["settings"]["frame_rate_cap"], 0);
    assert_eq!(doc["settings"]["fullscreen"], true);
    assert_eq!(
        std::fs::read_to_string(dir.join("Fallout.ini")).unwrap(),
        "[Display]\r\niPresentInterval=0\r\nfGamma=1.0\r\niFrameLimit=0\r\n"
    );
    let (code, doc) = f.display(&["set", "--vsync", "off"]);
    assert_eq!((code, doc["changed"].clone()), (0, Value::Bool(false)));
}

#[test]
fn a_missing_prefs_file_and_a_bad_value_are_refused() {
    let f = Fixture::new("raul-display-refuse");
    let (code, doc) = f.display(&["set", "--resolution", "1280x720"]);
    assert_eq!(code, raul_cli_legacy::REFUSED, "{doc}");
    assert_eq!(doc["error"]["code"], "no-file");
    let (code, doc) = f.display(&["set", "--resolution", "10x10"]);
    assert_eq!(code, raul_cli_legacy::REFUSED, "{doc}");
    assert_eq!(doc["error"]["code"], "invalid-value");
    let (code, _, err) = raul(&f.ctx, &["display", "set"]);
    assert_eq!(code, raul_cli_legacy::USAGE, "{err}");
}
