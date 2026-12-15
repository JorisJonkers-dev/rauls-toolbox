// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The one matcher for downloaded archives: every rule of it, on synthetic names and sizes (no game data).

use raul_testkit::{covers, ids};

use std::cell::Cell;
use std::collections::BTreeMap;

use raul_modlist::matcher::{By, Match, Md5Lookup, NexusRef, NoLookup, Outcome, Refusal, assign};
use raul_modlist::watch::{Candidate, Wanted};

fn w(id: &str, file: Option<&str>, size: Option<u64>, md5: Option<&str>) -> Wanted {
    Wanted {
        id: id.into(),
        name: id.into(),
        file_name: file.map(Into::into),
        pattern: None,
        uploaded: None,
        size,
        md5: md5.map(Into::into),
        nexus: None,
        url: None,
        sha256: None,
    }
}

fn nexus(id: &str, file: Option<&str>, mod_id: u64) -> Wanted {
    let mut e = w(id, file, None, None);
    e.nexus = Some(("newvegas".into(), mod_id, None));
    e
}

fn pat(id: &str, pattern: &str) -> Wanted {
    let mut e = w(id, None, None, None);
    e.pattern = Some(pattern.into());
    e
}

fn f(name: &str, size: u64) -> Candidate {
    Candidate {
        name: name.into(),
        size,
    }
}

/// The matcher with the md5s `hashes` gives (by file name) and no Nexus.
fn run(wants: &[Wanted], files: &[Candidate], hashes: &[(&str, &str)]) -> Outcome {
    let map: BTreeMap<String, String> = hashes
        .iter()
        .map(|(n, h)| ((*n).to_owned(), (*h).to_owned()))
        .collect();
    assign(
        wants,
        files,
        &mut |i| map.get(&files[i].name).cloned(),
        &NoLookup,
    )
}

/// The file an entry got, with how.
fn got<'a>(o: &Outcome, files: &'a [Candidate], id: &str) -> Option<(&'a str, By)> {
    o.of(id).map(|m| (files[m.file].name.as_str(), m.by))
}

#[test]
fn a_file_name_wins_and_ignores_case_spaces_and_browser_copies() {
    covers(&[ids::mods::downloads::BY_NAME]);
    let ws = [w("a", Some("Alpha Mod-1-0.7z"), None, None)];
    for name in [
        "alpha mod-1-0.7Z",
        "Alpha_Mod-1-0.7z",
        "Alpha Mod-1-0 (2).7z",
        "Alpha_Mod-1-0(1).7z",
    ] {
        let files = [f(name, 5)];
        let o = run(&ws, &files, &[]);
        assert_eq!(got(&o, &files, "a"), Some((name, By::Name)), "{name}");
    }
}

#[test]
fn the_very_spelling_beats_a_copy_of_it() {
    let ws = [w("a", Some("Alpha.7z"), None, None)];
    let files = [f("Alpha (1).7z", 5), f("alpha.7z", 5), f("Alpha.7z", 5)];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "a"), Some(("Alpha.7z", By::Name)));
    let files = [f("Alpha (2).7z", 5), f("Alpha (1).7z", 5)];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "a"), Some(("Alpha (1).7z", By::Name)));
}

#[test]
fn a_name_match_with_the_wrong_size_or_md5_is_refused_not_taken() {
    covers(&[ids::mods::downloads::WRONG_CHECKSUM]);
    let ws = [w("a", Some("A.7z"), Some(10), None)];
    let files = [f("A.7z", 11)];
    let o = run(&ws, &files, &[]);
    assert_eq!(o.matches, [] as [Match; 0]);
    assert_eq!(o.refused.len(), 1);
    assert!(o.refused[0].why.contains("11 bytes"), "{:?}", o.refused);

    let ws = [w("a", Some("A.7z"), Some(10), Some("aa"))];
    let files = [f("A.7z", 10)];
    let o = run(&ws, &files, &[("A.7z", "bb")]);
    assert_eq!(o.matches, [] as [Match; 0]);
    assert!(o.refused[0].why.contains("not the list's aa"));
    let o = run(&ws, &files, &[]);
    assert!(o.refused[0].why.contains("could not be read"));
    let o = run(&ws, &files, &[("A.7z", "AA")]);
    assert_eq!(got(&o, &files, "a"), Some(("A.7z", By::Md5)));
    assert_eq!(o.refused, [] as [Refusal; 0]);
}

#[test]
fn a_wrong_file_of_the_name_does_not_stop_a_good_one_of_another_name() {
    let ws = [w("a", Some("A.7z"), None, Some("aa"))];
    let files = [f("A.7z", 10), f("renamed.7z", 10)];
    let o = run(&ws, &files, &[("A.7z", "bb"), ("renamed.7z", "aa")]);
    assert_eq!(got(&o, &files, "a"), Some(("renamed.7z", By::Md5)));
    assert!(o.refused.is_empty(), "the entry has its file");
}

#[test]
fn md5_beats_the_name_and_reads_only_files_of_the_listed_size() {
    covers(&[ids::mods::downloads::BY_MD5]);
    let ws = [w("a", Some("A.7z"), Some(10), Some("aa"))];
    let files = [f("A.7z", 10), f("other.7z", 10), f("big.7z", 99)];
    let reads = Cell::new(0);
    let o = assign(
        &ws,
        &files,
        &mut |i| {
            reads.set(reads.get() + 1);
            Some(
                if files[i].name == "other.7z" {
                    "aa"
                } else {
                    "zz"
                }
                .to_owned(),
            )
        },
        &NoLookup,
    );
    assert_eq!(got(&o, &files, "a"), Some(("other.7z", By::Md5)));
    assert_eq!(reads.get(), 2, "the file of another size is never read");
}

#[test]
fn md5_names_a_file_whose_name_and_size_are_unknown_when_the_name_points_to_it() {
    let mut a = w("a", None, None, Some("aa"));
    a.nexus = Some(("newvegas".into(), 55, None));
    let files = [f("x-55-1-0-1700000000.zip", 3), f("y.zip", 3)];
    let o = run(
        &[a],
        &files,
        &[("x-55-1-0-1700000000.zip", "aa"), ("y.zip", "aa")],
    );
    assert_eq!(
        got(&o, &files, "a"),
        Some(("x-55-1-0-1700000000.zip", By::Md5)),
        "y.zip has nothing that points to it, so it is not read"
    );
}

#[test]
fn a_renamed_file_is_found_by_a_size_only_one_entry_has() {
    let ws = [
        w("a", Some("A.7z"), Some(10), None),
        w("b", Some("B.7z"), Some(20), None),
    ];
    let files = [f("download.7z", 20)];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "b"), Some(("download.7z", By::Size)));
    assert!(o.of("a").is_none());
}

#[test]
fn a_size_shared_by_two_entries_or_two_files_is_not_guessed() {
    covers(&[ids::mods::downloads::NO_GUESS]);
    let ws = [
        w("a", Some("A.7z"), Some(10), None),
        w("b", Some("B.7z"), Some(10), None),
    ];
    assert_eq!(run(&ws, &[f("x.7z", 10)], &[]).matches, [] as [Match; 0]);
    let one = [w("a", Some("A.7z"), Some(10), None)];
    assert_eq!(
        run(&one, &[f("x.7z", 10), f("y.7z", 10)], &[]).matches,
        [] as [Match; 0]
    );
}

#[test]
fn a_pattern_takes_the_newest_version_of_the_files_it_fits() {
    let ws = [pat("ui", "Vanilla_UI_Plus_New_Vegas_*.7z")];
    let files = [
        f("Vanilla_UI_Plus_New_Vegas_8.95.7z", 5),
        f("Vanilla_UI_Plus_New_Vegas_948.1.7z", 5),
        f("Vanilla UI Plus New Vegas 12.3.7z", 5),
        f("Vanilla_UI_Plus_New_Vegas_948.1(1).7z", 5),
        f("Vanilla_HUD_1.0.7z", 5),
    ];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "ui"),
        Some(("Vanilla_UI_Plus_New_Vegas_948.1.7z", By::Pattern))
    );
}

#[test]
fn a_version_placeholder_takes_a_version_and_nothing_else() {
    let ws = [pat("g", "Gamma Mod {version}.7z")];
    let files = [f("Gamma_Mod_Extras.7z", 5), f("Gamma Mod v1.2b.7z", 5)];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "g"),
        Some(("Gamma Mod v1.2b.7z", By::Pattern))
    );
    let o = run(&ws, &files[..1], &[]);
    assert_eq!(o.matches, [] as [Match; 0]);
}

#[test]
fn a_name_beats_a_pattern_and_a_pattern_beats_the_mod_id() {
    let mut a = pat("a", "Alpha*.7z");
    a.file_name = Some("Alpha 1.0.7z".into());
    a.nexus = Some(("newvegas".into(), 99, None));
    let files = [
        f("Alpha 2.0.7z", 5),
        f("Alpha 1.0.7z", 5),
        f("Other-99-9-0-1700000000.7z", 5),
    ];
    let o = run(&[a.clone()], &files, &[]);
    assert_eq!(got(&o, &files, "a"), Some(("Alpha 1.0.7z", By::Name)));
    let some = [files[0].clone(), files[2].clone()];
    let o = run(&[a], &some, &[]);
    assert_eq!(got(&o, &some, "a"), Some(("Alpha 2.0.7z", By::Pattern)));
    let mut b = nexus("b", None, 99);
    b.pattern = None;
    let o = run(&[b], &files[2..], &[]);
    assert_eq!(got(&o, &files[2..], "b").map(|g| g.1), Some(By::ModId));
}

#[test]
fn the_nexus_mod_id_takes_the_newest_file_of_the_mod() {
    let ws = [nexus("m", Some("Mod-100-1-0-1600000000.7z"), 100)];
    let files = [
        f("Mod-100-1-0-1600000000(1).7z", 5),
        f("Mod-100-1-2-1650000000.7z", 5),
        f("Mod-100-1-10-1640000000.7z", 5),
        f("Mod-100-1-10-1660000000.7z", 5),
        f("Other-101-9-9-1700000000.7z", 5),
    ];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "m"),
        Some(("Mod-100-1-0-1600000000(1).7z", By::Name)),
        "the file of the list's own name is the entry's"
    );
    let ws = [nexus("m", None, 100)];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "m"),
        Some(("Mod-100-1-10-1660000000.7z", By::ModId)),
        "1.10 is above 1.2 and 1.0, and of two 1.10 the later upload"
    );
}

#[test]
fn a_mod_page_with_several_files_in_the_list_is_told_apart_by_the_name() {
    let ws = [
        nexus("ini", Some("Minimap INI-79005-1-0-1.7z"), 79005),
        nexus("tweak", Some("Lighting Tweaks Patch-79005-1-0-2.7z"), 79005),
    ];
    let files = [
        f("Lighting Tweaks Patch-79005-1-1-1800000000.7z", 5),
        f("Minimap INI-79005-1-4-1700000000.7z", 5),
        f("Unrelated-79005-9-9-1900000000.7z", 5),
    ];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "ini"),
        Some(("Minimap INI-79005-1-4-1700000000.7z", By::ModId))
    );
    assert_eq!(
        got(&o, &files, "tweak"),
        Some(("Lighting Tweaks Patch-79005-1-1-1800000000.7z", By::ModId))
    );
}

#[test]
fn one_file_never_satisfies_two_entries() {
    // `a` has the mod id, `b` a pattern: the file goes to the stronger rule, and `a` is left without.
    let mut b = w("b", None, None, None);
    b.pattern = Some("Thing*.7z".into());
    let ws = [nexus("a", None, 77), b, w("c", Some("C.7z"), None, None)];
    let files = [f("Thing-77-1-0-1700000000.7z", 5), f("C.7z", 5)];
    let o = run(&ws, &files, &[]);
    assert_eq!(o.matches.len(), 2, "{o:?}");
    assert_eq!(got(&o, &files, "b").map(|g| g.1), Some(By::Pattern));
    assert_eq!(got(&o, &files, "c"), Some(("C.7z", By::Name)));
    assert!(o.of("a").is_none(), "the one file is not given twice");
}

#[test]
fn a_file_a_stronger_rule_gave_to_one_entry_is_not_taken_by_another() {
    // `a` wants its newest file by mod id; the file named by `b` is the very newest, but `b` has it by name.
    let ws = [nexus("a", None, 77), {
        let mut b = nexus("b", Some("Mod-77-2-0-1800000000.7z"), 88);
        b.nexus = Some(("newvegas".into(), 88, None));
        b
    }];
    let files = [
        f("Mod-77-2-0-1800000000.7z", 5),
        f("Mod-77-1-0-1700000000.7z", 5),
    ];
    let o = run(&ws, &files, &[]);
    assert_eq!(
        got(&o, &files, "b"),
        Some(("Mod-77-2-0-1800000000.7z", By::Name))
    );
    assert_eq!(
        got(&o, &files, "a"),
        Some(("Mod-77-1-0-1700000000.7z", By::ModId))
    );
}

#[test]
fn another_version_of_a_file_the_list_names_without_size_or_md5_is_taken() {
    let ws = [
        w("ui", Some("Vanilla_UI_Plus_New_Vegas_8.95.7z"), None, None),
        w("other", Some("Vanilla_Hud_1.2.7z"), None, None),
    ];
    for name in [
        "Vanilla_UI_Plus_New_Vegas_948.1.7z",
        "Vanilla_UI_Plus_New_Vegas_948.1(1).7z",
        "Vanilla UI Plus New Vegas 948.1 (1).7z",
    ] {
        let files = [f(name, 760_435)];
        let o = run(&ws, &files, &[]);
        assert_eq!(got(&o, &files, "ui"), Some((name, By::Version)), "{name}");
    }
    // An entry that gives a size or md5 is not guessed at by name.
    let sized = [w(
        "ui",
        Some("Vanilla_UI_Plus_New_Vegas_8.95.7z"),
        Some(5),
        None,
    )];
    assert_eq!(
        run(&sized, &[f("Vanilla_UI_Plus_New_Vegas_948.1.7z", 9)], &[]).matches,
        [] as [Match; 0]
    );
    // Two entries of one base name are not told apart by it.
    let twins = [
        w("a", Some("Thing_1.0.7z"), None, None),
        w("b", Some("Thing_2.0.7z"), None, None),
    ];
    assert_eq!(
        run(&twins, &[f("Thing_3.0.7z", 9)], &[]).matches,
        [] as [Match; 0]
    );
}

/// The Living Desert (Nexus mod 64623): its two files have a space before `.ini`, ` - ` in the name and the upload time
/// at the end. Browsers keep the names as they are, and a second copy gets " (1)".
#[test]
fn the_living_desert_files_are_told_apart_and_found_by_name_with_spaces_and_dots() {
    let main = "The Living Desert - Main File 2.7.3-64623-2-7-3-1769374510.zip";
    let ini = "The Living Desert .ini-64623-2-7-1742750097.zip";
    let patch = "The Living Desert - TTW Patch-78465-3-5-1758995705(1).zip";
    let ws = [
        w("main", Some(main), None, None),
        w("ini", Some(ini), None, None),
        w("patch", Some(patch), None, None),
    ];
    let files = [
        f(main, 10_188_642),
        f(&ini.replace(".zip", " (1).zip"), 1148),
        f("The Living Desert - TTW Patch-78465-3-5-1758995705.zip", 3),
    ];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "main"), Some((main, By::Name)));
    assert_eq!(got(&o, &files, "ini").map(|g| g.1), Some(By::Name));
    assert_eq!(got(&o, &files, "patch").map(|g| g.1), Some(By::Name));
    let files = [f(&main.replace(' ', "_"), 10_188_642)];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "main").map(|g| g.1), Some(By::Name));
    // A different upload of the same mod is still told from the other files of the mod.
    let files = [f(
        "The Living Desert - Main File 2.7.4-64623-2-7-4-1780000000.zip",
        3,
    )];
    let o = run(&ws, &files, &[]);
    assert_eq!(got(&o, &files, "main").map(|g| g.1), Some(By::Version));
}

#[test]
fn partial_and_hidden_files_are_never_matched() {
    let ws = [w("a", Some("A.7z"), None, None), nexus("b", None, 55)];
    let files = [
        f("A.7z.part", 5),
        f("A.7z.crdownload", 5),
        f("A.7z.download", 5),
        f("Mod-55-1-0-1700000000.7z.opdownload", 5),
        f(".A.7z", 5),
        f("Mod-55-1-0-1700000000.7z.tmp", 5),
    ];
    assert_eq!(run(&ws, &files, &[]).matches, [] as [Match; 0]);
}

#[test]
fn every_archive_extension_is_matched() {
    for ext in ["7z", "zip", "rar", "fomod", "ZIP"] {
        let ws = [nexus("m", None, 55)];
        let files = [f(&format!("Mod-55-1-0-1700000000.{ext}"), 5)];
        assert_eq!(run(&ws, &files, &[]).matches.len(), 1, "{ext}");
    }
}

struct Fake {
    answers: Vec<(&'static str, NexusRef)>,
    asked: Cell<usize>,
    budget: usize,
}

impl Md5Lookup for Fake {
    fn budget_left(&self) -> bool {
        self.asked.get() < self.budget
    }
    fn by_md5(&self, md5: &str) -> Option<NexusRef> {
        self.asked.set(self.asked.get() + 1);
        self.answers
            .iter()
            .find(|(m, _)| *m == md5)
            .map(|(_, r)| r.clone())
    }
}

fn nref(mod_id: u64, file_id: u64) -> NexusRef {
    NexusRef {
        game: "newvegas".into(),
        mod_id,
        file_id,
    }
}

#[test]
fn the_nexus_lookup_names_a_file_by_its_md5_and_the_matcher_says_what_it_learned() {
    let mut a = w("a", None, None, None);
    a.nexus = Some(("newvegas".into(), 7, Some(70)));
    let files = [f("random-name.7z", 11), f("other.7z", 12)];
    let fake = Fake {
        answers: vec![("ee", nref(7, 70))],
        asked: Cell::new(0),
        budget: 10,
    };
    let o = assign(
        &[a.clone()],
        &files,
        &mut |i| Some(if i == 0 { "ee" } else { "ff" }.to_owned()),
        &fake,
    );
    assert_eq!(got(&o, &files, "a"), Some(("random-name.7z", By::Lookup)));
    assert_eq!(o.learned.len(), 1);
    assert_eq!(o.learned[0].md5, "ee");
    assert_eq!(o.learned[0].size, 11);
    // Another file of the mod is not the entry's file.
    let fake = Fake {
        answers: vec![("ee", nref(7, 71))],
        asked: Cell::new(0),
        budget: 10,
    };
    let o = assign(&[a], &files, &mut |_| Some("ee".into()), &fake);
    assert_eq!(o.matches, [] as [Match; 0]);
}

#[test]
fn the_lookup_asks_only_about_files_nothing_else_placed_and_within_its_budget() {
    let mut a = w("a", Some("A.7z"), None, None);
    a.nexus = Some(("newvegas".into(), 7, None));
    let mut b = w("b", None, None, None);
    b.nexus = Some(("newvegas".into(), 88, None));
    let files = [f("A.7z", 1), f("x1.7z", 1), f("x2.7z", 1), f("x3.7z", 1)];
    let fake = Fake {
        answers: vec![("h3", nref(8, 1))],
        asked: Cell::new(0),
        budget: 2,
    };
    let o = assign(&[a, b], &files, &mut |i| Some(format!("h{i}")), &fake);
    assert_eq!(
        fake.asked.get(),
        2,
        "A.7z was placed by its name, and the budget is two"
    );
    assert!(o.of("b").is_none(), "x3 was not reached within the budget");
    assert_eq!(got(&o, &files, "a").map(|g| g.1), Some(By::Name));
}

#[test]
fn without_a_lookup_no_file_is_read_for_it() {
    let mut a = w("a", None, None, None);
    a.nexus = Some(("newvegas".into(), 7, None));
    let files = [f("x.7z", 1)];
    let reads = Cell::new(0);
    let o = assign(
        &[a],
        &files,
        &mut |_| {
            reads.set(reads.get() + 1);
            None
        },
        &NoLookup,
    );
    assert_eq!(o.matches, [] as [Match; 0]);
    assert_eq!(reads.get(), 0);
}

#[test]
fn the_md5_is_read_only_when_a_decision_needs_it() {
    let reads = Cell::new(0);
    let ws = [w("a", Some("A.7z"), Some(10), None)];
    let files = [f("A.7z", 10), f("zzz.7z", 99)];
    let o = assign(
        &ws,
        &files,
        &mut |_| {
            reads.set(reads.get() + 1);
            None
        },
        &NoLookup,
    );
    assert_eq!(got(&o, &files, "a"), Some(("A.7z", By::Name)));
    assert_eq!(reads.get(), 0);
}

#[test]
fn reasons_have_words_and_codes_that_read_back() {
    for by in [
        By::Md5,
        By::Lookup,
        By::Name,
        By::Pattern,
        By::ModId,
        By::Version,
        By::Size,
    ] {
        assert_eq!(By::from_code(by.code()), Some(by));
        assert_ne!(by.as_str(), "");
    }
    assert_eq!(By::from_code("nonsense"), None);
    assert!(By::Md5 < By::Name && By::Name < By::Pattern && By::Pattern < By::ModId);
}
