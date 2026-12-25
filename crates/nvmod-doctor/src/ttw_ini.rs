// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The Doctor's check of the `Fallout.ini` a Tale of Two Wastelands Profile starts the game with. The Profile's
//! plugin list holding `TaleOfTwoWastelands.esm` is the test (there is no flag in the Instance). Three values must
//! differ from the game's own; raul writes them before the game starts, so a file that has other values was edited
//! or was never started by raul. A file that does not exist yet is not a finding: it is made at the first start.

use nvdata_ini::Ini;
use nvmod_core::{Finding, Severity};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_sort::{Slot, read_slots};
use std::path::PathBuf;

const MASTER: &str = "TaleOfTwoWastelands.esm";

/// One value the game's INI needs: where it is, what it must be, and what goes wrong without it.
struct Need {
    code: &'static str,
    section: &'static str,
    key: &'static str,
    value: &'static str,
    effect: &'static str,
}

const NEEDS: [Need; 3] = [
    Need {
        code: "ttw-ini.start-quest",
        section: "General",
        key: "SCharGenQuest",
        value: "001FFFF8",
        effect: "a new game starts the New Vegas opening, not the choice of wasteland",
    },
    Need {
        code: "ttw-ini.lip-files",
        section: "BackgroundLoad",
        key: "bBackgroundLoadLipFiles",
        value: "1",
        effect: "Tale of Two Wastelands' scripts show the \"Misconfigured INI settings detected\" box",
    },
    Need {
        code: "ttw-ini.intro-movie",
        section: "General",
        key: "sIntroMovie",
        value: "",
        effect: "the New Vegas intro film plays before the main menu",
    },
];

/// The `Fallout.ini` of the Profile's run folder, as the game reads it.
fn fallout_ini(instance: &NvmodInstance, profile: &str) -> Option<PathBuf> {
    let dir = instance
        .root
        .join("run")
        .join(profile)
        .join("userdata")
        .join("Documents")
        .join("My Games")
        .join("FalloutNV");
    find_ci(&dir, "Fallout.ini")
}

/// Whether the load order lists `TaleOfTwoWastelands.esm` as active.
fn has_ttw(slots: &[Slot]) -> bool {
    slots
        .iter()
        .any(|s| s.active && s.name.eq_ignore_ascii_case(MASTER))
}

/// What is wrong with the three values of a Tale of Two Wastelands Profile's `Fallout.ini`.
fn ini_findings(ini: &Ini) -> Vec<Finding> {
    let mut findings = Vec::new();
    for need in &NEEDS {
        let found = ini.get_first(need.section, need.key);
        if found.is_some_and(|v| v.eq_ignore_ascii_case(need.value)) {
            continue;
        }
        let wanted = if need.value.is_empty() {
            "empty".to_owned()
        } else {
            need.value.to_owned()
        };
        let now = match found {
            None => format!("has no {} line", need.key),
            Some("") => format!("{} is empty", need.key),
            Some(v) => format!("{} is {v}", need.key),
        };
        findings.push(Finding::new(
            need.code,
            Severity::Warning,
            "Fallout.ini",
            format!(
                "this Profile has Tale of Two Wastelands, but its Fallout.ini {now} under [{}]; it must be {wanted}, or {}; raul sets it when the game starts, unless the value is your own",
                need.section, need.effect
            ),
        ));
    }
    findings
}

pub(crate) fn check(instance: &NvmodInstance, profile: &str, findings: &mut Vec<Finding>) {
    let Ok(slots) = read_slots(&instance.profile_dir(profile)) else {
        return;
    };
    if !has_ttw(&slots) {
        return;
    }
    let Some(path) = fallout_ini(instance, profile) else {
        return;
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return;
    };
    findings.extend(ini_findings(&Ini::parse(&String::from_utf8_lossy(&bytes))));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::codes;

    const GOOD: &str = "[General]\nSCharGenQuest=001FFFF8\nsIntroMovie=\n[BackgroundLoad]\nbBackgroundLoadLipFiles=1\n";

    fn slot(name: &str, active: bool) -> Slot {
        Slot {
            name: name.to_owned(),
            active,
        }
    }

    #[test]
    fn a_load_order_has_the_tale_when_its_master_is_active_whatever_the_case() {
        assert!(has_ttw(&[
            slot("FalloutNV.esm", true),
            slot("taleoftwowastelands.ESM", true)
        ]));
    }

    #[test]
    fn an_inactive_or_missing_master_is_not_the_tale() {
        assert!(!has_ttw(&[slot("TaleOfTwoWastelands.esm", false)]));
        assert!(!has_ttw(&[slot("FalloutNV.esm", true)]));
        assert!(!has_ttw(&[]));
    }

    #[test]
    fn an_ini_with_the_three_values_has_no_finding() {
        assert_eq!(ini_findings(&Ini::parse(GOOD)), []);
    }

    #[test]
    fn the_values_are_compared_without_regard_to_case() {
        let ini = Ini::parse(
            "[General]\nSCharGenQuest=001ffff8\nsIntroMovie=\n[BackgroundLoad]\nbBackgroundLoadLipFiles=1\n",
        );
        assert_eq!(ini_findings(&ini), []);
    }

    #[test]
    fn an_empty_ini_lacks_all_three_and_says_so_as_a_missing_line() {
        let found = ini_findings(&Ini::parse(""));
        assert_eq!(
            codes(&found),
            [
                "ttw-ini.start-quest",
                "ttw-ini.lip-files",
                "ttw-ini.intro-movie"
            ]
        );
        assert!(
            found
                .iter()
                .all(|f| f.severity == Severity::Warning && f.subject == "Fallout.ini")
        );
        assert!(
            found[0]
                .message
                .contains("has no SCharGenQuest line under [General]")
        );
        assert!(found[0].message.contains("must be 001FFFF8"));
        assert!(found[2].message.contains("must be empty"));
    }

    #[test]
    fn a_wrong_value_is_named_and_an_empty_one_is_called_empty() {
        let ini = Ini::parse(
            "[General]\nSCharGenQuest=\nsIntroMovie=Intro.bik\n[BackgroundLoad]\nbBackgroundLoadLipFiles=0\n",
        );
        let found = ini_findings(&ini);
        assert_eq!(found.len(), 3);
        assert!(found[0].message.contains("SCharGenQuest is empty"));
        assert!(found[1].message.contains("bBackgroundLoadLipFiles is 0"));
        assert!(found[2].message.contains("sIntroMovie is Intro.bik"));
    }

    #[test]
    fn only_the_values_that_are_wrong_are_reported_and_each_says_what_goes_wrong() {
        let ini = Ini::parse(
            "[General]\nSCharGenQuest=001FFFF8\nsIntroMovie=x\n[BackgroundLoad]\nbBackgroundLoadLipFiles=1\n",
        );
        let found = ini_findings(&ini);
        assert_eq!(codes(&found), ["ttw-ini.intro-movie"]);
        assert!(
            found[0]
                .message
                .contains("the New Vegas intro film plays before the main menu")
        );
    }

    #[test]
    fn the_first_of_a_repeated_key_counts() {
        let ini = Ini::parse(
            "[General]\nsIntroMovie=\nsIntroMovie=x\nSCharGenQuest=001FFFF8\n[BackgroundLoad]\nbBackgroundLoadLipFiles=1\n",
        );
        assert_eq!(ini_findings(&ini), []);
    }
}
