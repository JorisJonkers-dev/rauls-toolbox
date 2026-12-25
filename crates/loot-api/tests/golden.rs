// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Golden tests of what a check and a sort say.
//!
//! Every directory under `tests/golden_check/` (a check) and `tests/golden_sort/` (a sort) is one case:
//!
//! * `masterlist.yaml`, `plugins.txt`: the inputs;
//! * `data.txt`: the `Data` directory to build, one line each: `plugin NAME [esm] [masters=A,B]` writes a
//!   synthetic plugin, `file PATH text=TEXT` writes a file;
//! * `args` (optional): `--strict-groups`;
//! * `covers.toml`: the features of the catalogue that the case shows;
//! * `expected.txt`: what the library answers, written out by [`said`].
//!
//! Run with `UPDATE_GOLDEN=1` to rewrite the expected files, then read the diff: a golden file is a claim
//! about LOOT's rules, so a change is reviewed, not accepted.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use loot_api::api::{Message, PluginResult, SortOptions, check, sort_with};
use loot_api::on_files::{FilePaths, FromFiles, read};
use loot_testkit::{Fixture, build_data};

/// The cases of the folder `kind` of `tests/`, in the order of their names.
fn cases(kind: &str) -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(kind);
    let mut dirs: Vec<PathBuf> = fs::read_dir(root)
        .expect("the folder of the cases")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();
    dirs
}

fn messages(out: &mut String, indent: &str, messages: &[Message]) {
    for message in messages {
        let (kind, text) = (message.kind.label(), message.text.trim());
        let _ = writeln!(out, "{indent}{kind}: {text}");
    }
}

/// What applies to each plugin that has something to say.
fn said(out: &mut String, plugins: &[PluginResult]) {
    for plugin in plugins {
        let before = out.len();
        messages(out, "  ", &plugin.messages);
        messages(out, "  ", &plugin.generated_messages);
        for tag in &plugin.tags_added {
            let _ = writeln!(out, "  tag +{tag}");
        }
        for tag in &plugin.tags_removed {
            let _ = writeln!(out, "  tag -{tag}");
        }
        for finding in &plugin.findings {
            let weight = if finding.hard { "VIOLATION" } else { "note" };
            let _ = writeln!(out, "  {weight} {}: {}", finding.kind.label(), finding.text);
        }
        if out.len() > before {
            let inactive = if plugin.active { "" } else { ", inactive" };
            let head = format!("\n{} (group \"{}\"{inactive})\n", plugin.name, plugin.group);
            out.insert_str(before, &head);
        }
    }
}

/// What was left out, and how many rules are broken.
fn left_out(out: &mut String, not_installed: &[String], warnings: &[String], hard: usize) {
    for plugin in not_installed {
        let _ = writeln!(out, "note: {plugin} is listed but not installed, left out");
    }
    for warning in warnings {
        let _ = writeln!(out, "warning: {warning}");
    }
    let _ = writeln!(out, "\n{hard} broken rule(s)");
}

fn checked(files: &FromFiles, data: &Path, options: &SortOptions) -> String {
    let result = check(&files.load_order, &files.masterlist, None, data, options).expect("checks");
    let mut out = format!("Checked {} plugin(s)\n", result.plugins.len());
    messages(&mut out, "", &result.general_messages);
    messages(&mut out, "", &result.generated_general_messages);
    for finding in &result.general_findings {
        let _ = writeln!(out, "note {}: {}", finding.kind.label(), finding.text);
    }
    said(&mut out, &result.plugins);
    let hard = result.hard_violations();
    left_out(&mut out, &result.not_installed, &result.warnings, hard);
    out
}

fn sorted(files: &FromFiles, data: &Path, options: &SortOptions) -> String {
    let result =
        sort_with(&files.load_order, &files.masterlist, None, data, options).expect("sorts");
    let mut out = format!("Sorted load order ({} plugin(s)):\n", result.order.len());
    for plugin in &result.plugins {
        let inactive = if plugin.active { "" } else { " (inactive)" };
        let _ = writeln!(out, "{:>4}. {}{inactive}", plugin.position + 1, plugin.name);
    }
    messages(&mut out, "", &result.general_messages);
    messages(&mut out, "", &result.generated_general_messages);
    said(&mut out, &result.plugins);
    for (later, earlier) in &result.dropped_group_rules {
        let _ = writeln!(
            out,
            "\nnote: group rule dropped: {later} should load after {earlier}"
        );
    }
    let hard = result.hard_violations();
    left_out(&mut out, &result.not_installed, &result.warnings, hard);
    out
}

/// Every case of `kind` must say what its file says.
fn every_case(kind: &str, answer: fn(&FromFiles, &Path, &SortOptions) -> String) {
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut wrong = String::new();
    let dirs = cases(kind);
    assert_ne!(dirs, Vec::<PathBuf>::new());
    for dir in dirs {
        let text = |name: &str| fs::read_to_string(dir.join(name)).unwrap_or_default();
        let fixture = Fixture::new();
        build_data(&fixture, &text("data.txt"));
        let files = read(&FilePaths {
            masterlist: &dir.join("masterlist.yaml"),
            prelude: None,
            userlist: None,
            plugins: &dir.join("plugins.txt"),
        })
        .expect("the files of the case");
        let strict = text("args").contains("--strict-groups");
        let options = SortOptions::default().with_strict_groups(strict);
        let got = answer(&files, &fixture.data(), &options);
        if update {
            fs::write(dir.join("expected.txt"), &got).expect("write");
            continue;
        }
        let want = text("expected.txt");
        if got != want {
            let _ = writeln!(wrong, "{}:\n--- want\n{want}--- got\n{got}", dir.display());
        }
    }
    assert!(
        wrong.is_empty(),
        "{wrong}\n(UPDATE_GOLDEN=1 rewrites the files)"
    );
}

#[test]
fn every_checked_case_says_what_its_golden_file_says() {
    every_case("golden_check", checked);
}

#[test]
fn every_sorted_case_says_what_its_golden_file_says() {
    every_case("golden_sort", sorted);
}
