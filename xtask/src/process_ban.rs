// SPDX-License-Identifier: GPL-3.0-only

//! The process ban, checked by `cargo xtask lint`.
//!
//! nvmod-rs banned `std::process::Command::new` outside `nvmod-runner` with a clippy
//! `disallowed-methods` entry (ADR-0005: every subprocess goes through the runner). Here the
//! rule is: **a process is started only through `nvbase-process`**, and through `nvmod-runner`
//! until that crate is merged into it. It is an `xtask` rule and not a root `clippy.toml`
//! because a rule with an accept list can hold today's uses and refuse new ones; clippy can
//! only allow or refuse a whole path.
//!
//! What is read: the Rust files in `crates/<crate>/src/` and `engine/crates/<crate>/src/` of
//! every crate except the two allowed ones. Not read: `tests/`, `benches/` and `examples/`
//! folders (they are not under `src/`), files named `tests.rs` or `*_tests.rs`, everything from
//! a `#[cfg(test)]` line that is followed by `mod` to the end of the file, and comment lines.
//! `xtask` itself, build scripts (`build.rs`) and `scripts/` are out of scope: they run on the
//! developer's machine and in CI, and ship nowhere.
//!
//! What is refused: a line that names `process::Command` (`std::process::Command`,
//! `use std::process::Command`, `process::Command::new`), a `use std::process::{..}` import
//! that brings `Command` in, `tokio::process`, and `Command::new` in a file that has brought
//! the std `Command` in (so `clap::Command::new` is not a hit). What it cannot see: a
//! `Command` reached through a macro, a re-export from another crate or a type alias; those
//! need a review, and the clippy ban would not see them either.
//!
//! Today's offending files are listed, with a date and the count of offending lines per file,
//! in `xtask/process-uses.tsv`. The rule accepts exactly that list: a new file, a higher count,
//! or a listed file that is clean now or has fewer lines fails, so the list only shrinks.

use std::collections::BTreeMap;
use std::path::Path;

use crate::provenance_rows::is_iso_date;

/// The dated, counted list of files that start a process today.
const ACCEPT_FILE: &str = "xtask/process-uses.tsv";

/// The crates that may start a process.
/// `raul-runner` is the old toolbox's copy of `nvmod-runner`; both go away when they are merged into
/// `nvbase-process`.
const ALLOWED_CRATES: [&str; 3] = ["nvbase-process", "nvmod-runner", "raul-runner"];

/// The crate of a file the rule reads, or `None` for a file it does not read.
fn source_crate(path: &str) -> Option<&str> {
    let rest = path
        .strip_prefix("engine/crates/")
        .or_else(|| path.strip_prefix("crates/"))?;
    let (krate, below) = rest.split_once('/')?;
    let below = below.strip_prefix("src/")?;
    if Path::new(path).extension().is_none_or(|e| e != "rs") {
        return None;
    }
    let name = below.rsplit('/').next().unwrap_or(below);
    if name == "tests.rs" || name.ends_with("_tests.rs") {
        return None;
    }
    Some(krate)
}

/// The lines of a file that count: up to a `#[cfg(test)]` module.
fn shipped_lines(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let mut kept = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim() == "#[cfg(test)]"
            && lines[index + 1..]
                .iter()
                .map(|next| next.trim())
                .find(|next| !next.is_empty() && !next.starts_with("#["))
                .is_some_and(|next| next.starts_with("mod ") || next.starts_with("pub mod "))
        {
            break;
        }
        kept.push(*line);
    }
    kept
}

/// Whether the `use` statement that starts at `lines[at]` brings `Command` in from
/// `std::process` by a brace list.
fn brace_import_has_command(lines: &[&str], at: usize) -> bool {
    let mut statement = String::new();
    for line in &lines[at..] {
        statement.push_str(line);
        statement.push(' ');
        if line.contains(';') {
            break;
        }
    }
    statement.split_once("process::{").is_some_and(|(_, list)| {
        list.split('}')
            .next()
            .unwrap_or("")
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == "Command")
    })
}

/// Whether a line holds `needle` as whole path words: not the tail of a longer name
/// (`nvbase_process::Command`) and not the head of one (`Command::newer`, `CommandLine`).
fn names(line: &str, needle: &str) -> bool {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(needle).any(|(at, _)| {
        !word(line[..at].chars().next_back()) && !word(line[at + needle.len()..].chars().next())
    })
}

/// The number of lines of a file's text that start a process by the std or tokio types.
#[must_use]
pub fn count_uses(text: &str) -> usize {
    let lines = shipped_lines(text);
    let code = |line: &str| !line.trim_start().starts_with("//");
    let mut hits = vec![false; lines.len()];
    let mut std_command = false;
    for (index, line) in lines.iter().enumerate() {
        if !code(line) {
            continue;
        }
        let std = names(line, "process::Command");
        let braced = line.contains("use ")
            && line.contains("process::{")
            && brace_import_has_command(&lines, index);
        if std || braced || names(line, "tokio::process") {
            hits[index] = true;
        }
        std_command |= std || braced;
    }
    if std_command {
        for (index, line) in lines.iter().enumerate() {
            if code(line) && names(line, "Command::new") {
                hits[index] = true;
            }
        }
    }
    hits.into_iter().filter(|hit| *hit).count()
}

/// The offending files of a set of `(path, text)` pairs, with the count of lines each.
#[must_use]
pub fn offenders(files: &[(String, String)]) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for (path, text) in files {
        let Some(krate) = source_crate(path) else {
            continue;
        };
        if ALLOWED_CRATES.contains(&krate) {
            continue;
        }
        let count = count_uses(text);
        if count > 0 {
            found.insert(path.clone(), count);
        }
    }
    found
}

/// Reads the accept list: `path TAB count` per line, with a `# Dated:` and a `# Count:` line
/// (the number of files).
fn read_accepted(text: Option<&str>, out: &mut Vec<String>) -> BTreeMap<String, usize> {
    let mut accepted = BTreeMap::new();
    let Some(text) = text else {
        out.push(format!("{ACCEPT_FILE}: missing"));
        return accepted;
    };
    let (mut date, mut count) = (None, None);
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            let comment = comment.trim();
            if let Some(value) = comment.strip_prefix("Dated:") {
                date = Some(value.trim().to_owned());
            } else if let Some(value) = comment.strip_prefix("Count:") {
                count = value.trim().parse::<usize>().ok();
            }
            continue;
        }
        let parsed = line
            .split_once('\t')
            .and_then(|(path, n)| Some((path, n.trim().parse::<usize>().ok()?)));
        match parsed {
            Some((path, n)) if n > 0 => {
                if accepted.insert(path.to_owned(), n).is_some() {
                    out.push(format!(
                        "{ACCEPT_FILE}:{}: `{path}` is listed twice",
                        index + 1
                    ));
                }
            }
            _ => out.push(format!(
                "{ACCEPT_FILE}:{}: expected `<path> TAB <count above zero>`",
                index + 1
            )),
        }
    }
    if !date.as_deref().is_some_and(is_iso_date) {
        out.push(format!("{ACCEPT_FILE}: needs a `# Dated: YYYY-MM-DD` line"));
    }
    if count != Some(accepted.len()) {
        out.push(format!(
            "{ACCEPT_FILE}: the `# Count:` line says {count:?} but {} files are listed",
            accepted.len()
        ));
    }
    accepted
}

/// Compares the offending files with the accept list.
#[must_use]
pub fn check(files: &[(String, String)], accept: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    let accepted = read_accepted(accept, &mut out);
    let found = offenders(files);
    for (path, count) in &found {
        match accepted.get(path) {
            None => out.push(format!(
                "{path}: {count} line(s) start a process; only `nvbase-process` may (and \
                 `nvmod-runner` and `raul-runner` until they are merged into it). Go through `nvbase_process`"
            )),
            Some(listed) if count > listed => out.push(format!(
                "{path}: {count} lines start a process, {ACCEPT_FILE} accepts {listed}; go \
                 through `nvbase_process`"
            )),
            Some(listed) if count < listed => out.push(format!(
                "{ACCEPT_FILE}: `{path}` has {count} such line(s) now, the list says {listed}; \
                 lower it"
            )),
            Some(_) => {}
        }
    }
    for path in accepted.keys().filter(|path| !found.contains_key(*path)) {
        out.push(format!(
            "{ACCEPT_FILE}: lists `{path}`, which starts no process now or is no longer read; \
             remove the line"
        ));
    }
    out
}

/// Reads the tracked sources and the accept list and checks them.
#[must_use]
pub fn check_tracked(root: &Path, tracked: &[String]) -> Vec<String> {
    let files: Vec<(String, String)> = tracked
        .iter()
        .filter(|path| source_crate(path).is_some())
        .filter_map(|path| Some((path.clone(), std::fs::read_to_string(root.join(path)).ok()?)))
        .collect();
    let accept = std::fs::read_to_string(root.join(ACCEPT_FILE)).ok();
    check(&files, accept.as_deref())
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use super::*;

    const BAD: &str = "use std::process::Command;\n";

    fn file(path: &str, text: &str) -> (String, String) {
        (path.to_owned(), text.to_owned())
    }

    fn list(rows: &[(&str, usize)]) -> String {
        let mut text = format!("# Dated: 2026-12-14\n# Count: {}\n", rows.len());
        for (path, count) in rows {
            let _ = writeln!(text, "{path}\t{count}");
        }
        text
    }

    #[test]
    fn a_std_command_in_a_source_file_is_counted_by_line() {
        let text = "use std::process::Command;\nfn run() {\n    Command::new(\"x\");\n}\n";
        assert_eq!(count_uses(text), 2);
        assert_eq!(
            count_uses("fn a() { std::process::Command::new(\"x\"); }\n"),
            1
        );
    }

    #[test]
    fn a_brace_import_that_brings_command_in_counts() {
        let text = "use std::process::{self, Command};\nfn a() { Command::new(\"x\"); }\n";
        assert_eq!(count_uses(text), 2);
        let multi = "use std::process::{\n    Child,\n    Command,\n};\n";
        assert_eq!(count_uses(multi), 1);
        assert_eq!(count_uses("use std::process::{ExitCode, Stdio};\n"), 0);
    }

    #[test]
    fn a_longer_name_is_not_a_hit() {
        assert_eq!(count_uses("use nvbase_process::CommandLine;\n"), 0);
        assert_eq!(count_uses("use nvbase_process::Command;\n"), 0);
        assert_eq!(count_uses("use std::process::CommandExt;\n"), 0);
    }

    #[test]
    fn tokio_process_counts() {
        assert_eq!(count_uses("use tokio::process::Command;\n"), 1);
    }

    #[test]
    fn another_commands_new_is_not_a_hit() {
        let text = "use clap::Command;\nfn a() -> Command { Command::new(\"app\") }\n";
        assert_eq!(count_uses(text), 0);
    }

    #[test]
    fn comments_and_the_test_module_are_not_read() {
        let text = "// std::process::Command is banned\nfn a() {}\n#[cfg(test)]\nmod tests {\n    use std::process::Command;\n}\n";
        assert_eq!(count_uses(text), 0);
        let after_attr =
            "#[cfg(test)]\n#[allow(dead_code)]\nmod t {\n use std::process::Command;\n}\n";
        assert_eq!(count_uses(after_attr), 0);
        // `#[cfg(test)]` on a function does not end the reading.
        let on_fn = "#[cfg(test)]\nfn helper() {}\nuse std::process::Command;\n";
        assert_eq!(count_uses(on_fn), 1);
    }

    #[test]
    fn only_src_files_of_other_crates_are_read() {
        let files = [
            file("crates/made-up/src/lib.rs", BAD),
            file("engine/crates/made-up-engine/src/a/b.rs", BAD),
            file("crates/made-up/tests/it.rs", BAD),
            file("crates/made-up/benches/b.rs", BAD),
            file("crates/made-up/examples/e.rs", BAD),
            file("crates/made-up/src/tests.rs", BAD),
            file("crates/made-up/src/run_tests.rs", BAD),
            file("crates/made-up/build.rs", BAD),
            file("crates/nvbase-process/src/lib.rs", BAD),
            file("crates/nvmod-runner/src/lib.rs", BAD),
            file("xtask/src/git.rs", BAD),
            file("scripts/x.rs", BAD),
        ];
        let found = offenders(&files);
        let paths: Vec<&str> = found.keys().map(String::as_str).collect();
        assert_eq!(
            paths,
            [
                "crates/made-up/src/lib.rs",
                "engine/crates/made-up-engine/src/a/b.rs"
            ]
        );
    }

    #[test]
    fn the_accept_list_holds_exactly_today() {
        let files = [file("crates/made-up/src/lib.rs", BAD)];
        let accept = list(&[("crates/made-up/src/lib.rs", 1)]);
        assert_eq!(check(&files, Some(&accept)), Vec::<String>::new());
    }

    #[test]
    fn a_new_file_or_a_higher_count_is_refused() {
        let text = "use std::process::Command;\nstd::process::Command::new(\"x\");\n";
        let files = [file("crates/made-up/src/lib.rs", text)];
        let problems = check(&files, Some(&list(&[])));
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("crates/made-up/src/lib.rs"));
        assert!(problems[0].contains("nvbase_process"));
        let higher = check(&files, Some(&list(&[("crates/made-up/src/lib.rs", 1)])));
        assert!(higher.iter().any(|p| p.contains("accepts 1")));
    }

    #[test]
    fn a_stale_or_lower_listing_is_refused() {
        let files = [file("crates/made-up/src/lib.rs", BAD)];
        let lower = check(&files, Some(&list(&[("crates/made-up/src/lib.rs", 3)])));
        assert!(lower.iter().any(|p| p.contains("lower it")));
        let gone = check(&[], Some(&list(&[("crates/made-up/src/old.rs", 1)])));
        assert!(gone.iter().any(|p| p.contains("remove the line")));
    }

    #[test]
    fn the_list_needs_a_date_a_count_and_well_formed_rows() {
        let problems = check(&[], Some("crates/a/src/x.rs\t1\n"));
        assert!(problems.iter().any(|p| p.contains("Dated")));
        assert!(problems.iter().any(|p| p.contains("Count")));
        let bad = check(&[], Some("# Dated: 2026-12-14\n# Count: 0\nno tab here\n"));
        assert!(bad.iter().any(|p| p.contains("expected")));
        assert!(check(&[], None).iter().any(|p| p.contains("missing")));
    }
}
