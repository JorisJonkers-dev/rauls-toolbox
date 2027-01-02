// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The report and its JSON shape.

use crate::plugins::is_plugin;
use nvdata_pe::{PeReport, Version4};
use nvmod_catalog::Kind;
use nvmod_core::games::{is_new_vegas, new_vegas, values};
use nvmod_core::{Finding, Game, Severity};
use serde::Serialize;

/// The game executable.
#[derive(Debug, Clone, Serialize)]
pub struct ExeReport {
    /// File name as found in the game folder.
    pub file: String,
    /// Version resource file version.
    pub file_version: Option<Version4>,
    /// Large-address-aware flag (a 4GB-patched executable has it).
    pub large_address_aware: bool,
    /// The executable imports `nvse_steam_loader.dll`, so xNVSE loads without `nvse_loader.exe`. FOSE has no such library.
    pub imports_nvse_steam_loader: bool,
    /// The copy that the common patcher leaves exists next to it: `FalloutNV_backup.exe` or `Fallout3_backup.exe`.
    pub backup_present: bool,
}

/// The game folder.
#[derive(Debug, Clone, Serialize)]
pub struct GameReport {
    /// The game; absent for New Vegas.
    #[serde(skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The folder, when known and present.
    pub path: Option<String>,
    /// The executable, when found and readable.
    pub exe: Option<ExeReport>,
    /// File version of the script extender's library, when present: `nvse_1_4.dll`, or `fose_1_7.dll` for Fallout 3.
    pub xnvse_version: Option<Version4>,
    /// The loader of the script extender exists: `nvse_loader.exe`, or `fose_loader.exe` for Fallout 3.
    pub nvse_loader_present: bool,
}

impl Default for GameReport {
    fn default() -> Self {
        Self {
            game: new_vegas(),
            path: None,
            exe: None,
            xnvse_version: None,
            nvse_loader_present: false,
        }
    }
}

/// One plugin DLL of the merged view.
#[derive(Debug, Clone, Serialize)]
pub struct PluginReport {
    /// The DLL's file name as the winning mod spells it.
    pub dll: String,
    /// The mod whose file wins.
    pub winner: String,
    /// Mods whose copy is hidden by the winner.
    pub shadowed: Vec<String>,
    /// Catalogue id, when the catalogue knows the DLL.
    pub catalog_id: Option<String>,
    /// `user` when the entry comes from the player's overlay; left out for a shipped entry or an unknown DLL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub catalog_source: Option<&'static str>,
    /// What provides it on nv-rs (`external` when the catalogue does not say, which on nv-rs means unknown).
    pub nv_rs: Kind,
    /// What the PE inspector found, `None` when the file could not be read as a PE file.
    pub pe: Option<PeReport>,
}

/// Counts for a quick look.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// Plugin DLLs in the merged view.
    pub plugins: usize,
    /// Of those, in the catalogue.
    pub catalogued: usize,
    /// Findings of severity info.
    pub info: usize,
    /// Findings of severity warning.
    pub warnings: usize,
    /// Findings of severity error.
    pub errors: usize,
}

impl Summary {
    /// Count `findings` and `plugins`.
    #[must_use]
    pub fn of(findings: &[Finding], plugins: &[PluginReport]) -> Summary {
        let count = |s| findings.iter().filter(|f| f.severity == s).count();
        Summary {
            plugins: plugins.len(),
            catalogued: plugins.iter().filter(|p| p.catalog_id.is_some()).count(),
            info: count(Severity::Info),
            warnings: count(Severity::Warning),
            errors: count(Severity::Error),
        }
    }
}

/// The result of one doctor run.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// Version of this JSON layout.
    pub schema_version: u32,
    /// The instance folder.
    pub instance: String,
    /// The profile checked.
    pub profile: String,
    /// The game folder facts.
    pub game: GameReport,
    /// The plugins of the merged view.
    pub plugins: Vec<PluginReport>,
    /// What was found, in the order the checks ran.
    pub findings: Vec<Finding>,
    /// Counts.
    pub summary: Summary,
}

impl Report {
    /// Puts `findings` behind its own, for a check that the caller made.
    pub fn add(&mut self, findings: Vec<Finding>) {
        self.findings.extend(findings);
        self.summary = Summary::of(&self.findings, &self.plugins);
    }

    /// The most serious finding, if any.
    #[must_use]
    pub fn worst(&self) -> Option<Severity> {
        self.findings.iter().map(|f| f.severity).max()
    }

    /// The report as text for people.
    #[must_use]
    pub fn to_text(&self) -> String {
        let game = values(self.game.game);
        let extender = &game.extender;
        let kind = extender.plugins.to_ascii_lowercase();
        let mut lines = vec![format!(
            "raul doctor: profile `{}` of {}",
            self.profile, self.instance
        )];
        if let Some(exe) = &self.game.exe {
            lines.push(format!(
                "game: {} {} (4GB/large address aware: {}), {} {}",
                exe.file,
                exe.file_version
                    .map_or_else(|| "unknown version".to_owned(), |v| v.to_string()),
                if exe.large_address_aware { "yes" } else { "no" },
                extender.name,
                self.game
                    .xnvse_version
                    .map_or_else(|| "not found".to_owned(), |v| v.to_string()),
            ));
        }
        lines.push(format!(
            "plugins ({}, {} in the catalogue):",
            self.summary.plugins, self.summary.catalogued
        ));
        for p in &self.plugins {
            let state = match (&p.pe, &p.catalog_id) {
                (None, _) => "unreadable".to_owned(),
                (Some(pe), id) => format!(
                    "{}{}",
                    if is_plugin(pe, game) {
                        format!("{kind} plugin")
                    } else {
                        format!(
                            "not a{} {kind} plugin",
                            if is_new_vegas(&game.game) { "n" } else { "" }
                        )
                    },
                    id.as_ref()
                        .map_or(", not catalogued".to_owned(), |i| format!(
                            ", catalogue `{i}`"
                        ))
                ),
            };
            // nv-rs runs New Vegas alone.
            let on_nv_rs = if is_new_vegas(&game.game) {
                format!("; nv-rs: {}", p.nv_rs.label())
            } else {
                String::new()
            };
            lines.push(format!("  {} <- {} ({state}{on_nv_rs})", p.dll, p.winner));
        }
        lines.push(format!(
            "findings: {}, {}, {} info",
            nvmod_core::plural(self.summary.errors, "error"),
            nvmod_core::plural(self.summary.warnings, "warning"),
            self.summary.info
        ));
        for f in &self.findings {
            lines.push(format!(
                "  [{}] {}: {} ({})",
                f.severity, f.subject, f.message, f.code
            ));
        }
        lines.join("\n") + "\n"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{pe, v};

    fn finding(severity: Severity) -> Finding {
        Finding::new("x.y", severity, "subject", "message")
    }

    fn plugin(dll: &str, id: Option<&str>, pe: Option<PeReport>) -> PluginReport {
        PluginReport {
            dll: dll.to_owned(),
            winner: "Mod A".to_owned(),
            shadowed: Vec::new(),
            catalog_id: id.map(str::to_owned),
            catalog_source: None,
            nv_rs: Kind::External,
            pe,
        }
    }

    fn report(plugins: Vec<PluginReport>, findings: Vec<Finding>) -> Report {
        Report {
            schema_version: 1,
            instance: "/inst".to_owned(),
            profile: "P".to_owned(),
            game: GameReport::default(),
            summary: Summary::of(&findings, &plugins),
            plugins,
            findings,
        }
    }

    #[test]
    fn the_summary_counts_findings_by_severity_and_plugins_by_catalogue() {
        let findings = [
            Severity::Info,
            Severity::Info,
            Severity::Warning,
            Severity::Error,
            Severity::Error,
            Severity::Error,
        ]
        .map(finding);
        let plugins = [
            plugin("a.dll", Some("a"), None),
            plugin("b.dll", None, None),
        ];
        assert_eq!(
            Summary::of(&findings, &plugins),
            Summary {
                plugins: 2,
                catalogued: 1,
                info: 2,
                warnings: 1,
                errors: 3
            }
        );
    }

    #[test]
    fn the_summary_of_nothing_is_zero() {
        assert_eq!(Summary::of(&[], &[]), Summary::default());
    }

    #[test]
    fn the_worst_finding_is_the_most_serious_and_none_without_findings() {
        assert_eq!(report(vec![], vec![]).worst(), None);
        let r = report(
            vec![],
            vec![
                finding(Severity::Info),
                finding(Severity::Error),
                finding(Severity::Warning),
            ],
        );
        assert_eq!(r.worst(), Some(Severity::Error));
        let r = report(
            vec![],
            vec![finding(Severity::Info), finding(Severity::Warning)],
        );
        assert_eq!(r.worst(), Some(Severity::Warning));
    }

    #[test]
    fn the_text_of_an_empty_report_names_the_profile_and_counts_nothing() {
        assert_eq!(
            report(vec![], vec![]).to_text(),
            "raul doctor: profile `P` of /inst\nplugins (0, 0 in the catalogue):\nfindings: 0 errors, 0 warnings, 0 info\n"
        );
    }

    #[test]
    fn the_text_shows_the_game_line_with_versions_and_the_large_address_flag() {
        let mut r = report(vec![], vec![]);
        r.game.exe = Some(ExeReport {
            file: "FalloutNV.exe".to_owned(),
            file_version: Some(v(1, 4, 0, 525)),
            large_address_aware: true,
            imports_nvse_steam_loader: false,
            backup_present: false,
        });
        r.game.xnvse_version = Some(v(6, 3, 0, 0));
        assert!(r.to_text().contains(
            "game: FalloutNV.exe 1.4.0.525 (4GB/large address aware: yes), xNVSE 6.3.0.0\n"
        ));
    }

    #[test]
    fn the_text_says_unknown_version_and_xnvse_not_found_when_they_are_missing() {
        let mut r = report(vec![], vec![]);
        r.game.exe = Some(ExeReport {
            file: "f.exe".to_owned(),
            file_version: None,
            large_address_aware: false,
            imports_nvse_steam_loader: false,
            backup_present: false,
        });
        assert!(r.to_text().contains(
            "game: f.exe unknown version (4GB/large address aware: no), xNVSE not found\n"
        ));
    }

    #[test]
    fn each_plugin_line_says_what_it_is_where_it_comes_from_and_what_nv_rs_does_with_it() {
        let plugins = vec![
            plugin("a.dll", Some("a"), Some(pe())),
            plugin("b.dll", None, Some(pe())),
            plugin("c.dll", Some("c"), None),
            {
                let mut helper = pe();
                helper.nvse.is_plugin = false;
                plugin("d.dll", None, Some(helper))
            },
        ];
        let text = report(plugins, vec![]).to_text();
        assert!(text.contains("plugins (4, 2 in the catalogue):\n"));
        assert!(text.contains("  a.dll <- Mod A (nvse plugin, catalogue `a`; nv-rs: external)\n"));
        assert!(text.contains("  b.dll <- Mod A (nvse plugin, not catalogued; nv-rs: external)\n"));
        assert!(text.contains("  c.dll <- Mod A (unreadable; nv-rs: external)\n"));
        assert!(
            text.contains(
                "  d.dll <- Mod A (not an nvse plugin, not catalogued; nv-rs: external)\n"
            )
        );
    }

    #[test]
    fn the_text_lists_every_finding_after_the_counts_in_the_order_found() {
        let findings = vec![
            Finding::new("a.b", Severity::Error, "S1", "first"),
            Finding::new("c.d", Severity::Info, "S2", "second"),
        ];
        let text = report(vec![], findings).to_text();
        assert!(text.ends_with(
            "findings: 1 error, 0 warnings, 1 info\n  [error] S1: first (a.b)\n  [info] S2: second (c.d)\n"
        ));
    }

    #[test]
    fn adding_findings_extends_the_report_and_updates_the_summary() {
        let mut r = report(vec![], vec![]);
        assert_eq!(r.findings.len(), 0);
        assert_eq!(r.summary.errors, 0);
        r.add(vec![finding(Severity::Warning), finding(Severity::Error)]);
        assert_eq!(r.findings.len(), 2);
        assert_eq!(r.summary.warnings, 1);
        assert_eq!(r.summary.errors, 1);
    }
}
