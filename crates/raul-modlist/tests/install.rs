// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The install steps of a synthetic list against synthetic Instances and download folders.

use raul_testkit as _;

use raul_modlist::ModList;
use raul_modlist::install::{Chosen, InstallPlan, Place, plan_install_with, wants_of};
use raul_modlist::matcher::{NoLookup, assign};
use raul_modlist::watch::Candidate;

/// The steps for an Instance that has the Mods `present` and the files `archives`, which are known by their names.
fn plan_install(list: &ModList, present: &[String], archives: &[String]) -> InstallPlan {
    let files: Vec<Candidate> = archives
        .iter()
        .map(|name| Candidate {
            name: name.clone(),
            size: 0,
        })
        .collect();
    let wants = wants_of(list);
    let outcome = assign(&wants, &files, &mut |_| None, &NoLookup);
    let chosen = outcome
        .matches
        .iter()
        .map(|m| {
            (
                m.id.clone(),
                Chosen {
                    archive: files[m.file].name.clone(),
                    by: m.by,
                },
            )
        })
        .collect();
    plan_install_with(list, present, &chosen)
}

const LIST: &str = r#"
schema = "raul-modlist/1"
id = "tiny"
name = "Tiny"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "a"
name = "A"
source = { type = "nexus", game = "newvegas", mod = 1, file = 1, file_name = "A.zip" }
[[mods]]
id = "b"
name = "B"
source = { type = "url", url = "https://x.example/b.7z", sha256 = "0000000000000000000000000000000000000000000000000000000000000000", file_name = "B.7z" }
[[mods]]
id = "c"
name = "C"
enabled = false
why_off = "replaced"
source = { type = "manual", file_name = "C.zip" }
[[mods]]
id = "d"
name = "D"
source = { type = "manual", note = "find it" }
[[mods]]
id = "e"
name = "E"
enabled = false
why_off = "replaced"
source = { type = "manual", file_name = "E.zip" }
[[mods]]
id = "lod"
name = "LOD"
source = { type = "generated", tool = "lodwright-rs" }
[[mods]]
id = "f"
name = "F"
source = { type = "manual", file_name = "F.zip" }
"#;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

fn list() -> ModList {
    ModList::parse(LIST).unwrap()
}

#[test]
fn present_archives_become_steps_in_list_order_and_the_rest_is_reported() {
    let p = plan_install(&list(), &[], &s(&["f.zip", "a.ZIP", "B.7z", "C.zip"]));
    let order: Vec<(&str, bool)> = p.steps.iter().map(|x| (x.id.as_str(), x.enabled)).collect();
    assert_eq!(order, [("a", true), ("b", true), ("c", false), ("f", true)]);
    assert_eq!(
        p.steps[0].archive, "a.ZIP",
        "the archive is named as it is on disk"
    );
    assert_eq!(p.missing.len(), 1, "D has no archive named, E is off");
    assert_eq!(p.missing[0].id, "d");
    assert_eq!(p.skipped, 1);
    assert_eq!(p.elsewhere[0].id, "lod");
}

#[test]
fn each_mod_goes_above_the_earlier_ones_and_below_a_later_one_that_is_there() {
    // Nothing installed: every new Mod goes on top, so the last of the list ends up first.
    let p = plan_install(&list(), &[], &s(&["A.zip", "B.7z"]));
    assert!(p.steps.iter().all(|x| x.place == Place::Top));
    // F is already there: A and B go right under it, and B (later in the list) goes above A.
    let p = plan_install(&list(), &s(&["f"]), &s(&["A.zip", "B.7z"]));
    assert_eq!(p.present, 1);
    assert!(
        p.steps
            .iter()
            .all(|x| x.place == Place::After("F".to_owned()))
    );
}

#[test]
fn a_run_with_everything_present_has_nothing_to_do() {
    let p = plan_install(
        &list(),
        &s(&["a", "B", "c", "d", "e", "LOD", "f"]),
        &s(&["A.zip"]),
    );
    assert!(p.steps.is_empty() && p.missing.is_empty());
    assert_eq!(p.present, 7);
}

const SAME_MOD: &str = r#"
schema = "raul-modlist/1"
id = "same"
name = "Same"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "a"
name = "A"
source = { type = "nexus", game = "newvegas", mod = 68604, file_name = "TTW Reputations-68604-1-3-111.7z" }
[[mods]]
id = "b"
name = "B"
source = { type = "nexus", game = "newvegas", mod = 79687, file_name = "B-79687-2-01-5.7z" }
[[mods]]
id = "c"
name = "C"
source = { type = "nexus", game = "newvegas", mod = 79687, file_name = "C-79687-2-01-6.7z" }
"#;

#[test]
fn a_downloaded_newer_version_of_the_same_nexus_mod_counts_as_its_archive() {
    let list = ModList::parse(SAME_MOD).unwrap();
    let p = plan_install(
        &list,
        &[],
        &s(&[
            "TTW Reputations-68604-1-5-1700000000.7z",
            "TTW Reputations-68604-1-6-1-1756035166.7z",
            "B-79687-2-01-5.7z",
        ]),
    );
    let a = p.steps.iter().find(|x| x.id == "a").expect("A is ready");
    assert_eq!(a.archive, "TTW Reputations-68604-1-6-1-1756035166.7z");
    // B has its own archive; C's is not there and the one of its mod id is B's, so C stays missing.
    assert!(p.steps.iter().any(|x| x.id == "b"));
    assert!(p.missing.iter().any(|m| m.id == "c"));
}

const SIBLINGS: &str = r#"
schema = "raul-modlist/1"
id = "t"
name = "T"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "plain"
name = "Simple Maps - TTW"
source = { type = "nexus", game = "newvegas", mod = 83902, file_name = "Simple Maps - TTW-83902-1-0-1702026178.zip" }

[[mods]]
id = "compressed"
name = "Simple Maps - TTW Compressed"
source = { type = "nexus", game = "newvegas", mod = 83902, file_name = "Simple Maps - TTW.zip" }
"#;

#[test]
fn a_file_one_entry_names_is_never_given_to_a_sibling_even_when_that_entry_is_installed() {
    let list = ModList::parse(SIBLINGS).expect("the list parses");
    let files = s(&["Simple Maps - TTW-83902-1-0-1702026178.zip"]);
    // The plain entry is installed: its file stays its own, and Compressed has no file of its own.
    let plan = plan_install(&list, &s(&["Simple Maps - TTW"]), &files);
    assert!(plan.steps.is_empty(), "{:?}", plan.steps);
    assert_eq!(plan.missing.len(), 1);
    assert_eq!(plan.missing[0].id, "compressed");
    // Neither is installed: the file is the plain entry's, Compressed is still missing.
    let plan = plan_install(&list, &[], &files);
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].id, "plain");
    assert_eq!(plan.missing.len(), 1);
}

#[test]
fn a_newer_unfound_loot_archive_from_mod_pub_is_accepted_by_its_name() {
    let list = ModList::parse(
        r#"
schema = "raul-modlist/1"
id = "t"
name = "T"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "unfound-loot"
name = "Unfound Loot"
source = { type = "manual", url = "https://mod.pub/falloutnv/24-unfound-loot", file_name = "Unfound Loot 1.0rc2 [eddoursul.win].7z" }
"#,
    )
    .expect("the list parses");
    let plan = plan_install(&list, &[], &s(&["Unfound Loot 1.1.0 [eddoursul.win].7z"]));
    assert_eq!(plan.steps.len(), 1, "{plan:?}");
    assert_eq!(
        plan.steps[0].archive,
        "Unfound Loot 1.1.0 [eddoursul.win].7z"
    );
}
