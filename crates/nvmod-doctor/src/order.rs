// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The Doctor's checks of an nvmod Instance's Load order and of its NVSE plugins against the catalogue: missing
//! masters, a Load order that differs from what loot-rs would sort, plugin file times that do not encode the order,
//! and a catalogue requirement (game or xNVSE version) the installation does not meet. Read only.

use nvdata_pe::{Version4, inspect_file};
use nvmod_catalog::{Catalog, Plugin};
use nvmod_core::games::{of_master, values};
use nvmod_core::{Finding, Severity};
use nvmod_instance::{Game, GameValues, NvmodInstance, base_masters_present, find_ci};
use nvmod_sort::{Error, Slot, empty_masterlist, load_masterlist, propose, read_slots};
use std::path::Path;
use std::time::SystemTime;

fn position(order: &[Slot], name: &str) -> Option<usize> {
    order.iter().position(|s| s.name.eq_ignore_ascii_case(name))
}

/// What is wrong with the masters of the active plugin `order[index]`: each must be in the Load order, active and
/// earlier. One that came with another game than `own` is named as such.
fn master_findings(order: &[Slot], index: usize, masters: &[String], own: Game) -> Vec<Finding> {
    let slot = &order[index];
    let mut findings = Vec::new();
    for master in masters {
        let problem = match position(order, master) {
            None => "is not in the Load order",
            Some(at) if !order[at].active => "is in the Load order but not active",
            Some(at) if at > index => "loads after it",
            Some(_) => continue,
        };
        let of_the_other = of_master(master).filter(|game| *game != own);
        let origin =
            of_the_other.map_or_else(String::new, |game| format!(" of {}", values(game).name));
        findings.push(Finding::new(
            "loadorder.missing-master",
            Severity::Error,
            slot.name.clone(),
            format!("its master {master}{origin} {problem}"),
        ));
    }
    findings
}

/// A plugin that is active needs every master of its header active and earlier in the Load order.
fn missing_masters(order: &[Slot], data: &Path, own: Game, findings: &mut Vec<Finding>) {
    for (index, slot) in order.iter().enumerate().filter(|(_, s)| s.active) {
        let Some(path) = nvmod_sort::staged_file(data, &slot.name) else {
            continue;
        };
        match nvmod_sort::masters_of(&path) {
            Ok(masters) => findings.extend(master_findings(order, index, &masters, own)),
            Err(why) => findings.push(Finding::new(
                "loadorder.plugin-unreadable",
                Severity::Warning,
                slot.name.clone(),
                format!("its header cannot be read, so its masters are not checked: {why}"),
            )),
        }
    }
}

fn differs_from_loot(
    instance: &NvmodInstance,
    profile: &str,
    masterlist: Option<&Path>,
    findings: &mut Vec<Finding>,
) {
    let list = match masterlist.map(load_masterlist) {
        None => empty_masterlist(),
        Some(Ok(list)) => list,
        Some(Err(Error::Refused(why) | Error::Failed(why))) => {
            findings.push(Finding::new(
                "loadorder.masterlist-unreadable",
                Severity::Warning,
                profile,
                format!("the Load order was not compared with loot-rs: {why}"),
            ));
            return;
        }
    };
    let proposal = match propose(instance, profile, &list) {
        Ok(proposal) => proposal,
        Err(Error::Refused(why) | Error::Failed(why)) => {
            findings.push(Finding::new(
                "loadorder.sort-failed",
                Severity::Warning,
                profile,
                why,
            ));
            return;
        }
    };
    if proposal.reordered() {
        findings.push(loot_finding(
            profile,
            masterlist.is_some(),
            &proposal.current,
            &proposal.proposed,
        ));
    }
}

/// The finding that loot-rs would sort the Load order differently: the first position that differs, and whether
/// the masterlist was used. `current` and `proposed` differ.
fn loot_finding(
    profile: &str,
    with_masterlist: bool,
    current: &[Slot],
    proposed: &[Slot],
) -> Finding {
    let first = current
        .iter()
        .zip(proposed)
        .position(|(a, b)| !a.name.eq_ignore_ascii_case(&b.name))
        .unwrap_or(0);
    let (now, wanted) = (&current[first], &proposed[first]);
    let (severity, basis) = if with_masterlist {
        (Severity::Warning, "the masterlist and the plugin headers")
    } else {
        (
            Severity::Info,
            "the plugin headers only (no --masterlist given)",
        )
    };
    Finding::new(
        "loadorder.differs-from-loot",
        severity,
        profile,
        format!(
            "loot-rs, using {basis}, would sort this Load order differently: position {} would hold {} instead of {}; `raul sort --dry-run` shows the whole proposal",
            first + 1,
            wanted.name,
            now.name
        ),
    )
}

/// The first plugin whose file time is not later than that of the plugin before it, from the `(name, time)` of
/// the plugins that have a file, in Load order (nv-rs orders by file time).
fn times_finding(timed: &[(&str, SystemTime)], profile: &str, engine: &str) -> Option<Finding> {
    timed.windows(2).find_map(|pair| {
        let ((before, before_time), (name, time)) = (pair[0], pair[1]);
        (time <= before_time).then(|| {
            Finding::new(
                "loadorder.times-out-of-order",
                Severity::Warning,
                profile,
                format!(
                    "the file time of {name} is not later than that of {before}, so {engine} would not load it after {before}; run `raul sort`"
                ),
            )
        })
    })
}

/// The plugin files of the Staging tree must carry times that increase in Load order.
fn times(
    order: &[Slot],
    data: &Path,
    profile: &str,
    game: &GameValues,
    findings: &mut Vec<Finding>,
) {
    let timed: Vec<(&str, SystemTime)> = order
        .iter()
        .filter_map(|slot| {
            let path = nvmod_sort::staged_file(data, &slot.name)?;
            let time = std::fs::metadata(&path).and_then(|m| m.modified()).ok()?;
            Some((slot.name.as_str(), time))
        })
        .collect();
    // nv-rs runs New Vegas alone. The original programs of both games sort by the file times too.
    let engine = match game.game {
        Game::NewVegas => "nv-rs",
        Game::Fallout3 => "the game",
    };
    findings.extend(times_finding(&timed, profile, engine));
}

fn version_of(path: &Path) -> Option<Version4> {
    inspect_file(path).ok().and_then(|pe| pe.file_version)
}

/// The file names of the DLLs of the script extender's plugins in the Staging tree's `Data`, sorted.
pub(crate) fn staged_dlls(data: &Path, game: &GameValues) -> Vec<String> {
    let entries = find_ci(data, game.extender.folder)
        .and_then(|own| find_ci(&own, "plugins"))
        .and_then(|plugins| std::fs::read_dir(plugins).ok());
    let Some(entries) = entries else {
        return Vec::new();
    };
    let mut dlls: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_lowercase().ends_with(".dll"))
        .collect();
    dlls.sort();
    dlls
}

/// NVSE plugin DLLs of the Staging tree against the catalogue's required game and xNVSE versions. A field the
/// catalogue does not record is reported as unknown; nothing is guessed.
fn nvse_plugins(
    instance: &NvmodInstance,
    data: &Path,
    game: Option<Version4>,
    catalog: &Catalog,
    findings: &mut Vec<Finding>,
) {
    let dlls = staged_dlls(data, instance.game());
    let xnvse = find_ci(&instance.config.base, instance.game().extender.library)
        .as_deref()
        .and_then(version_of);
    for dll in dlls {
        if let Some(plugin) = catalog.by_dll(&dll) {
            findings.extend(requirement_findings(plugin, game, xnvse));
        }
    }
}

/// What the installation does not meet of the game and xNVSE versions the catalogue records for `plugin`. A
/// field the catalogue does not record is reported as unknown, once, for both.
fn requirement_findings(
    plugin: &Plugin,
    game: Option<Version4>,
    xnvse: Option<Version4>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut unknown = Vec::new();
    match plugin.game_version.as_deref().and_then(Version4::parse) {
        None => unknown.push("the game version it requires"),
        Some(wanted) => match game {
            Some(actual) if actual != wanted => findings.push(Finding::new(
                "plugin.game-version-mismatch",
                Severity::Warning,
                plugin.dll.clone(),
                format!("the catalogue says it requires game version {wanted}; the base copy's executable is {actual}"),
            )),
            Some(_) => {}
            None => findings.push(Finding::new(
                "plugin.game-version-unknown",
                Severity::Info,
                plugin.dll.clone(),
                format!("the catalogue says it requires game version {wanted}, but the base copy's executable version is not known"),
            )),
        },
    }
    match plugin.min_xnvse.as_deref().and_then(Version4::parse) {
        None => unknown.push("the lowest xNVSE it requires"),
        Some(wanted) => match xnvse {
            Some(actual) if actual < wanted => findings.push(Finding::new(
                "plugin.xnvse-version-mismatch",
                Severity::Warning,
                plugin.dll.clone(),
                format!("the catalogue says it requires xNVSE {wanted} or later; the xNVSE of the base copy is {actual}"),
            )),
            Some(_) => {}
            None => findings.push(Finding::new(
                "plugin.xnvse-version-unknown",
                Severity::Info,
                plugin.dll.clone(),
                format!("the catalogue says it requires xNVSE {wanted} or later, but no readable nvse_1_4.dll is in the base copy"),
            )),
        },
    }
    if !unknown.is_empty() {
        findings.push(Finding::new(
            "plugin.requirements-unknown",
            Severity::Info,
            plugin.dll.clone(),
            format!(
                "the catalogue does not record {}: unknown",
                unknown.join(" or ")
            ),
        ));
    }
    findings
}

/// A master of the base copy that the Profile does not list at all: New Vegas loads it anyway (through its `.nam`
/// file), but sort, LOD planning and the save checks read the list and do not see it. A Profile made before
/// `profile create` listed the base masters has this; it is never rewritten silently. A master that is listed but
/// inactive is a choice, and not reported. Fallout 3 loads only what is listed `[hypothesis]`, so there the player lacks
/// it in the game.
fn unlisted_base_masters(
    instance: &NvmodInstance,
    profile: &str,
    order: &[Slot],
    findings: &mut Vec<Finding>,
) {
    let missing: Vec<&str> = base_masters_present(instance.config.game, &instance.config.base)
        .into_iter()
        .filter(|name| position(order, name).is_none())
        .collect();
    findings.extend(base_masters_finding(
        profile,
        &missing,
        instance.config.game,
    ));
}

fn base_masters_finding(profile: &str, missing: &[&str], game: Game) -> Option<Finding> {
    if missing.is_empty() {
        return None;
    }
    let it = if missing.len() == 1 { "it" } else { "them" };
    let so = match game {
        Game::NewVegas => {
            format!("the game loads {it}, but sort, LOD planning and save checks do not see {it}")
        }
        Game::Fallout3 => {
            format!("the game may not load {it}, and sort and save checks do not see {it}")
        }
    };
    Some(Finding::new(
        "loadorder.base-master-unlisted",
        Severity::Warning,
        profile,
        format!(
            "the base copy has {} that this profile's plugins.txt does not list; {so}. List {it} with `raul plugins enable`: each goes to its place among the base masters, and nothing else changes",
            missing.join(", "),
        ),
    ))
}

/// What the checks compare the Instance with.
pub(crate) struct Inputs<'a> {
    pub masterlist: Option<&'a Path>,
    pub game: Option<Version4>,
    pub catalog: &'a Catalog,
}

/// Every Load order and NVSE plugin check for `profile`. Needs the Staging tree; without one the Doctor's
/// `stage.missing` finding already says so and these checks have nothing to read.
pub(crate) fn check(
    instance: &NvmodInstance,
    profile: &str,
    inputs: &Inputs,
    findings: &mut Vec<Finding>,
) {
    let Inputs {
        masterlist,
        game,
        catalog,
    } = *inputs;
    let listed = read_slots(&instance.profile_dir(profile));
    if let Ok(order) = &listed {
        unlisted_base_masters(instance, profile, order, findings);
    }
    let Ok(data) = nvmod_sort::staging_data(instance, profile) else {
        return;
    };
    nvse_plugins(instance, &data, game, catalog, findings);
    let order = match listed {
        Ok(order) => order,
        Err(Error::Refused(why) | Error::Failed(why)) => {
            findings.push(Finding::new(
                "loadorder.lists-missing",
                Severity::Info,
                profile,
                why,
            ));
            return;
        }
    };
    missing_masters(&order, &data, instance.config.game, findings);
    match nvmod_sort::read_locks(&instance.profile_dir(profile)) {
        Ok(locks) => findings.extend(nvmod_sort::lock_findings(&order, &locks, Some(&data))),
        Err(Error::Refused(why) | Error::Failed(why)) => findings.push(Finding::new(
            "loadorder.locks-unreadable",
            Severity::Warning,
            profile,
            why,
        )),
    }
    differs_from_loot(instance, profile, masterlist, findings);
    times(&order, &data, profile, instance.game(), findings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{catalog, codes, entry, v};
    use std::time::Duration;

    fn times_finding(timed: &[(&str, SystemTime)], profile: &str) -> Option<Finding> {
        super::times_finding(timed, profile, "nv-rs")
    }

    fn base_masters_finding(profile: &str, missing: &[&str]) -> Option<Finding> {
        super::base_masters_finding(profile, missing, Game::NewVegas)
    }

    fn slots(list: &[(&str, bool)]) -> Vec<Slot> {
        list.iter()
            .map(|(name, active)| Slot {
                name: (*name).to_owned(),
                active: *active,
            })
            .collect()
    }

    fn masters(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn plugin(extra: &str) -> Plugin {
        catalog(&[entry("x", "x.dll", extra)]).plugins[0].clone()
    }

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    #[test]
    fn a_missing_master_of_the_other_game_is_named_as_one() {
        let order = slots(&[("Lamps.esp", true)]);
        for (own, master, says) in [
            (
                Game::NewVegas,
                "zeta.esm",
                "its master zeta.esm of Fallout 3 is not in the Load order",
            ),
            (
                Game::Fallout3,
                "Zeta.esm",
                "its master Zeta.esm is not in the Load order",
            ),
            (
                Game::Fallout3,
                "FalloutNV.esm",
                "its master FalloutNV.esm of Fallout: New Vegas is not in the Load order",
            ),
        ] {
            let found = master_findings(&order, 0, &masters(&[master]), own);
            assert_eq!(codes(&found), ["loadorder.missing-master"]);
            assert_eq!(found[0].message, says);
        }
    }

    #[test]
    fn a_name_is_found_in_the_order_without_regard_to_case() {
        let order = slots(&[("A.esm", true), ("B.esp", false)]);
        assert_eq!(position(&order, "b.ESP"), Some(1));
        assert_eq!(position(&order, "c.esp"), None);
    }

    #[test]
    fn masters_that_are_active_and_earlier_are_fine() {
        let order = slots(&[("A.esm", true), ("B.esm", true), ("C.esp", true)]);
        assert_eq!(
            master_findings(&order, 2, &masters(&["a.esm", "B.esm"]), Game::NewVegas),
            []
        );
        assert_eq!(master_findings(&order, 2, &[], Game::NewVegas), []);
    }

    #[test]
    fn a_master_that_is_not_in_the_load_order_is_an_error_naming_the_plugin_and_the_master() {
        let order = slots(&[("C.esp", true)]);
        let f = master_findings(&order, 0, &masters(&["Gone.esm"]), Game::NewVegas);
        assert_eq!(codes(&f), ["loadorder.missing-master"]);
        assert_eq!(
            (f[0].severity, f[0].subject.as_str()),
            (Severity::Error, "C.esp")
        );
        assert_eq!(f[0].message, "its master Gone.esm is not in the Load order");
    }

    #[test]
    fn a_master_that_is_listed_but_inactive_is_reported_as_inactive() {
        let order = slots(&[("A.esm", false), ("C.esp", true)]);
        let f = master_findings(&order, 1, &masters(&["A.esm"]), Game::NewVegas);
        assert_eq!(
            f[0].message,
            "its master A.esm is in the Load order but not active"
        );
    }

    #[test]
    fn a_master_that_loads_after_the_plugin_is_reported() {
        let order = slots(&[("C.esp", true), ("A.esm", true)]);
        let f = master_findings(&order, 0, &masters(&["A.esm"]), Game::NewVegas);
        assert_eq!(f[0].message, "its master A.esm loads after it");
    }

    #[test]
    fn each_bad_master_is_its_own_finding_in_the_order_of_the_header() {
        let order = slots(&[("C.esp", true), ("L.esm", true)]);
        let f = master_findings(
            &order,
            0,
            &masters(&["X.esm", "L.esm", "Y.esm"]),
            Game::NewVegas,
        );
        let said: Vec<&str> = f.iter().map(|f| f.message.as_str()).collect();
        assert_eq!(
            said,
            [
                "its master X.esm is not in the Load order",
                "its master L.esm loads after it",
                "its master Y.esm is not in the Load order"
            ]
        );
    }

    #[test]
    fn a_load_order_that_loot_would_change_names_the_first_position_that_differs() {
        let now = slots(&[("A.esm", true), ("C.esp", true), ("B.esp", true)]);
        let wanted = slots(&[("a.esm", true), ("B.esp", true), ("C.esp", true)]);
        let f = loot_finding("P", true, &now, &wanted);
        assert_eq!(
            (f.code, f.severity, f.subject.as_str()),
            ("loadorder.differs-from-loot", Severity::Warning, "P")
        );
        assert!(
            f.message
                .contains("position 2 would hold B.esp instead of C.esp"),
            "{}",
            f.message
        );
        assert!(f.message.contains("the masterlist and the plugin headers"));
    }

    #[test]
    fn without_a_masterlist_the_difference_is_only_an_info_and_says_so() {
        let f = loot_finding(
            "P",
            false,
            &slots(&[("A.esp", true), ("B.esp", true)]),
            &slots(&[("B.esp", true), ("A.esp", true)]),
        );
        assert_eq!(f.severity, Severity::Info);
        assert!(
            f.message.contains("no --masterlist given")
                && f.message
                    .contains("position 1 would hold B.esp instead of A.esp")
        );
    }

    #[test]
    fn a_proposal_that_only_adds_a_plugin_at_the_end_names_the_first_slot_of_the_shorter_list() {
        // The lists differ in length and agree on the common part: the zip finds nothing, so position 1 is named.
        let f = loot_finding(
            "P",
            true,
            &slots(&[("A.esp", true)]),
            &slots(&[("A.esp", true), ("B.esp", true)]),
        );
        assert!(f.message.contains("position 1"), "{}", f.message);
    }

    #[test]
    fn file_times_that_rise_in_load_order_have_no_finding() {
        assert_eq!(
            times_finding(&[("A", at(1)), ("B", at(2)), ("C", at(9))], "P"),
            None
        );
        assert_eq!(times_finding(&[], "P"), None);
        assert_eq!(times_finding(&[("A", at(1))], "P"), None);
    }

    #[test]
    fn a_time_that_is_not_later_than_the_one_before_is_a_warning_naming_both_plugins() {
        let f = times_finding(&[("A", at(5)), ("B", at(7)), ("C", at(7))], "P").unwrap();
        assert_eq!(
            (f.code, f.severity, f.subject.as_str()),
            ("loadorder.times-out-of-order", Severity::Warning, "P")
        );
        assert!(
            f.message
                .contains("file time of C is not later than that of B")
        );
        assert!(f.message.contains("run `raul sort`"));
    }

    #[test]
    fn an_earlier_time_is_found_too_and_only_the_first_violation_is_reported() {
        let f = times_finding(&[("A", at(9)), ("B", at(1)), ("C", at(0))], "P").unwrap();
        assert!(
            f.message
                .contains("file time of B is not later than that of A")
        );
    }

    #[test]
    fn a_plugin_with_the_recorded_game_and_xnvse_versions_met_has_no_finding() {
        let p = plugin("game_version = \"1.4.0.525\"\nmin_xnvse = \"6.0.0.0\"");
        assert_eq!(
            requirement_findings(&p, Some(v(1, 4, 0, 525)), Some(v(6, 3, 0, 0))),
            []
        );
        assert_eq!(
            requirement_findings(&p, Some(v(1, 4, 0, 525)), Some(v(6, 0, 0, 0))),
            []
        );
    }

    #[test]
    fn another_game_version_than_the_one_required_is_a_warning_with_both() {
        let p = plugin("game_version = \"1.4.0.525\"\nmin_xnvse = \"6.0.0.0\"");
        let f = requirement_findings(&p, Some(v(1, 3, 0, 1)), Some(v(6, 0, 0, 0)));
        assert_eq!(codes(&f), ["plugin.game-version-mismatch"]);
        assert!(f[0].message.contains("1.4.0.525") && f[0].message.contains("1.3.0.1"));
        assert_eq!(f[0].severity, Severity::Warning);
    }

    #[test]
    fn an_xnvse_older_than_the_minimum_is_a_warning_and_a_newer_one_is_not() {
        let p = plugin("game_version = \"1.4.0.525\"\nmin_xnvse = \"6.3.0.0\"");
        let f = requirement_findings(&p, Some(v(1, 4, 0, 525)), Some(v(6, 2, 9, 9)));
        assert_eq!(codes(&f), ["plugin.xnvse-version-mismatch"]);
        assert!(f[0].message.contains("6.3.0.0 or later") && f[0].message.contains("is 6.2.9.9"));
    }

    #[test]
    fn versions_that_cannot_be_read_are_unknown_infos_that_name_what_was_required() {
        let p = plugin("game_version = \"1.4.0.525\"\nmin_xnvse = \"6.3.0.0\"");
        let f = requirement_findings(&p, None, None);
        assert_eq!(
            codes(&f),
            [
                "plugin.game-version-unknown",
                "plugin.xnvse-version-unknown"
            ]
        );
        assert!(f.iter().all(|f| f.severity == Severity::Info));
        assert!(f[0].message.contains("1.4.0.525") && f[1].message.contains("6.3.0.0"));
    }

    #[test]
    fn fields_the_catalogue_does_not_record_are_one_unknown_info_naming_both_and_nothing_is_guessed()
     {
        let f = requirement_findings(&plugin(""), Some(v(1, 4, 0, 525)), None);
        assert_eq!(codes(&f), ["plugin.requirements-unknown"]);
        assert!(f[0].message.ends_with(
            "does not record the game version it requires or the lowest xNVSE it requires: unknown"
        ));
    }

    #[test]
    fn only_the_missing_field_is_named_when_the_other_is_recorded() {
        let only_game = plugin("game_version = \"1.4.0.525\"");
        let f = requirement_findings(&only_game, Some(v(1, 4, 0, 525)), None);
        assert_eq!(f.len(), 1);
        assert!(
            f[0].message.contains("the lowest xNVSE it requires")
                && !f[0].message.contains("game version it")
        );
        let only_xnvse = plugin("min_xnvse = \"6.0.0.0\"");
        let f = requirement_findings(&only_xnvse, None, Some(v(6, 0, 0, 0)));
        assert!(
            f[0].message.contains("the game version it requires")
                && !f[0].message.contains("lowest xNVSE")
        );
    }

    #[test]
    fn listed_base_masters_raise_nothing() {
        assert_eq!(base_masters_finding("P", &[]), None);
    }

    #[test]
    fn one_unlisted_base_master_is_told_about_in_the_singular() {
        let f = base_masters_finding("P", &["Old.esm"]).unwrap();
        assert_eq!(
            (f.code, f.severity, f.subject.as_str()),
            ("loadorder.base-master-unlisted", Severity::Warning, "P")
        );
        assert!(f.message.starts_with("the base copy has Old.esm that this profile's plugins.txt does not list; the game loads it,"));
        assert!(f.message.contains("List it with `raul plugins enable`:"));
        assert!(!f.message.contains("them"));
    }

    #[test]
    fn several_unlisted_base_masters_are_told_about_in_the_plural_with_the_enable_command() {
        let f = base_masters_finding("P", &["A.esm", "B.esm"]).unwrap();
        assert!(f.message.starts_with("the base copy has A.esm, B.esm that"));
        assert!(
            f.message.contains("the game loads them,")
                && f.message
                    .contains("do not see them. List them with `raul plugins enable`:")
        );
    }
}
