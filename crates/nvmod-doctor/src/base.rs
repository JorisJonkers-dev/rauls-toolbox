// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The Doctor on a base copy of the game: the storefront, the executable and the `Data` folder. Read only.
//! A 4GB-patched executable is accepted, as nv-rs accepts it (its check hashes only data sections,
//! docs/DECISIONS.md); an executable that is not the supported build is reported as unknown.

use crate::builtin::{self, NvRsReport};
use crate::engine_signs;
use crate::our_engine::{self, OurEngineReport};
use nvdata_pe::{PeReport, Version4, inspect_file};
use nvmod_catalog::{Catalog, EngineMods, Plugin};
use nvmod_core::games::{ExtenderFiles, is_new_vegas};
use nvmod_core::{Finding, Severity, Target};
use nvmod_instance::{
    Game, GameValues, NvmodInstance, Storefront, detect_storefront, find_ci, game_of, values,
};
use nvmod_mo2::{Mo2Instance, Mo2Profile};
use serde::Serialize;
use std::path::Path;

/// The executable of the base copy.
#[derive(Debug, Clone, Serialize)]
pub struct BaseExe {
    /// File version from the version resource.
    pub file_version: Option<Version4>,
    /// Large-address-aware flag (a 4GB-patched executable has it).
    pub large_address_aware: bool,
}

/// Counts of findings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BaseSummary {
    /// Findings of severity info.
    pub info: usize,
    /// Findings of severity warning.
    pub warnings: usize,
    /// Findings of severity error.
    pub errors: usize,
}

/// The result of the Doctor on a base copy.
#[derive(Debug, Clone, Serialize)]
pub struct BaseReport {
    /// Version of this JSON layout.
    pub schema_version: u32,
    /// The base folder.
    pub base: String,
    /// The game that the copy is of; absent for New Vegas.
    #[serde(skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The storefront the copy came from.
    pub storefront: Storefront,
    /// The executable, when found and readable.
    pub exe: Option<BaseExe>,
    /// What the Instance runs on; absent for a plain base copy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// On the nv-rs target: the capabilities file used and the coverage it gave.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nv_rs: Option<NvRsReport>,
    /// On `nvengine`, the engine of this project: how the Mods and tools of the Profile stand with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nvengine: Option<OurEngineReport>,
    /// What was found.
    pub findings: Vec<Finding>,
    /// Counts.
    pub summary: BaseSummary,
}

impl BaseReport {
    /// Puts `findings` behind its own, for a check that the caller made.
    pub fn add(&mut self, findings: Vec<Finding>) {
        self.findings.extend(findings);
        self.recount();
    }

    fn recount(&mut self) {
        let count = |s| self.findings.iter().filter(|f| f.severity == s).count();
        self.summary = BaseSummary {
            info: count(Severity::Info),
            warnings: count(Severity::Warning),
            errors: count(Severity::Error),
        };
    }

    /// The most serious finding, if any.
    #[must_use]
    pub fn worst(&self) -> Option<Severity> {
        self.findings.iter().map(|f| f.severity).max()
    }

    /// The report as text for people.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut lines = vec![format!(
            "raul doctor: base copy {} ({})",
            self.base, self.storefront
        )];
        if let Some(exe) = &self.exe {
            lines.push(format!(
                "executable: {} {} (4GB/large address aware: {})",
                values(self.game).program(),
                exe.file_version
                    .map_or_else(|| "unknown version".to_owned(), |v| v.to_string()),
                if exe.large_address_aware { "yes" } else { "no" }
            ));
        }
        if let Some(nv_rs) = &self.nv_rs {
            lines.extend(nv_rs.readiness.to_lines());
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
        lines.extend(self.nvengine.iter().flat_map(OurEngineReport::to_lines));
        lines.join("\n") + "\n"
    }
}

/// Check the base copy in `dir`, which is of the game whose program is in it.
///
/// # Errors
/// The reason, when the base is not a folder or is a storefront nvmod refuses (Epic, unknown).
pub fn check_base(dir: &Path) -> Result<BaseReport, String> {
    check_copy(dir, game_of(dir))
}

fn check_copy(dir: &Path, game: Game) -> Result<BaseReport, String> {
    if !dir.is_dir() {
        return Err(format!("{} is not a folder", dir.display()));
    }
    let storefront = detect_storefront(dir);
    if let Some(reason) = storefront.refusal() {
        return Err(reason.to_owned());
    }
    let mut findings = Vec::new();
    let exe = check_exe(dir, values(game), &mut findings);
    if find_ci(dir, "Data").is_none_or(|p| !p.is_dir()) {
        findings.push(Finding::new(
            "base.data-missing",
            Severity::Error,
            "Data",
            "the base copy has no Data folder",
        ));
    }
    findings.extend(loader_alone(dir, values(game)));
    let mut report = BaseReport {
        schema_version: crate::SCHEMA_VERSION,
        base: dir.display().to_string(),
        game,
        storefront,
        exe,
        target: None,
        nv_rs: None,
        nvengine: None,
        findings,
        summary: BaseSummary::default(),
    };
    report.recount();
    Ok(report)
}

/// The finding that the copy in `dir` has the loader of the script extender without the library.
fn loader_alone(dir: &Path, game: &GameValues) -> Option<Finding> {
    let extender = &game.extender;
    let files = game.extender_files(|name| find_ci(dir, name).is_some());
    (files == ExtenderFiles::LoaderAlone).then(|| {
        Finding::new(
            LIBRARY_MISSING,
            Severity::Warning,
            extender.library,
            format!(
                "{} is in the base copy and {} is not, so nothing starts {} and no {} plugin loads; put the files of {} into the base copy again",
                extender.loader, extender.library, extender.name, extender.plugins, extender.name
            ),
        )
    })
}

/// The code of [`loader_alone`].
const LIBRARY_MISSING: &str = "extender.library-missing";

/// Check an nvmod Instance: its base copy and, when it has profiles, the Staging tree of `profile` (or of the
/// only profile), its lists and the folders of its Mods, its Load order (missing masters; the order loot-rs would give,
/// from `masterlist` when one is given, else from the plugin headers only; file times), and the libraries of its merged
/// view, also against `catalog`. The catalogue is of New Vegas, so for another game none is used.
///
/// # Errors
/// The reason, when the base copy is refused, `profile` names no profile of the Instance or the Profiles cannot be read.
pub fn check_instance(
    instance: &NvmodInstance,
    profile: Option<&str>,
    masterlist: Option<&Path>,
    catalog: &Catalog,
) -> Result<BaseReport, String> {
    let none = Catalog::empty();
    let catalog = if instance.config.game == Game::NewVegas {
        catalog
    } else {
        &none
    };
    let mut report = check_copy(&instance.config.base, instance.config.game)?;
    report.target = Some(instance.config.target);
    let names = instance.profile_names().map_err(|why| why.to_string())?;
    let resolved = if profile.is_none() && names.is_empty() {
        None
    } else {
        Some(
            instance
                .resolve_profile(profile)
                .map_err(|why| why.to_string())?,
        )
    };
    let mut dlls = Vec::new();
    let mut mods = crate::readiness::DataOnly::default();
    if let Some(profile) = &resolved {
        mods = crate::readiness::count_mods(instance, profile);
        report
            .findings
            .extend(nvmod_deploy::doctor_findings(instance, profile));
        if let Ok(findings) = nvmod_conflicts::audit_archives(instance, profile) {
            report.findings.extend(findings);
        }
        let game = report.exe.as_ref().and_then(|e| e.file_version);
        crate::order::check(
            instance,
            profile,
            &crate::order::Inputs {
                masterlist,
                game,
                catalog,
            },
            &mut report.findings,
        );
        let more_memory = report.exe.as_ref().is_some_and(|e| e.large_address_aware);
        report.nvengine = check_mods(
            instance,
            profile,
            catalog,
            more_memory,
            &mut report.findings,
        );
        if let Ok(data) = nvmod_sort::staging_data(instance, profile) {
            dlls = crate::order::staged_dlls(&data, instance.game());
        }
    }
    if let (Some(profile), Target::NvRs) = (&resolved, instance.config.target) {
        crate::ttw_ini::check(instance, profile, &mut report.findings);
    }
    report
        .findings
        .extend(crate::overlay_findings(catalog, &dlls));
    report.nv_rs = builtin::check(instance, catalog, &dlls, mods, &mut report.findings);
    // With the catalogue the check of the target has said already that the library is missing.
    if report.findings.iter().any(|f| f.code == "extender.missing") {
        report.findings.retain(|f| f.code != LIBRARY_MISSING);
    }
    report.recount();
    Ok(report)
}

/// The lists of `profile`, the folders of its Mods, and the libraries and refused paths among their files. `findings`
/// holds what the other checks of the Profile found; none of it is said again. For an Instance that is played with the
/// engine of this project it gives how the Mods stand with it; `more_memory` says of the program of the game that it may
/// use more than it did when it was sold.
fn check_mods(
    instance: &NvmodInstance,
    profile: &str,
    catalog: &Catalog,
    more_memory: bool,
    findings: &mut Vec<Finding>,
) -> Option<OurEngineReport> {
    let folders = folders_of(instance);
    let lists = match folders.load_profile(profile) {
        Ok(lists) => lists,
        Err(why) => {
            findings.push(Finding::new(
                "profile.list-missing",
                Severity::Warning,
                "modlist.txt",
                format!("the list of the mods cannot be read, so none of them is checked: {why}"),
            ));
            return None;
        }
    };
    let lists_told = findings.iter().any(|f| f.code == "loadorder.lists-missing");
    let other_lists: Option<Vec<Mo2Profile>> = instance.profile_names().ok().and_then(|names| {
        let others = names.iter().filter(|name| *name != profile);
        others.map(|name| folders.load_profile(name).ok()).collect()
    });
    let of_the_profile = crate::profile::check(
        &folders,
        &lists,
        catalog,
        &crate::profile::RAUL,
        // While a list cannot be read, no folder can be said to be in none.
        |name| {
            other_lists
                .as_ref()
                .is_some_and(|others| in_no_list(name, std::iter::once(&lists).chain(others)))
        },
    );
    findings.extend(
        of_the_profile
            .into_iter()
            .filter(|f| !(lists_told && f.code == "profile.list-missing")),
    );
    // Without a base copy that has a `Data` folder there is no merged view, and `base.data-missing` says so.
    let game = instance.game();
    let mut standing = None;
    let table = (instance.config.target == Target::NvEngine).then(EngineMods::builtin);
    let is_wanted = |path: &str| match &table {
        Some(table) => engine_signs::is_wanted(path, game, table),
        None => game.is_of_extender(path),
    };
    let view = nvmod_deploy::merged_view(instance, profile, is_wanted).ok();
    if let Some(table) = &table {
        let enabled = lists.modlist.enabled_mods();
        let mods = enabled.map(|one| (one.name.clone(), instance.mod_dir(&one.name)));
        let base = &instance.config.base;
        let seen = engine_signs::look(base, more_memory, mods, view.as_ref(), game, table);
        let report = our_engine::judge(&seen, game, table, catalog);
        findings.extend(report.finding(profile));
        standing = Some(report);
    }
    if let Some(view) = &view {
        let on_nv_rs = instance.config.target == Target::NvRs;
        crate::plugins::check(
            view,
            &crate::plugins::Around {
                game,
                base: Some(nvmod_deploy::BASE_SOURCE),
                // Most libraries are in no catalogue, and nothing is wrong with them.
                say_unknown: false,
                // The extender is no plugin, and what nv-rs builds in needs no DLL: `builtin::check` tells about both.
                told_elsewhere: &|plugin: &Plugin| {
                    plugin.role.as_deref() == Some("extender")
                        || (on_nv_rs && plugin.provided_by.nv_rs.kind.is_builtin())
                },
            },
            catalog,
            findings,
        );
    }
    let enabled: Vec<_> = lists.modlist.enabled_mods().collect();
    findings.extend(crate::other_game::check(
        enabled
            .iter()
            .map(|entry| (entry.name.as_str(), instance.mod_dir(&entry.name))),
        instance.config.game,
        lists.plugins.as_deref().unwrap_or_default(),
    ));
    findings.extend(crate::refused::check(
        enabled
            .iter()
            .rev()
            .map(|entry| (entry.name.as_str(), instance.mod_dir(&entry.name)))
            .chain([(
                nvmod_deploy::OVERWRITE_SOURCE,
                folders.overwrite_dir.clone(),
            )]),
    ));
    standing
}

/// The folders of an Instance for the reader of Mod Organizer 2's files: an Instance keeps its lists, its Mods and their
/// `meta.ini` in the same form.
fn folders_of(instance: &NvmodInstance) -> Mo2Instance {
    Mo2Instance {
        root: instance.root.clone(),
        game_name: String::new(),
        game_path_raw: None,
        game_path: None,
        selected_profile: None,
        mods_dir: instance.root.join("mods"),
        profiles_dir: instance.root.join("profiles"),
        downloads_dir: instance.root.join("downloads"),
        overwrite_dir: instance.root.join(nvmod_deploy::OVERWRITE_DIR),
        executables: Vec::new(),
        issues: Vec::new(),
    }
}

/// Whether the folder `name` belongs on a list and no list of `lists` has it, in any case. The folder of a separator and
/// a backup of a Mod (a name that ends in `backup` and a number) never take part in the game.
fn in_no_list<'a>(name: &str, lists: impl IntoIterator<Item = &'a Mo2Profile>) -> bool {
    let lower = name.to_ascii_lowercase();
    let backup = lower
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .ends_with("backup");
    !backup
        && !lower.ends_with("_separator")
        && !lists
            .into_iter()
            .flat_map(|list| &list.modlist.entries)
            .any(|entry| entry.name.eq_ignore_ascii_case(name))
}

/// What the executable of a base copy is, and what is wrong with it: the build that nv-rs and the script extender support
/// is 32-bit x86 at the version of the table; a 4GB patch is accepted and noted.
pub(crate) fn exe_verdict(pe: &PeReport, game: &GameValues) -> (BaseExe, Vec<Finding>) {
    let mut findings = Vec::new();
    let supported = Version4(game.version);
    let version = || {
        pe.file_version
            .map_or_else(|| "none".to_owned(), |v| v.to_string())
    };
    let known = pe.is_x86_32bit() && pe.file_version == Some(supported);
    let of_new_vegas = is_new_vegas(&game.game);
    if !known && !of_new_vegas {
        // nv-rs does not run this game, and the game itself runs in any version of it.
        let extender = &game.extender;
        findings.push(Finding::new(
            "base.exe-unknown",
            Severity::Warning,
            game.program(),
            format!(
                "found version {}: {} is made for version {supported}, 32-bit x86, so no {} plugin can be expected to load{}",
                version(),
                extender.name,
                extender.plugins,
                extender.patched_by.map_or_else(String::new, |patcher| format!(
                    ". The {patcher} changes a copy of the game to that version"
                ))
            ),
        ));
    } else if !known {
        findings.push(Finding::new(
            "base.exe-unknown",
            Severity::Error,
            game.program(),
            format!(
                "not the build nv-rs supports ({supported}, 32-bit x86): found version {}",
                version()
            ),
        ));
    } else if pe.large_address_aware {
        findings.push(Finding::new(
            "base.exe-4gb-patched",
            Severity::Info,
            game.program(),
            if of_new_vegas {
                "4GB-patched (large address aware); nv-rs accepts it"
            } else {
                "4GB-patched (large address aware)"
            },
        ));
    }
    (
        BaseExe {
            file_version: pe.file_version,
            large_address_aware: pe.large_address_aware,
        },
        findings,
    )
}

fn check_exe(dir: &Path, game: &GameValues, findings: &mut Vec<Finding>) -> Option<BaseExe> {
    let program = game.program();
    let Some(path) = find_ci(dir, program) else {
        findings.push(Finding::new(
            "base.exe-missing",
            Severity::Error,
            program,
            "not found in the base copy",
        ));
        return None;
    };
    match inspect_file(&path) {
        Ok(pe) => {
            let (exe, found) = exe_verdict(&pe, game);
            findings.extend(found);
            Some(exe)
        }
        Err(why) => {
            findings.push(Finding::new(
                "base.exe-unreadable",
                Severity::Error,
                program,
                why.to_string(),
            ));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::SUPPORTED_GAME_VERSION;
    use crate::testing::{caps, catalog, codes, pe, v};

    fn exe_verdict(pe: &PeReport) -> (BaseExe, Vec<Finding>) {
        super::exe_verdict(pe, values(Game::NewVegas))
    }

    fn base_report(findings: Vec<Finding>) -> BaseReport {
        let mut r = BaseReport {
            schema_version: 1,
            base: "/base".to_owned(),
            game: Game::NewVegas,
            storefront: Storefront::Steam,
            exe: None,
            target: None,
            nv_rs: None,
            nvengine: None,
            findings,
            summary: BaseSummary::default(),
        };
        r.recount();
        r
    }

    fn supported() -> PeReport {
        let mut p = pe();
        p.file_version = Some(SUPPORTED_GAME_VERSION);
        p
    }

    #[test]
    fn a_program_of_fallout_3_is_measured_by_the_version_that_fose_is_made_for() {
        let game = values(Game::Fallout3);
        let of = |version, patched| {
            let mut p = pe();
            p.file_version = version;
            p.large_address_aware = patched;
            super::exe_verdict(&p, game).1
        };
        assert_eq!(of(Some(v(1, 7, 0, 3)), false), []);
        let patched = of(Some(v(1, 7, 0, 3)), true);
        assert_eq!(codes(&patched), ["base.exe-4gb-patched"]);
        assert!(!patched[0].message.contains("nv-rs"));
        for version in [Some(v(1, 7, 0, 4)), None] {
            let found = of(version, false);
            assert_eq!(codes(&found), ["base.exe-unknown"]);
            assert_eq!(found[0].severity, Severity::Warning);
            assert_eq!(found[0].subject, "Fallout3.exe");
            let said = &found[0].message;
            assert!(said.contains("FOSE is made for version 1.7.0.3"), "{said}");
            assert!(!said.contains("nv-rs"), "{said}");
        }
    }

    #[test]
    fn a_folder_is_in_no_list_unless_a_profile_names_it_in_any_case() {
        let list = |text: &str| Mo2Profile {
            name: "P".to_owned(),
            dir: "/p".into(),
            modlist: nvmod_mo2::Modlist::parse(text),
            plugins: None,
            load_order: None,
            fallout_ini_read_only: false,
        };
        let lists = [list("+One\n"), list("-Two\n")];
        assert!(!in_no_list("ONE", &lists));
        assert!(!in_no_list("two", &lists), "another Profile lists it");
        assert!(in_no_list("Three", &lists));
        assert!(!in_no_list("Three_separator", &lists));
        assert!(!in_no_list("Three_backup12", &lists));
    }

    #[test]
    fn a_library_from_the_players_own_catalogue_is_told_for_an_instance() {
        use nvdata_testkit::{PeBuilder, TempDir, write_file};
        let base = TempDir::new("doctor-overlay-base");
        nvmod_testkit::BaseBuilder::steam().write(base.path());
        let folder = TempDir::new("doctor-overlay");
        let root = folder.path().join("fnv");
        let instance = NvmodInstance::create(&root, base.path()).unwrap();
        instance.create_profile("Default").unwrap();
        let own = PeBuilder::nvse_plugin().nvse_version(1, 1).build();
        write_file(&root, "mods/Mine/nvse/plugins/mine.dll", &own);
        write_file(&root, "profiles/Default/modlist.txt", b"+Mine\r\n");
        nvmod_deploy::stage(&instance, "Default", nvmod_deploy::Options::default()).unwrap();
        let overlay = format!(
            "schema = 1\n{}",
            crate::testing::entry("mine", "mine.dll", "")
        );
        let catalog = Catalog::builtin().with_overlay(&[("mine.toml".to_owned(), overlay)]);
        let report = check_instance(&instance, None, None, &catalog).unwrap();
        let own: Vec<_> = report
            .findings
            .iter()
            .filter(|f| f.code == "catalog.user-entry")
            .map(|f| (f.severity, f.subject.as_str()))
            .collect();
        assert_eq!(own, [(Severity::Info, "mine.dll")]);
    }

    #[test]
    fn the_supported_build_has_no_finding() {
        let (exe, findings) = exe_verdict(&supported());
        assert_eq!(findings, []);
        assert_eq!(exe.file_version, Some(SUPPORTED_GAME_VERSION));
        assert!(!exe.large_address_aware);
    }

    #[test]
    fn a_four_gb_patched_supported_build_is_an_info() {
        let mut p = supported();
        p.large_address_aware = true;
        let (exe, findings) = exe_verdict(&p);
        assert_eq!(codes(&findings), ["base.exe-4gb-patched"]);
        assert_eq!(findings[0].severity, Severity::Info);
        assert!(exe.large_address_aware);
    }

    #[test]
    fn another_version_is_an_error_that_names_the_version_found() {
        let mut p = pe();
        p.file_version = Some(v(1, 3, 0, 452));
        let (_, findings) = exe_verdict(&p);
        assert_eq!(codes(&findings), ["base.exe-unknown"]);
        assert_eq!(findings[0].severity, Severity::Error);
        assert!(
            findings[0].message.ends_with("found version 1.3.0.452"),
            "{}",
            findings[0].message
        );
    }

    #[test]
    fn no_version_resource_is_unknown_and_says_none() {
        let (exe, findings) = exe_verdict(&pe());
        assert_eq!(codes(&findings), ["base.exe-unknown"]);
        assert!(findings[0].message.ends_with("found version none"));
        assert_eq!(exe.file_version, None);
    }

    #[test]
    fn a_64_bit_image_of_the_right_version_is_unknown_and_a_patched_one_is_not_noted() {
        let mut p = supported();
        p.machine = 0x8664;
        p.large_address_aware = true;
        assert_eq!(codes(&exe_verdict(&p).1), ["base.exe-unknown"]);
    }

    #[test]
    fn recounting_counts_findings_by_severity() {
        let r = base_report(vec![
            Finding::new("a", Severity::Error, "s", "m"),
            Finding::new("b", Severity::Warning, "s", "m"),
            Finding::new("c", Severity::Warning, "s", "m"),
        ]);
        assert_eq!(
            r.summary,
            BaseSummary {
                info: 0,
                warnings: 2,
                errors: 1
            }
        );
    }

    #[test]
    fn the_worst_finding_of_a_base_report_is_the_most_serious() {
        assert_eq!(base_report(vec![]).worst(), None);
        let r = base_report(vec![
            Finding::new("a", Severity::Info, "s", "m"),
            Finding::new("b", Severity::Warning, "s", "m"),
        ]);
        assert_eq!(r.worst(), Some(Severity::Warning));
    }

    #[test]
    fn the_text_of_a_base_report_names_the_copy_the_storefront_and_the_findings() {
        let r = base_report(vec![Finding::new(
            "base.data-missing",
            Severity::Error,
            "Data",
            "no Data",
        )]);
        assert_eq!(
            r.to_text(),
            "raul doctor: base copy /base (Steam)\nfindings: 1 error, 0 warnings, 0 info\n  [error] Data: no Data (base.data-missing)\n"
        );
    }

    #[test]
    fn the_text_shows_the_executable_line_and_the_nv_rs_readiness_when_there_are_any() {
        let mut r = base_report(vec![]);
        r.exe = Some(BaseExe {
            file_version: None,
            large_address_aware: true,
        });
        let catalog = catalog(&[]);
        let used = crate::builtin::CapabilitiesUse {
            path: "p".to_owned(),
            status: crate::builtin::CapabilitiesStatus::Used,
            reason: None,
        };
        let mut sink = Vec::new();
        r.nv_rs = Some(crate::builtin::nv_rs_report(
            &catalog,
            &[],
            crate::readiness::DataOnly::default(),
            used,
            Some(&caps(&[])),
            &mut sink,
        ));
        let text = r.to_text();
        assert!(text.contains(
            "executable: FalloutNV.exe unknown version (4GB/large address aware: yes)\n"
        ));
        assert!(text.contains("nv-rs readiness:\n"));
    }
}
