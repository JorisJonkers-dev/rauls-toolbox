// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! What provides each catalogue entry on the Instance's target (ticket 29). On the vanilla target the script
//! extender is an external DLL the Doctor requires. On nv-rs it is built in: nothing is required, the coverage is
//! read at run time from the installed nv-rs's `capabilities.json` (never from the catalogue), a plugin DLL that is
//! built in is redundant, one the catalogue marks absent cannot load, and one that is external is reported unknown,
//! because nothing records that nv-rs loads third-party NVSE plugins.

use crate::readiness::{self, DataOnly, Readiness};
use nvdata_pe::{Version4, inspect_file};
use nvmod_catalog::{Catalog, Kind, Plugin};
use nvmod_core::{Finding, Severity, Target};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_tools::{Capabilities, CapabilitiesError};
use serde::Serialize;

/// How far the installed nv-rs's `capabilities.json` could be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CapabilitiesStatus {
    /// Read, valid, and it lists every extender the catalogue says is built in.
    Used,
    /// There is no file.
    Missing,
    /// There is a file that cannot be used (not JSON, breaks the contract, newer schema).
    Invalid,
    /// Valid, but it lacks an extender the catalogue says is built in (an nv-rs older than the catalogue expects).
    Stale,
}

/// The `capabilities.json` the report used.
#[derive(Debug, Clone, Serialize)]
pub struct CapabilitiesUse {
    /// Where it was looked for.
    pub path: String,
    /// What came of it.
    pub status: CapabilitiesStatus,
    /// Why it was not used, when it was not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The coverage of one built-in extender, from `capabilities.json`.
#[derive(Debug, Clone, Serialize)]
pub struct ExtenderCoverage {
    /// The extender's id in `capabilities.json`.
    pub id: String,
    /// The catalogue entry that is built in through it.
    pub plugin: String,
    /// What the catalogue says (`builtin-full` or `builtin-partial`).
    pub kind: Kind,
    /// Commands implemented.
    pub implemented: u64,
    /// Commands that exist.
    pub total: u64,
    /// Commands not implemented.
    pub missing: u64,
}

/// The nv-rs part of a report.
#[derive(Debug, Clone, Serialize)]
pub struct NvRsReport {
    /// The capabilities file the coverage came from, or why there is none.
    pub capabilities: CapabilitiesUse,
    /// The coverage of each built-in extender the file lists.
    pub extenders: Vec<ExtenderCoverage>,
    /// How much of the profile's load order nv-rs provides, per category.
    pub readiness: Readiness,
}

fn is_present(plugin: &Plugin, dlls: &[String]) -> bool {
    dlls.iter().any(|d| d.eq_ignore_ascii_case(&plugin.dll))
}

/// What the base copy has of a script extender's DLL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dll {
    /// The DLL is not in the base copy.
    Missing,
    /// It is there and its version cannot be read.
    Unreadable,
    /// It is there and carries this version.
    Version(Version4),
}

/// The finding about the script extender `plugin` on the vanilla target, from what the base copy has of its DLL.
pub(crate) fn extender_finding(plugin: &Plugin, found: Dll) -> Option<Finding> {
    let actual = match found {
        Dll::Version(v) => Some(v),
        Dll::Unreadable => None,
        Dll::Missing => {
            return Some(Finding::new(
                "extender.missing",
                Severity::Error,
                plugin.dll.clone(),
                format!(
                    "{} is an external DLL on the vanilla target and {} is not in the base copy",
                    plugin.name, plugin.dll
                ),
            ));
        }
    };
    let wanted = plugin.version.as_deref().and_then(Version4::parse);
    match (wanted, actual) {
        (None, _) => Some(Finding::new(
            "extender.version-unknown",
            Severity::Info,
            plugin.dll.clone(),
            format!(
                "the catalogue does not record which version of {} it expects: unknown",
                plugin.name
            ),
        )),
        (Some(wanted), Some(actual)) if actual != wanted => Some(Finding::new(
            "extender.version-mismatch",
            Severity::Warning,
            plugin.dll.clone(),
            format!(
                "the catalogue expects {} {wanted}; the base copy has {actual}",
                plugin.name
            ),
        )),
        (Some(_), Some(_)) => None,
        (Some(wanted), None) => Some(Finding::new(
            "extender.version-unknown",
            Severity::Info,
            plugin.dll.clone(),
            format!(
                "the catalogue expects {} {wanted}, but the version of the DLL in the base copy cannot be read",
                plugin.name
            ),
        )),
    }
}

/// The vanilla target: the extender's DLL is in the base copy, at the version the catalogue records.
fn vanilla(instance: &NvmodInstance, catalog: &Catalog, findings: &mut Vec<Finding>) {
    for plugin in catalog
        .plugins
        .iter()
        .filter(|p| p.role.as_deref() == Some("extender"))
    {
        let found = match find_ci(&instance.config.base, &plugin.dll) {
            None => Dll::Missing,
            Some(path) => inspect_file(&path)
                .ok()
                .and_then(|pe| pe.file_version)
                .map_or(Dll::Unreadable, Dll::Version),
        };
        findings.extend(extender_finding(plugin, found));
    }
}

fn load(
    instance: &NvmodInstance,
    catalog: &Catalog,
    findings: &mut Vec<Finding>,
) -> (CapabilitiesUse, Option<Capabilities>) {
    let path = instance.nv_rs_capabilities();
    let (used, caps, finding) = capabilities_state(
        Capabilities::load(&path),
        catalog,
        path.display().to_string(),
    );
    findings.extend(finding);
    (used, caps)
}

/// What came of reading `capabilities.json` at `shown`: how far it could be used, the file when it can, and the
/// finding that says why not (a file with every extender the catalogue says is built in has none).
pub(crate) fn capabilities_state(
    loaded: Result<Capabilities, CapabilitiesError>,
    catalog: &Catalog,
    shown: String,
) -> (CapabilitiesUse, Option<Capabilities>, Option<Finding>) {
    let warn = |code: &'static str, message: String| {
        Finding::new(code, Severity::Warning, "nv-rs", message)
    };
    let loaded = match loaded {
        Ok(caps) => caps,
        Err(CapabilitiesError::Missing) => {
            let finding = warn(
                "capabilities.missing",
                format!(
                    "{shown} does not exist, so the installed nv-rs's coverage is unknown: no coverage was used (reinstall the engine, or install a newer one)"
                ),
            );
            let reason = Some("the file does not exist".to_owned());
            return (
                CapabilitiesUse {
                    path: shown,
                    status: CapabilitiesStatus::Missing,
                    reason,
                },
                None,
                Some(finding),
            );
        }
        Err(CapabilitiesError::Invalid(why)) => {
            let finding = warn(
                "capabilities.invalid",
                format!("{shown} cannot be used ({why}): no coverage was used"),
            );
            return (
                CapabilitiesUse {
                    path: shown,
                    status: CapabilitiesStatus::Invalid,
                    reason: Some(why),
                },
                None,
                Some(finding),
            );
        }
    };
    let lacking: Vec<&str> = catalog
        .plugins
        .iter()
        .filter(|p| p.provided_by.nv_rs.kind.is_builtin())
        .filter_map(|p| p.provided_by.nv_rs.extender.as_deref())
        .filter(|id| loaded.extender(id).is_none())
        .collect();
    if lacking.is_empty() {
        return (
            CapabilitiesUse {
                path: shown,
                status: CapabilitiesStatus::Used,
                reason: None,
            },
            Some(loaded),
            None,
        );
    }
    let why = format!(
        "it does not list {}, which the catalogue says nv-rs builds in; it is from an nv-rs older than this catalogue expects",
        lacking.join(", ")
    );
    let finding = warn(
        "capabilities.stale",
        format!("{shown}: {why}; the coverage of the extenders it does list was used"),
    );
    (
        CapabilitiesUse {
            path: shown,
            status: CapabilitiesStatus::Stale,
            reason: Some(why),
        },
        Some(loaded),
        Some(finding),
    )
}

fn coverage_findings(
    plugin: &Plugin,
    coverage: &nvmod_tools::Coverage,
    path: &str,
    dll_present: bool,
    findings: &mut Vec<Finding>,
) {
    let line = format!(
        "built in on nv-rs, {} of {} implemented",
        coverage.implemented,
        nvmod_core::plural(coverage.total, "command")
    );
    let (severity, message) = if coverage.missing() == 0 {
        (Severity::Info, format!("{line} (coverage from {path})"))
    } else {
        let severity = if dll_present || plugin.role.as_deref() == Some("extender") {
            Severity::Warning
        } else {
            Severity::Info
        };
        let note = if plugin.provided_by.nv_rs.kind == Kind::BuiltinFull {
            "; the catalogue lists it as fully built in, the file says otherwise"
        } else {
            ""
        };
        (
            severity,
            format!(
                "{line}, {} missing{note} (coverage from {path}); which commands a mod's scripts use is not checked",
                coverage.missing()
            ),
        )
    };
    findings.push(Finding::new(
        "extender.coverage",
        severity,
        plugin.name.clone(),
        message,
    ));
}

/// The finding about a plugin DLL that is present in the Staging tree, on nv-rs, by what the catalogue says
/// provides it there. A script extender gets none: its coverage is reported instead.
fn dll_finding(plugin: &Plugin) -> Option<Finding> {
    let dll = plugin.dll.clone();
    if plugin.role.as_deref() == Some("extender") {
        return None;
    }
    Some(match plugin.provided_by.nv_rs.kind {
        Kind::BuiltinFull | Kind::BuiltinPartial => Finding::new(
            "plugin.redundant-on-nv-rs",
            Severity::Info,
            dll,
            format!(
                "{} is built in on nv-rs, so this DLL is not needed there",
                plugin.name
            ),
        ),
        Kind::Absent => Finding::new(
            "plugin.unable-to-load-on-nv-rs",
            Severity::Error,
            dll,
            format!(
                "{} cannot load on nv-rs: the catalogue marks it absent there",
                plugin.name
            ),
        ),
        Kind::External => Finding::new(
            "plugin.nv-rs-unknown",
            Severity::Info,
            dll,
            format!(
                "{} is an external DLL; nothing records that nv-rs loads it, so whether it works on nv-rs is unknown",
                plugin.name
            ),
        ),
    })
}

fn nv_rs(
    instance: &NvmodInstance,
    catalog: &Catalog,
    dlls: &[String],
    mods: DataOnly,
    findings: &mut Vec<Finding>,
) -> NvRsReport {
    let (used, caps) = load(instance, catalog, findings);
    nv_rs_report(catalog, dlls, mods, used, caps.as_ref(), findings)
}

/// The nv-rs part of the report, from the catalogue, the staged DLL names and what was read of
/// `capabilities.json`.
pub(crate) fn nv_rs_report(
    catalog: &Catalog,
    dlls: &[String],
    mods: DataOnly,
    used: CapabilitiesUse,
    caps: Option<&Capabilities>,
    findings: &mut Vec<Finding>,
) -> NvRsReport {
    let mut extenders = Vec::new();
    for plugin in &catalog.plugins {
        let provided = &plugin.provided_by.nv_rs;
        let present = is_present(plugin, dlls);
        if provided.kind.is_builtin() {
            let coverage = provided
                .extender
                .as_deref()
                .and_then(|id| caps.and_then(|c| c.extender(id)));
            if let Some(coverage) = coverage {
                coverage_findings(plugin, coverage, &used.path, present, findings);
                extenders.push(ExtenderCoverage {
                    id: coverage.id.clone(),
                    plugin: plugin.name.clone(),
                    kind: provided.kind,
                    implemented: coverage.implemented,
                    total: coverage.total,
                    missing: coverage.missing(),
                });
            }
        }
        if present {
            findings.extend(dll_finding(plugin));
        }
    }
    NvRsReport {
        capabilities: used,
        extenders,
        readiness: readiness::build(catalog, dlls, caps, mods),
    }
}

/// The per-target checks. Returns the nv-rs part of the report on the nv-rs target.
pub(crate) fn check(
    instance: &NvmodInstance,
    catalog: &Catalog,
    dlls: &[String],
    mods: DataOnly,
    findings: &mut Vec<Finding>,
) -> Option<NvRsReport> {
    match instance.config.target {
        Target::Vanilla => {
            vanilla(instance, catalog, findings);
            None
        }
        Target::NvRs => Some(nv_rs(instance, catalog, dlls, mods, findings)),
        // Nothing is said about what this engine has built in, so nothing is reported and nothing is promised.
        Target::NvEngine => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{caps, catalog, codes, entry, v};

    fn extender(version: &str) -> Plugin {
        let extra = if version.is_empty() {
            "role = \"extender\"".to_owned()
        } else {
            format!("role = \"extender\"\nversion = \"{version}\"")
        };
        let c = catalog(&[entry("x", "nvse_1_4.dll", &extra)]);
        c.plugins[0].clone()
    }

    fn builtin_entry(id: &str, dll: &str, kind: &str, ext: &str, extra: &str) -> String {
        entry(
            id,
            dll,
            &format!(
                "provided_by = {{ nv-rs = {{ kind = \"{kind}\", extender = \"{ext}\" }} }}\n{extra}"
            ),
        )
    }

    fn used() -> CapabilitiesUse {
        CapabilitiesUse {
            path: "caps.json".to_owned(),
            status: CapabilitiesStatus::Used,
            reason: None,
        }
    }

    fn report(
        c: &Catalog,
        dlls: &[&str],
        caps: Option<&Capabilities>,
    ) -> (NvRsReport, Vec<Finding>) {
        let dlls: Vec<String> = dlls.iter().map(ToString::to_string).collect();
        let mut findings = Vec::new();
        let r = nv_rs_report(c, &dlls, DataOnly::default(), used(), caps, &mut findings);
        (r, findings)
    }

    #[test]
    fn an_extender_dll_that_is_not_in_the_base_copy_is_an_error() {
        let f = extender_finding(&extender("6.3.0.0"), Dll::Missing).unwrap();
        assert_eq!((f.code, f.severity), ("extender.missing", Severity::Error));
        assert!(f.message.contains("is not in the base copy"));
    }

    #[test]
    fn an_extender_at_the_recorded_version_has_no_finding() {
        assert_eq!(
            extender_finding(&extender("6.3.0.0"), Dll::Version(v(6, 3, 0, 0))),
            None
        );
    }

    #[test]
    fn an_extender_at_another_version_is_a_warning_with_both_versions() {
        let f = extender_finding(&extender("6.3.0.0"), Dll::Version(v(6, 2, 0, 0))).unwrap();
        assert_eq!(
            (f.code, f.severity),
            ("extender.version-mismatch", Severity::Warning)
        );
        assert!(f.message.contains("6.3.0.0") && f.message.contains("6.2.0.0"));
    }

    #[test]
    fn an_extender_whose_version_cannot_be_read_is_unknown_and_names_the_expected_one() {
        let f = extender_finding(&extender("6.3.0.0"), Dll::Unreadable).unwrap();
        assert_eq!(
            (f.code, f.severity),
            ("extender.version-unknown", Severity::Info)
        );
        assert!(f.message.contains("cannot be read") && f.message.contains("6.3.0.0"));
    }

    #[test]
    fn an_extender_with_no_recorded_version_is_unknown_whatever_the_dll_has() {
        for found in [Dll::Version(v(1, 0, 0, 0)), Dll::Unreadable] {
            let f = extender_finding(&extender(""), found).unwrap();
            assert_eq!(f.code, "extender.version-unknown");
            assert!(f.message.contains("does not record"));
        }
    }

    #[test]
    fn a_missing_file_is_reported_as_such_and_gives_no_coverage() {
        let (u, c, f) = capabilities_state(
            Err(CapabilitiesError::Missing),
            &catalog(&[]),
            "p".to_owned(),
        );
        assert_eq!(u.status, CapabilitiesStatus::Missing);
        assert_eq!(u.reason.as_deref(), Some("the file does not exist"));
        assert!(c.is_none());
        assert_eq!(
            codes(&f.into_iter().collect::<Vec<_>>()),
            ["capabilities.missing"]
        );
    }

    #[test]
    fn a_file_that_cannot_be_used_keeps_its_reason() {
        let (u, c, f) = capabilities_state(
            Err(CapabilitiesError::Invalid("not JSON".to_owned())),
            &catalog(&[]),
            "p".to_owned(),
        );
        assert_eq!(
            (u.status, u.reason.as_deref()),
            (CapabilitiesStatus::Invalid, Some("not JSON"))
        );
        assert!(c.is_none());
        let f = f.unwrap();
        assert_eq!(
            (f.code, f.subject.as_str()),
            ("capabilities.invalid", "nv-rs")
        );
        assert!(f.message.contains("not JSON") && f.message.starts_with("p cannot be used"));
    }

    #[test]
    fn a_file_with_every_built_in_extender_is_used_without_a_finding() {
        let c = catalog(&[
            builtin_entry("a", "a.dll", "builtin-full", "xnvse", ""),
            entry("e", "e.dll", ""),
        ]);
        let (u, loaded, f) = capabilities_state(Ok(caps(&[("xnvse", 1, 1)])), &c, "p".to_owned());
        assert_eq!((u.status, u.reason), (CapabilitiesStatus::Used, None));
        assert!(loaded.is_some() && f.is_none());
    }

    #[test]
    fn a_file_that_lacks_a_built_in_extender_is_stale_and_names_it_but_is_still_used() {
        let c = catalog(&[
            builtin_entry("a", "a.dll", "builtin-full", "xnvse", ""),
            builtin_entry("b", "b.dll", "builtin-partial", "jip", ""),
        ]);
        let (u, loaded, f) = capabilities_state(Ok(caps(&[("xnvse", 1, 1)])), &c, "p".to_owned());
        assert_eq!(u.status, CapabilitiesStatus::Stale);
        assert!(u.reason.unwrap().contains("does not list jip"));
        assert!(loaded.is_some());
        assert_eq!(f.unwrap().code, "capabilities.stale");
    }

    #[test]
    fn an_extender_with_nothing_missing_is_an_info_with_the_source_of_the_figures() {
        let c = catalog(&[builtin_entry(
            "a",
            "a.dll",
            "builtin-full",
            "xnvse",
            "role = \"extender\"",
        )]);
        let (r, f) = report(&c, &[], Some(&caps(&[("xnvse", 5, 5)])));
        assert_eq!(codes(&f), ["extender.coverage"]);
        assert_eq!(f[0].severity, Severity::Info);
        assert!(
            f[0].message.contains("5 of 5") && f[0].message.contains("(coverage from caps.json)")
        );
        assert_eq!(
            (
                r.extenders[0].implemented,
                r.extenders[0].total,
                r.extenders[0].missing
            ),
            (5, 5, 0)
        );
    }

    #[test]
    fn missing_commands_are_a_warning_for_an_extender_or_a_present_dll_and_an_info_otherwise() {
        let cases = [
            ("role = \"extender\"", false, Severity::Warning),
            ("", true, Severity::Warning),
            ("", false, Severity::Info),
        ];
        for (extra, present, want) in cases {
            let c = catalog(&[builtin_entry(
                "a",
                "a.dll",
                "builtin-partial",
                "xnvse",
                extra,
            )]);
            let dlls: &[&str] = if present { &["A.DLL"] } else { &[] };
            let (_, f) = report(&c, dlls, Some(&caps(&[("xnvse", 3, 5)])));
            let coverage = f.iter().find(|f| f.code == "extender.coverage").unwrap();
            assert_eq!(coverage.severity, want, "{extra} {present}");
            assert!(coverage.message.contains("2 missing"));
        }
    }

    #[test]
    fn a_fully_built_in_entry_with_missing_commands_says_the_catalogue_is_out_of_date() {
        let full = catalog(&[builtin_entry("a", "a.dll", "builtin-full", "xnvse", "")]);
        let (_, f) = report(&full, &[], Some(&caps(&[("xnvse", 3, 5)])));
        assert!(
            f[0].message
                .contains("lists it as fully built in, the file says otherwise")
        );
        let partial = catalog(&[builtin_entry("a", "a.dll", "builtin-partial", "xnvse", "")]);
        let (_, f) = report(&partial, &[], Some(&caps(&[("xnvse", 3, 5)])));
        assert!(!f[0].message.contains("fully built in"));
    }

    #[test]
    fn without_a_capabilities_file_there_is_no_coverage_and_no_extender_row() {
        let c = catalog(&[builtin_entry("a", "a.dll", "builtin-full", "xnvse", "")]);
        let (r, f) = report(&c, &[], None);
        assert_eq!(f, []);
        assert!(r.extenders.is_empty() && r.readiness.commands.is_none());
    }

    #[test]
    fn a_present_dll_is_judged_by_what_the_catalogue_says_provides_it_on_nv_rs() {
        let c = catalog(&[
            builtin_entry("b", "built.dll", "builtin-full", "xnvse", ""),
            entry(
                "n",
                "none.dll",
                "provided_by = { nv-rs = { kind = \"absent\" } }",
            ),
            entry("x", "ext.dll", ""),
            builtin_entry(
                "e",
                "engine.dll",
                "builtin-full",
                "xnvse",
                "role = \"extender\"",
            ),
        ]);
        let (_, f) = report(
            &c,
            &["built.dll", "NONE.dll", "ext.dll", "engine.dll"],
            None,
        );
        let got: Vec<(&str, &str, Severity)> = f
            .iter()
            .map(|f| (f.code, f.subject.as_str(), f.severity))
            .collect();
        assert_eq!(
            got,
            [
                ("plugin.redundant-on-nv-rs", "built.dll", Severity::Info),
                (
                    "plugin.unable-to-load-on-nv-rs",
                    "none.dll",
                    Severity::Error
                ),
                ("plugin.nv-rs-unknown", "ext.dll", Severity::Info),
            ]
        );
    }

    #[test]
    fn a_dll_that_is_not_present_gets_no_plugin_finding() {
        let c = catalog(&[entry("x", "ext.dll", "")]);
        assert_eq!(report(&c, &[], None).1, []);
    }

    #[test]
    fn the_report_keeps_the_capabilities_it_was_given_and_builds_the_readiness() {
        let c = catalog(&[]);
        let (r, _) = report(&c, &[], Some(&caps(&[("a", 1, 4), ("b", 2, 2)])));
        assert_eq!(r.capabilities.path, "caps.json");
        let commands = r.readiness.commands.unwrap();
        assert_eq!((commands.implemented, commands.total), (3, 6));
    }

    #[test]
    fn the_catalogue_check_of_the_extender_entry_in_a_plain_entry_has_no_role() {
        assert_eq!(dll_finding(&extender("")), None);
    }
}
