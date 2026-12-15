// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! Export log of the Stability tests page: the whole log of a run as one text file, to share or attach to an issue.
//!
//! The file holds the Toolbox's own lines and then, for every start of the engine the run made, the files it wrote:
//! `log.jsonl`, `log.log`, `run.log`, `summary.json` and the crash logs. Keys and tokens are hidden the way every log
//! of the Toolbox hides them ([`raul_core::nexus::redact::redact_log`]). The game's own folders are never read.

use raul_core::nexus::redact::redact_log;
use raul_ui_model::pages::mods_test::{Level, LogLine};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The most of one file the export keeps (its last bytes); a game that logs for hours does not make a file nobody opens.
pub const FILE_MAX: u64 = 16 * 1024 * 1024;

/// The files of a start's folder the export keeps, by name.
fn wanted(name: &str) -> bool {
    matches!(
        name,
        "log.jsonl" | "log.log" | "run.log" | "summary.json" | "log.hitches.csv"
    ) || (name.starts_with("run-summary-")
        && std::path::Path::new(name)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json")))
        || name.to_ascii_lowercase().contains("crash")
}

/// The word a level has in the file.
fn level_word(level: Level) -> &'static str {
    match level {
        Level::Info => "info",
        Level::Warning => "warning",
        Level::Error => "error",
    }
}

/// The Toolbox's lines as text: the time, the level and the line, and its detail indented under it.
pub fn toolbox_text(lines: &[LogLine]) -> String {
    let mut out = String::new();
    for line in lines {
        let _ = writeln!(
            out,
            "{} {:<7} {}",
            line.time,
            level_word(line.level),
            line.text
        );
        for detail in line.detail.lines() {
            out.push_str("    ");
            out.push_str(detail);
            out.push('\n');
        }
    }
    out
}

/// The files of one sweep folder worth exporting, in the order the starts ran: `sweep.md`, then for each start folder
/// (`run2` before `run10`) the wanted files of the folders in it and of their `crash` folder. Never goes into `game` or
/// `xdg`, which hold the game's own files.
pub fn files_under(out: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let report = out.join("sweep.md");
    if report.is_file() {
        files.push(report);
    }
    let mut runs: Vec<(u64, PathBuf)> = std::fs::read_dir(out)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let number = e
                .file_name()
                .to_string_lossy()
                .trim_start_matches(|c: char| !c.is_ascii_digit())
                .parse::<u64>()
                .unwrap_or(0);
            (number, e.path())
        })
        .filter(|(_, p)| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("run"))
        })
        .collect();
    runs.sort();
    for (_, run) in runs {
        let mut inners: Vec<PathBuf> = std::fs::read_dir(&run)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        inners.sort();
        for inner in inners {
            let mut here = Vec::new();
            for entry in std::fs::read_dir(&inner).into_iter().flatten().flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if path.is_file() && wanted(&name) {
                    here.push(path);
                } else if path.is_dir() && name.eq_ignore_ascii_case("crash") {
                    here.extend(
                        std::fs::read_dir(&path)
                            .into_iter()
                            .flatten()
                            .flatten()
                            .map(|e| e.path())
                            .filter(|p| p.is_file()),
                    );
                }
            }
            here.sort();
            files.extend(here);
        }
    }
    files
}

/// A file's text, hidden of keys, the last [`FILE_MAX`] bytes of it when it is longer; what cannot be read says so.
fn read_hidden(path: &Path) -> String {
    use std::io::{Read, Seek, SeekFrom};
    let read = || -> std::io::Result<String> {
        let mut file = std::fs::File::open(path)?;
        let len = file.metadata()?.len();
        let mut note = String::new();
        if len > FILE_MAX {
            file.seek(SeekFrom::Start(len - FILE_MAX))?;
            note = format!("[the first {} bytes are left out]\n", len - FILE_MAX);
        }
        let mut bytes = Vec::new();
        file.take(FILE_MAX).read_to_end(&mut bytes)?;
        Ok(note + &String::from_utf8_lossy(&bytes))
    };
    match read() {
        Ok(text) => redact_log(&text, None),
        Err(e) => format!("[could not be read: {e}]\n"),
    }
}

/// The whole text of the export: the Toolbox's lines, then each file of each sweep folder in `out_dirs` under a heading
/// with its path below the folder's parent (`2026-12-08T203256Z/run1/soak/log.jsonl`). Every part is hidden of keys.
pub fn export_text(lines: &[LogLine], out_dirs: &[PathBuf]) -> String {
    let mut text = String::from("Raul's Toolbox, stability test log\n\n=== Toolbox log\n");
    text.push_str(&redact_log(&toolbox_text(lines), None));
    for out in out_dirs {
        let base = out.parent().unwrap_or(out);
        for file in files_under(out) {
            let name = file.strip_prefix(base).unwrap_or(&file);
            let _ = write!(
                text,
                "\n=== {}\n",
                name.to_string_lossy().replace('\\', "/")
            );
            let body = read_hidden(&file);
            text.push_str(&body);
            if !body.ends_with('\n') {
                text.push('\n');
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn the_export_has_the_toolbox_lines_and_every_start_with_keys_hidden() {
        let dir = nvdata_testkit::TempDir::new("log-export");
        let out = dir.path().join("2026-12-08T203256Z");
        put(&out.join("sweep.md"), "# Sweep\n");
        put(
            &out.join("run1/soak/log.jsonl"),
            "{\"ts\":\"2026-12-08T20:32:57.210Z\",\"message\":\"apikey: SECRETKEY1 here\"}\n",
        );
        put(
            &out.join("run1/soak/run.log"),
            "run one\npassword=hunter2\n",
        );
        put(&out.join("run2/soak/log.log"), "second start");
        put(
            &out.join("run10/soak/summary.json"),
            "{\"token\":\"tok-1\"}",
        );
        put(&out.join("run1/soak/crash/crash-1.txt"), "crashed here");
        put(&out.join("run1/soak/game/Data/big.esm"), "game data");
        put(&out.join("run1/soak/xdg/state/x.log"), "xdg");
        put(&out.join("run1/soak/notes.txt"), "not wanted");
        let lines = [
            LogLine::new(Level::Info, "21:32:57", "Stability test started", "5 mods"),
            LogLine::new(Level::Error, "21:34:52", "Stopped in Freeside", "a\nb"),
        ];
        let text = export_text(&lines, std::slice::from_ref(&out));
        assert!(
            text.contains("21:32:57 info    Stability test started\n    5 mods\n"),
            "{text}"
        );
        assert!(text.contains("21:34:52 error   Stopped in Freeside\n    a\n    b\n"));
        let at = |h: &str| {
            text.find(&format!("=== {h}\n"))
                .unwrap_or_else(|| panic!("{h} in {text}"))
        };
        let order = [
            "Toolbox log",
            "2026-12-08T203256Z/sweep.md",
            "2026-12-08T203256Z/run1/soak/crash/crash-1.txt",
            "2026-12-08T203256Z/run1/soak/log.jsonl",
            "2026-12-08T203256Z/run1/soak/run.log",
            "2026-12-08T203256Z/run2/soak/log.log",
            "2026-12-08T203256Z/run10/soak/summary.json",
        ];
        assert!(order.windows(2).all(|w| at(w[0]) < at(w[1])), "{text}");
        for gone in [
            "SECRETKEY1",
            "hunter2",
            "tok-1",
            "game data",
            "xdg",
            "not wanted",
        ] {
            assert!(!text.contains(gone), "{gone} in {text}");
        }
        assert!(text.contains("[redacted]") && text.contains("second start\n"));
    }

    #[test]
    fn a_run_without_folders_exports_the_toolbox_lines_alone() {
        let text = export_text(&[LogLine::new(Level::Warning, "10:00:00", "x", "")], &[]);
        assert!(text.contains("10:00:00 warning x\n"));
        assert!(!text.contains("run1"));
        let missing = PathBuf::from("/nowhere/at/all/2026");
        assert!(files_under(&missing).is_empty());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named_not_skipped() {
        assert!(read_hidden(Path::new("/nowhere/log.jsonl")).starts_with("[could not be read"));
    }
}
