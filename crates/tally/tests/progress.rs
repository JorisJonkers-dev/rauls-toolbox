// SPDX-License-Identifier: GPL-3.0-only
//! Tracks, capabilities and stages through the command line: the JSON reports and the checks.

mod common;

use common::tracks::{LAUNCH, RULES, TEST, repo, settings};
use common::{Repo, covers, ids};
use serde_json::{Value, json};

fn report(r: &Repo, args: &[&str]) -> Value {
    let mut all = vec!["report"];
    all.extend_from_slice(args);
    let (code, out, err) = r.tally(&all);
    assert_eq!(code, 0, "{out}{err}");
    serde_json::from_str(&out).unwrap()
}

fn sorter(r: &Repo, args: &[&str]) -> Value {
    let mut all = vec!["--catalogue", "catalogue/sorter", "--format", "json"];
    all.extend_from_slice(args);
    report(r, &all)
}

fn one_catalogue(r: &Repo) -> (i32, String, String) {
    r.tally(&[
        "report",
        "--catalogue",
        "catalogue/sorter",
        "--format",
        "json",
    ])
}

fn check(r: &Repo, name: &str) -> (i32, String) {
    r.check(&["--catalogue", &format!("catalogue/{name}")])
}

fn refused(r: &Repo, name: &str, says: &str) {
    let (code, out) = check(r, name);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains(says), "expected {says:?} in:\n{out}");
}

#[test]
fn a_repository_reports_every_level_of_its_tracks() {
    covers(&[
        ids::report::format::ALL_TRACKS,
        ids::progress::model::SHARED,
        ids::progress::model::LATER,
        ids::progress::model::TOTAL,
        ids::progress::model::NEEDS_GAME,
        ids::progress::model::TRACKS,
    ]);
    let got = report(&repo(), &["--tracks", "--depth", "3"]);
    let want = json!({
        "schema": "tally-progress.v1",
        "tool": format!("tally {}", env!("CARGO_PKG_VERSION")),
        "results": false,
        "tracks": [{
            "id": "raul",
            "title": "Raul",
            "counts": {"total": 5, "not_built": 2, "built": 2, "tested": 1, "proven": 0, "usable": 3, "works_another_way": 0, "needs_game": 1},
            "catalogues": [{"id": "app"}, {"id": "sorter", "name": "Sorting"}],
            "empty_catalogues": [],
            "capabilities": [
                {
                    "id": "sort",
                    "title": "Sort load order",
                    "counts": {"total": 3, "not_built": 2, "built": 0, "tested": 1, "proven": 0, "usable": 1, "works_another_way": 0, "needs_game": 0},
                    "feature_sets": [{
                        "id": "rules.list",
                        "catalogue": "sorter",
                        "title": "Sorting rules",
                        "counts": {"total": 3, "not_built": 2, "built": 0, "tested": 1, "proven": 0, "usable": 1, "works_another_way": 0, "needs_game": 0},
                        "features": [
                            {"id": "rules.list.sort", "title": "Sort the plugins", "stage": "tested"},
                            {"id": "rules.list.explain", "title": "Explain the order", "stage": "not_built", "later": true},
                            {"id": "rules.list.undo", "title": "Undo a sort", "stage": "not_built"},
                        ],
                    }],
                },
                {
                    "id": "play",
                    "title": "Play",
                    "counts": {"total": 2, "not_built": 0, "built": 2, "tested": 0, "proven": 0, "usable": 2, "works_another_way": 0, "needs_game": 1},
                    "feature_sets": [
                        {
                            "id": "play.launch",
                            "catalogue": "app",
                            "title": "Starting the game",
                            "counts": {"total": 1, "not_built": 0, "built": 1, "tested": 0, "proven": 0, "usable": 1, "works_another_way": 0, "needs_game": 0},
                            "features": [{"id": "play.launch.start", "title": "Start the game", "stage": "built"}],
                        },
                        {
                            "id": "rules.list",
                            "catalogue": "sorter",
                            "title": "Sorting rules",
                            "counts": {"total": 1, "not_built": 0, "built": 1, "tested": 0, "proven": 0, "usable": 1, "works_another_way": 0, "needs_game": 1},
                            "features": [{"id": "rules.list.start", "title": "Start the game sorted", "stage": "built", "needs_game": true}],
                        },
                    ],
                },
            ],
        }, {
            "id": "engine",
            "title": "Engine",
            "counts": {"total": 0, "not_built": 0, "built": 0, "tested": 0, "proven": 0, "usable": 0, "works_another_way": 0, "needs_game": 0},
            "catalogues": [],
            "empty_catalogues": [],
            "capabilities": [],
        }],
        "sources": [{
            "name": "Own work",
            "counts": {"total": 5, "not_built": 2, "built": 2, "tested": 1, "proven": 0, "usable": 3, "works_another_way": 0, "needs_game": 1},
        }],
        "tooling": [],
        "without_track": ["tooling"],
    });
    assert_eq!(got, want, "{got:#}");
}

#[test]
fn the_json_report_of_one_catalogue_carries_its_track_to_the_asked_depth() {
    covers(&[ids::report::format::TRACKS]);
    let r = repo();
    let play = |v: &Value| v["tracks"][0]["capabilities"][1].clone();
    let one = play(&sorter(&r, &["--depth", "1"]));
    assert_eq!(one["counts"]["total"], 1);
    assert!(one.get("feature_sets").is_none(), "{one}");
    let two = play(&sorter(&r, &[]));
    assert_eq!(two["feature_sets"][0]["id"], "rules.list");
    assert!(two["feature_sets"][0].get("features").is_none(), "{two}");
    let three = play(&sorter(&r, &["--depth", "3"]));
    assert_eq!(
        three["feature_sets"][0]["features"][0]["id"],
        "rules.list.start"
    );
}

#[test]
fn a_filtered_report_and_a_catalogue_without_a_track_have_no_tracks() {
    covers(&[ids::report::format::TRACKS]);
    let r = repo();
    for args in [&["--missing"][..], &["--origin", "ours"][..]] {
        assert!(sorter(&r, args).get("tracks").is_none(), "{args:?}");
    }
    let tooling = report(
        &r,
        &["--catalogue", "catalogue/tooling", "--format", "json"],
    );
    assert!(tooling.get("tracks").is_none(), "{tooling}");
}

#[test]
fn a_deferred_item_stays_in_the_totals_and_reads_as_not_built() {
    covers(&[ids::progress::model::LATER, ids::progress::model::TOTAL]);
    let r = repo();
    let v = sorter(&r, &[]);
    assert_eq!(v["totals"]["total"], 4);
    assert_eq!(v["totals"]["missing"], 1);
    assert_eq!(v["totals"]["deferred"], 1);
    assert_eq!(v["totals"]["not_applicable"], 1);
    let (_, md, _) = r.tally(&[
        "report",
        "--catalogue",
        "catalogue/sorter",
        "--format",
        "md",
        "--depth",
        "3",
    ]);
    let header = "| | Built | Has a test | Tested on some OSes | Tested on all OSes | Not built yet | Needs the game to test | Not needed |\n";
    assert!(md.starts_with(header), "{md}");
    assert!(
        md.contains("| **Total** | 2/4 | 1 | 0 | 0 | 2 | 1 | 1 |"),
        "{md}"
    );
    assert!(
        md.contains("`rules.list.explain` | not built yet, later |"),
        "{md}"
    );
    let (_, svg, _) = r.tally(&[
        "report",
        "--catalogue",
        "catalogue/sorter",
        "--format",
        "svg",
    ]);
    assert!(svg.contains("2 not built yet"), "{svg}");
    assert!(svg.contains("1 not needed"), "{svg}");
}

#[test]
fn a_feature_that_works_another_way_is_not_built_with_a_footnote_count() {
    covers(&[ids::progress::model::WORKS]);
    let r = repo();
    r.write(
        "state.tsv",
        "id\tstate\nrules.list.sort\tdone\nrules.list.start\tdone\nrules.list.undo\tfallback\n",
    );
    let text = r.read("catalogue/sorter/tally.toml")
        + "\n[[evidence]]\nkind = \"tsv\"\npath = \"state.tsv\"\nstatus_column = \"state\"\nimplemented = [\"done\"]\nworks = [\"fallback\"]\n";
    r.write("catalogue/sorter/tally.toml", &text);
    let v = sorter(&r, &["--depth", "3"]);
    let sort = &v["tracks"][0]["capabilities"][0];
    assert_eq!(sort["counts"]["not_built"], 2, "{sort}");
    assert_eq!(sort["counts"]["works_another_way"], 1, "{sort}");
    assert_eq!(
        sort["feature_sets"][0]["features"][2]["works_another_way"],
        true
    );
}

#[test]
fn a_tagged_feature_that_needs_the_game_is_tested_also_when_the_test_passed_everywhere() {
    covers(&[ids::progress::model::NEEDS_GAME]);
    let r = repo();
    r.write(
        "src/lib.rs",
        &TEST.replace("SORT]", "SORT, ids::rules::list::START]"),
    );
    let cases = r#"[{"suite":"demo","name":"it_sorts","outcome":"pass"}]"#;
    let runs: Vec<String> = ["linux", "windows", "macos"]
        .iter()
        .map(|os| format!(r#"{{"os":"{os}","cases":{cases}}}"#))
        .collect();
    r.write(
        "results.json",
        &format!(
            r#"{{"schema":"tally-results.v1","runs":[{}]}}"#,
            runs.join(",")
        ),
    );
    let results = r.path("results.json").to_string_lossy().into_owned();
    let v = sorter(&r, &["--depth", "3", "--results", &results]);
    let caps = &v["tracks"][0]["capabilities"];
    let start = &caps[1]["feature_sets"][0]["features"][0];
    assert_eq!(start["id"], "rules.list.start");
    assert_eq!(start["stage"], "tested", "{start}");
    assert_eq!(start["needs_game"], true, "{start}");
    let sort = &caps[0]["feature_sets"][0]["features"][0];
    assert_eq!(sort["stage"], "proven", "{sort}");
}

#[test]
fn a_catalogue_with_nothing_in_its_total_is_named_and_its_track_stays_with_zero_counts() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"engine\"");
    r.write(
        "catalogue/app/play/launch.toml",
        &LAUNCH.replace("implemented", "n/a\"\nreason = \"dropped"),
    );
    let v = report(&r, &["--tracks"]);
    let engine = &v["tracks"][1];
    assert_eq!(engine["id"], "engine", "{v}");
    assert_eq!(engine["counts"]["total"], 0);
    assert_eq!(engine["catalogues"], json!([]));
    assert_eq!(engine["empty_catalogues"], json!([{"id": "app"}]));
    assert_eq!(v["without_track"], json!(["tooling"]));
}

#[test]
fn a_mapping_without_a_track_is_not_checked() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.write(
        "catalogue/tooling/tally.toml",
        &settings("tests", "[progress.capabilities]\nnothing = \"play\"\n"),
    );
    let (code, out) = check(&r, "tooling");
    assert_eq!(code, 0, "{out}");
}

#[test]
fn tracks_takes_no_filter_and_no_other_format() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    for args in [
        &["--missing"][..],
        &["--origin", "ours"][..],
        &["--format", "svg"][..],
    ] {
        let mut all = vec!["report", "--tracks"];
        all.extend_from_slice(args);
        let (code, _, err) = r.tally(&all);
        assert_eq!(code, 2, "{args:?}");
        assert!(err.contains("--tracks counts every feature"), "{err}");
    }
}

#[test]
fn a_broken_catalogue_fails_the_report_and_is_not_left_out() {
    covers(&[ids::report::format::ALL_TRACKS]);
    for (file, from, to, says) in [
        ("app/tally.toml", "track =", "trakc =", "unknown field"),
        (
            "app/tally.toml",
            "\"raul\"",
            "\"rauls\"",
            "catalogue `app`: progress.track names `rauls`",
        ),
        (
            "sorter/tally.toml",
            "\"sort\"",
            "\"sorts\"",
            "catalogue `sorter`: progress.capabilities maps `rules` to `sorts`",
        ),
        (
            "sorter/tally.toml",
            "rules = \"sort\"\n",
            "",
            "catalogue `sorter`: `rules.list.sort` belongs to the capability `rules`",
        ),
        (
            "sorter/tally.toml",
            "\"rules.list.start\"",
            "\"rules.list.other\" = \"nowhere\"\n\"rules.list.start\"",
            "maps `rules.list.other` to `nowhere`",
        ),
        (
            "sorter/tally.toml",
            "rules.list.start",
            "rules.list.sta",
            "maps `rules.list.sta`, but no id starts with it",
        ),
        ("tracks.toml", "title = \"Play\"", "", "missing field"),
        ("tracks.toml", "[[track]]", "[[track", "tracks.toml: "),
        (
            "app/play/launch.toml",
            "title =",
            "titel =",
            "app/play/launch.toml: ",
        ),
    ] {
        let r = repo();
        r.edit(&format!("catalogue/{file}"), from, to);
        let (code, _, err) = r.tally(&["report", "--tracks"]);
        assert_eq!(code, 1, "{err}");
        assert!(!err.contains("usage:"), "{err}");
        assert!(err.contains(says), "expected {says:?} in:\n{err}");
    }
    // The report of one catalogue gives the same answer.
    for (file, from, to) in [
        ("sorter/tally.toml", "\"raul\"", "\"rauls\""),
        ("tracks.toml", "title = \"Play\"", ""),
    ] {
        let r = repo();
        r.edit(&format!("catalogue/{file}"), from, to);
        let (code, out, err) = one_catalogue(&r);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        assert!(!err.contains("usage:"), "{err}");
    }
}

#[test]
fn a_tracks_file_that_cannot_be_read_ends_both_reports_with_exit_2() {
    covers(&[ids::report::format::ALL_TRACKS, ids::report::format::TRACKS]);
    let r = repo();
    r.remove("catalogue/tracks.toml");
    for (code, out, err) in [r.tally(&["report", "--tracks"]), one_catalogue(&r)] {
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains("tracks.toml: "), "{err}");
    }
}

#[test]
fn a_feature_id_that_two_catalogues_of_a_track_count_is_refused() {
    covers(&[ids::progress::model::SHARED]);
    let r = repo();
    r.edit(
        "catalogue/tooling/tally.toml",
        "[ids]",
        "[progress]\ntrack = \"raul\"\n\n[ids]",
    );
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(
        err.contains(
            "the feature `play.launch.start` is in the catalogue `app` and in the catalogue `tooling`"
        ),
        "{err}"
    );
    // Moved from one catalogue to the other: only one of them counts it.
    r.edit(
        "catalogue/app/play/launch.toml",
        "status = \"implemented\"",
        "retired = \"moved to tooling\"",
    );
    let v = report(&r, &["--tracks"]);
    assert_eq!(v["tracks"][0]["counts"]["total"], 5);
}

#[test]
fn a_catalogue_without_a_track_is_named_also_when_its_items_have_mistakes() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    // The key is there only when it names one.
    assert_eq!(report(&r, &["--tracks"]).get("broken"), None);
    let before = report(&r, &["--tracks"]);
    r.edit("catalogue/tooling/play/launch.toml", "title =", "titel =");
    let v = report(&r, &["--tracks"]);
    assert_eq!(v["without_track"], json!(["tooling"]));
    assert_eq!(v["broken"], json!(["tooling"]));
    assert_eq!(v["tracks"], before["tracks"]);
    refused(&r, "tooling", "error[parse]");
    // Without its settings nobody knows its track.
    r.write("catalogue/tooling/tally.toml", "[progress");
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.contains("tooling/tally.toml: "), "{err}");
}

#[test]
fn a_folder_without_settings_is_no_catalogue_and_settings_that_cannot_be_read_are_an_error() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    r.write("catalogue/notes/readme.txt", "no catalogue");
    let v = report(&r, &["--tracks"]);
    assert_eq!(v["without_track"], json!(["tooling"]));
    // A folder in the place of the file: it is there, and it cannot be read.
    r.write("catalogue/notes/tally.toml/x", "");
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("notes/tally.toml"), "{err}");
}

#[cfg(unix)]
#[test]
fn settings_that_are_a_link_to_nothing_are_an_error_and_not_a_catalogue_without_settings() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    r.remove("catalogue/sorter/tally.toml");
    std::os::unix::fs::symlink(r.path("nowhere"), r.path("catalogue/sorter/tally.toml")).unwrap();
    let (check_code, check_out) = check(&r, "sorter");
    for (code, text) in [
        {
            let (code, out, err) = r.tally(&["report", "--tracks"]);
            (code, out + &err)
        },
        {
            let (code, out, err) = one_catalogue(&r);
            (code, out + &err)
        },
        (check_code, check_out),
    ] {
        assert_eq!(code, 2, "{text}");
        assert!(text.contains("sorter/tally.toml: "), "{text}");
    }
}

#[test]
fn check_exits_2_for_a_file_it_cannot_read_also_next_to_a_mistake() {
    covers(&[ids::cmd::cli::CHECK]);
    let r = repo();
    r.edit("catalogue/app/play/launch.toml", "title =", "titel =");
    refused(&r, "app", "error[parse]");
    r.write(
        "catalogue/app/play/more.toml",
        "[group]\nid = \"play.more\"\ntitle = \"More\"\norigin = \"ours\"\nitems_from = \"ref/none.tsv\"\n",
    );
    let (code, out) = check(&r, "app");
    assert_eq!(code, 2, "{out}");
    assert_eq!(out.matches("error[parse]").count(), 2, "{out}");
}

#[test]
fn a_prefix_that_fits_no_id_is_found_also_when_the_track_is_not() {
    covers(&[ids::check::progress::CAPABILITY]);
    for (file, from, to, code) in [
        (
            "sorter/tally.toml",
            "\"raul\"",
            "\"rauls\"",
            "error[track-unknown]",
        ),
        ("tracks.toml", "[[track]]", "[[track", "error[tracks-file]"),
    ] {
        let r = repo();
        r.edit(
            "catalogue/sorter/tally.toml",
            "rules.list.start",
            "rules.list.sta",
        );
        r.edit(&format!("catalogue/{file}"), from, to);
        refused(&r, "sorter", "error[capability-prefix]");
        refused(&r, "sorter", code);
    }
}

#[test]
fn a_report_names_every_mistake_of_every_catalogue() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"rauls\"");
    r.edit("catalogue/sorter/tally.toml", "\"sort\"", "\"sorts\"");
    r.edit(
        "catalogue/sorter/tally.toml",
        "\"rules.list.start\" = \"play\"",
        "\"rules.list.sta\" = \"plays\"",
    );
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    for says in [
        "error: 4 problems\n",
        "catalogue `app`: progress.track names `rauls`",
        "catalogue `sorter`: progress.capabilities maps `rules` to `sorts`",
        "catalogue `sorter`: progress.capabilities maps `rules.list.sta`, but no id",
        "catalogue `sorter`: progress.capabilities maps `rules.list.sta` to `plays`",
    ] {
        assert!(err.contains(says), "expected {says:?} in:\n{err}");
    }
}

#[test]
fn an_id_twice_in_one_catalogue_is_said_to_be_twice_in_it() {
    covers(&[ids::progress::model::SHARED]);
    let r = repo();
    let twice = LAUNCH.to_string() + &LAUNCH[LAUNCH.find("\n[[item]]").unwrap()..];
    r.write("catalogue/app/play/launch.toml", &twice);
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert_eq!(
        err,
        "error: catalogue `app`: the feature `play.launch.start` is defined twice\n"
    );
}

#[cfg(unix)]
#[test]
fn an_entry_that_cannot_be_read_is_an_error_and_not_left_out() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    std::os::unix::fs::symlink(r.path("nowhere"), r.path("catalogue/linked")).unwrap();
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(err.contains("catalogue/linked: "), "{err}");
}

#[test]
fn a_catalogue_that_names_a_good_track_passes_and_is_warned_without_a_reader_name() {
    covers(&[ids::check::progress::TRACK]);
    let r = repo();
    let (code, out) = check(&r, "sorter");
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("track-name"), "{out}");
    let (code, out) = check(&r, "app");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("warning[track-name]"), "{out}");
}

#[test]
fn an_unknown_track_is_refused_with_the_known_ones() {
    covers(&[ids::check::progress::TRACK]);
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"rauls\"");
    refused(&r, "app", "error[track-unknown]");
    refused(&r, "app", "(`raul`, `engine`)");
}

#[test]
fn a_missing_tracks_file_matters_only_to_a_catalogue_with_a_track() {
    covers(&[ids::check::progress::TRACKS_FILE]);
    let r = repo();
    r.remove("catalogue/tracks.toml");
    let (code, out) = check(&r, "app");
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("error[tracks-file]"), "{out}");
    let (code, out) = check(&r, "tooling");
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_capability_the_track_does_not_list_is_refused_once() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.edit("catalogue/sorter/tally.toml", "rules = \"sort\"\n", "");
    let (code, out) = check(&r, "sorter");
    assert_eq!(code, 1, "{out}");
    assert_eq!(out.matches("error[capability-unknown]").count(), 1, "{out}");
}

#[test]
fn a_mapping_to_a_capability_the_track_does_not_list_is_refused_also_for_a_feature_not_needed() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.edit(
        "catalogue/sorter/tally.toml",
        "\"rules.list.start\"",
        "\"rules.list.other\" = \"nowhere\"\n\"rules.list.start\"",
    );
    refused(&r, "sorter", "maps `rules.list.other` to `nowhere`");
}

#[test]
fn a_mapped_prefix_without_an_id_is_refused() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.edit(
        "catalogue/sorter/tally.toml",
        "rules.list.start",
        "rules.list.sta",
    );
    refused(&r, "sorter", "error[capability-prefix]");
}

#[test]
fn a_feature_outside_the_total_needs_no_capability() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"engine\"");
    r.write(
        "catalogue/app/play/launch.toml",
        &LAUNCH.replace("implemented", "n/a\"\nreason = \"dropped"),
    );
    let (code, out) = check(&r, "app");
    assert_eq!(code, 0, "{out}");
}

#[test]
fn a_bad_title_is_a_warning_until_the_catalogue_asks_for_an_error() {
    covers(&[ids::check::titles::STRICT]);
    let r = repo();
    r.edit(
        "catalogue/tooling/play/launch.toml",
        "Start the game",
        "Run start.sh",
    );
    let (code, out) = check(&r, "tooling");
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("warning[title]") && out.contains("names the file `start.sh`"),
        "{out}"
    );
    r.write(
        "catalogue/tooling/tally.toml",
        &settings("tests", "[check]\nstrict_titles = true\n"),
    );
    refused(&r, "tooling", "error[title]");
}

#[test]
fn help_after_a_command_prints_the_usage() {
    covers(&[ids::cmd::cli::HELP]);
    let r = repo();
    for args in [
        &["report", "--help"][..],
        &["check", "-h"][..],
        &["report", "--depth", "1", "--help"][..],
    ] {
        let (code, out, err) = r.tally(args);
        assert_eq!((code, err.as_str()), (0, ""), "{args:?}");
        assert!(out.contains("usage:"), "{out}");
    }
}

/// Runs the report of one catalogue in every format, and filtered; each must refuse with `code`, print no report and
/// name every one of `says`.
fn no_format_reports(r: &Repo, name: &str, code: i32, says: &[&str]) {
    let dir = format!("catalogue/{name}");
    for args in [
        &["--format", "term"][..],
        &["--format", "md"][..],
        &["--format", "json"][..],
        &["--format", "svg"][..],
        &["--missing"][..],
        &["--origin", "ours"][..],
    ] {
        let mut all = vec!["report", "--catalogue", dir.as_str()];
        all.extend_from_slice(args);
        let (got, out, err) = r.tally(&all);
        assert_eq!((got, out.as_str()), (code, ""), "{args:?}: {err}");
        for s in says {
            assert!(err.contains(s), "{args:?}: expected {s:?} in:\n{err}");
        }
    }
}

const CASES: &str =
    "\n[[data]]\nfiles = \"cases/*/covers.toml\"\ntest = \"src/lib.rs::it_sorts\"\n";

#[test]
fn every_format_refuses_a_catalogue_with_a_mistake_also_one_without_a_track() {
    covers(&[ids::report::format::WHOLE]);
    for name in ["app", "tooling"] {
        let r = repo();
        r.write(&format!("catalogue/{name}/sources.toml"), "oops");
        let group = format!("catalogue/{name}/play/launch.toml");
        r.edit(&group, "title =", "titel =");
        let says = &["2 problems", "sources.toml: ", "launch.toml: "];
        no_format_reports(&r, name, 1, says);
    }
    let r = repo();
    r.edit("catalogue/app/tally.toml", "\"raul\"", "\"rauls\"");
    no_format_reports(&r, "app", 1, &["progress.track names `rauls`"]);
}

#[test]
fn a_report_refuses_evidence_with_a_mistake_and_exits_2_for_evidence_it_cannot_read() {
    covers(&[ids::report::format::WHOLE, ids::cmd::cli::CHECK]);
    let r = repo();
    let evidence = "\n[[evidence]]\nkind = \"tsv\"\npath = \"state.tsv\"\nkey_column = \"id\"\nstatus_column = \"s\"\nimplemented = [\"yes\"]\nworks = [\"other\"]\n";
    for name in ["app", "tooling"] {
        let file = format!("catalogue/{name}/tally.toml");
        r.write(&file, &(r.read(&file) + evidence));
    }
    r.write("state.tsv", "id\tstatus\nplay.launch.start\tyes\n");
    let says = &["evidence state.tsv: "][..];
    no_format_reports(&r, "app", 1, says);
    no_format_reports(&r, "tooling", 1, says);
    assert_eq!(r.tally(&["report", "--tracks"]).0, 1);
    assert_eq!(check(&r, "app").0, 1);
    // Each file is right by itself, but both say something about one feature.
    let twice = "id\ts\nplay.launch.start\tother\n";
    r.write("state.tsv", twice);
    r.write("again.tsv", twice);
    let file = "catalogue/app/tally.toml";
    let once = r.read(file);
    r.write(
        file,
        &(once.clone() + &evidence.replace("state.tsv", "again.tsv")),
    );
    no_format_reports(
        &r,
        "app",
        1,
        &["evidence again.tsv: `play.launch.start` already"],
    );
    refused(
        &r,
        "app",
        "error[evidence-import]: catalogue/app/tally.toml evidence again.tsv: ",
    );
    r.write(file, &once);
    r.remove("state.tsv");
    no_format_reports(&r, "app", 2, says);
    assert_eq!(r.tally(&["report", "--tracks"]).0, 2);
    assert_eq!(check(&r, "app").0, 2);
}

#[test]
fn a_report_refuses_tags_it_cannot_read_and_does_not_count_the_feature_as_untested() {
    covers(&[ids::report::format::WHOLE, ids::report::format::ALL_TRACKS]);
    let r = repo();
    let file = "catalogue/sorter/tally.toml";
    r.write(file, &(r.read(file) + CASES));
    r.write("cases/readme.txt", "a file next to the cases");
    r.write("cases/one/covers.toml", "covers = [\"rules.list.undo\"]\n");
    assert_eq!(one_catalogue(&r).0, 0);
    r.write("cases/two/covers.toml", "covers = [");
    no_format_reports(&r, "sorter", 1, &["cases/two/covers.toml: "]);
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.contains("catalogue `sorter`: cases/two/"), "{err}");
    assert_eq!(check(&r, "sorter").0, 1);
    r.remove("cases/two/covers.toml");
    // A file in the place of a folder: it is there, and it cannot be listed.
    r.edit(file, "[\"src\"]", "[\"src\", \"src/lib.rs\"]");
    no_format_reports(&r, "sorter", 2, &["src/lib.rs: "]);
    assert_eq!(check(&r, "sorter").0, 2);
}

#[cfg(unix)]
#[test]
fn a_link_to_nothing_is_an_error_and_not_an_empty_area_or_a_missing_case() {
    covers(&[ids::report::format::WHOLE, ids::report::format::ALL_TRACKS]);
    let link = |r: &Repo, at: &str| {
        std::os::unix::fs::symlink(r.path("nowhere"), r.path(at)).unwrap();
    };
    for at in ["catalogue/app/saves", "catalogue/app/play/more"] {
        let r = repo();
        link(&r, at);
        no_format_reports(&r, "app", 2, &[at]);
        let (code, out, err) = r.tally(&["report", "--tracks"]);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert_eq!(check(&r, "app").0, 2);
    }
    for at in ["cases/two", "cases/one/covers.toml"] {
        let r = repo();
        let file = "catalogue/sorter/tally.toml";
        r.write(file, &(r.read(file) + CASES));
        r.write("cases/zero/covers.toml", "covers = [\"rules.list.undo\"]\n");
        r.write("cases/one/readme.txt", "");
        link(&r, at);
        no_format_reports(&r, "sorter", 2, &[at]);
    }
}

#[cfg(unix)]
#[test]
fn a_catalogue_folder_that_cannot_be_listed_is_an_error() {
    use std::os::unix::fs::PermissionsExt as _;
    covers(&[ids::report::format::WHOLE, ids::report::format::ALL_TRACKS]);
    let mode = |r: &Repo, dir: &str, mode| {
        std::fs::set_permissions(r.path(dir), std::fs::Permissions::from_mode(mode)).unwrap();
    };
    for dir in ["catalogue/app", "catalogue/app/play"] {
        let r = repo();
        mode(&r, dir, 0o111);
        // The administrator can list every folder, so there is nothing to see then.
        let listed = std::fs::read_dir(r.path(dir)).is_ok();
        let one = r.tally(&["report", "--catalogue", "catalogue/app"]);
        let all = r.tally(&["report", "--tracks"]);
        mode(&r, dir, 0o755);
        if listed {
            return;
        }
        for (code, out, err) in [one, all] {
            assert_eq!((code, out.as_str()), (2, ""), "{err}");
            assert!(err.contains(dir), "{err}");
        }
    }
}

#[test]
fn a_report_names_the_mistakes_of_every_layer_at_once() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    // The tracks file, the settings of one catalogue, and a prefix and a group file of the others.
    r.edit(
        "catalogue/tracks.toml",
        "title = \"Engine\"",
        "titel = \"Engine\"",
    );
    r.write("catalogue/tooling/tally.toml", "[progress");
    r.edit(
        "catalogue/sorter/tally.toml",
        "\"rules.list.start\"",
        "\"rules.list.sta\"",
    );
    r.edit("catalogue/app/play/launch.toml", "title =", "titel =");
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    for says in [
        "tracks.toml: ",
        "tooling/tally.toml: ",
        "maps `rules.list.sta`, but no id",
        "app/play/launch.toml: ",
    ] {
        assert!(err.contains(says), "expected {says:?} in:\n{err}");
    }
}

#[test]
fn a_broken_group_file_hides_no_other_mistake_of_its_catalogue_and_adds_none() {
    covers(&[
        ids::report::format::ALL_TRACKS,
        ids::check::progress::CAPABILITY,
    ]);
    let r = repo();
    r.write("catalogue/sorter/rules/broken.toml", "[group");
    let file = "catalogue/sorter/tally.toml";
    r.edit(file, "\"raul\"", "\"rauls\"");
    r.edit(
        file,
        "\"rules.list.start\"",
        "\"rules.broken\" = \"play\"\n\"rules.list.start\"",
    );
    let (code, _, err) = r.tally(&["report", "--tracks"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("rules/broken.toml: "), "{err}");
    assert!(err.contains("progress.track names `rauls`"), "{err}");
    // The ids of the broken file are not known, so nobody can say that none starts with the prefix.
    assert!(!err.contains("no id starts with it"), "{err}");
    let (_, out) = check(&r, "sorter");
    assert!(out.contains("error[track-unknown]"), "{out}");
    assert!(!out.contains("capability-prefix"), "{out}");
}

#[test]
fn a_repository_without_a_track_needs_no_tracks_file() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    for name in ["app", "sorter"] {
        std::fs::remove_dir_all(r.path(&format!("catalogue/{name}"))).unwrap();
    }
    r.edit(
        "catalogue/tracks.toml",
        "title = \"Engine\"",
        "titel = \"Engine\"",
    );
    assert_eq!(r.tally(&["report", "--tracks"]).0, 1);
    r.remove("catalogue/tracks.toml");
    let v = report(&r, &["--tracks"]);
    assert_eq!(v["tracks"], json!([]));
    assert_eq!(v["without_track"], json!(["tooling"]));
}

/// Adds lines to the settings of the catalogue `app`.
fn with_settings(more: &str) -> Repo {
    let r = repo();
    let file = "catalogue/app/tally.toml";
    r.write(file, &(r.read(file) + more));
    r
}

#[test]
fn settings_that_would_lower_a_count_stop_every_format_with_the_words_of_check() {
    covers(&[ids::report::format::WHOLE, ids::check::tags::DATA]);
    let paths = |from: &str, to: &str| {
        let r = repo();
        r.edit("catalogue/app/tally.toml", from, to);
        r
    };
    let ledger = "\n[[evidence]]\nkind = \"ledger\"\npath = \"src/lib.rs\"\nworks = [\"other\"]\n";
    let group = "\n[[evidence]]\nkind = \"tsv\"\npath = \"state.tsv\"\ngroups = [\"play.lunch\"]\n";
    for (r, says) in [
        (paths("[\"tests\"]", "[]"), "scan.paths is empty"),
        (
            paths("[\"tests\"]", "[\"tests\", \"tsets\"]"),
            "scan path `tsets` is not a directory",
        ),
        (
            with_settings(ledger),
            "`works` and `share_column` are for the tsv importer only",
        ),
        (
            with_settings(&ledger.replace("\"ledger\"", "\"yaml\"")),
            "unknown importer `yaml`",
        ),
        (with_settings(group), "group `play.lunch` is not in the"),
        (
            with_settings("\n[report]\nleave_out_of_total = [\"pley\"]\n"),
            "names `pley`, which is not an area",
        ),
    ] {
        r.write("state.tsv", "id\n");
        no_format_reports(&r, "app", 1, &[says]);
        let (code, out, err) = r.tally(&["report", "--tracks"]);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        assert!(err.contains(says), "{err}");
        refused(&r, "app", says);
    }
}

#[test]
fn a_group_that_a_broken_file_may_hold_is_not_called_unknown() {
    covers(&[ids::check::evidence::IMPORT]);
    let r = with_settings(
        "\n[report]\nleave_out_of_total = [\"play\"]\n\n[[evidence]]\nkind = \"tsv\"\npath = \"state.tsv\"\ngroups = [\"play.launch\"]\n",
    );
    r.write("state.tsv", "id\nplay.launch.start\n");
    assert_eq!(check(&r, "app").0, 0, "{}", check(&r, "app").1);
    r.edit("catalogue/app/play/launch.toml", "title =", "titel =");
    refused(&r, "app", "error[parse]");
    let (_, out) = check(&r, "app");
    assert!(!out.contains("is not in the catalogue"), "{out}");
    assert!(!out.contains("is not an area"), "{out}");
    let (_, _, err) = r.tally(&["report", "--tracks"]);
    assert!(err.contains("launch.toml: "), "{err}");
    assert!(!err.contains("is not"), "{err}");
}

#[test]
fn settings_that_do_not_parse_exit_1_and_a_file_that_cannot_be_read_outweighs_a_mistake() {
    covers(&[ids::report::format::WHOLE, ids::cmd::cli::CHECK]);
    for name in ["app", "tooling"] {
        let r = repo();
        r.write(&format!("catalogue/{name}/tally.toml"), "[progress");
        no_format_reports(&r, name, 1, &["tally.toml: "]);
        refused(&r, name, "error[parse]");
    }
    // The mistake comes first and last, so the order does not decide.
    let evidence = "\n[[evidence]]\nkind = \"tsv\"\npath = \"gone.tsv\"\nworks = [\"other\"]\nstatus_column = \"s\"\n\n[progress.capabilities]\n\"play.lunch\" = \"play\"\n";
    let r = with_settings(evidence);
    r.edit("catalogue/app/play/launch.toml", "title =", "titel =");
    no_format_reports(&r, "app", 2, &["gone.tsv: ", "launch.toml: "]);
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert_eq!(check(&r, "app").0, 2);
}

#[test]
fn a_misplaced_file_hides_no_prefix_that_fits_no_id() {
    covers(&[ids::check::progress::CAPABILITY]);
    let r = repo();
    r.write("catalogue/sorter/stray.toml", "");
    r.edit(
        "catalogue/sorter/tally.toml",
        "\"rules.list.start\"",
        "\"rules.list.sta\"",
    );
    let says = &["sorter/stray.toml: ", "maps `rules.list.sta`, but no id"];
    no_format_reports(&r, "sorter", 1, says);
    refused(&r, "sorter", "error[capability-prefix]");
}

#[test]
fn two_evidence_files_about_one_item_are_found_also_next_to_one_that_is_gone() {
    covers(&[ids::check::evidence::IMPORT]);
    let one = |path: &str| {
        format!(
            "\n[[evidence]]\nkind = \"tsv\"\npath = \"{path}\"\nstatus_column = \"s\"\nimplemented = [\"yes\"]\nworks = [\"other\"]\n"
        )
    };
    let r = with_settings(&(one("gone.tsv") + &one("a.tsv") + &one("b.tsv")));
    r.edit(
        "catalogue/app/play/launch.toml",
        "status = \"implemented\"\n",
        "",
    );
    for file in ["a.tsv", "b.tsv"] {
        r.write(file, "id\ts\nplay.launch.start\tother\n");
    }
    let (code, out) = check(&r, "app");
    assert_eq!(code, 2, "{out}");
    assert_eq!(out.matches("gone.tsv: ").count(), 1, "{out}");
    let double = "evidence b.tsv: `play.launch.start` already has";
    assert_eq!(out.matches(double).count(), 1, "{out}");
    no_format_reports(&r, "app", 2, &["gone.tsv: ", double]);
}

#[test]
fn a_catalogue_of_one_crate_says_where_its_paths_start_when_all_are_read_together() {
    covers(&[ids::report::format::ALL_TRACKS]);
    let r = repo();
    std::fs::remove_dir_all(r.path("src")).unwrap();
    r.write("crates/sorter/src/lib.rs", TEST);
    let (code, _, err) = r.tally(&["report", "--tracks"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("scan path `src` is not a directory"), "{err}");
    r.edit(
        "catalogue/sorter/tally.toml",
        "[progress]\n",
        "[progress]\nroot = \"crates/sorter\"\n",
    );
    let v = report(&r, &["--tracks"]);
    assert_eq!(v["tracks"][0]["counts"]["tested"], 1, "{v:#}");
    r.edit(
        "catalogue/sorter/tally.toml",
        "root = \"crates/sorter\"",
        "root = \"crates/../crates/sorter\"",
    );
    for args in [
        &["report", "--tracks"][..],
        &["check", "--catalogue", "catalogue/sorter"],
    ] {
        let (code, out, err) = r.tally(args);
        assert_eq!(code, 1, "{out}{err}");
        assert!(
            format!("{out}{err}").contains("progress.root"),
            "{out}{err}"
        );
    }
}

/// A group of the old programs: one item in it works in this program, and two work nowhere yet.
const OLD: &str = r#"[group]
id = "play.old"
title = "The old window"
origin = "ours"
reach = "old programs"

[[item]]
id = "start"
title = "Start the game"
status = "implemented"
evidence = ["tests/play.rs#fn it_plays"]

[[item]]
id = "trace"
title = "Trace the game"
status = "partial"
gated = "needs the game"

[[item]]
id = "both"
title = "Stop the game"
status = "implemented"
reach = "this program"

[[item]]
id = "none"
title = "Pause the game"

[[item]]
id = "later"
title = "Record the game"
status = "deferred"
reason = "after the first release"
"#;

/// The other way round: a group of this program with one item that only the old programs have.
const NEW: &str = r#"[group]
id = "play.new"
title = "The new window"
origin = "ours"

[[item]]
id = "start"
title = "Start the game from the new window"
status = "implemented"

[[item]]
id = "export"
title = "Export the settings"
status = "implemented"
reach = "old programs"
"#;

/// The catalogue `app` with the groups `OLD` and `NEW`, a tag for each item that is built, and the path of results in
/// which every test passed on all three systems.
fn two_reaches() -> (Repo, String) {
    let r = repo();
    r.remove("catalogue/app/play/launch.toml");
    r.write("catalogue/app/play/old.toml", OLD);
    r.write("catalogue/app/play/new.toml", NEW);
    r.write(
        "tests/play.rs",
        "#[test]\nfn it_plays() {\n    covers(&[\n        ids::play::old::START,\n        ids::play::old::TRACE,\n        ids::play::old::BOTH,\n        ids::play::new::START,\n        ids::play::new::EXPORT,\n    ]);\n}\n",
    );
    let runs = ["linux", "windows", "macos"].map(|os| {
        json!({"os": os, "cases": [{"suite": "demo::play", "name": "it_plays", "outcome": "pass"}]})
    });
    let results = json!({"schema": "tally-results.v1", "runs": runs});
    r.write("results.json", &results.to_string());
    let results = r.path("results.json").to_string_lossy().into_owned();
    (r, results)
}

#[test]
fn a_feature_that_only_the_old_programs_have_is_not_built_also_when_its_tests_passed_everywhere() {
    covers(&[ids::progress::model::REACH, ids::progress::model::TOTAL]);
    let (r, results) = two_reaches();
    let v = report(
        &r,
        &[
            "--tracks",
            "--depth",
            "3",
            "--format",
            "json",
            "--results",
            &results,
        ],
    );
    let play = &v["tracks"][0]["capabilities"][1];
    assert_eq!(play["id"], "play", "{v:#}");
    let want = json!([
        {
            "id": "play.new",
            "catalogue": "app",
            "title": "The new window",
            "counts": {"total": 2, "not_built": 1, "built": 0, "tested": 0, "proven": 1, "usable": 1, "works_another_way": 1, "needs_game": 0},
            "features": [
                {"id": "play.new.start", "title": "Start the game from the new window", "stage": "proven"},
                {"id": "play.new.export", "title": "Export the settings", "stage": "not_built", "works_another_way": true, "reach": "old programs"},
            ],
        },
        {
            "id": "play.old",
            "catalogue": "app",
            "title": "The old window",
            "counts": {"total": 5, "not_built": 4, "built": 0, "tested": 0, "proven": 1, "usable": 1, "works_another_way": 2, "needs_game": 0},
            "features": [
                {"id": "play.old.start", "title": "Start the game", "stage": "not_built", "works_another_way": true, "reach": "old programs"},
                {"id": "play.old.trace", "title": "Trace the game", "stage": "not_built", "works_another_way": true, "reach": "old programs"},
                {"id": "play.old.both", "title": "Stop the game", "stage": "proven"},
                {"id": "play.old.none", "title": "Pause the game", "stage": "not_built"},
                {"id": "play.old.later", "title": "Record the game", "stage": "not_built", "later": true},
            ],
        },
    ]);
    let sets = play["feature_sets"].as_array().unwrap();
    let app: Vec<&Value> = sets.iter().filter(|s| s["catalogue"] == "app").collect();
    assert_eq!(json!(app), want, "{play:#}");
    // The track also counts the four features of the other catalogue.
    let counts = &v["tracks"][0]["counts"];
    let n = |key: &str| counts[key].as_u64().unwrap();
    assert_eq!(
        (n("total"), n("usable"), n("works_another_way")),
        (11, 4, 3)
    );
    assert_eq!(
        n("not_built") + n("built") + n("tested") + n("proven"),
        n("total"),
        "{counts}"
    );
}

#[test]
fn the_check_and_the_counts_of_a_catalogue_do_not_change_with_the_reach_of_its_features() {
    covers(&[ids::progress::model::REACH]);
    let (r, results) = two_reaches();
    let file = "catalogue/app/tally.toml";
    r.write(
        file,
        &(r.read(file)
            + "\n[[evidence]]\nkind = \"tsv\"\npath = \"state.tsv\"\nstatus_column = \"state\"\nimplemented = [\"done\"]\ngroups = [\"play.old\"]\n"),
    );
    r.write(
        "state.tsv",
        "id\tstate\nplay.old.start\tdone\nplay.old.trace\tdone\nplay.old.both\tdone\n",
    );
    // The other line of the group would say nothing new without the first one.
    r.edit(
        "catalogue/app/play/old.toml",
        "reach = \"this program\"\n",
        "",
    );
    let read = || {
        let (code, checked) = check(&r, "app");
        assert_eq!(code, 0, "{checked}");
        let args = [
            "--catalogue",
            "catalogue/app",
            "--format",
            "json",
            "--depth",
            "3",
            "--results",
            &results,
        ];
        let mut v = report(&r, &args);
        let tracks = v.as_object_mut().unwrap().remove("tracks").unwrap();
        let usable = tracks[0]["counts"]["usable"].clone();
        (checked, v, usable)
    };
    let (checked, counted, usable) = read();
    assert_eq!(counted["totals"]["covered"], 4, "{counted:#}");
    assert_eq!(usable, 1);
    r.edit(
        "catalogue/app/play/old.toml",
        "reach = \"old programs\"\n",
        "",
    );
    let (checked_without, counted_without, usable_without) = read();
    assert_eq!(checked, checked_without);
    assert_eq!(counted, counted_without);
    assert_eq!(usable_without, 4);
}

#[test]
fn a_reach_that_the_status_contradicts_is_refused() {
    covers(&[ids::progress::model::REACH]);
    let (r, _) = two_reaches();
    // The group says it for an item that works nowhere, and that is no mistake.
    let (code, out) = check(&r, "app");
    assert_eq!(code, 0, "{out}");
    assert!(!out.contains("[reach-"), "{out}");
    let file = "catalogue/app/play/new.toml";
    for status in [
        "status = \"missing\"",
        "status = \"deferred\"\nreason = \"after the first release\"",
        "status = \"n/a\"\nreason = \"nobody needs it\"",
        "status = \"implemented\"\nretired = \"nobody needs it\"",
    ] {
        r.write(
            file,
            &NEW.replace(
                "status = \"implemented\"\nreach =",
                &format!("{status}\nreach ="),
            ),
        );
        let (code, out) = check(&r, "app");
        assert_eq!(code, 1, "{status}: {out}");
        let found: Vec<&str> = out.lines().filter(|l| l.contains("[reach-")).collect();
        assert_eq!(found.len(), 1, "{status}: {out}");
        assert!(
            found[0].contains("error[reach-not-built]") && found[0].contains("`play.new.export`"),
            "{status}: {out}"
        );
    }
}

#[test]
fn a_reach_that_an_item_has_without_the_line_is_a_warning() {
    covers(&[ids::progress::model::REACH]);
    for (file, from, to, id) in [
        (
            "old.toml",
            "reach = \"this program\"",
            "reach = \"old programs\"",
            "play.old.both",
        ),
        (
            "new.toml",
            "reach = \"old programs\"",
            "reach = \"this program\"",
            "play.new.export",
        ),
    ] {
        let (r, _) = two_reaches();
        r.edit(&format!("catalogue/app/play/{file}"), from, to);
        let (code, out) = check(&r, "app");
        assert_eq!(code, 0, "{out}");
        let found: Vec<&str> = out.lines().filter(|l| l.contains("[reach-")).collect();
        assert_eq!(found.len(), 1, "{out}");
        assert!(
            found[0].contains("warning[reach-no-use]") && found[0].contains(id),
            "{out}"
        );
    }
}

#[test]
fn an_unknown_reach_stops_the_check_and_every_report() {
    covers(&[ids::progress::model::REACH]);
    let (r, _) = two_reaches();
    r.edit(
        "catalogue/app/play/old.toml",
        "\"old programs\"",
        "\"old program\"",
    );
    refused(&r, "app", "error[parse]");
    no_format_reports(&r, "app", 1, &["old.toml: ", "`old program`"]);
    let (code, out, err) = r.tally(&["report", "--tracks"]);
    assert_eq!((code, out.as_str()), (1, ""), "{err}");
    assert!(err.contains("old.toml: "), "{err}");
}

/// The ports file of the fixture repository, with a source that has no feature.
const PORTS: &str = "[defaults]\ncache = \"x\"\n\n[sources.old-sorter]\nlicense = \"GPL-3.0-only\"\ntier = \"A\"\n\n\
                     [sources.old-launcher]\nlicense = \"MIT\"\n\n[sources.unused]\nlicense = \"MIT\"\n";

/// The fixture repository with `ported_from` as the default of the sorting rules, and on the one launch item.
fn ported() -> Repo {
    let r = repo();
    r.write("ports/sources.toml", PORTS);
    r.write(
        "catalogue/sorter/rules/list.toml",
        &RULES.replace(
            "origin = \"ours\"\n",
            "origin = \"ours\"\nported_from = \"old-sorter\"\n",
        ),
    );
    r.write(
        "catalogue/app/play/launch.toml",
        &format!("{LAUNCH}ported_from = \"old-launcher\"\n"),
    );
    r
}

/// Without what says where code came from.
fn no_sources(mut v: Value) -> Value {
    fn strip(v: &mut Value) {
        match v {
            Value::Object(map) => {
                map.remove("sources");
                map.remove("ported_from");
                map.values_mut().for_each(strip);
            }
            Value::Array(list) => list.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut v);
    v
}

#[test]
fn a_source_changes_no_number_of_the_progress() {
    covers(&[ids::progress::model::SOURCES]);
    let before = report(&repo(), &["--tracks", "--depth", "3"]);
    let after = report(&ported(), &["--tracks", "--depth", "3"]);
    assert_ne!(before, after);
    assert_eq!(no_sources(before), no_sources(after));
}

#[test]
fn each_source_counts_its_features_by_the_stages_and_totals_of_the_tracks() {
    covers(&[ids::progress::model::SOURCES]);
    let got = report(&ported(), &["--tracks", "--depth", "3"]);
    let rows = got["sources"].as_array().unwrap();
    let brief: Vec<Value> = rows
        .iter()
        .map(|s| {
            let c = &s["counts"];
            json!([
                s["name"],
                s["id"],
                s["license"],
                c["total"],
                c["not_built"],
                c["built"]
            ])
        })
        .collect();
    // The retired item and the one that is not needed are in no total, so also in no source; a source without a
    // feature has no row, and here every feature has a source.
    assert_eq!(
        brief,
        [
            json!(["old-sorter", "old-sorter", "GPL-3.0-only", 4, 2, 1]),
            json!(["old-launcher", "old-launcher", "MIT", 1, 0, 1]),
        ]
    );
    let of_tracks: u64 = got["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["counts"]["total"].as_u64().unwrap())
        .sum();
    let of_sources: u64 = rows
        .iter()
        .map(|s| s["counts"]["total"].as_u64().unwrap())
        .sum();
    assert_eq!((of_tracks, of_sources), (5, 5));
}

#[test]
fn a_feature_without_a_source_is_own_work_and_an_item_goes_before_its_group() {
    covers(&[ids::progress::model::SOURCES]);
    let r = ported();
    r.write("catalogue/app/play/launch.toml", LAUNCH);
    r.write(
        "catalogue/sorter/rules/list.toml",
        &RULES
            .replace(
                "origin = \"ours\"\n",
                "origin = \"ours\"\nported_from = \"old-sorter\"\n",
            )
            .replace(
                "id = \"undo\"\n",
                "id = \"undo\"\nported_from = \"old-launcher\"\n",
            ),
    );
    let got = report(&r, &["--tracks", "--depth", "3"]);
    let brief: Vec<Value> = got["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            json!([
                s["name"],
                s.get("id"),
                s.get("license"),
                s["counts"]["total"]
            ])
        })
        .collect();
    assert_eq!(
        brief,
        [
            json!(["old-sorter", "old-sorter", "GPL-3.0-only", 3]),
            json!(["old-launcher", "old-launcher", "MIT", 1]),
            json!(["Own work", null, null, 1]),
        ]
    );
    let features: Vec<Value> = got["tracks"][0]["capabilities"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["feature_sets"].as_array().unwrap())
        .flat_map(|s| s["features"].as_array().unwrap())
        .map(|f| json!([f["id"], f.get("ported_from")]))
        .collect();
    assert!(
        features.contains(&json!(["rules.list.undo", "old-launcher"])),
        "{features:?}"
    );
    assert!(
        features.contains(&json!(["rules.list.sort", "old-sorter"])),
        "{features:?}"
    );
    assert!(
        features.contains(&json!(["play.launch.start", null])),
        "{features:?}"
    );
}

#[test]
fn a_source_that_the_ports_file_does_not_have_is_refused() {
    covers(&[ids::check::progress::SOURCE]);
    let r = ported();
    r.write(
        "catalogue/app/play/launch.toml",
        &format!("{LAUNCH}ported_from = \"nobody\"\n"),
    );
    refused(
        &r,
        "app",
        "ported_from names `nobody`, which is not a source of ports/sources.toml",
    );
    let (code, _, err) = r.tally(&["report", "--tracks"]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("ported_from names `nobody`"), "{err}");

    // A group that has no item is checked too.
    r.write("catalogue/app/play/launch.toml", LAUNCH);
    r.write(
        "catalogue/app/play/empty.toml",
        "[group]\nid = \"play.empty\"\ntitle = \"Nothing yet\"\norigin = \"ours\"\nported_from = \"nobody\"\n",
    );
    refused(&r, "app", "ported_from names `nobody`");
}

#[test]
fn a_ports_file_that_is_missing_matters_only_to_a_catalogue_that_names_a_source() {
    covers(&[ids::check::progress::SOURCE]);
    let r = repo();
    let (code, out) = check(&r, "app");
    assert_eq!(code, 0, "{out}");
    let r = ported();
    std::fs::remove_file(r.path("ports/sources.toml")).unwrap();
    let (code, out) = check(&r, "app");
    assert_eq!(code, 2, "{out}");
    assert!(out.contains("error[ported-from]"), "{out}");
    let (code, _, err) = r.tally(&["report", "--tracks"]);
    assert_eq!(code, 2, "{err}");
}
