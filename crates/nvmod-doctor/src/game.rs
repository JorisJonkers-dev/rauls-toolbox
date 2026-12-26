// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! Checks of the game folder: the executable, the files of the script extender and the launch target. Read only; the 4GB state is
//! detected and advised on, never changed (docs/DECISIONS.md, Q6).

use crate::report::{ExeReport, GameReport};
use nvdata_pe::{PeReport, Version4, inspect_file};
use nvmod_core::games::of_organizer;
use nvmod_core::{Finding, Severity};
use nvmod_instance::{Game, GameValues, values};
use nvmod_mo2::Mo2Instance;
use std::path::Path;

/// The game of a folder of Mod Organizer 2. For a name that Raul does not know, the copy of the game in `game_dir` says it.
pub(crate) fn game_of(instance: &Mo2Instance, game_dir: Option<&Path>) -> &'static GameValues {
    let copy = || game_dir.map_or(Game::NewVegas, nvmod_instance::game_of);
    values(of_organizer(&instance.game_name).unwrap_or_else(copy))
}

pub(crate) fn check(
    game_dir: Option<&Path>,
    of: &GameValues,
    findings: &mut Vec<Finding>,
) -> GameReport {
    let extender = &of.extender;
    let mut game = GameReport {
        game: of.game,
        ..GameReport::default()
    };
    let Some(dir) = game_dir else {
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

    match nvmod_instance::find_ci(dir, of.program()) {
        None => findings.push(Finding::new(
            "game.exe-missing",
            Severity::Error,
            of.program(),
            "not found in the game folder",
        )),
        Some(path) => game.exe = Some(check_exe(dir, &path, of, findings)),
    }
    match nvmod_instance::find_ci(dir, extender.library) {
        None => findings.push(Finding::new(
            "nvse.dll-missing",
            Severity::Error,
            extender.library,
            format!(
                "{} is not installed in the game folder: no {} plugin can load",
                extender.name, extender.plugins
            ),
        )),
        Some(path) => match inspect_file(&path) {
            Ok(report) => game.xnvse_version = report.file_version,
            Err(why) => findings.push(Finding::new(
                "nvse.dll-unreadable",
                Severity::Warning,
                extender.library,
                why.to_string(),
            )),
        },
    }
    game.nvse_loader_present = nvmod_instance::find_ci(dir, extender.loader).is_some();
    game
}

/// What the executable's PE report says, as the game report holds it.
pub(crate) fn exe_report(
    file: String,
    backup_present: bool,
    pe: &PeReport,
    game: &GameValues,
) -> ExeReport {
    ExeReport {
        file,
        file_version: pe.file_version,
        large_address_aware: pe.large_address_aware,
        imports_nvse_steam_loader: game
            .extender
            .steam_loader
            .is_some_and(|library| pe.imports.iter().any(|i| i.eq_ignore_ascii_case(library))),
        backup_present,
    }
}

/// What is wrong with the game executable `pe` of `game`, given whether the copy of the common patcher is next to it.
pub(crate) fn exe_findings(pe: &PeReport, backup_present: bool, game: &GameValues) -> Vec<Finding> {
    let (exe, supported) = (game.program(), Version4(game.version));
    let mut findings = Vec::new();
    if !pe.is_x86_32bit() {
        findings.push(Finding::new(
            "game.exe-not-32-bit",
            Severity::Error,
            exe,
            "not a 32-bit x86 executable",
        ));
    }
    match pe.file_version {
        Some(v) if v != supported => findings.push(Finding::new(
            "game.exe-version",
            Severity::Warning,
            exe,
            format!(
                "version {v}; the {} this tool knows targets {supported}",
                game.extender.name
            ),
        )),
        Some(_) => {}
        None => findings.push(Finding::new(
            "game.exe-version-unknown",
            Severity::Info,
            exe,
            "the executable has no readable version resource",
        )),
    }
    if pe.large_address_aware {
        if !backup_present {
            findings.push(Finding::new(
                "game.no-backup",
                Severity::Warning,
                exe,
                format!("the executable is large address aware (patched) but {} is not next to it; keep an unpatched copy", game.backup_program),
            ));
        }
    } else {
        findings.push(Finding::new(
            "game.not-4gb",
            Severity::Warning,
            exe,
            "not large address aware: the game is limited to 2 GiB; a 4GB patch is advised (nvmod only detects it for now)",
        ));
    }
    findings
}

fn check_exe(dir: &Path, path: &Path, game: &GameValues, findings: &mut Vec<Finding>) -> ExeReport {
    let file = path.file_name().map_or_else(
        || game.program().to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let backup_present = nvmod_instance::find_ci(dir, game.backup_program).is_some();
    match inspect_file(path) {
        Ok(pe) => {
            findings.extend(exe_findings(&pe, backup_present, game));
            exe_report(file, backup_present, &pe, game)
        }
        Err(why) => {
            findings.push(Finding::new(
                "game.exe-unreadable",
                Severity::Error,
                game.program(),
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

/// Whether anything launches the script extender: an executable entry for the loader, or an executable that links the Steam
/// stub, or one that was patched to start the extender `by_itself`.
pub(crate) fn launch_target(
    instance: &Mo2Instance,
    game: &GameReport,
    by_itself: bool,
) -> Vec<Finding> {
    let of = values(game.game);
    let extender = &of.extender;
    let launches_loader = instance.executables.iter().any(|e| {
        e.binary
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .is_some_and(|name| name.eq_ignore_ascii_case(extender.loader))
    });
    let mut findings = Vec::new();
    if launches_loader && game.path.is_some() && !game.nvse_loader_present {
        findings.push(Finding::new(
            "nvse.loader-missing",
            Severity::Error,
            extender.loader,
            "an MO2 executable launches the loader but it is not in the game folder",
        ));
    }
    let steam_stub = game
        .exe
        .as_ref()
        .is_some_and(|e| e.imports_nvse_steam_loader);
    if launches_loader || steam_stub || by_itself {
        return findings;
    }
    findings.push(match &game.exe {
        None => Finding::new(
            "launch.unchecked",
            Severity::Info,
            "launch target",
            format!(
                "the game executable could not be read, so it is not known whether {} is started",
                extender.name
            ),
        ),
        Some(_) => Finding::new(
            "launch.no-loader",
            Severity::Warning,
            "launch target",
            format!(
                "no MO2 executable launches {} and {} does not {}: started as it is, no plugin loads",
                extender.loader,
                of.program(),
                extender.steam_loader.map_or_else(
                    || format!("start {} by itself", extender.name),
                    |library| format!("import {library}")
                )
            ),
        ),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::SUPPORTED_GAME_VERSION;
    use crate::testing::{codes, pe, v};
    use nvmod_mo2::Executable;

    const BACKUP: &str = "FalloutNV_backup.exe";

    fn exe_findings(pe: &PeReport, backup_present: bool) -> Vec<Finding> {
        super::exe_findings(pe, backup_present, values(Game::NewVegas))
    }

    fn launch_target(instance: &Mo2Instance, game: &GameReport) -> Vec<Finding> {
        super::launch_target(instance, game, false)
    }

    fn exe_report(file: String, backup_present: bool, pe: &PeReport) -> ExeReport {
        super::exe_report(file, backup_present, pe, values(Game::NewVegas))
    }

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
            game: Game::NewVegas,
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
    fn a_program_of_fallout_3_that_the_patcher_changed_starts_its_extender_by_itself() {
        let mut organizer = instance_with(&[]);
        organizer.game_name = "Fallout 3".to_owned();
        assert_eq!(game_of(&organizer, None).game, Game::Fallout3);
        // The copy says it for a name that Raul does not know, and for no other.
        let copy = nvdata_testkit::TempDir::new("doctor-copy");
        nvmod_testkit::BaseBuilder::steam()
            .of(Game::Fallout3)
            .write(copy.path());
        for (name, dir, expected) in [
            ("Something else", None, Game::NewVegas),
            ("Something else", Some(copy.path()), Game::Fallout3),
            ("TTW", Some(copy.path()), Game::NewVegas),
        ] {
            organizer.game_name = name.to_owned();
            assert_eq!(game_of(&organizer, dir).game, expected, "{name}");
        }
        let of = |by_itself: bool| {
            let mut report = game(true, false, false);
            report.game = Game::Fallout3;
            super::launch_target(&instance_with(&[]), &report, by_itself)
        };
        assert_eq!(of(true), []);
        let found = of(false);
        assert_eq!(codes(&found), ["launch.no-loader"]);
        let said = &found[0].message;
        assert!(
            said.contains("fose_loader.exe") && said.contains("Fallout3.exe"),
            "{said}"
        );
        assert!(!said.to_lowercase().contains("nvse"), "{said}");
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
