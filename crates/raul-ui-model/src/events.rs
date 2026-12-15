// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The `raul-events` v1 stream (`contracts/raul-events.v1.json`): what a driver command such as `raul ttw --json`
//! prints, one JSON object per line, and how each line becomes an event of the job table.
//!
//! Every line carries `schema_version`, `contract`, `seq` (from 1), `command` and `event`. A command that is refused
//! before it starts prints only `result` and `finished`; `finished` is always the last line and its `exit_code` is
//! the process's.

use crate::error::ExitClass;
use crate::job::{JobEvent, JobId, Outcome};
use serde::Deserialize;

/// The contract name.
pub const CONTRACT: &str = "raul-events";
/// The version this build reads.
pub const VERSION: u32 = 1;

/// How a driver command ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Done (exit code 0). For a dry run: everything checked, nothing written.
    Success,
    /// Refused before anything was written (exit code 2).
    Refused,
    /// The Component refused the input as one it does not support (exit code 2); nothing was written.
    Unsupported,
    /// The program could not be verified against its checksum (exit code 3); it was not started.
    Unverifiable,
    /// A step failed (exit code 4); the Instance is as it was.
    Failed,
    /// Cancelled (exit code 4); the Instance is as it was, and `--resume` continues.
    Cancelled,
}

impl Status {
    /// The job outcome it is; `dry_run` turns a success into [`Outcome::DryRun`].
    pub fn outcome(self, dry_run: bool) -> Outcome {
        match self {
            Status::Success if dry_run => Outcome::DryRun,
            Status::Success => Outcome::Completed,
            Status::Refused | Status::Unsupported | Status::Unverifiable => Outcome::Refused,
            // The driver leaves the Instance as it was on both, so nothing is left to clean up.
            Status::Failed => Outcome::RolledBack,
            Status::Cancelled => Outcome::Cancelled,
        }
    }
}

/// The Component program a driver runs.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ToolInfo {
    /// Its name, such as `ttwright`.
    pub name: String,
    /// The file that ran.
    pub path: String,
    /// Its SHA-256.
    pub sha256: String,
    /// Its version as it reported it; `None` before it ran.
    pub version: Option<String>,
}

/// One event of the stream.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// The checks passed and the Component program is about to start.
    Started {
        /// Nothing is written.
        dry_run: bool,
        /// The run continues an interrupted one.
        resume: bool,
        /// The Instance.
        instance: String,
        /// The Profile that gets the result.
        profile: String,
        /// The program that runs.
        tool: ToolInfo,
    },
    /// A phase of the work began.
    Phase {
        /// The phase.
        phase: String,
    },
    /// Progress within a phase.
    Progress {
        /// The phase.
        phase: String,
        /// Items done.
        done: u64,
        /// Items in all; 0 when not known yet.
        of: u64,
        /// What is being worked on.
        message: Option<String>,
        /// The minutes the run still needs, when the Component estimates them.
        #[serde(default)]
        minutes_left: Option<u64>,
    },
    /// Something did not go as planned, but the run goes on.
    Warning {
        /// For people.
        message: String,
    },
    /// The command's result document, such as a `raul-ttw-result`.
    Result {
        /// The document.
        result: serde_json::Value,
    },
    /// The run ended; always the last line.
    Finished {
        /// How it ended.
        status: Status,
        /// The exit code of `raul`.
        exit_code: u8,
        /// The stable error code of the result, unless the status is `success`.
        code: Option<String>,
        /// For people.
        message: Option<String>,
        /// `--resume` continues the run.
        resumable: bool,
        /// Whether the Instance was changed.
        changed: bool,
    },
}

/// One line of the stream.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Line {
    /// The version of the stream.
    pub schema_version: u32,
    /// Always [`CONTRACT`].
    pub contract: String,
    /// The order of the line, from 1.
    pub seq: u64,
    /// The command, such as `ttw`.
    pub command: String,
    /// The event.
    #[serde(flatten)]
    pub event: Event,
}

/// Why a line is not one this build reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// Not JSON, or not a `raul-events` line.
    NotAnEvent,
    /// A `raul-events` line of a newer version than this build reads.
    Newer(u32),
    /// A `raul-events` line whose event this build does not know or cannot read.
    Unreadable(String),
}

/// Parses one line of the stream.
///
/// # Errors
/// [`LineError::NotAnEvent`] for anything that is not a `raul-events` line (setup's own stream, a log line),
/// [`LineError::Newer`] for a newer version, and [`LineError::Unreadable`] for a line of this version that does
/// not match it.
pub fn parse_line(text: &str) -> Result<Line, LineError> {
    let value: serde_json::Value =
        serde_json::from_str(text.trim()).map_err(|_| LineError::NotAnEvent)?;
    if value.get("contract").and_then(serde_json::Value::as_str) != Some(CONTRACT) {
        return Err(LineError::NotAnEvent);
    }
    let version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| LineError::Unreadable("no schema_version".into()))?;
    if version > u64::from(VERSION) {
        return Err(LineError::Newer(u32::try_from(version).unwrap_or(u32::MAX)));
    }
    serde_json::from_value(value).map_err(|e| LineError::Unreadable(e.to_string()))
}

/// The job event a line becomes, if any (a `result` is read by the caller, not shown). A `started` line counts as
/// writing unless it is a dry run; whoever runs the command narrows that with [`JobEvent::of_command`].
pub fn to_job_event(id: JobId, line: &Line, dry_run: bool) -> Option<JobEvent> {
    let seq = line.seq;
    match &line.event {
        Event::Started { dry_run, .. } => Some(JobEvent::Started {
            id,
            op: line.command.clone(),
            writes: !dry_run,
            cancellable: !dry_run,
        }),
        Event::Phase { phase } => Some(JobEvent::Progress {
            id,
            seq,
            phase: phase.clone(),
            done: 0,
            total: None,
            message: None,
            minutes_left: None,
        }),
        Event::Progress {
            phase,
            done,
            of,
            message,
            minutes_left,
        } => Some(JobEvent::Progress {
            id,
            seq,
            phase: phase.clone(),
            done: *done,
            total: (*of > 0).then_some(*of),
            message: message.clone(),
            minutes_left: *minutes_left,
        }),
        Event::Warning { message } => Some(JobEvent::Log {
            id,
            seq,
            line: format!("warning: {message}"),
        }),
        Event::Result { .. } => None,
        Event::Finished {
            status, exit_code, ..
        } => Some(JobEvent::Finished {
            id,
            seq,
            outcome: status.outcome(dry_run),
            exit: ExitClass::from_code(i64::from(*exit_code)),
        }),
    }
}

/// The `stream` tag of the lines `raul modlist install --json --progress` prints as each Mod begins and ends.
pub const INSTALL_STREAM: &str = "modlist-install";

/// One line of `raul modlist install --json --progress` as a job event: the step is the Mod that begins, "Installing
/// <mod> (i of N)", the count is the Mods that ended, and the counts so far go to the job's tally, so the bar is
/// drawn in segments as a download's is.
pub fn install_job_event(id: JobId, text: &str) -> Option<JobEvent> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    if v.get("stream").and_then(serde_json::Value::as_str) != Some(INSTALL_STREAM) {
        return None;
    }
    let seq = v.get("seq")?.as_u64()?;
    let number = |key: &str| v.get(key).and_then(serde_json::Value::as_u64).unwrap_or(0);
    let name = v
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let (installed, skipped, failed, of) = (
        number("installed"),
        number("skipped"),
        number("failed"),
        number("of"),
    );
    Some(JobEvent::Progress {
        id,
        seq,
        phase: format!("Installing {name} ({} of {of})", number("index")),
        done: installed + skipped + failed,
        total: Some(of).filter(|n| *n > 0),
        message: Some(format!(
            "{} {installed} {skipped} {failed} 0 {of}",
            crate::job::TALLY_PREFIX
        )),
        minutes_left: None,
    })
}

/// `stdout` without the progress lines of `raul modlist install --json --progress`: the run's own document.
pub fn without_install_stream(stdout: &str) -> String {
    stdout
        .lines()
        .filter(|l| {
            serde_json::from_str::<serde_json::Value>(l.trim())
                .ok()
                .and_then(|v| {
                    v.get("stream")
                        .and_then(|s| s.as_str())
                        .map(|s| s == INSTALL_STREAM)
                })
                != Some(true)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `stream` tag of the lines `raul modlist fill --json` prints (ADR-0027).
pub const FILL_STREAM: &str = "modlist-fill";

/// What a download's job says before its first line comes.
pub const FILL_STARTING: &str = "Starting…";

/// A size in words: `12.3 MB`.
#[must_use]
pub fn bytes_words(b: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    #[allow(clippy::cast_precision_loss)]
    let mut v = b as f64;
    let mut unit = 0;
    while v >= 1024.0 && unit < UNITS.len() - 1 {
        v /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{b} B")
    } else {
        format!("{v:.1} {}", UNITS[unit])
    }
}

/// The `progress` line of a fill: the file being fetched or finished, as one progress event.
fn fill_progress(id: JobId, seq: u64, v: &serde_json::Value) -> JobEvent {
    let text_of = |key: &str| {
        v.get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let number = |key: &str| v.get(key).and_then(serde_json::Value::as_u64);
    let file = text_of("file").unwrap_or_default();
    let fetching = text_of("phase").as_deref() == Some("fetching");
    let verb = if fetching {
        "Downloading"
    } else {
        "Downloaded"
    };
    let n = if fetching {
        number("index")
    } else {
        number("finished")
    }
    .unwrap_or(0);
    let size = number("size")
        .filter(|b| *b > 0)
        .map_or_else(String::new, |b| format!(" · {}", bytes_words(b)));
    JobEvent::Progress {
        id,
        seq,
        phase: format!("{verb} {file} · {n} of {}{size}", number("of").unwrap_or(0)),
        done: number("finished").unwrap_or(0),
        total: number("of").filter(|n| *n > 0),
        message: Some(match (text_of("phase").as_deref(), text_of("mod")) {
            (Some("fetching"), _) => format!("Fetching {file}"),
            (_, Some(who)) if !who.is_empty() => {
                format!("{}{who}", crate::job::LANDED_PREFIX)
            }
            _ => format!("Done with {file}"),
        }),
        minutes_left: None,
    }
}

/// One line of `raul modlist fill --json` as a job event: a `progress` line moves the count of files, the others
/// are log lines. The `done` line is no event of its own: the job ends with the command's exit code.
pub fn fill_job_event(id: JobId, text: &str) -> Option<JobEvent> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    if v.get("stream").and_then(serde_json::Value::as_str) != Some(FILL_STREAM) {
        return None;
    }
    let seq = v.get("seq")?.as_u64()?;
    let text_of = |key: &str| {
        v.get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let number = |key: &str| v.get(key).and_then(serde_json::Value::as_u64);
    let file = text_of("file").unwrap_or_default();
    let log = |line: String| JobEvent::Log { id, seq, line };
    Some(match text_of("event")?.as_str() {
        "start" => JobEvent::Progress {
            id,
            seq,
            phase: FILL_STARTING.to_owned(),
            done: 0,
            total: number("to_fetch").filter(|n| *n > 0),
            message: None,
            minutes_left: None,
        },
        "lookup" => {
            let of = number("of").unwrap_or(0);
            let index = number("index").unwrap_or(0);
            JobEvent::Progress {
                id,
                seq,
                phase: format!("Looking up files on Nexus ({index} of {of})"),
                done: index.saturating_sub(1),
                total: Some(of).filter(|n| *n > 0),
                message: None,
                minutes_left: None,
            }
        }
        "in_place" => log(format!(
            "{}{}",
            crate::job::THERE_PREFIX,
            text_of("mod").unwrap_or_default()
        )),
        "tally" => log(format!(
            "{} {} {} {} {} {}",
            crate::job::TALLY_PREFIX,
            number("done").unwrap_or(0),
            number("skipped").unwrap_or(0),
            number("failed").unwrap_or(0),
            number("by_hand").unwrap_or(0),
            number("total").unwrap_or(0)
        )),
        "resolved" => log(format!(
            "chose {} for {}",
            file,
            text_of("mod").unwrap_or_default()
        )),
        "unresolved" => log(format!(
            "unresolved: {}: {}",
            text_of("mod").unwrap_or_default(),
            text_of("why").unwrap_or_default()
        )),
        "progress" => fill_progress(id, seq, &v),
        "verified" => log(format!("verified: {file}")),
        "retry" => log(format!(
            "retry {}: {file}: {}",
            number("attempt").unwrap_or(0),
            text_of("why").unwrap_or_default()
        )),
        "skipped" => log(format!("skipped: {file}")),
        "by_hand" => log(format!("by hand: {file}")),
        "failed" => log(format!(
            "failed: {file}: {}",
            text_of("why").unwrap_or_default()
        )),
        "paused" => log(format!("paused: {}", text_of("why").unwrap_or_default())),
        "stopped" => log(format!("stopped: {}", text_of("why").unwrap_or_default())),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_install_progress_line_is_the_counts_so_far_and_the_mod_that_begins() {
        let begin = r#"{"stream":"modlist-install","seq":3,"event":"mod","name":"B","index":2,"of":3,"installed":1,"skipped":0,"failed":0}"#;
        let Some(JobEvent::Progress {
            seq,
            phase,
            done,
            total,
            message,
            ..
        }) = install_job_event(JobId(1), begin)
        else {
            panic!("progress");
        };
        assert_eq!(seq, 3);
        assert_eq!(phase, "Installing B (2 of 3)");
        assert_eq!((done, total), (1, Some(3)));
        assert_eq!(message.as_deref(), Some("tally: 1 0 0 0 3"));
        let end = r#"{"stream":"modlist-install","seq":4,"event":"done","name":"B","index":2,"of":3,"installed":1,"skipped":0,"failed":1,"result":"failed"}"#;
        let mut table = crate::job::JobTable::default();
        table.apply(JobEvent::Started {
            id: JobId(1),
            op: "modlist".into(),
            writes: true,
            cancellable: true,
        });
        table.apply(install_job_event(JobId(1), end).unwrap());
        let job = table.get(JobId(1)).unwrap();
        assert_eq!(
            job.tally.map(|t| (t.done, t.failed, t.total)),
            Some((1, 1, 3))
        );
        assert!(install_job_event(JobId(1), "{}").is_none());
        let out = format!("{begin}\n{end}\n{{\n  \"steps\": []\n}}\n");
        let doc: serde_json::Value = serde_json::from_str(&without_install_stream(&out)).unwrap();
        assert!(doc.get("steps").is_some());
    }

    const LINE: &str = r#"{"schema_version":1,"contract":"raul-events","seq":6,"command":"ttw","event":"progress","phase":"assets","done":1200,"of":2400,"message":"copying"}"#;

    #[test]
    fn a_progress_line_becomes_job_progress() {
        let line = parse_line(LINE).unwrap();
        assert_eq!((line.seq, line.command.as_str()), (6, "ttw"));
        assert_eq!(
            to_job_event(JobId(3), &line, false),
            Some(JobEvent::Progress {
                id: JobId(3),
                seq: 6,
                phase: "assets".into(),
                done: 1200,
                total: Some(2400),
                message: Some("copying".into()),
                minutes_left: None,
            })
        );
    }

    #[test]
    fn a_progress_line_carries_the_minutes_left_when_it_has_them() {
        let with = LINE.replace("\"message\"", "\"minutes_left\":9,\"message\"");
        let line = parse_line(&with).unwrap();
        assert!(matches!(
            to_job_event(JobId(3), &line, false),
            Some(JobEvent::Progress {
                minutes_left: Some(9),
                ..
            })
        ));
    }

    #[test]
    fn other_lines_are_not_events_and_newer_ones_are_refused() {
        assert_eq!(parse_line("plain text"), Err(LineError::NotAnEvent));
        assert_eq!(
            parse_line(r#"{"contract":"setup","seq":1}"#),
            Err(LineError::NotAnEvent)
        );
        assert_eq!(
            parse_line(&LINE.replace("\"schema_version\":1", "\"schema_version\":2")),
            Err(LineError::Newer(2))
        );
        assert!(matches!(
            parse_line(&LINE.replace("\"progress\"", "\"teleport\"")),
            Err(LineError::Unreadable(_))
        ));
        assert_eq!(
            parse_line(&LINE.replace("\"schema_version\":1", "\"schema_version\":99999999999")),
            Err(LineError::Newer(u32::MAX))
        );
        assert!(matches!(
            parse_line(r#"{"contract":"raul-events"}"#),
            Err(LineError::Unreadable(_))
        ));
    }

    #[test]
    fn statuses_map_onto_outcomes() {
        assert_eq!(Status::Success.outcome(false), Outcome::Completed);
        assert_eq!(Status::Success.outcome(true), Outcome::DryRun);
        for s in [Status::Refused, Status::Unsupported, Status::Unverifiable] {
            assert_eq!(s.outcome(false), Outcome::Refused);
        }
        assert_eq!(Status::Failed.outcome(false), Outcome::RolledBack);
        assert_eq!(Status::Cancelled.outcome(false), Outcome::Cancelled);
    }

    #[test]
    fn a_started_line_carries_whether_the_run_writes() {
        let line = |dry_run: bool| {
            let tool = r#""tool":{"name":"lodwright","path":"/t","sha256":"abc","version":"1"}"#;
            parse_line(&format!(
                r#"{{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"started","dry_run":{dry_run},"resume":false,"instance":"/i","profile":"Default",{tool}}}"#
            ))
            .unwrap()
        };
        assert!(matches!(
            to_job_event(JobId(3), &line(false), false),
            Some(JobEvent::Started {
                writes: true,
                cancellable: true,
                ..
            })
        ));
        assert!(matches!(
            to_job_event(JobId(3), &line(true), false),
            Some(JobEvent::Started {
                writes: false,
                cancellable: false,
                ..
            })
        ));
        // The command's own flag decides: a read that streams `dry_run: false` is no writer, so a write can start
        // beside it.
        let read = to_job_event(JobId(3), &line(false), false)
            .unwrap()
            .of_command(false);
        let mut table = crate::job::JobTable::default();
        table.apply(read);
        assert!(table.get(JobId(3)).is_some_and(|j| !j.writes));
        assert_eq!(table.check_can_start_writer(), Ok(()));
    }

    /// The published fixtures of the Contract: every line parses, the last one is `finished`, and the outcome
    /// follows its status.
    #[test]
    fn every_published_fixture_reads() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../raul-drivers/contracts/fixtures/raul-events");
        let mut read = 0;
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<Line> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(|l| parse_line(l).unwrap_or_else(|e| panic!("{}: {e:?}: {l}", path.display())))
                .collect();
            let seqs: Vec<u64> = lines.iter().map(|l| l.seq).collect();
            assert!(seqs.windows(2).all(|w| w[0] < w[1]), "{}", path.display());
            let Some(Event::Finished { status, .. }) = lines.last().map(|l| &l.event) else {
                panic!("{} does not end with finished", path.display());
            };
            let event = to_job_event(JobId(1), lines.last().unwrap(), false).unwrap();
            assert!(
                matches!(event, JobEvent::Finished { outcome, .. } if outcome == status.outcome(false)),
                "{}",
                path.display()
            );
            read += 1;
        }
        assert!(read >= 6, "{read}");
    }

    #[test]
    fn a_fill_progress_line_moves_the_count_of_files_and_names_the_file() {
        let line = r#"{"stream":"modlist-fill","seq":4,"event":"progress","phase":"finished","file":"a.7z","index":1,"finished":1,"of":3}"#;
        match fill_job_event(JobId(7), line) {
            Some(JobEvent::Progress {
                done,
                total,
                message,
                seq,
                ..
            }) => {
                assert_eq!((done, total, seq), (1, Some(3), 4));
                assert_eq!(message.as_deref(), Some("Done with a.7z"));
            }
            other => panic!("expected a progress event, got {other:?}"),
        }
    }

    #[test]
    fn the_other_fill_lines_are_log_lines_and_the_done_line_is_no_event() {
        let retry = r#"{"stream":"modlist-fill","seq":2,"event":"retry","file":"a.7z","attempt":1,"why":"reset"}"#;
        assert!(matches!(
            fill_job_event(JobId(1), retry),
            Some(JobEvent::Log { line, .. }) if line == "retry 1: a.7z: reset"
        ));
        let failed =
            r#"{"stream":"modlist-fill","seq":3,"event":"failed","file":"b.7z","why":"damaged"}"#;
        assert!(matches!(
            fill_job_event(JobId(1), failed),
            Some(JobEvent::Log { line, .. }) if line == "failed: b.7z: damaged"
        ));
        let done = r#"{"stream":"modlist-fill","seq":9,"event":"done","in_place":[]}"#;
        assert!(fill_job_event(JobId(1), done).is_none());
    }

    #[test]
    fn a_line_of_another_stream_is_not_a_fill_event() {
        assert!(fill_job_event(JobId(1), r#"{"event":"progress","seq":1}"#).is_none());
        assert!(fill_job_event(JobId(1), "not json").is_none());
    }

    #[test]
    fn every_fill_event_becomes_its_job_line_or_progress() {
        let id = JobId(3);
        let line = |text: &str| fill_job_event(id, text);
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":4}"#),
            Some(JobEvent::Progress {
                total: Some(4),
                done: 0,
                ..
            })
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":2,"event":"start"}"#),
            Some(JobEvent::Progress { total: None, .. })
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":3,"event":"progress","phase":"fetching","file":"a.7z","finished":0,"of":0}"#),
            Some(JobEvent::Progress { total: None, message: Some(m), .. }) if m == "Fetching a.7z"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":4,"event":"verified","file":"a.7z"}"#),
            Some(JobEvent::Log { line, .. }) if line == "verified: a.7z"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":5,"event":"by_hand","file":"b.7z","page":"x"}"#),
            Some(JobEvent::Log { line, .. }) if line == "by hand: b.7z"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":6,"event":"paused","why":"Nexus asked to slow down"}"#),
            Some(JobEvent::Log { line, .. }) if line == "paused: Nexus asked to slow down"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":7,"event":"stopped","why":"cancelled"}"#),
            Some(JobEvent::Log { line, .. }) if line == "stopped: cancelled"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":20,"event":"tally","done":2,"skipped":3,"failed":1,"by_hand":4,"total":78}"#),
            Some(JobEvent::Log { line, .. }) if line == "tally: 2 3 1 4 78"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":8,"event":"lookup","mod":"A","index":3,"of":9}"#),
            Some(JobEvent::Progress { phase, done: 2, total: Some(9), .. })
                if phase == "Looking up files on Nexus (3 of 9)"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":9,"event":"progress","phase":"fetching","file":"a.7z","index":2,"finished":1,"of":4,"size":3145728}"#),
            Some(JobEvent::Progress { phase, done: 1, total: Some(4), .. })
                if phase == "Downloading a.7z · 2 of 4 · 3.0 MB"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":10,"event":"resolved","mod":"A","file":"a.7z"}"#),
            Some(JobEvent::Log { line, .. }) if line == "chose a.7z for A"
        ));
        assert!(matches!(
            line(r#"{"stream":"modlist-fill","seq":12,"event":"progress","phase":"finished","file":"a.7z","mod":"Alpha","index":1,"finished":1,"of":4}"#),
            Some(JobEvent::Progress { message: Some(m), .. }) if m == "landed: Alpha"
        ));
        assert!(line(r#"{"stream":"modlist-fill","seq":11,"event":"unknown"}"#).is_none());
        assert!(line(r#"{"stream":"modlist-fill","event":"verified"}"#).is_none());
    }
}
