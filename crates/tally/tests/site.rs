// SPDX-License-Identifier: GPL-3.0-only
//! `tally site`: the files of the progress site, from the catalogues to the folder.

mod common;

use common::tracks::{LAUNCH, RULES, repo, settings};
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
    assert!(
        engine.contains(">The list of features is being made<"),
        "{engine}"
    );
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
        if t["counts"]["total"] == 0 {
            // A track without a feature has no bar.
            let said = bars(&r, id);
            assert!(
                said[0].starts_with("Engine: The list of features is being made"),
                "{said:?}"
            );
            continue;
        }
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
    assert_eq!(site(&r, &["--date", "2026-12-22"]).0, 0);
    assert_eq!(site(&r, &["--date", "2026-12-23"]).0, 0);
    // Two days are too few to see a change, so neither the picture nor its place on the page is there.
    let trend = "site/progress/raul/trend-light.svg";
    let over_time = |r: &Repo| {
        r.read("site/progress/raul/index.html")
            .contains("Over time")
    };
    assert!(!r.path(trend).exists() && !over_time(&r));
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
            {"date": "2026-12-22", "results": false, "tracks": raul(2, 2)},
            {"date": "2026-12-23", "results": false, "tracks": raul(2, 2)},
            {"date": "2026-12-24", "results": false, "tracks": raul(3, 1)},
        ]})
    );
    assert!(over_time(&r));
    let trend = r.read(trend);
    assert!(trend.contains(">22 December 2026<"), "{trend}");
    assert!(
        trend.contains("Raul: 4 of 5.") && trend.contains(">80%<"),
        "{trend}"
    );
    assert!(!r.path("site/progress/engine/trend-light.svg").exists());
}

#[test]
fn without_a_named_history_the_one_in_the_folder_goes_on() {
    covers(&[ids::history::series::DAY]);
    let r = repo();
    let (_, out, _) = site(&r, &["--date", "2026-12-23"]);
    assert!(out.contains("the history has 1 day"), "{out}");
    let (_, out, _) = site(&r, &["--date", "2026-12-24"]);
    assert!(out.contains("the history has 2 days"), "{out}");
    let text = r.read("site/progress/history.json");
    assert!(text.contains("2026-12-23") && text.contains("2026-12-24"));
    r.write("site/progress/history.json", "{}");
    let (code, _, err) = site(&r, &["--date", "2026-12-25"]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(r.read("site/progress/history.json"), "{}");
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

/// Makes the catalogue `tooling` of `r` one of the project's own tools.
fn with_a_tool(r: &Repo) {
    r.write(
        "catalogue/tooling/tally.toml",
        &settings(
            "tests",
            "[progress]\ntooling = true\nname = \"The checker\"\n",
        ),
    );
}

fn pages(r: &Repo) -> Vec<String> {
    let mut all = written(r);
    all.retain(|f| f.ends_with("index.html"));
    all
}

#[test]
fn the_data_of_the_site_is_the_report_with_its_day() {
    covers(&[ids::site::pages::DATA]);
    let r = repo();
    with_a_tool(&r);
    site(&r, &[]);
    let (_, out, _) = r.tally(&["report", "--tracks", "--depth", "3"]);
    let mut want: Value = serde_json::from_str(&out).unwrap();
    want["date"] = json!("2026-12-24");
    let got: Value = serde_json::from_str(&r.read("site/progress/progress.json")).unwrap();
    assert_eq!(got, want);
    assert_eq!(got["tooling"][0]["name"], "The checker");
}

#[test]
fn counts_apart_have_a_page_and_a_card_and_are_in_no_total() {
    covers(&[ids::site::pages::LEVELS, ids::progress::model::TRACKS]);
    let r = repo();
    site(&r, &[]);
    let read = |file: &str| r.read(&format!("site/progress/{file}"));
    let before: Value = serde_json::from_str(&read("progress.json")).unwrap();
    let (track, history) = (read("raul-light.svg"), read("history.json"));
    assert_eq!(before.get("apart"), None);
    let tracks = r.read("catalogue/tracks.toml");
    r.write(
        "catalogue/tracks.toml",
        &format!(
            "{tracks}\n[[apart]]\nid = \"scripts\"\ntitle = \"Script functions\"\nfile = \"counts/scripts.toml\"\n"
        ),
    );
    // Without its file nothing is written, and the file is named.
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("counts/scripts.toml: "), "{err}");
    r.write(
        "counts/scripts.toml",
        "total = 5\nbuilt = 2\n\n[[bar]]\nid = \"game\"\ntitle = \"The game\"\ntotal = 4\nbuilt = 1\n",
    );
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 0, "{err}");
    let mut after: Value = serde_json::from_str(&read("progress.json")).unwrap();
    let apart = after.as_object_mut().unwrap().remove("apart").unwrap();
    assert_eq!(after, before);
    assert_eq!(
        (read("raul-light.svg"), read("history.json")),
        (track, history)
    );
    assert_eq!(apart[0]["counts"]["usable"], 2);
    assert_eq!(apart[0]["capabilities"][0]["title"], "The game");
    assert!(read("scripts/index.html").contains("1 of 4"));
    assert!(read("scripts-dark.svg").contains(">2 of 5<"));
}

#[test]
fn there_is_a_page_for_every_level() {
    covers(&[ids::site::pages::LEVELS]);
    let r = repo();
    site(&r, &[]);
    assert_eq!(
        pages(&r),
        [
            "progress/engine/index.html",
            "progress/index.html",
            "progress/raul/index.html",
            "progress/raul/play/index.html",
            "progress/raul/sort/index.html",
            "progress/tooling/index.html",
        ]
    );
    let raul = r.read("site/progress/raul/index.html");
    for (id, title, count) in [
        ("sort", "Sort load order", "1 of 3"),
        ("play", "Play", "2 of 2"),
    ] {
        let row = raul
            .lines()
            .find(|l| l.contains(&format!("href=\"{id}/\"")));
        let row = row.unwrap();
        assert!(row.contains(title) && row.contains(count), "{row}");
    }
}

/// The value of every attribute `name` in a page.
fn values<'a>(page: &'a str, name: &str) -> Vec<&'a str> {
    page.split(&format!(" {name}=\""))
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect()
}

#[test]
fn every_link_is_relative_and_leads_to_a_file_of_the_site() {
    covers(&[ids::site::pages::LINKS]);
    let r = repo();
    with_a_tool(&r);
    site(&r, &[]);
    let all = written(&r);
    let mut count = 0;
    for page in pages(&r) {
        let html = r.read(&format!("site/{page}"));
        assert!(!html.contains("<script"), "{page}");
        for link in ["href", "src", "srcset"]
            .iter()
            .flat_map(|name| values(&html, name))
        {
            assert!(
                !link.starts_with('/') && !link.contains(':'),
                "{page}: {link}"
            );
            let (link, section) = link.split_once('#').unwrap_or((link, ""));
            if link.is_empty() {
                let id = format!("id=\"{section}\"");
                assert!(html.contains(&id), "{page}: #{section}");
                continue;
            }
            let mut at: Vec<&str> = page.split('/').collect();
            at.pop();
            for part in link.split('/') {
                match part {
                    "" | "." => {}
                    ".." => assert!(at.pop().is_some(), "{page}: {link}"),
                    name => at.push(name),
                }
            }
            if link.ends_with('/') {
                at.push("index.html");
            }
            // The header leads to the first page of the site, which is not one of tally's.
            let at = at.join("/");
            assert!(
                at == "index.html" || section.is_empty() && all.contains(&at),
                "{page}: {link}"
            );
            count += 1;
        }
    }
    assert!(count > 50, "{count}");
}

#[test]
fn the_same_catalogues_give_the_same_site() {
    covers(&[ids::cmd::cli::SITE]);
    let r = repo();
    with_a_tool(&r);
    site(&r, &[]);
    let all = written(&r);
    let read = |r: &Repo| -> Vec<String> {
        let one = |f: &String| r.read(&format!("site/{f}"));
        all.iter().map(one).collect()
    };
    let before = read(&r);
    std::fs::remove_dir_all(r.path("site")).unwrap();
    site(&r, &[]);
    assert_eq!(written(&r), all);
    assert_eq!(read(&r), before);
}

#[test]
fn a_reader_sees_no_id_on_a_page() {
    covers(&[ids::site::pages::WORDS]);
    let r = repo();
    with_a_tool(&r);
    site(&r, &[]);
    for page in pages(&r) {
        let html = r.read(&format!("site/{page}"));
        let text: String = html
            .split('<')
            .map(|part| part.split_once('>').map_or("", |(_, text)| text))
            .collect();
        for id in ["rules.list", "play.launch", "sorter", "tally"] {
            assert!(!text.contains(id), "{page}: {id}\n{text}");
        }
    }
    let sort = r.read("site/progress/raul/sort/index.html");
    assert!(
        sort.contains("<tr id=\"sorter.rules.list.undo\">"),
        "{sort}"
    );
}

#[test]
fn a_catalogue_on_a_track_and_of_the_tools_is_refused() {
    covers(&[ids::site::pages::TOOLING]);
    let r = repo();
    r.write(
        "catalogue/app/tally.toml",
        &settings(
            "tests",
            "[progress]\ntrack = \"raul\"\ntooling = true\nname = \"The app\"\n",
        ),
    );
    let says = "a tool of the project is on no track";
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 1);
    assert!(err.contains(says), "{err}");
    let (code, out, _) = r.tally(&["check", "--catalogue", "catalogue/app"]);
    assert_eq!(code, 1);
    assert!(out.contains(says), "{out}");
}

#[test]
fn the_groups_of_a_tool_are_whole_and_in_the_order_of_its_catalogue() {
    covers(&[ids::site::pages::TOOLING]);
    let r = repo();
    // A tool is on no track, so capabilities mean nothing for it.
    r.write(
        "catalogue/tooling/tally.toml",
        &settings(
            "tests",
            "[progress]\ntooling = true\nname = \"The checker\"\n\n[progress.capabilities]\nplay = \"z\"\n\"rules.list.sort\" = \"a\"\n",
        ),
    );
    r.write("catalogue/tooling/rules/list.toml", RULES);
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&r.read("site/progress/progress.json")).unwrap();
    let sets: Vec<(&str, u64)> = v["tooling"][0]["feature_sets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let total = s["counts"]["total"].as_u64().unwrap();
            (s["id"].as_str().unwrap(), total)
        })
        .collect();
    assert_eq!(sets, [("play.launch", 1), ("rules.list", 4)]);
}

#[test]
fn a_tool_without_a_name_gets_the_warning_of_a_track() {
    covers(&[ids::site::pages::TOOLING]);
    let r = repo();
    let tool = |name: &str| {
        let text = format!("[progress]\ntooling = true\n{name}");
        r.write("catalogue/tooling/tally.toml", &settings("tests", &text));
        r.tally(&["check", "--catalogue", "catalogue/tooling"]).1
    };
    let says = "the name a reader sees for the catalogue, is not set";
    assert!(tool("").contains(says));
    let named = tool("name = \"The checker\"\n");
    assert!(!named.contains(says), "{named}");
}

#[test]
fn a_mistake_in_a_tool_stops_the_site() {
    covers(&[ids::site::pages::TOOLING]);
    let r = repo();
    with_a_tool(&r);
    r.edit(
        "catalogue/tooling/play/launch.toml",
        "status = \"implemented\"",
        "status = \"finished\"",
    );
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("finished"), "{err}");
    assert!(!r.path("site").exists());
}

/// The repository of the examples in SITE.md.
fn example() -> Repo {
    let r = repo();
    std::fs::remove_dir_all(r.path("catalogue")).unwrap();
    r.write(
        "catalogue/tracks.toml",
        "[[track]]\nid = \"raul\"\ntitle = \"Raul\"\nsummary = \"The mod manager.\"\n\n[[track.capability]]\nid = \"play\"\ntitle = \"Play\"\nsummary = \"Start the game with your mods.\"\n\n[[track]]\nid = \"engine\"\ntitle = \"Engine\"\n",
    );
    r.write(
        "catalogue/app/tally.toml",
        &settings(
            "tests",
            "[progress]\ntrack = \"raul\"\nname = \"The app\"\n",
        ),
    );
    r.write(
        "ports/sources.toml",
        "[sources.old-launcher]\nlicense = \"MIT\"\n",
    );
    r.write(
        "catalogue/app/play/launch.toml",
        &format!(
            "{LAUNCH}gated = \"needs the game\"\nported_from = \"old-launcher\"\n\n[[item]]\nid = \"shortcut\"\ntitle = \"Make a shortcut\"\nstatus = \"implemented\"\nreach = \"old programs\"\n\n[[item]]\nid = \"resume\"\ntitle = \"Go on from the last save\"\nstatus = \"deferred\"\nreason = \"after the first release\"\n"
        ),
    );
    r.write(
        "catalogue/checker/tally.toml",
        &settings(
            "tests",
            "[progress]\ntooling = true\nname = \"The checker\"\n",
        ),
    );
    r.write(
        "catalogue/checker/rules/list.toml",
        "[group]\nid = \"rules.list\"\ntitle = \"Rules\"\norigin = \"ours\"\n\n[[item]]\nid = \"links\"\ntitle = \"Find a broken link\"\nstatus = \"implemented\"\n",
    );
    r
}

#[test]
fn the_examples_of_the_document_are_what_the_site_writes() {
    covers(&[ids::site::pages::DATA, ids::history::series::COUNTS]);
    let r = example();
    let (code, _, err) = site(&r, &[]);
    assert_eq!(code, 0, "{err}");
    let doc = include_str!("../docs/SITE.md").replace("\r\n", "\n");
    let examples: Vec<Value> = doc
        .split("```json\n")
        .skip(1)
        .map(|rest| serde_json::from_str(rest.split("```").next().unwrap()).unwrap())
        .collect();
    for (example, file) in examples.iter().zip(["progress.json", "history.json"]) {
        let text = r.read(&format!("site/progress/{file}"));
        let got: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(&got, example, "{file} is now\n{got:#}");
    }
    assert_eq!(examples.len(), 2);
}
