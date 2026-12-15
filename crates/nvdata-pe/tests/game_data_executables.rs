// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: the PE inspector on the player's own programs and libraries (`docs/testing.md`, "The game-data
//! lane").
//!
//! It reads every `.exe` and `.dll` in the folder above each game data folder (the data folder itself is left
//! out) and in the mods root. `inspect_file` must return, never panic, and the game's own program must show a
//! version. Only counts, error kinds and times are printed. A new reader of programs joins by adding one function
//! that records its verdict in `program_checks`.

use std::sync::OnceLock;
use std::time::Instant;

use nvdata_pe::{PeError, inspect_file};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest programs of the game root the lane must inspect. A game folder has at least its executable.
const FLOOR_PROGRAMS: usize = 1;

fn programs(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found_programs(&["exe", "dll"]))
}

fn pe_error(error: &PeError) -> &'static str {
    match error {
        PeError::Io(_) => "io",
        PeError::NotPe(_) => "not_pe",
        PeError::Truncated(_) => "truncated",
        PeError::Unsupported(_) => "unsupported",
    }
}

/// Whether the file is the game's own program: the one executable of that name next to a game data folder.
fn is_game_program(source: &Source) -> bool {
    let name = source.name().to_lowercase();
    matches!(source.root, RootKind::Game | RootKind::Fallout3)
        && (name == "falloutnv.exe" || name == "fallout3.exe")
}

fn program_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "pe", source, |findings| {
        findings.checked(source.root);
        if is_empty_file(findings, "pe", source) {
            return;
        }
        let bytes = source.len();
        let started = Instant::now();
        let report = inspect_file(&source.path);
        findings.time("program.inspect", source, started.elapsed(), bytes);
        match report {
            Err(error) => findings.fail(&format!("pe.inspect.{}", pe_error(&error)), source, ""),
            Ok(report) => {
                findings.count("inspected", 1);
                findings.count("issues.lines", report.issues.len() as u64);
                if report.is_x86_32bit() {
                    findings.count("format.x86_32bit", 1);
                }
                if is_game_program(source) && report.file_version.is_none() {
                    findings.fail("pe.game_program.no_version", source, "no file version");
                }
            }
        }
    });
    findings
}

#[test]
fn game_data_programs_are_inspected_and_the_game_program_shows_a_version() {
    let Some(roots) =
        game_data::start("game_data_programs_are_inspected_and_the_game_program_shows_a_version")
    else {
        return;
    };
    let found = programs(&roots);
    let mut findings = Findings::new();
    for part in par_map(&found.files, program_checks) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    let game_programs = found
        .files
        .iter()
        .filter(|file| is_game_program(file))
        .count();
    assert!(
        game_programs >= 1,
        "no game program (FalloutNV.exe or Fallout3.exe) was found"
    );
    findings.finish(
        "game_data_programs_are_inspected_and_the_game_program_shows_a_version",
        &roots,
        FLOOR_PROGRAMS,
    );
}
