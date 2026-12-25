// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! Checks of the profile and its mods that need no plugin file: the lists, the folders, the Nexus ids.

use nvmod_catalog::Catalog;
use nvmod_core::{Finding, Severity};
use nvmod_mo2::{Mo2Instance, Mo2Profile, ModMeta};

/// What comes of a fault, which depends on the program that reads the Profile next.
pub(crate) struct Words {
    folder_missing: &'static str,
    unlisted: &'static str,
    ini_read_only: &'static str,
    no_plugins: &'static str,
    no_load_order: &'static str,
    wrong_id: &'static str,
}

/// The sentences for a folder of Mod Organizer 2.
pub(crate) const MO2: Words = Words {
    folder_missing: "listed in modlist.txt but has no folder in mods/; MO2 drops the line on its next start",
    unlisted: "has a folder in mods/ but is not in modlist.txt; MO2 adds it at the highest priority on its next start",
    ini_read_only: "the profile's fallout.ini is read-only; MO2 stalls on a hidden dialog",
    no_plugins: "the profile has no such file; every plugin counts as inactive until MO2 writes it",
    no_load_order: "the profile has no such file; every plugin counts as inactive until MO2 writes it",
    wrong_id: "MO2 cannot check this mod for updates",
};

/// The sentences for an Instance.
pub(crate) const RAUL: Words = Words {
    folder_missing: "listed in modlist.txt but has no folder in mods/; raul leaves it out of the game. Install it again, or take it off the list with `raul mods remove`",
    unlisted: "has a folder in mods/ but no Profile lists it; raul leaves it out of the game. `raul mods adopt` puts it on the list",
    ini_read_only: "the Profile's fallout.ini is read-only; raul does not put the Profile in place until the read-only flag is cleared",
    no_plugins: "the Profile has no such file; raul counts every plugin as inactive",
    no_load_order: "the Profile has no such file; raul takes the order of plugins.txt",
    wrong_id: "raul goes by the id in meta.ini and takes this Mod for another one",
};

/// The checks of `profile` of `instance`, told in `words`. `unlisted_too` says whether a folder that the list of the
/// Profile lacks is a fault.
pub(crate) fn check(
    instance: &Mo2Instance,
    profile: &Mo2Profile,
    catalog: &Catalog,
    words: &Words,
    unlisted_too: impl Fn(&str) -> bool,
) -> Vec<Finding> {
    let (missing, mut unlisted) = instance.reconcile(profile);
    unlisted.retain(|name| unlisted_too(name));
    findings(
        &instance.issues,
        missing,
        unlisted,
        profile,
        catalog,
        words,
        |name| instance.mod_meta(name),
    )
}

/// The findings about the profile and its mods, from what was read of the instance: the path issues, the mods
/// listed without a folder (`missing`) and the folders not listed (`unlisted`), and the `meta.ini` of a mod
/// (`meta`), told in `words`.
fn findings(
    issues: &[String],
    missing: Vec<String>,
    unlisted: Vec<String>,
    profile: &Mo2Profile,
    catalog: &Catalog,
    words: &Words,
    meta: impl Fn(&str) -> Option<ModMeta>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for issue in issues {
        findings.push(Finding::new(
            "instance.path-unresolved",
            Severity::Warning,
            "ModOrganizer.ini",
            issue.clone(),
        ));
    }
    for name in missing {
        findings.push(Finding::new(
            "profile.mod-folder-missing",
            Severity::Warning,
            name,
            words.folder_missing,
        ));
    }
    for name in unlisted {
        findings.push(Finding::new(
            "profile.mod-unlisted",
            Severity::Info,
            name,
            words.unlisted,
        ));
    }
    if profile.fallout_ini_read_only {
        findings.push(Finding::new(
            "profile.fallout-ini-read-only",
            Severity::Warning,
            "fallout.ini",
            words.ini_read_only,
        ));
    }
    for (file, list, effect) in [
        ("plugins.txt", &profile.plugins, words.no_plugins),
        ("loadorder.txt", &profile.load_order, words.no_load_order),
    ] {
        if list.is_none() {
            findings.push(Finding::new(
                "profile.list-missing",
                Severity::Warning,
                file,
                effect,
            ));
        }
    }
    for entry in profile.modlist.enabled_mods() {
        let expected = catalog
            .known_mod(&entry.name)
            .map(|m| m.nexus_mod_id)
            .or_else(|| {
                catalog
                    .plugins
                    .iter()
                    .find(|p| p.name == entry.name)
                    .and_then(|p| p.nexus_mod_id)
            });
        let (Some(expected), Some(meta)) = (expected, meta(&entry.name)) else {
            continue;
        };
        match meta.modid {
            Some(id) if id != expected => findings.push(Finding::new(
                "meta.modid-mismatch",
                Severity::Warning,
                entry.name.clone(),
                format!(
                    "meta.ini says Nexus id {id}, the catalogue says {expected}; {}",
                    words.wrong_id
                ),
            )),
            None => findings.push(Finding::new(
                "meta.modid-missing",
                Severity::Info,
                entry.name.clone(),
                format!("meta.ini has no Nexus id; the catalogue says {expected}"),
            )),
            Some(_) => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{catalog, codes, entry};
    use nvmod_mo2::Modlist;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn profile(modlist: &str, plugins: bool, load_order: bool, read_only: bool) -> Mo2Profile {
        Mo2Profile {
            name: "P".to_owned(),
            dir: PathBuf::from("/p"),
            modlist: Modlist::parse(modlist),
            plugins: plugins.then(Vec::new),
            load_order: load_order.then(Vec::new),
            fallout_ini_read_only: read_only,
        }
    }

    fn metas(list: &[(&str, Option<u64>)]) -> impl Fn(&str) -> Option<ModMeta> {
        let map: BTreeMap<String, ModMeta> = list
            .iter()
            .map(|(n, id)| {
                (
                    (*n).to_owned(),
                    ModMeta {
                        modid: *id,
                        ..ModMeta::default()
                    },
                )
            })
            .collect();
        move |name| map.get(name).cloned()
    }

    fn run(
        issues: &[&str],
        missing: &[&str],
        unlisted: &[&str],
        profile: &Mo2Profile,
        catalog: &Catalog,
        meta: impl Fn(&str) -> Option<ModMeta>,
    ) -> Vec<Finding> {
        let own = |l: &[&str]| l.iter().map(ToString::to_string).collect::<Vec<_>>();
        findings(
            &own(issues),
            own(missing),
            own(unlisted),
            profile,
            catalog,
            &MO2,
            meta,
        )
    }

    #[test]
    fn no_sentence_for_an_instance_speaks_of_mod_organizer() {
        let c = Catalog::parse("schema = 1\n[[mod]]\nname = \"Known\"\nnexus_mod_id = 7\nprovenance = { source = \"s\", verified_on = \"2026-01-01\", verified = true }\n").unwrap();
        let told = |words| {
            findings(
                &[],
                vec!["Gone".to_owned()],
                vec!["Extra".to_owned()],
                &profile("+Known\n", false, false, true),
                &c,
                words,
                metas(&[("Known", Some(9))]),
            )
        };
        let (instance, mo2) = (told(&RAUL), told(&MO2));
        assert_eq!(codes(&instance), codes(&mo2));
        assert_eq!(instance.len(), 6);
        for (ours, theirs) in instance.iter().zip(&mo2) {
            assert!(!ours.message.contains("MO2"), "{}", ours.message);
            assert!(theirs.message.contains("MO2"), "{}", theirs.message);
            assert_eq!(ours.severity, theirs.severity);
        }
    }

    fn quiet() -> Mo2Profile {
        profile("", true, true, false)
    }

    #[test]
    fn a_clean_profile_has_no_findings() {
        assert_eq!(run(&[], &[], &[], &quiet(), &catalog(&[]), |_| None), []);
    }

    #[test]
    fn every_path_issue_is_a_warning_on_the_instance_ini_in_order() {
        let got = run(&["one", "two"], &[], &[], &quiet(), &catalog(&[]), |_| None);
        assert_eq!(
            codes(&got),
            ["instance.path-unresolved", "instance.path-unresolved"]
        );
        assert_eq!(got[0].message, "one");
        assert_eq!(got[1].subject, "ModOrganizer.ini");
        assert_eq!(got[0].severity, Severity::Warning);
    }

    #[test]
    fn a_listed_mod_without_a_folder_warns_and_an_unlisted_folder_is_an_info() {
        let got = run(&[], &["Gone"], &["Extra"], &quiet(), &catalog(&[]), |_| {
            None
        });
        assert_eq!(
            codes(&got),
            ["profile.mod-folder-missing", "profile.mod-unlisted"]
        );
        assert_eq!(
            (got[0].subject.as_str(), got[0].severity),
            ("Gone", Severity::Warning)
        );
        assert_eq!(
            (got[1].subject.as_str(), got[1].severity),
            ("Extra", Severity::Info)
        );
    }

    #[test]
    fn a_read_only_fallout_ini_warns() {
        let got = run(
            &[],
            &[],
            &[],
            &profile("", true, true, true),
            &catalog(&[]),
            |_| None,
        );
        assert_eq!(codes(&got), ["profile.fallout-ini-read-only"]);
    }

    #[test]
    fn each_missing_list_is_named() {
        let got = run(
            &[],
            &[],
            &[],
            &profile("", false, false, false),
            &catalog(&[]),
            |_| None,
        );
        assert_eq!(
            codes(&got),
            ["profile.list-missing", "profile.list-missing"]
        );
        assert_eq!(
            (got[0].subject.as_str(), got[1].subject.as_str()),
            ("plugins.txt", "loadorder.txt")
        );
        let only_order = run(
            &[],
            &[],
            &[],
            &profile("", true, false, false),
            &catalog(&[]),
            |_| None,
        );
        assert_eq!(only_order[0].subject, "loadorder.txt");
    }

    #[test]
    fn a_mod_with_another_nexus_id_than_the_known_mod_warns_with_both_ids() {
        let c = Catalog::parse("schema = 1\n[[mod]]\nname = \"Known\"\nnexus_mod_id = 7\nprovenance = { source = \"s\", verified_on = \"2026-01-01\", verified = true }\n").unwrap();
        let got = run(
            &[],
            &[],
            &[],
            &profile("+Known\n", true, true, false),
            &c,
            metas(&[("Known", Some(9))]),
        );
        assert_eq!(codes(&got), ["meta.modid-mismatch"]);
        assert!(got[0].message.contains("id 9") && got[0].message.contains("says 7"));
    }

    #[test]
    fn a_mod_without_a_nexus_id_in_its_meta_is_an_info() {
        let c = Catalog::parse("schema = 1\n[[mod]]\nname = \"Known\"\nnexus_mod_id = 7\nprovenance = { source = \"s\", verified_on = \"2026-01-01\", verified = true }\n").unwrap();
        let got = run(
            &[],
            &[],
            &[],
            &profile("+Known\n", true, true, false),
            &c,
            metas(&[("Known", None)]),
        );
        assert_eq!(codes(&got), ["meta.modid-missing"]);
        assert_eq!(got[0].severity, Severity::Info);
    }

    #[test]
    fn a_matching_id_a_mod_without_meta_or_a_disabled_mod_says_nothing() {
        let c = Catalog::parse("schema = 1\n[[mod]]\nname = \"Known\"\nnexus_mod_id = 7\nprovenance = { source = \"s\", verified_on = \"2026-01-01\", verified = true }\n").unwrap();
        let same = run(
            &[],
            &[],
            &[],
            &profile("+Known\n", true, true, false),
            &c,
            metas(&[("Known", Some(7))]),
        );
        assert_eq!(same, []);
        let no_meta = run(
            &[],
            &[],
            &[],
            &profile("+Known\n", true, true, false),
            &c,
            metas(&[]),
        );
        assert_eq!(no_meta, []);
        let disabled = run(
            &[],
            &[],
            &[],
            &profile("-Known\n", true, true, false),
            &c,
            metas(&[("Known", Some(1))]),
        );
        assert_eq!(disabled, []);
    }

    #[test]
    fn a_mod_named_like_a_catalogue_plugin_uses_the_plugins_nexus_id() {
        let c = catalog(&[entry("p", "p.dll", "nexus_mod_id = 5")]);
        let got = run(
            &[],
            &[],
            &[],
            &profile("+p mod\n", true, true, false),
            &c,
            metas(&[("p mod", Some(6))]),
        );
        assert_eq!(codes(&got), ["meta.modid-mismatch"]);
        assert!(got[0].message.contains("says 5"));
    }

    #[test]
    fn a_mod_the_catalogue_does_not_know_is_not_checked() {
        let got = run(
            &[],
            &[],
            &[],
            &profile("+Other\n", true, true, false),
            &catalog(&[]),
            metas(&[("Other", Some(1))]),
        );
        assert_eq!(got, []);
    }
}
