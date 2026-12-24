// SPDX-License-Identifier: GPL-3.0-only
//! `tally site`: the files of the progress site, from the catalogues to the folder.

mod common;

use common::tracks::repo;
use common::{Repo, covers, ids};
use serde_json::{Value, json};
use std::path::Path;

/// Writes the site of `r`; returns (exit code, output, errors).
fn site(r: &Repo, args: &[&str]) -> (i32, String, String) {
    let out = r.path("site").to_string_lossy().into_owned();
    let mut all = vec!["site", "--out", &out];
    if !args.contains(&"--date") {
        all.extend_from_slice(&["--date", "2026-12-24"]);
    }
    all.extend_from_slice(args);
    r.tally(&all)
}

/// Every file under `dir`, relative to it, sorted.
fn files(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap().to_string_lossy();
                out.push(rel.replace('\\', "/"));
            }
        }
    }
    out.sort();
    out
}

fn written(r: &Repo) -> Vec<String> {
    files(&r.path("site"))
}

#[test]
fn the_site_has_a_light_and_a_dark_picture_of_every_level() {
    covers(&[
        ids::cmd::cli::SITE,
        ids::pictures::bars::LEVELS,
        ids::pictures::look::THEMES,
    ]);
    let r = repo();
    let (code, out, err) = site(&r, &[]);
    assert_eq!(code, 0, "{out}{err}");
    let pictures: Vec<String> = written(&r)
        .into_iter()
        .filter(|f| f.ends_with("-light.svg") && !f.contains("/trend-"))
        .collect();
    assert_eq!(
        pictures,
        [
            "progress/engine-light.svg",
            "progress/raul-light.svg",
            "progress/raul/capabilities-light.svg",
            "progress/raul/play/feature-sets-light.svg",
            "progress/raul/sort/feature-sets-light.svg",
        ]
    );
    for light in pictures {
        let dark = light.replace("-light", "-dark");
        assert_ne!(
            r.read(&format!("site/{light}")),
            r.read(&format!("site/{dark}")),
            "{light}"
        );
    }
}

#[test]
fn a_picture_names_its_rows_and_no_id() {
    covers(&[ids::pictures::bars::LEVELS]);
    let r = repo();
    site(&r, &[]);
    let raul = r.read("site/progress/raul/capabilities-dark.svg");
    let sort = raul.find(">Sort load order<").unwrap();
    assert!(sort < raul.find(">Play<").unwrap(), "{raul}");
    let sets = r.read("site/progress/raul/play/feature-sets-dark.svg");
    assert!(sets.contains(">Starting the game<"), "{sets}");
    assert!(sets.contains(">Sorting rules<"), "{sets}");
    assert!(!sets.contains("rules.list"), "{sets}");
    let engine = r.read("site/progress/engine-dark.svg");
    assert!(engine.contains(">0 of 0<"), "{engine}");
}

/// "Name: n of m." of every bar, as the description of a picture has them.
fn bars(r: &Repo, picture: &str) -> Vec<String> {
    let svg = r.read(&format!("site/progress/{picture}-light.svg"));
    let (_, words) = svg.split_once("<desc id=\"description\">").unwrap();
    let (words, _) = words.split_once("</desc>").unwrap();
    // Each bar is two sentences: the name with its count, and the stages.
    words.split(". ").step_by(2).map(str::to_string).collect()
}

#[test]
fn every_bar_has_the_numbers_of_the_report() {
    covers(&[ids::pictures::bars::LEVELS, ids::progress::model::REACH]);
    let r = repo();
    // The old programs have it, so the report and the pictures count it as not built.
    r.edit(
        "catalogue/app/play/launch.toml",
        "origin = \"ours\"\n",
        "origin = \"ours\"\nreach = \"old programs\"\n",
    );
    site(&r, &[]);
    let (_, out, _) = r.tally(&["report", "--tracks", "--depth", "2"]);
    let v: Value = serde_json::from_str(&out).unwrap();
    let bar = |row: &Value| {
        let c = &row["counts"];
        let title = row["title"].as_str().unwrap();
        format!("{title}: {} of {}", c["usable"], c["total"])
    };
    let list = |rows: &Value| -> Vec<String> { rows.as_array().unwrap().iter().map(bar).collect() };
    for t in v["tracks"].as_array().unwrap() {
        let id = t["id"].as_str().unwrap();
        assert_eq!(bars(&r, id), [bar(t)]);
        for c in t["capabilities"].as_array().unwrap() {
            let name = format!("{id}/{}/feature-sets", c["id"].as_str().unwrap());
            assert_eq!(bars(&r, &name), list(&c["feature_sets"]));
        }
    }
    let all = bars(&r, "raul/capabilities");
    assert_eq!(all, list(&v["tracks"][0]["capabilities"]));
    assert_eq!(all, ["Sort load order: 1 of 3", "Play: 1 of 2"]);
}

#[test]
fn a_mistake_in_a_catalogue_writes_no_site() {
    covers(&[ids::cmd::cli::SITE]);
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"rauls\"");
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 1, "{err}");
    assert!(!r.path("site").exists());
}

#[test]
fn a_site_needs_a_folder_it_can_write() {
    covers(&[ids::cmd::cli::SITE]);
    let r = repo();
    for (args, says) in [
        (&["site"][..], "site needs --out <dir>"),
        (
            &["site", "--out", "x"][..],
            "site needs --date <YYYY-MM-DD>",
        ),
        (
            &["site", "--out", "x", "--date", "24-12-2026"][..],
            "--date: `24-12-2026` is not a day",
        ),
    ] {
        let (code, _, err) = r.tally(args);
        assert_eq!(code, 2);
        assert!(err.contains(says), "{err}");
    }
    r.write("site", "a file in the place of the folder");
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 2, "{err}");
}

#[test]
fn the_history_goes_on_from_the_last_site_and_the_trend_shows_it() {
    covers(&[
        ids::history::series::DAY,
        ids::history::series::COUNTS,
        ids::pictures::trend::DAYS,
    ]);
    let r = repo();
    assert_eq!(site(&r, &["--date", "2026-12-23"]).0, 0);
    let live = r.path("site/progress/history.json");
    let live = live.to_string_lossy().into_owned();
    // One more feature on the next day.
    r.edit(
        "catalogue/sorter/rules/list.toml",
        "title = \"Undo a sort\"\n",
        "title = \"Undo a sort\"\nstatus = \"implemented\"\n",
    );
    let (code, _, err) = site(&r, &["--history", &live]);
    assert_eq!(code, 0, "{err}");
    let h: Value = serde_json::from_str(&r.read("site/progress/history.json")).unwrap();
    let raul = |built: usize, not_built: usize| {
        json!({
            "engine": {"not_built": 0, "built": 0, "tested": 0, "proven": 0},
            "raul": {"not_built": not_built, "built": built, "tested": 1, "proven": 0},
        })
    };
    assert_eq!(
        h,
        json!({"schema": "tally-history.v1", "days": [
            {"date": "2026-12-23", "results": false, "tracks": raul(2, 2)},
            {"date": "2026-12-24", "results": false, "tracks": raul(3, 1)},
        ]})
    );
    let trend = r.read("site/progress/raul/trend-light.svg");
    assert!(trend.contains(">23 December 2026<"), "{trend}");
    assert!(trend.contains(">4 of 5<"), "{trend}");
    assert!(!r.path("site/progress/engine").exists());
}

#[test]
fn a_history_that_cannot_be_used_stops_the_site_and_changes_nothing() {
    covers(&[ids::history::series::FILE, ids::history::series::DAY]);
    let r = repo();
    assert_eq!(site(&r, &[]).0, 0);
    let before = r.read("site/progress/history.json");
    let live = r.path("site/progress/history.json");
    let live = live.to_string_lossy().into_owned();
    let gone = r.path("gone.json").to_string_lossy().into_owned();
    r.write("broken.json", "{\"schema\": \"tally-history.v1\"}");
    let broken = r.path("broken.json").to_string_lossy().into_owned();
    for (args, code, says) in [
        (&["--history", &gone][..], 2, "gone.json: "),
        (&["--history", &broken][..], 1, "missing field `days`"),
        (
            &["--history", &live, "--date", "2026-12-23"][..],
            1,
            "goes up to 2026-12-24",
        ),
    ] {
        let (got, _, err) = site(&r, args);
        assert_eq!(got, code, "{err}");
        assert!(err.contains(says), "{err}");
        assert_eq!(r.read("site/progress/history.json"), before);
    }
}
