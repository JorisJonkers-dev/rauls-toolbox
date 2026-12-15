// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The real [`Parts`]: runs the `raul engine` and `raul loot` command lines through an [`Exec`] with `--json` and reads
//! their documents (ADR-0026). No command is started here except through the `Exec` the window or a test gives.

use serde_json::Value;

use crate::exec::Exec;
use crate::parts::{
    Channel, EnginePart, LootRules, NoteLine, Parts, PartsReport, ReleaseNote, UNAVAILABLE,
};

/// The parts read and changed through the `raul` command line.
#[derive(Debug)]
pub struct CliParts<E: Exec> {
    exec: E,
}

impl<E: Exec> CliParts<E> {
    /// Parts that run `raul` through `exec`.
    pub fn new(exec: E) -> Self {
        Self { exec }
    }

    /// Runs `raul <args>` with `--json` and returns the document it printed, as it is (for a command whose document
    /// has no `ok`).
    fn raw(&self, args: &[&str]) -> Result<Value, String> {
        let mut words: Vec<String> = args.iter().map(|w| (*w).to_owned()).collect();
        words.push("--json".to_owned());
        let out = self.exec.run(&words).map_err(|_| UNAVAILABLE.to_owned())?;
        out.stdout
            .lines()
            .rev()
            .find_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
            .ok_or_else(|| UNAVAILABLE.to_owned())
    }

    /// Runs `raul <args>` with `--json` and returns the `result` of its document.
    fn call(&self, args: &[&str]) -> Result<Value, String> {
        let mut words: Vec<String> = args.iter().map(|w| (*w).to_owned()).collect();
        words.push("--json".to_owned());
        let out = self.exec.run(&words).map_err(|_| UNAVAILABLE.to_owned())?;
        let doc = document(&out.stdout).ok_or_else(|| UNAVAILABLE.to_owned())?;
        if doc["ok"] == Value::Bool(true) {
            Ok(doc["result"].clone())
        } else {
            Err(doc["error"].as_str().unwrap_or(UNAVAILABLE).to_owned())
        }
    }
}

/// The document a command printed: its last line that is a JSON document with `ok` (or a `raul-events` line whose
/// `result` carries one).
fn document(stdout: &str) -> Option<Value> {
    stdout.lines().rev().find_map(|line| {
        let v: Value = serde_json::from_str(line.trim()).ok()?;
        if v.get("ok").is_some() {
            Some(v)
        } else {
            v.pointer("/event/result")
                .filter(|r| r.get("ok").is_some())
                .cloned()
        }
    })
}

/// The Toolbox releases newer than the running one, newest first, from an `update check` document: every release
/// between the running one and the newest (`releases`), or only the newest (`newer`) for a document without the list.
/// The newest is the one an update installs.
fn notes_of(check: &Value) -> Vec<ReleaseNote> {
    let releases: Vec<&Value> = match check.get("releases").and_then(Value::as_array) {
        Some(list) => list.iter().collect(),
        None => check
            .get("newer")
            .filter(|v| !v.is_null())
            .into_iter()
            .collect(),
    };
    releases
        .into_iter()
        .enumerate()
        .filter_map(|(i, release)| {
            let version = release["version"].as_str()?;
            let lines = release["notes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|p| p["part"].as_str() == Some(raul_core::update::TOOLBOX))
                .flat_map(|p| p["lines"].as_array().into_iter().flatten())
                .filter_map(|l| l.as_str())
                .map(|text| NoteLine {
                    feature: true,
                    text: text.to_owned(),
                })
                .collect();
            Some(ReleaseNote {
                version: version.to_owned(),
                date: short_date(release["published"].as_str().unwrap_or_default()),
                with_update: i == 0,
                installed: false,
                lines,
            })
        })
        .collect()
}

/// `2026-11-21` as the list writes it: `21 Nov`. Anything else is left as it is.
fn short_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = iso.split('-');
    let (Some(_y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return iso.to_owned();
    };
    match (m.parse::<usize>(), d.parse::<u32>()) {
        (Ok(m @ 1..=12), Ok(d)) => format!("{d} {}", MONTHS[m - 1]),
        _ => iso.to_owned(),
    }
}

fn channel_of(word: &str) -> Channel {
    if word == "rolling" {
        Channel::Rolling
    } else {
        Channel::Stable
    }
}

impl<E: Exec> Parts for CliParts<E> {
    fn read(&self) -> Result<PartsReport, String> {
        let status = self.call(&["engine", "status", "--check"])?;
        let loot = self.call(&["loot", "rules", "status"])?;
        // The notes are optional: a release list that cannot be read leaves the list without them.
        let notes = match self.raw(&["update", "check"]) {
            Ok(check) => notes_of(&check),
            Err(_) => Vec::new(),
        };
        let active = status["active"].as_str().map(str::to_owned);
        // A development build runs the engine built from source with it, unless one was installed by hand.
        let built_from_source = status["development"].as_bool() == Some(true) && active.is_none();
        let channel = channel_of(status["channel"].as_str().unwrap_or("stable"));
        let offered = status["offered"]["version"].as_str();
        let update_to = offered
            .filter(|v| Some(*v) != active.as_deref())
            .map(str::to_owned);
        let dev_build =
            update_to.is_some() && status["offered"]["kind"].as_str() != Some("release");
        let builds: Vec<String> = status["installed"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        let updated_days_ago = loot["updated_days_ago"]
            .as_u64()
            .and_then(|d| u32::try_from(d).ok());
        let engine_notes: Vec<NoteLine> = status["offered"]["notes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str())
            .map(|text| NoteLine {
                feature: true,
                text: text.to_owned(),
            })
            .collect();
        Ok(PartsReport {
            engine: EnginePart {
                // The engine built into the Toolbox names its real version (`raul engine status`, built_in).
                version: active
                    .unwrap_or_else(|| status["built_in"].as_str().unwrap_or_default().to_owned()),
                update_to,
                dev_build,
                built_from_source,
                notes: engine_notes,
            },
            builds,
            channel,
            loot: LootRules {
                updated_days_ago,
                new_messages: u32::try_from(loot["new_messages"].as_u64().unwrap_or(0))
                    .unwrap_or(u32::MAX),
            },
            notes,
        })
    }

    fn update_engine(&self, to: &str) -> Result<(), String> {
        self.call(&["engine", "update", "--to", to]).map(|_| ())
    }

    fn use_build(&self, version: &str) -> Result<(), String> {
        self.call(&["engine", "update", "--to", version])
            .map(|_| ())
    }

    fn remove_build(&self, version: &str) -> Result<(), String> {
        self.call(&["engine", "remove", version]).map(|_| ())
    }

    fn update_loot(&self) -> Result<(), String> {
        self.call(&["loot", "rules", "update"]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::ScriptedExec;

    #[test]
    fn read_builds_the_report_from_the_engine_and_loot_documents() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":true,"result":{"channel":"stable","active":null,"previous":null,"installed":["0.24.0","0.23.0"],"built_in":"0.24.0","offered":{"version":"0.25.0","kind":"release","notes":["Tells when the LOD is out of date"]}}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"ok":true,"result":{"updated_days_ago":2,"messages":4,"new_messages":1}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"current":"0.24.0","newer":null,"releases":[]}"#],
            0,
            "",
        );
        let report = CliParts::new(exec).read().unwrap();
        assert_eq!(report.engine.version, "0.24.0");
        assert_eq!(report.engine.update_to.as_deref(), Some("0.25.0"));
        assert!(!report.engine.dev_build);
        assert!(!report.engine.built_from_source, "a release build");
        assert_eq!(report.builds, ["0.24.0", "0.23.0"]);
        assert_eq!(report.channel, Channel::Stable);
        assert_eq!(report.loot.updated_days_ago, Some(2));
        assert_eq!(
            report.engine.notes[0].text,
            "Tells when the LOD is out of date"
        );
        assert_eq!(report.loot.new_messages, 1);
    }

    #[test]
    fn read_marks_a_dev_offer_and_hides_an_offer_that_is_the_active_engine() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":true,"result":{"channel":"rolling","active":"0.25.0","installed":["0.25.0"],"offered":{"version":"0.26.0","kind":"dev"}}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"ok":true,"result":{"updated_days_ago":null,"messages":0,"new_messages":0}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"current":"0.25.0","newer":null,"releases":[]}"#],
            0,
            "",
        );
        let report = CliParts::new(exec).read().unwrap();
        assert_eq!(report.engine.version, "0.25.0");
        assert_eq!(report.engine.update_to.as_deref(), Some("0.26.0"));
        assert!(report.engine.dev_build);
        assert_eq!(report.channel, Channel::Rolling);
        assert_eq!(report.loot.updated_days_ago, None, "never updated");
    }

    #[test]
    fn a_failed_document_says_why_in_plain_words() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":false,"error":"there is no earlier engine to go back to"}"#],
            2,
            "",
        );
        let err = CliParts::new(exec).read().unwrap_err();
        assert_eq!(err, "there is no earlier engine to go back to");
    }

    #[test]
    fn output_that_is_no_document_is_the_unavailable_message() {
        let exec = ScriptedExec::new();
        exec.on_run(&["not json"], 1, "boom");
        assert_eq!(CliParts::new(exec).read().unwrap_err(), UNAVAILABLE);
    }

    #[test]
    fn a_command_that_cannot_start_is_the_unavailable_message() {
        let exec = ScriptedExec::new();
        exec.on_start_failure("no such program");
        assert_eq!(CliParts::new(exec).update_loot().unwrap_err(), UNAVAILABLE);
    }

    #[test]
    fn the_changes_run_the_matching_command_lines() {
        let exec = ScriptedExec::new();
        exec.on_run(&[r#"{"ok":true,"result":{}}"#], 0, "");
        exec.on_run(&[r#"{"ok":true,"result":{}}"#], 0, "");
        exec.on_run(&[r#"{"ok":true,"result":{}}"#], 0, "");
        exec.on_run(&[r#"{"ok":true,"result":{}}"#], 0, "");
        exec.on_run(&[r#"{"ok":true,"result":{}}"#], 0, "");
        let parts = CliParts::new(exec);
        parts.update_engine("0.25.0").unwrap();
        parts.use_build("0.24.0").unwrap();
        parts.remove_build("0.23.0").unwrap();
        parts.update_loot().unwrap();
        let calls = parts.exec.calls();
        assert_eq!(calls[0], ["engine", "update", "--to", "0.25.0", "--json"]);
        assert_eq!(calls[1], ["engine", "update", "--to", "0.24.0", "--json"]);
        assert_eq!(calls[2], ["engine", "remove", "0.23.0", "--json"]);
        assert_eq!(calls[3], ["loot", "rules", "update", "--json"]);
    }

    #[test]
    fn read_shows_the_newer_toolbox_release_with_its_day_and_its_lines() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":true,"result":{"channel":"stable","active":null,"installed":[]}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"ok":true,"result":{"updated_days_ago":0,"messages":1,"new_messages":0}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"current":"0.5.0","newer":{"version":"0.6.0","url":"u","published":"2026-11-21","notes":[{"part":"Toolbox","lines":["Profiles: switch the whole setup at once"]},{"part":"Engine","lines":["Not shown here"]}]},"releases":[{"version":"0.6.0","url":"u","published":"2026-11-21","notes":[{"part":"Toolbox","lines":["Profiles: switch the whole setup at once"]},{"part":"Engine","lines":["Not shown here"]}]},{"version":"0.5.1","url":"v","published":"2026-11-10","notes":[{"part":"Toolbox","lines":["Mod lists keep their order"]}]}]}"#],
            0,
            "",
        );
        let report = CliParts::new(exec).read().unwrap();
        assert_eq!(
            report.notes.len(),
            2,
            "every release between the running one and the newest"
        );
        assert_eq!(report.notes[0].version, "0.6.0");
        assert_eq!(report.notes[0].date, "21 Nov");
        assert!(
            report.notes[0].with_update,
            "the newest is the one an update installs"
        );
        assert_eq!(
            report.notes[0].lines[0].text,
            "Profiles: switch the whole setup at once"
        );
        assert_eq!(report.notes[1].version, "0.5.1");
        assert!(!report.notes[1].with_update);
        assert_eq!(report.notes[1].lines[0].text, "Mod lists keep their order");
    }

    #[test]
    fn a_missing_release_list_leaves_the_notes_out_and_the_rest_still_reads() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":true,"result":{"channel":"stable","active":null,"installed":[]}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"ok":true,"result":{"updated_days_ago":0,"messages":1,"new_messages":0}}"#],
            0,
            "",
        );
        exec.on_run(&["no document"], 1, "offline");
        let report = CliParts::new(exec).read().unwrap();
        assert!(report.notes.is_empty());
        assert_eq!(short_date("sometime"), "sometime");
        assert_eq!(short_date("2026-13-01"), "2026-13-01");
    }

    #[test]
    fn a_document_with_only_the_newest_release_still_shows_it_as_the_update() {
        let newer = serde_json::json!({
            "current": "0.5.0",
            "newer": {"version": "0.6.0", "published": "2026-11-21", "notes": []}
        });
        let notes = notes_of(&newer);
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].version, "0.6.0");
        assert!(notes[0].with_update);
        assert!(notes_of(&serde_json::json!({"newer": null})).is_empty());
    }

    #[test]
    fn a_result_event_line_is_read_as_the_document() {
        let line = r#"{"schema_version":1,"contract":"raul-events","seq":3,"command":"engine","event":{"event":"result","result":{"ok":true,"result":{"active":"0.25.0"}}}}"#;
        let stdout = format!("{{\"event\":{{\"event\":\"phase\"}}}}\n{line}\n");
        let doc = document(&stdout).unwrap();
        assert_eq!(doc["result"]["active"], "0.25.0");
    }

    #[test]
    fn read_says_a_development_build_runs_the_engine_built_from_source_and_offers_none() {
        let exec = ScriptedExec::new();
        exec.on_run(
            &[r#"{"ok":true,"result":{"channel":"stable","active":null,"installed":[],"built_in":"0.24.0","development":true,"offered":null}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"ok":true,"result":{"updated_days_ago":null,"messages":0,"new_messages":0}}"#],
            0,
            "",
        );
        exec.on_run(
            &[r#"{"current":"0.0.0","newer":null,"releases":[]}"#],
            0,
            "",
        );
        let report = CliParts::new(exec).read().unwrap();
        assert!(report.engine.built_from_source);
        assert_eq!(report.engine.version, "0.24.0");
        assert_eq!(report.engine.update_to, None);
    }
}
