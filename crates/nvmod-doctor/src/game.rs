// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! Checks of the game folder: the executable, the xNVSE files and the launch target. Read only; the 4GB state is
//! detected and advised on, never changed (docs/DECISIONS.md, Q6).

use crate::SUPPORTED_GAME_VERSION;
use crate::report::{ExeReport, GameReport};
use nvdata_pe::{PeReport, inspect_file};
use nvmod_core::{Finding, Severity};
use nvmod_mo2::Mo2Instance;
use std::path::Path;

const EXE: &str = "FalloutNV.exe";
const BACKUP: &str = "FalloutNV_backup.exe";
const LOADER: &str = "nvse_loader.exe";
const STEAM_LOADER: &str = "nvse_steam_loader.dll";
const NVSE_DLL: &str = "nvse_1_4.dll";

pub(crate) fn check(
    instance: &Mo2Instance,
    game_dir: Option<&Path>,
    findings: &mut Vec<Finding>,
) -> GameReport {
    let mut game = GameReport::default();
    let Some(dir) = game_dir.or(instance.game_path.as_deref()) else {
        findings.push(Finding::new(
            "game.path-unusable",
            Severity::Warning,
            "gamePath",
            "the instance's game folder is not set or not on this machine; pass --game <dir> to check the game files",
        ));
        return game;
    };
    if !dir.is_dir() {
        findings.push(Finding::new(
            "game.path-unusable",
            Severity::Warning,
            dir.display().to_string(),
            "the game folder does not exist",
        ));
        return game;
    }
    game.path = Some(dir.display().to_string());

    match nvmod_instance::find_ci(dir, EXE) {
        None => findings.push(Finding::new(
            "game.exe-missing",
            Severity::Error,
            EXE,
            "not found in the game folder",
        )),
        Some(path) => game.exe = Some(check_exe(dir, &path, findings)),
    }
    match nvmod_instance::find_ci(dir, NVSE_DLL) {
        None => findings.push(Finding::new(
            "nvse.dll-missing",
            Severity::Error,
            NVSE_DLL,
            "xNVSE is not installed in the game folder: no NVSE plugin can load",
        )),
        Some(path) => match inspect_file(&path) {
            Ok(report) => game.xnvse_version = report.file_version,
            Err(why) => findings.push(Finding::new(
                "nvse.dll-unreadable",
                Severity::Warning,
                NVSE_DLL,
                why.to_string(),
            )),
        },
    }
    game.nvse_loader_present = nvmod_instance::find_ci(dir, LOADER).is_some();
    game
}

/// What the executable's PE report says, as the game report holds it.
pub(crate) fn exe_report(file: String, backup_present: bool, pe: &PeReport) -> ExeReport {
    ExeReport {
        file,
        file_version: pe.file_version,
        large_address_aware: pe.large_address_aware,
        imports_nvse_steam_loader: pe
            .imports
            .iter()
            .any(|i| i.eq_ignore_ascii_case(STEAM_LOADER)),
        backup_present,
    }
}

/// What is wrong with the game executable `pe`, given whether `FalloutNV_backup.exe` is next to it.
pub(crate) fn exe_findings(pe: &PeReport, backup_present: bool) -> Vec<Finding> {
    let mut findings = Vec::new();
    if !pe.is_x86_32bit() {
        findings.push(Finding::new(
            "game.exe-not-32-bit",
            Severity::Error,
            EXE,
            "not a 32-bit x86 executable",
        ));
    }
    match pe.file_version {
        Some(v) if v != SUPPORTED_GAME_VERSION => findings.push(Finding::new(
            "game.exe-version",
            Severity::Warning,
            EXE,
            format!("version {v}; the xNVSE this tool knows targets {SUPPORTED_GAME_VERSION}"),
        )),
        Some(_) => {}
        None => findings.push(Finding::new(
            "game.exe-version-unknown",
            Severity::Info,
            EXE,
            "the executable has no readable version resource",
        )),
    }
    if pe.large_address_aware {
        if !backup_present {
            findings.push(Finding::new(
                "game.no-backup",
                Severity::Warning,
                EXE,
                format!("the executable is large address aware (patched) but {BACKUP} is not next to it; keep an unpatched copy"),
            ));
        }
    } else {
        findings.push(Finding::new(
            "game.not-4gb",
            Severity::Warning,
            EXE,
            "not large address aware: the game is limited to 2 GiB; a 4GB patch is advised (nvmod only detects it for now)",
        ));
    }
    findings
}

fn check_exe(dir: &Path, path: &Path, findings: &mut Vec<Finding>) -> ExeReport {
    let file = path
        .file_name()
        .map_or_else(|| EXE.to_owned(), |n| n.to_string_lossy().into_owned());
    let backup_present = nvmod_instance::find_ci(dir, BACKUP).is_some();
    match inspect_file(path) {
        Ok(pe) => {
            findings.extend(exe_findings(&pe, backup_present));
            exe_report(file, backup_present, &pe)
        }
        Err(why) => {
            findings.push(Finding::new(
                "game.exe-unreadable",
                Severity::Error,
                EXE,
                why.to_string(),
            ));
            ExeReport {
                file,
                file_version: None,
                large_address_aware: false,
                imports_nvse_steam_loader: false,
                backup_present,
            }
        }
    }
}

/// Whether anything launches xNVSE: an executable entry for the loader, or an executable that links the Steam stub.
pub(crate) fn launch_target(instance: &Mo2Instance, game: &GameReport) -> Vec<Finding> {
    let launches_loader = instance.executables.iter().any(|e| {
        e.binary
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case(LOADER))
    });
    let mut findings = Vec::new();
    if launches_loader && game.path.is_some() && !game.nvse_loader_present {
        findings.push(Finding::new(
            "nvse.loader-missing",
            Severity::Error,
            LOADER,
            "an MO2 executable launches the loader but it is not in the game folder",
        ));
    }
    let steam_stub = game
        .exe
        .as_ref()
        .is_some_and(|e| e.imports_nvse_steam_loader);
    if launches_loader || steam_stub {
        return findings;
    }
    findings.push(match &game.exe {
        None => Finding::new(
            "launch.unchecked",
            Severity::Info,
            "launch target",
            "the game executable could not be read, so it is not known whether xNVSE is started",
        ),
        Some(_) => Finding::new(
            "launch.no-loader",
            Severity::Warning,
            "launch target",
            format!("no MO2 executable launches {LOADER} and {EXE} does not import {STEAM_LOADER}: started as it is, no plugin loads"),
        ),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{codes, pe, v};
    use nvmod_mo2::Executable;

    fn aware(backup: bool) -> Vec<Finding> {
        let mut p = pe();
        p.file_version = Some(SUPPORTED_GAME_VERSION);
        p.large_address_aware = true;
        exe_findings(&p, backup)
    }

    fn supported() -> PeReport {
        let mut p = pe();
        p.file_version = Some(SUPPORTED_GAME_VERSION);
        p
    }

    fn executable(binary: &str) -> Executable {
        Executable {
            title: "t".to_owned(),
            binary: binary.to_owned(),
            binary_host: None,
            arguments: String::new(),
            working_directory: None,
            working_directory_host: None,
            steam_app_id: None,
            hidden: false,
        }
    }

    fn instance_with(binaries: &[&str]) -> Mo2Instance {
        Mo2Instance {
            root: "/i".into(),
            game_name: "FalloutNV".to_owned(),
            game_path_raw: None,
            game_path: None,
            selected_profile: None,
            mods_dir: "/i/mods".into(),
            profiles_dir: "/i/profiles".into(),
            downloads_dir: "/i/downloads".into(),
            overwrite_dir: "/i/overwrite".into(),
            executables: binaries.iter().map(|b| executable(b)).collect(),
            issues: Vec::new(),
        }
    }

    fn game(exe: bool, steam_stub: bool, loader: bool) -> GameReport {
        GameReport {
            path: Some("/g".to_owned()),
            exe: exe.then(|| ExeReport {
                file: "FalloutNV.exe".to_owned(),
                file_version: None,
                large_address_aware: false,
                imports_nvse_steam_loader: steam_stub,
                backup_present: false,
            }),
            xnvse_version: None,
            nvse_loader_present: loader,
        }
    }

    #[test]
    fn a_patched_supported_executable_with_a_backup_has_no_finding() {
        assert_eq!(aware(true), []);
    }

    #[test]
    fn a_patched_executable_without_the_backup_warns_to_keep_an_unpatched_copy() {
        let found = aware(false);
        assert_eq!(codes(&found), ["game.no-backup"]);
        assert_eq!(found[0].severity, Severity::Warning);
        assert!(found[0].message.contains(BACKUP));
    }

    #[test]
    fn an_unpatched_executable_is_told_to_get_the_four_gb_patch_with_or_without_a_backup() {
        for backup in [true, false] {
            assert_eq!(codes(&exe_findings(&supported(), backup)), ["game.not-4gb"]);
        }
    }

    #[test]
    fn a_64_bit_executable_is_an_error() {
        let mut p = supported();
        p.format = nvdata_pe::PeFormat::Pe32Plus;
        let found = exe_findings(&p, true);
        assert_eq!(codes(&found)[0], "game.exe-not-32-bit");
        assert_eq!(found[0].severity, Severity::Error);
    }

    #[test]
    fn another_version_warns_with_both_versions() {
        let mut p = supported();
        p.file_version = Some(v(1, 3, 0, 1));
        let found = exe_findings(&p, true);
        assert_eq!(codes(&found), ["game.exe-version", "game.not-4gb"]);
        assert!(found[0].message.contains("1.3.0.1") && found[0].message.contains("1.4.0.525"));
    }

    #[test]
    fn no_version_resource_is_an_info() {
        let found = exe_findings(&pe(), true);
        assert_eq!(codes(&found), ["game.exe-version-unknown", "game.not-4gb"]);
        assert_eq!(found[0].severity, Severity::Info);
    }

    #[test]
    fn the_exe_report_takes_the_facts_of_the_pe_report_and_finds_the_steam_loader_import_without_case()
     {
        let mut p = supported();
        p.large_address_aware = true;
        p.imports = vec![
            "KERNEL32.dll".to_owned(),
            "NVSE_Steam_Loader.DLL".to_owned(),
        ];
        let r = exe_report("FALLOUTNV.EXE".to_owned(), true, &p);
        assert_eq!(r.file, "FALLOUTNV.EXE");
        assert_eq!(r.file_version, Some(SUPPORTED_GAME_VERSION));
        assert!(r.large_address_aware && r.imports_nvse_steam_loader && r.backup_present);
        assert!(!exe_report("f".to_owned(), false, &supported()).imports_nvse_steam_loader);
    }

    #[test]
    fn a_loader_entry_in_the_game_folder_with_the_loader_launches_without_findings() {
        let i = instance_with(&["Z:\\games\\NVSE_Loader.EXE"]);
        assert_eq!(launch_target(&i, &game(true, false, true)), []);
    }

    #[test]
    fn a_loader_entry_whose_loader_is_not_in_the_game_folder_is_an_error() {
        let i = instance_with(&["Z:/g/nvse_loader.exe"]);
        let found = launch_target(&i, &game(true, false, false));
        assert_eq!(codes(&found), ["nvse.loader-missing"]);
        assert_eq!(found[0].severity, Severity::Error);
    }

    #[test]
    fn a_loader_entry_is_not_checked_when_the_game_folder_is_not_known() {
        let i = instance_with(&["nvse_loader.exe"]);
        let mut g = game(true, false, false);
        g.path = None;
        assert_eq!(launch_target(&i, &g), []);
    }

    #[test]
    fn the_steam_stub_import_starts_xnvse_without_a_loader_entry() {
        assert_eq!(
            launch_target(&instance_with(&[]), &game(true, true, false)),
            []
        );
    }

    #[test]
    fn nothing_that_starts_xnvse_warns_that_no_plugin_loads() {
        let found = launch_target(
            &instance_with(&["Z:/x/other.exe"]),
            &game(true, false, false),
        );
        assert_eq!(codes(&found), ["launch.no-loader"]);
        assert_eq!(found[0].severity, Severity::Warning);
    }

    #[test]
    fn an_unreadable_executable_leaves_the_launch_target_unchecked() {
        let found = launch_target(&instance_with(&[]), &game(false, false, false));
        assert_eq!(codes(&found), ["launch.unchecked"]);
        assert_eq!(found[0].severity, Severity::Info);
    }

    #[test]
    fn a_name_that_only_ends_like_the_loader_is_not_the_loader() {
        let found = launch_target(
            &instance_with(&["my_nvse_loader.exe"]),
            &game(true, false, false),
        );
        assert_eq!(codes(&found), ["launch.no-loader"]);
    }
}
