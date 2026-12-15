// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The failure log: every command of the window that did not succeed is appended to `logs/failures.log` in the
//! configuration folder, with what is needed to read it later or attach it to a bug report: the time, the command and
//! its arguments (keys and tokens hidden), the exit code, the whole of standard error, the last lines of standard
//! output, and the profile, Instance and versions. The log rotates, so it stays small. A collection install (its own
//! document, or the one `modlist fill` ends with) is summed up first: the count of each result, and every Mod that did
//! not go in with why, which the last lines alone cut off.

use crate::exec::Output;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The folder of the log inside the configuration folder.
const FOLDER: &str = "logs";
/// The name of the log.
pub const FILE_NAME: &str = "failures.log";
/// Past this size the log is moved aside (`failures.log.1`, replacing the one before) and a new one starts, so the two
/// files together stay under twice this.
pub const MAX_BYTES: u64 = 256 * 1024;
/// How many of the last lines of standard output an entry keeps.
const STDOUT_LINES: usize = 20;
/// What stands in the place of a secret.
const HIDDEN: &str = "<hidden>";
/// The options whose next word is a secret.
const SECRET_OPTIONS: &[&str] = &[
    "--key",
    "--api-key",
    "--nexus-key",
    "--token",
    "--password",
    "--secret",
];

/// The log the last failure was written to, which is what a dialog opens.
static LAST: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The log file for configuration folder `folder`.
#[must_use]
pub fn path_in(folder: &Path) -> PathBuf {
    folder.join(FOLDER).join(FILE_NAME)
}

/// The log a failure was last written to, else the person's own log; `None` when there is no configuration folder.
#[must_use]
pub fn path() -> Option<PathBuf> {
    let last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    last.or_else(|| raul_core::config::folder().map(|f| path_in(&f)))
}

/// Names the log the window opens, for a window whose configuration folder is not the person's own.
pub fn set_path(path: Option<PathBuf>) {
    *LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = path;
}

/// `args` with the word after a secret option, and the value of `--option=value` for one, hidden.
#[must_use]
pub fn hide_secrets(args: &[String]) -> Vec<String> {
    let mut hide_next = false;
    args.iter()
        .map(|a| {
            if std::mem::take(&mut hide_next) {
                return HIDDEN.to_owned();
            }
            if SECRET_OPTIONS.contains(&a.as_str()) {
                hide_next = true;
            }
            match a.split_once('=') {
                Some((name, _)) if SECRET_OPTIONS.contains(&name) => format!("{name}={HIDDEN}"),
                _ => a.clone(),
            }
        })
        .collect()
}

/// The word after `option` in `args`.
fn value_of<'a>(args: &'a [String], option: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == option)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// The summary of a collection install in `stdout`: how many steps ended each way, then each step that did not go in,
/// with its result and why. `None` when `stdout` holds no such document.
#[must_use]
pub fn install_summary(stdout: &str) -> Option<String> {
    use serde_json::Value;
    let stdout = &raul_ui_model::events::without_install_stream(stdout);
    let whole = serde_json::from_str::<Value>(stdout.trim()).ok();
    let doc = whole
        .filter(|v| v.get("steps").is_some())
        .or_else(|| {
            stdout
                .lines()
                .rev()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find_map(|v| v.get("install").cloned())
        })
        .filter(|v| v.get("steps").is_some())?;
    let steps = doc.get("steps")?.as_array()?;
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut left = String::new();
    for step in steps {
        let result = step
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        *counts.entry(result.to_owned()).or_insert(0) += 1;
        if result != "installed" && result != "would-install" {
            let name = step.get("name").and_then(Value::as_str).unwrap_or("?");
            let why = step
                .get("why")
                .and_then(Value::as_str)
                .unwrap_or("no reason given");
            let _ = writeln!(left, "  {name}: {result}: {why}");
        }
    }
    let counted: Vec<String> = counts.iter().map(|(r, n)| format!("{r} {n}")).collect();
    Some(format!(
        "summary: {}
{left}",
        counted.join(", ")
    ))
}

/// The text of one entry: `when` is the time line, `args` the command line as it was run.
#[must_use]
pub fn entry(when: &str, args: &[String], out: &Output) -> String {
    use std::fmt::Write as _;
    let code = out
        .code
        .map_or_else(|| "none (stopped)".to_owned(), |c| c.to_string());
    let tail: Vec<&str> = {
        let mut lines: Vec<&str> = out.stdout.lines().rev().take(STDOUT_LINES).collect();
        lines.reverse();
        lines
    };
    let mut text = format!(
        "=== {when}\ncommand: raul {}\n",
        hide_secrets(args).join(" ")
    );
    let _ = writeln!(text, "exit code: {code}");
    let _ = write!(
        text,
        "profile: {}\ninstance: {}\n",
        value_of(args, "--profile").unwrap_or("-"),
        value_of(args, "--instance").unwrap_or("-")
    );
    let _ = writeln!(
        text,
        "versions: raul-ui-service {}, {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    text.push_str("stderr:\n");
    for line in out.stderr.lines() {
        let _ = writeln!(text, "  {line}");
    }
    if let Some(summary) = install_summary(&out.stdout) {
        text.push_str(&summary);
    }
    let _ = writeln!(text, "stdout (last {} lines):", tail.len());
    for line in tail {
        let _ = writeln!(text, "  {line}");
    }
    text.push('\n');
    text
}

/// The UTC time of `secs` since the epoch as `YYYY-MM-DD HH:MM:SS UTC`.
#[must_use]
pub fn utc(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = secs % 86_400;
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Appends `text` to the log at `file`, moving the log aside first when it is past [`MAX_BYTES`].
///
/// # Errors
/// What the file system said; a caller that only logs ignores it.
pub fn append(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if std::fs::metadata(file).is_ok_and(|m| m.len() >= MAX_BYTES) {
        let mut aside = file.as_os_str().to_owned();
        aside.push(".1");
        std::fs::rename(file, aside)?;
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?;
    f.write_all(text.as_bytes())
}

/// Writes the failure of `raul <args>` that ended as `out` to the log in `folder`, and remembers the log for the
/// dialog. A run that succeeded writes nothing; a log that cannot be written is left alone, since a failure must not
/// fail again for it.
pub fn record(folder: Option<&Path>, args: &[String], out: &Output) {
    if out.code == Some(0) {
        return;
    }
    let Some(folder) = folder else { return };
    let file = path_in(folder);
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if append(&file, &entry(&utc(secs), args, out)).is_ok() {
        set_path(Some(file));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: &[&str]) -> Vec<String> {
        w.iter().map(|s| (*s).to_owned()).collect()
    }

    fn failed(stderr: &str) -> Output {
        Output {
            code: Some(1),
            stdout: (1..=30).fold(String::new(), |mut all, n| {
                let _ = writeln!(all, "out {n}");
                all
            }),
            stderr: stderr.to_owned(),
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("raul-failure-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn keys_and_tokens_are_hidden_in_both_forms() {
        let shown = hide_secrets(&words(&[
            "nexus",
            "set",
            "--key",
            "abc123",
            "--token=xyz",
            "x",
        ]));
        assert_eq!(
            shown,
            words(&[
                "nexus",
                "set",
                "--key",
                HIDDEN,
                &format!("--token={HIDDEN}"),
                "x"
            ])
        );
    }

    #[test]
    fn an_entry_has_the_command_code_context_whole_stderr_and_last_stdout_lines() {
        let args = words(&[
            "modlist",
            "fill",
            "tiny",
            "--instance",
            "/i",
            "--profile",
            "P",
            "--key",
            "sekrit",
        ]);
        let text = entry("T", &args, &failed("first\nsecond\n"));
        assert!(
            text.contains(
                "command: raul modlist fill tiny --instance /i --profile P --key <hidden>"
            ),
            "{text}"
        );
        assert!(!text.contains("sekrit"));
        assert!(
            text.contains("exit code: 1")
                && text.contains("profile: P")
                && text.contains("instance: /i")
        );
        assert!(text.contains("versions: raul-ui-service"));
        assert!(text.contains("  first\n  second\n"));
        assert!(
            text.contains("  out 30\n")
                && text.contains("  out 11\n")
                && !text.contains("  out 10\n")
        );
        assert!(
            entry(
                "T",
                &[],
                &Output {
                    code: None,
                    stdout: String::new(),
                    stderr: String::new()
                }
            )
            .contains("exit code: none (stopped)")
        );
    }

    #[test]
    fn the_time_is_read_as_utc() {
        assert_eq!(utc(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc(951_782_400 + 3661), "2000-02-29 01:01:01 UTC");
    }

    #[test]
    fn a_failure_is_appended_and_a_success_is_not() {
        let d = scratch("append");
        record(
            Some(&d),
            &words(&["a"]),
            &Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            },
        );
        assert!(!path_in(&d).exists());
        record(Some(&d), &words(&["a"]), &failed("boom"));
        record(Some(&d), &words(&["b"]), &failed("bang"));
        let log = std::fs::read_to_string(path_in(&d)).unwrap();
        assert!(log.contains("raul a") && log.contains("raul b") && log.contains("boom"));
        record(None, &words(&["c"]), &failed("x"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_log_rotates_when_it_is_large() {
        let d = scratch("rotate");
        let file = path_in(&d);
        append(&file, &"x".repeat(usize::try_from(MAX_BYTES).unwrap())).unwrap();
        append(&file, "new\n").unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "new\n");
        assert!(file.with_file_name("failures.log.1").exists());
        append(&file, &"y".repeat(usize::try_from(MAX_BYTES).unwrap())).unwrap();
        append(&file, "newer").unwrap();
        let aside = std::fs::read_to_string(file.with_file_name("failures.log.1")).unwrap();
        assert!(aside.starts_with("new") && !aside.contains('x'));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_collection_install_is_summed_up_with_every_mod_that_did_not_go_in() {
        let doc = r#"{"list":"b","steps":[
          {"name":"A","result":"installed","why":null},
          {"name":"B","result":"needs-answers","why":"its installer asks questions"},
          {"name":"C","result":"failed","why":"the archive is damaged"}]}"#;
        let summary = install_summary(doc).unwrap();
        assert!(
            summary.starts_with("summary: failed 1, installed 1, needs-answers 1\n"),
            "{summary}"
        );
        assert!(summary.contains("  B: needs-answers: its installer asks questions\n"));
        assert!(summary.contains("  C: failed: the archive is damaged\n"));
        assert!(!summary.contains("  A:"));
        let fill = format!(
            "{{\"stream\":\"modlist-fill\",\"event\":\"start\"}}\n{{\"stream\":\"modlist-fill\",\"event\":\"done\",\"install\":{}}}\n",
            doc.replace('\n', "")
        );
        assert!(install_summary(&fill).is_some_and(|s| s.contains("C: failed")));
        assert_eq!(install_summary("plain words"), None);
        let out = Output {
            code: Some(4),
            stdout: doc.to_owned(),
            stderr: String::new(),
        };
        let e = entry("now", &words(&["modlist", "install", "b"]), &out);
        assert!(e.find("summary:").unwrap() < e.find("stdout (last").unwrap());
    }
}
