// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The plugin DLLs of the merged view and what is wrong with each.

use crate::OVERWRITE;
use crate::report::PluginReport;
use nvdata_pe::{PeReport, inspect_file};
use nvdata_vfs::subtree::files_under;
use nvdata_vfs::{Provider, Vfs, VfsBuilder};
use nvmod_catalog::{Catalog, Kind, Plugin};
use nvmod_core::games::GameValues;
use nvmod_core::{Finding, Game, Severity};
use nvmod_mo2::{Mo2Instance, Mo2Profile};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Import names that mean the Visual C++ runtime (or its predecessors) must be in the prefix.
fn is_vc_runtime(import: &str) -> bool {
    let lower = import.to_lowercase();
    lower.strip_suffix(".dll").is_some_and(|stem| {
        ["msvcp", "vcruntime", "concrt", "msvcr"]
            .iter()
            .any(|p| stem.starts_with(p))
    })
}

/// Whether the script extender of `game` takes the library for one of its plugins.
pub(crate) fn is_plugin(pe: &PeReport, game: &GameValues) -> bool {
    match game.game {
        Game::NewVegas => pe.nvse.is_plugin,
        Game::Fallout3 => {
            game.is_extender_plugin(pe.exports.iter().map(|export| export.name.as_str()))
        }
    }
}

fn pe_findings(dll: &str, pe: &PeReport, game: &GameValues, findings: &mut Vec<Finding>) {
    let mut add =
        |code, severity, message: String| findings.push(Finding::new(code, severity, dll, message));
    if !pe.is_x86_32bit() {
        add(
            "pe.not-32-bit",
            Severity::Error,
            format!(
                "{} {:?} image: the game is 32-bit x86 and cannot load it",
                pe.machine_name, pe.format
            ),
        );
    }
    if !pe.is_dll {
        add(
            "pe.not-a-dll",
            Severity::Error,
            "the DLL flag is not set".to_owned(),
        );
    }
    if !is_plugin(pe, game) {
        let extender = &game.extender;
        let (last, others) = extender.exports.split_last().unwrap_or((&"", &[]));
        add(
            "pe.not-nvse-plugin",
            Severity::Warning,
            format!(
                "exports none of {} or {last}: {} will not treat it as a plugin (a helper library?)",
                others.join(", "),
                extender.name
            ),
        );
    }
    let runtimes: Vec<&str> = pe
        .imports
        .iter()
        .map(String::as_str)
        .filter(|i| is_vc_runtime(i))
        .collect();
    if !runtimes.is_empty() {
        add(
            "pe.needs-vc-runtime",
            Severity::Info,
            format!(
                "imports {}: the Visual C++ runtime must be in the Wine prefix",
                runtimes.join(", ")
            ),
        );
    }
    for issue in &pe.issues {
        add("pe.damaged", Severity::Warning, issue.clone());
    }
}

/// The mods, other than the winner, that provide the same DLL, sorted and each once. A file of the `base` copy is
/// there to be replaced, so it is not one of them.
fn shadowed_sources(providers: &[&Provider], base: Option<&str>) -> Vec<String> {
    providers[1..]
        .iter()
        .map(|p| p.source.clone())
        .filter(|s| *s != providers[0].source && Some(s.as_str()) != base)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn shadow_finding(file_name: &str, winner: &str, shadowed: &[String]) -> Option<Finding> {
    (!shadowed.is_empty()).then(|| {
        Finding::new(
            "plugin.shadowed",
            Severity::Warning,
            file_name,
            format!(
                "provided by {} as well; the copy of {winner} wins and the others are hidden",
                shadowed.join(", "),
            ),
        )
    })
}

/// What the inspection of the DLL gave: the PE report with its findings, or the finding that it cannot be read.
fn pe_outcome(
    file_name: &str,
    inspected: Result<PeReport, String>,
    game: &GameValues,
    findings: &mut Vec<Finding>,
) -> Option<PeReport> {
    match inspected {
        Ok(pe) => {
            pe_findings(file_name, &pe, game, findings);
            Some(pe)
        }
        Err(why) => {
            findings.push(Finding::new(
                "pe.unreadable",
                Severity::Error,
                file_name,
                why,
            ));
            None
        }
    }
}

fn unknown_finding(file_name: &str, winner: &str, entry: Option<&Plugin>) -> Option<Finding> {
    entry.is_none().then(|| {
        Finding::new(
            "catalog.unknown-plugin",
            Severity::Info,
            file_name,
            format!("not in the plugin catalogue (from {winner})"),
        )
    })
}

fn plugin_report(
    file_name: String,
    winner: &str,
    shadowed: Vec<String>,
    entry: Option<&Plugin>,
    pe: Option<PeReport>,
) -> PluginReport {
    PluginReport {
        dll: file_name,
        winner: winner.to_owned(),
        shadowed,
        catalog_id: entry.map(|p| p.id.clone()),
        catalog_source: entry
            .filter(|p| !p.source.is_shipped())
            .map(|p| p.source.label()),
        nv_rs: entry.map_or(Kind::External, |p| p.provided_by.nv_rs.kind),
        pe,
    }
}

/// Whether the file at `path`, in lower case, is a DLL directly in the plugin folder.
pub(crate) fn is_library_of(path: &str, game: &GameValues) -> bool {
    let below = path.strip_prefix(game.extender.folder);
    below
        .and_then(|rest| rest.strip_prefix("/plugins/"))
        .is_some_and(|rest| {
            !rest.contains('/')
                && Path::new(rest)
                    .extension()
                    .is_some_and(|extension| extension == "dll")
        })
}

/// The copies of every DLL directly in the plugin folder, in path order: the strongest first, the ones it hides after.
fn plugin_dlls<'a>(index: &'a Vfs, game: &GameValues) -> Vec<Vec<&'a Provider>> {
    index
        .paths()
        .filter(|(path, _)| is_library_of(path.as_str(), game))
        .map(|(_, providers)| providers.iter().rev().collect())
        .collect()
}

/// The folders of the script extender in a folder of Mod Organizer 2, merged: the Mods from the lowest priority to the highest, then
/// Overwrite.
pub(crate) fn mo2_view(instance: &Mo2Instance, profile: &Mo2Profile, game: &GameValues) -> Vfs {
    let files = |folder: &Path| -> Vec<(String, PathBuf)> {
        files_under(folder, game.extender.folder)
            .into_iter()
            .map(|file| (file.clone(), folder.join(file)))
            .collect()
    };
    let mut builder = VfsBuilder::new().keep_native_plugins();
    let enabled: Vec<_> = profile.modlist.enabled_mods().collect();
    for entry in enabled.iter().rev() {
        builder = builder.loose_files(&entry.name, files(&instance.mod_dir(&entry.name)));
    }
    builder
        .overwrite_files(OVERWRITE, files(&instance.overwrite_dir))
        .build()
}

/// What is special about the merged view that [`check`] looks at, which needs only the files below the folder of the script
/// extender.
pub(crate) struct Around<'a> {
    /// The game that the libraries are for.
    pub(crate) game: &'a GameValues,
    /// The source in it that is no Mod: the base copy.
    pub(crate) base: Option<&'a str>,
    /// Whether a library that the catalogue does not know is worth a line.
    pub(crate) say_unknown: bool,
    /// Whether another check already says if this plugin is there.
    pub(crate) told_elsewhere: &'a dyn Fn(&Plugin) -> bool,
}

/// The plugin DLLs of the merged view `index`, and what is wrong with them.
pub(crate) fn check(
    index: &Vfs,
    around: &Around<'_>,
    catalog: &Catalog,
    findings: &mut Vec<Finding>,
) -> Vec<PluginReport> {
    let mut reports = Vec::new();
    for providers in plugin_dlls(index, around.game) {
        let winner = providers[0];
        let file_name = winner
            .spelling
            .rsplit('/')
            .next()
            .unwrap_or(&winner.spelling)
            .to_owned();
        // A file inside an archive has no place on disk, and nothing loads a DLL from there.
        let Some(file) = &winner.disk_path else {
            continue;
        };
        let shadowed = shadowed_sources(&providers, around.base);
        findings.extend(shadow_finding(&file_name, &winner.source, &shadowed));
        let pe = pe_outcome(
            &file_name,
            inspect_file(file).map_err(|why| why.to_string()),
            around.game,
            findings,
        );
        let entry = catalog.by_dll(&file_name);
        if around.say_unknown {
            findings.extend(unknown_finding(&file_name, &winner.source, entry));
        }
        reports.push(plugin_report(
            file_name,
            &winner.source,
            shadowed,
            entry,
            pe,
        ));
    }
    catalogue_checks(catalog, index, &reports, around.told_elsewhere, findings);
    reports
}

/// The checks that a catalogue makes possible. It is of the plugins of xNVSE, so the INIs are below its folder.
fn catalogue_checks(
    catalog: &Catalog,
    index: &Vfs,
    reports: &[PluginReport],
    told_elsewhere: &dyn Fn(&Plugin) -> bool,
    findings: &mut Vec<Finding>,
) {
    let present: BTreeSet<&str> = reports
        .iter()
        .filter_map(|r| r.catalog_id.as_deref())
        .collect();
    for id in &present {
        let Some(plugin) = catalog.plugin(id) else {
            continue;
        };
        for ini in &plugin.ini {
            if index.winner(&format!("nvse/plugins/{ini}")).is_none() {
                findings.push(Finding::new(
                    "plugin.ini-missing",
                    Severity::Info,
                    plugin.dll.clone(),
                    format!("{ini} is not in the merged view; the plugin runs on its defaults"),
                ));
            }
        }
        for required in &plugin.requires {
            let entry = catalog.plugin(required);
            if !present.contains(required.as_str()) && !entry.is_some_and(told_elsewhere) {
                let name = entry.map_or(required.as_str(), |p| p.dll.as_str());
                findings.push(Finding::new(
                    "plugin.missing-requirement",
                    Severity::Error,
                    plugin.dll.clone(),
                    format!("requires {name}, which is not in the merged view"),
                ));
            }
        }
        for other in plugin
            .conflicts
            .iter()
            .filter(|c| present.contains(c.as_str()) && c.as_str() > *id)
        {
            let name = catalog
                .plugin(other)
                .map_or(other.as_str(), |p| p.dll.as_str());
            findings.push(Finding::new(
                "plugin.conflict",
                Severity::Warning,
                plugin.dll.clone(),
                format!("conflicts with {name}, which is also present"),
            ));
        }
        if let Some(replacement) = plugin
            .replaced_by
            .as_deref()
            .and_then(|r| catalog.plugin(r))
        {
            findings.push(Finding::new(
                "plugin.replaced",
                Severity::Info,
                plugin.dll.clone(),
                format!("replaced by {}", replacement.dll),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{catalog, codes, entry, pe};
    use nvdata_pe::PeFormat;

    fn provider(source: &str, path: &str) -> Provider {
        Provider {
            source: source.to_owned(),
            kind: nvdata_vfs::SourceKind::Loose,
            spelling: path.to_owned(),
            disk_path: None,
            rank: None,
        }
    }

    fn new_vegas() -> &'static GameValues {
        nvmod_core::games::values(Game::NewVegas)
    }

    fn pe_outcome(
        file_name: &str,
        inspected: Result<PeReport, String>,
        findings: &mut Vec<Finding>,
    ) -> Option<PeReport> {
        super::pe_outcome(file_name, inspected, new_vegas(), findings)
    }

    fn pe_findings(dll: &str, pe: &PeReport, findings: &mut Vec<Finding>) {
        super::pe_findings(dll, pe, new_vegas(), findings);
    }

    #[test]
    fn a_library_is_a_plugin_of_fose_by_what_it_exports() {
        let game = nvmod_core::games::values(Game::Fallout3);
        let mut p = pe();
        let mut found = Vec::new();
        super::pe_findings("a.dll", &p, game, &mut found);
        assert_eq!(codes(&found), ["pe.not-nvse-plugin"]);
        let said = "exports none of FOSEPlugin_Query or FOSEPlugin_Load: FOSE will not treat it as a plugin (a helper library?)";
        assert_eq!(found[0].message, said);
        p.exports = vec![nvdata_pe::Export {
            name: "FOSEPlugin_Query".to_owned(),
            rva: 0x1000,
            forwarded: false,
        }];
        p.nvse.is_plugin = false;
        found.clear();
        super::pe_findings("a.dll", &p, game, &mut found);
        assert_eq!(found, []);
        let view = VfsBuilder::new().keep_native_plugins().loose_listing(
            "Mod",
            ["FOSE/Plugins/one.dll", "nvse/plugins/two.dll"].map(str::to_owned),
        );
        let view = view.build();
        let dlls = |game| -> Vec<String> {
            let found = plugin_dlls(&view, game).into_iter();
            found.map(|copies| copies[0].spelling.clone()).collect()
        };
        assert_eq!(dlls(game), ["FOSE/Plugins/one.dll"]);
        assert_eq!(dlls(new_vegas()), ["nvse/plugins/two.dll"]);
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn checks(c: &Catalog, files: &[(&str, &str)]) -> Vec<Finding> {
        // The files are given strongest first, as the test names them; the VFS takes the weakest first.
        let mut builder = VfsBuilder::new().keep_native_plugins();
        for (source, path) in files.iter().rev() {
            builder = builder.loose_listing(source, [(*path).to_owned()]);
        }
        let index = builder.build();
        let reports: Vec<PluginReport> = plugin_dlls(&index, new_vegas())
            .into_iter()
            .map(|providers| {
                let name = providers[0].spelling.rsplit('/').next().unwrap().to_owned();
                plugin_report(
                    name.clone(),
                    &providers[0].source,
                    Vec::new(),
                    c.by_dll(&name),
                    None,
                )
            })
            .collect();
        let mut findings = Vec::new();
        catalogue_checks(c, &index, &reports, &|_| false, &mut findings);
        findings
    }

    #[test]
    fn the_visual_cpp_runtime_is_recognised_by_import_name_without_case() {
        for dll in [
            "MSVCP140.dll",
            "vcruntime140_1.DLL",
            "concrt140.dll",
            "msvcr100.dll",
            "msvcp60.dll",
        ] {
            assert!(is_vc_runtime(dll), "{dll}");
        }
        for dll in [
            "kernel32.dll",
            "msvcp140",
            "xmsvcp.dll",
            "vcruntime",
            "ucrtbase.dll",
            "",
        ] {
            assert!(!is_vc_runtime(dll), "{dll}");
        }
    }

    #[test]
    fn a_good_plugin_has_no_pe_finding() {
        let mut found = Vec::new();
        pe_findings("a.dll", &pe(), &mut found);
        assert_eq!(found, []);
    }

    #[test]
    fn a_64_bit_image_is_an_error_naming_the_machine_and_format() {
        let mut p = pe();
        p.machine = 0x8664;
        p.machine_name = "x64".to_owned();
        p.format = PeFormat::Pe32Plus;
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(codes(&found), ["pe.not-32-bit"]);
        assert_eq!(found[0].severity, Severity::Error);
        assert!(found[0].message.contains("x64") && found[0].message.contains("Pe32Plus"));
        assert_eq!(found[0].subject, "a.dll");
    }

    #[test]
    fn an_image_without_the_dll_flag_is_an_error() {
        let mut p = pe();
        p.is_dll = false;
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(codes(&found), ["pe.not-a-dll"]);
        assert_eq!(found[0].severity, Severity::Error);
    }

    #[test]
    fn a_dll_with_no_nvse_entry_point_is_a_warning() {
        let mut p = pe();
        p.nvse.is_plugin = false;
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(codes(&found), ["pe.not-nvse-plugin"]);
        assert_eq!(found[0].severity, Severity::Warning);
    }

    #[test]
    fn the_runtime_imports_are_listed_in_one_info_and_other_imports_are_not() {
        let mut p = pe();
        p.imports = names(&["KERNEL32.dll", "MSVCP140.dll", "VCRUNTIME140.dll"]);
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(codes(&found), ["pe.needs-vc-runtime"]);
        assert_eq!(found[0].severity, Severity::Info);
        assert!(
            found[0].message.contains("MSVCP140.dll, VCRUNTIME140.dll")
                && !found[0].message.contains("KERNEL32")
        );
    }

    #[test]
    fn every_damage_the_inspector_reports_is_a_warning_of_its_own() {
        let mut p = pe();
        p.issues = names(&["bad export table", "bad resource"]);
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(codes(&found), ["pe.damaged", "pe.damaged"]);
        assert_eq!(found[1].message, "bad resource");
    }

    #[test]
    fn the_findings_of_one_dll_come_in_the_order_32_bit_dll_nvse_runtime_damage() {
        let mut p = pe();
        p.machine = 1;
        p.is_dll = false;
        p.nvse.is_plugin = false;
        p.imports = names(&["msvcp140.dll"]);
        p.issues = names(&["x"]);
        let mut found = Vec::new();
        pe_findings("a.dll", &p, &mut found);
        assert_eq!(
            codes(&found),
            [
                "pe.not-32-bit",
                "pe.not-a-dll",
                "pe.not-nvse-plugin",
                "pe.needs-vc-runtime",
                "pe.damaged"
            ]
        );
    }

    #[test]
    fn a_dll_one_mod_provides_has_no_shadow() {
        let one = provider("A", "nvse/plugins/x.dll");
        let providers = [&one];
        assert_eq!(shadowed_sources(&providers, None), Vec::<String>::new());
        assert_eq!(shadow_finding("x.dll", "A", &[]), None);
    }

    #[test]
    fn the_hidden_copies_are_listed_sorted_and_once_without_the_winner() {
        let list = [
            provider("W", "a"),
            provider("Z", "a"),
            provider("B", "a"),
            provider("Z", "a"),
            provider("W", "a"),
        ];
        let providers: Vec<&Provider> = list.iter().collect();
        assert_eq!(shadowed_sources(&providers, None), ["B", "Z"]);
        assert_eq!(
            shadowed_sources(&providers, Some("Z")),
            ["B"],
            "a file of the base copy is there to be replaced"
        );
    }

    #[test]
    fn a_shadowed_dll_is_a_warning_that_names_the_winner_and_the_hidden_mods() {
        let f = shadow_finding("x.dll", "Win", &names(&["B", "C"])).unwrap();
        assert_eq!(
            (f.code, f.severity, f.subject.as_str()),
            ("plugin.shadowed", Severity::Warning, "x.dll")
        );
        assert!(
            f.message.contains("provided by B, C as well")
                && f.message.contains("copy of Win wins")
        );
    }

    #[test]
    fn a_pe_report_is_kept_with_its_findings_and_an_unreadable_file_is_an_error() {
        let mut found = Vec::new();
        let kept = pe_outcome("a.dll", Ok(pe()), &mut found);
        assert!(kept.is_some() && found.is_empty());
        let lost = pe_outcome("a.dll", Err("too short".to_owned()), &mut found);
        assert!(lost.is_none());
        assert_eq!(codes(&found), ["pe.unreadable"]);
        assert_eq!(
            (found[0].severity, found[0].message.as_str()),
            (Severity::Error, "too short")
        );
    }

    #[test]
    fn a_dll_the_catalogue_does_not_know_is_an_info_naming_where_it_came_from() {
        let f = unknown_finding("x.dll", "Mod A", None).unwrap();
        assert_eq!(
            (f.code, f.severity),
            ("catalog.unknown-plugin", Severity::Info)
        );
        assert!(f.message.contains("from Mod A"));
        let c = catalog(&[entry("x", "x.dll", "")]);
        assert_eq!(unknown_finding("x.dll", "Mod A", c.by_dll("x.dll")), None);
    }

    #[test]
    fn the_report_of_a_known_plugin_carries_its_catalogue_id_and_what_provides_it_on_nv_rs() {
        let c = catalog(&[entry(
            "x",
            "x.dll",
            "provided_by = { nv-rs = { kind = \"absent\" } }",
        )]);
        let r = plugin_report(
            "x.dll".to_owned(),
            "Mod",
            names(&["Other"]),
            c.by_dll("x.dll"),
            Some(pe()),
        );
        assert_eq!(
            (r.dll.as_str(), r.winner.as_str(), r.catalog_id.as_deref()),
            ("x.dll", "Mod", Some("x"))
        );
        assert_eq!(
            (r.nv_rs, r.catalog_source, r.shadowed),
            (Kind::Absent, None, names(&["Other"]))
        );
        assert!(r.pe.is_some());
    }

    #[test]
    fn the_report_of_an_unknown_plugin_has_no_id_and_is_external() {
        let r = plugin_report("u.dll".to_owned(), "Mod", Vec::new(), None, None);
        assert_eq!((r.catalog_id, r.nv_rs, r.pe), (None, Kind::External, None));
    }

    #[test]
    fn a_plugin_ini_that_is_not_in_the_merged_view_is_an_info_and_one_that_is_does_not_count() {
        let c = catalog(&[entry("x", "x.dll", "ini = [\"x.ini\", \"y.ini\"]")]);
        let found = checks(
            &c,
            &[("A", "nvse/plugins/x.dll"), ("A", "NVSE/Plugins/Y.INI")],
        );
        assert_eq!(codes(&found), ["plugin.ini-missing"]);
        assert_eq!(
            (found[0].severity, found[0].subject.as_str()),
            (Severity::Info, "x.dll")
        );
        assert!(found[0].message.starts_with("x.ini "));
    }

    #[test]
    fn a_required_plugin_that_is_absent_is_an_error_naming_its_dll_and_a_present_one_is_fine() {
        let c = catalog(&[
            entry("x", "x.dll", "requires = [\"lib\"]"),
            entry("lib", "lib.dll", ""),
        ]);
        let missing = checks(&c, &[("A", "nvse/plugins/x.dll")]);
        assert_eq!(codes(&missing), ["plugin.missing-requirement"]);
        assert_eq!(missing[0].severity, Severity::Error);
        assert!(missing[0].message.starts_with("requires lib.dll"));
        let present = checks(
            &c,
            &[("A", "nvse/plugins/x.dll"), ("A", "nvse/plugins/lib.dll")],
        );
        assert_eq!(present, []);
    }

    #[test]
    fn two_plugins_that_conflict_are_reported_once_from_the_lower_id() {
        let c = catalog(&[
            entry("a", "a.dll", "conflicts = [\"b\"]"),
            entry("b", "b.dll", "conflicts = [\"a\"]"),
        ]);
        let found = checks(
            &c,
            &[("M", "nvse/plugins/a.dll"), ("M", "nvse/plugins/b.dll")],
        );
        assert_eq!(codes(&found), ["plugin.conflict"]);
        assert_eq!(
            (found[0].subject.as_str(), found[0].severity),
            ("a.dll", Severity::Warning)
        );
        assert!(found[0].message.contains("conflicts with b.dll"));
        let alone = checks(&c, &[("M", "nvse/plugins/a.dll")]);
        assert_eq!(alone, []);
    }

    #[test]
    fn a_plugin_that_a_catalogue_entry_replaces_is_an_info_naming_the_replacement() {
        let c = catalog(&[
            entry("old", "old.dll", "replaced_by = \"new\""),
            entry("new", "new.dll", ""),
        ]);
        let found = checks(&c, &[("M", "nvse/plugins/old.dll")]);
        assert_eq!(codes(&found), ["plugin.replaced"]);
        assert_eq!(found[0].message, "replaced by new.dll");
    }

    #[test]
    fn plugins_the_catalogue_does_not_know_raise_no_catalogue_check() {
        assert_eq!(checks(&catalog(&[]), &[("M", "nvse/plugins/z.dll")]), []);
    }
}
