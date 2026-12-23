// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul loot rules update|status`: the LOOT sorting rules (the masterlist) the Toolbox sorts with. `update` fetches
//! the pinned masterlist (checked against its pinned checksum by `raul_core::pinned`), reads it with loot-rs to count
//! its messages, and records when it was updated and how many messages are new since the last update. `status`
//! reports that record for the System page.

use std::io::Write;
use std::path::{Path, PathBuf};

use loot_core::metadata::{self, Metadata};
use nvbase_fetch::Fetcher;
use nvbase_fetch_curl::CurlFetcher;
use raul_core::data;
use raul_core::pinned::{MasterlistPin, PinnedError, masterlist};
use serde::{Deserialize, Serialize};
use serde_json::json;

const USAGE_LINE: &str =
    "loot takes `rules update` or `rules status`, each with [--instance <dir>] [--json]";

/// The record of the last update, in the data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// When the rules were updated, in seconds since the Unix epoch.
    pub updated_unix: u64,
    /// The messages in the rules.
    pub messages: u64,
    /// The messages that were not in the rules before the last update.
    pub new_messages: u64,
}

/// The messages of a masterlist: its general messages and each plugin's.
#[must_use]
pub fn message_count(meta: &Metadata) -> u64 {
    let plugins: usize = meta.plugins.iter().map(|p| p.msg.len()).sum();
    (meta.globals.len() + plugins) as u64
}

/// Where the record is kept: `<data>/loot/rules.json`.
fn record_path(data_root: &Path) -> PathBuf {
    data_root.join("loot").join("rules.json")
}

fn read_record(data_root: &Path) -> Result<Option<Record>, String> {
    let path = record_path(data_root);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| format!("{} is not readable: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{} cannot be read ({})", path.display(), e.kind())),
    }
}

fn write_record(data_root: &Path, record: &Record) -> Result<(), String> {
    let path = record_path(data_root);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("{} cannot be made ({})", dir.display(), e.kind()))?;
    }
    let text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)
        .map_err(|e| format!("{} cannot be written ({})", tmp.display(), e.kind()))?;
    std::fs::rename(&tmp, &path)
        .map_err(|e| format!("{} cannot be replaced ({})", path.display(), e.kind()))
}

/// Runs `raul loot ...` with the person's data folder, the pinned masterlist and `curl`.
pub(crate) fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let Some(data_root) = data::folder() else {
        let _ = writeln!(err, "raul: the data folder cannot be found");
        return crate::FAILED;
    };
    let fetcher = CurlFetcher::default();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    run_with(
        &data_root,
        &fetcher,
        &MasterlistPin::default(),
        now,
        args,
        out,
        err,
    )
}

/// [`run`] with the data folder, the fetcher, the pin and the time given: how the tests run it.
pub(crate) fn run_with(
    data_root: &Path,
    fetcher: &dyn Fetcher,
    pin: &MasterlistPin,
    now: u64,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let json = args.iter().any(|a| a == "--json");
    let mut instance = None;
    let mut words = Vec::new();
    let mut rest = args.iter();
    while let Some(word) = rest.next() {
        match word.as_str() {
            "--json" => {}
            "--instance" => match rest.next() {
                Some(dir) => instance = Some(PathBuf::from(dir)),
                None => return crate::usage(err, "--instance needs a folder"),
            },
            other => words.push(other),
        }
    }
    let result = match words.as_slice() {
        ["rules", "update"] => update(data_root, fetcher, pin, instance.as_deref(), now),
        ["rules", "status"] => status(data_root, now),
        _ => return crate::usage(err, USAGE_LINE),
    };
    match result {
        Ok((doc, text)) => {
            let line = if json {
                format!("{}\n", json!({ "ok": true, "result": doc }))
            } else {
                format!("{text}\n")
            };
            crate::write_or_fail(out, err, &line)
        }
        Err(why) => {
            if json {
                let _ = writeln!(out, "{}", json!({ "ok": false, "error": why }));
            } else {
                let _ = writeln!(err, "raul: {why}");
            }
            crate::FAILED
        }
    }
}

fn update(
    data_root: &Path,
    fetcher: &dyn Fetcher,
    pin: &MasterlistPin,
    instance: Option<&Path>,
    now: u64,
) -> Result<(serde_json::Value, String), String> {
    let file = masterlist(instance.unwrap_or(data_root), pin, fetcher)
        .map_err(|e: PinnedError| format!("the masterlist could not be fetched: {e}"))?;
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("{} cannot be read ({})", file.display(), e.kind()))?;
    let meta = metadata::parse(&text).map_err(|e| format!("the masterlist does not read: {e}"))?;
    let messages = message_count(&meta);
    let previous = read_record(data_root)?;
    let new_messages = previous.map_or(0, |p| messages.saturating_sub(p.messages));
    let record = Record {
        updated_unix: now,
        messages,
        new_messages,
    };
    write_record(data_root, &record)?;
    let doc = json!({ "updated_days_ago": 0, "messages": messages, "new_messages": new_messages, "file": file });
    Ok((
        doc,
        format!("the LOOT rules are up to date: {messages} messages, {new_messages} new"),
    ))
}

fn status(data_root: &Path, now: u64) -> Result<(serde_json::Value, String), String> {
    let Some(r) = read_record(data_root)? else {
        let doc = json!({ "updated_days_ago": null, "messages": 0, "new_messages": 0 });
        return Ok((doc, "the LOOT rules have not been updated yet".to_owned()));
    };
    let days = now.saturating_sub(r.updated_unix) / 86_400;
    let doc =
        json!({ "updated_days_ago": days, "messages": r.messages, "new_messages": r.new_messages });
    Ok((doc, format!("the LOOT rules were updated {days} days ago")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{FetchDone, FetchError, FetchRequest, ScriptedFetcher, Step, TempFile};
    use nvbase_jobs::{CancelToken, ProgressSink};
    use nvdata_testkit::TempDir;

    /// A masterlist with one general message and one plugin message.
    const MASTERLIST: &str = "globals:\n  - type: say\n    content: hello\nplugins:\n  - name: Mod.esp\n    msg:\n      - type: warn\n        content: careful\n";

    struct Fixed(Vec<u8>);

    impl Fetcher for Fixed {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            ScriptedFetcher::new([Step::file(self.0.clone())])
                .fetch(request, into, progress, cancel)
        }
    }

    /// A lock file and store in `dir` that pin `body`, and the pin that names them.
    fn pin_for(dir: &Path, body: &[u8]) -> MasterlistPin {
        let hash = raul_runner::sha256_hex(body);
        let lock = dir.join("lock.toml");
        std::fs::write(
            &lock,
            format!(
                "schema_version = 1\n[[tool]]\nname = \"loot-masterlist-falloutnv\"\nversion = \"v1\"\nkind = \"third-party\"\n[tool.assets.any]\nurl = \"https://example.test/m.yaml\"\nsha256 = \"{hash}\"\n"
            ),
        )
        .unwrap();
        MasterlistPin {
            lock: Some(lock),
            store: Some(dir.join("store")),

            retry_delay: None,
        }
    }

    fn call(
        data: &Path,
        fetcher: &dyn Fetcher,
        pin: &MasterlistPin,
        now: u64,
        words: &[&str],
    ) -> (u8, String, String) {
        let args: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_with(data, fetcher, pin, now, &args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn status_before_any_update_says_so() {
        let data = TempDir::new("loot-data");
        let pin = MasterlistPin::default();
        let (code, out, _) = call(
            data.path(),
            &Fixed(Vec::new()),
            &pin,
            0,
            &["rules", "status", "--json"],
        );
        assert_eq!(code, 0);
        assert!(out.contains("\"updated_days_ago\":null"), "{out}");
    }

    #[test]
    fn update_fetches_the_pinned_masterlist_counts_its_messages_and_records_the_day() {
        let dir = TempDir::new("loot-update");
        let body = MASTERLIST.as_bytes();
        let pin = pin_for(dir.path(), body);
        let data = dir.path().join("data");
        let fetcher = Fixed(body.to_vec());
        let (code, out, _) = call(
            &data,
            &fetcher,
            &pin,
            1_000_000,
            &["rules", "update", "--json"],
        );
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("\"messages\":2"), "{out}");
        assert!(
            out.contains("\"new_messages\":0"),
            "the first update has nothing to compare with: {out}"
        );
        let (code, out, _) = call(
            &data,
            &fetcher,
            &pin,
            1_000_000 + 3 * 86_400 + 5,
            &["rules", "status", "--json"],
        );
        assert_eq!(code, 0);
        assert!(out.contains("\"updated_days_ago\":3"), "{out}");
    }

    #[test]
    fn a_later_update_counts_the_messages_that_are_new() {
        let dir = TempDir::new("loot-new");
        let data = dir.path().join("data");
        let first = pin_for(dir.path(), MASTERLIST.as_bytes());
        call(
            &data,
            &Fixed(MASTERLIST.as_bytes().to_vec()),
            &first,
            10,
            &["rules", "update"],
        );
        let more = "globals:\n  - type: say\n    content: hello\n  - type: warn\n    content: more\nplugins:\n  - name: Mod.esp\n    msg:\n      - type: warn\n        content: careful\n";
        let second = pin_for(dir.path(), more.as_bytes());
        let (code, out, _) = call(
            &data,
            &Fixed(more.as_bytes().to_vec()),
            &second,
            20,
            &["rules", "update", "--json"],
        );
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("\"new_messages\":1"), "{out}");
    }

    #[test]
    fn a_masterlist_that_fails_its_checksum_is_refused_and_nothing_is_recorded() {
        let dir = TempDir::new("loot-bad");
        let pin = pin_for(dir.path(), b"the pinned bytes");
        let data = dir.path().join("data");
        let (code, out, _) = call(
            &data,
            &Fixed(b"other bytes".to_vec()),
            &pin,
            5,
            &["rules", "update", "--json"],
        );
        assert_eq!(code, crate::FAILED);
        assert!(out.contains("\"ok\":false"), "{out}");
        assert!(!record_path(&data).exists());
    }

    #[test]
    fn a_masterlist_that_does_not_read_is_refused() {
        let dir = TempDir::new("loot-unreadable");
        let body = b"globals: [";
        let pin = pin_for(dir.path(), body);
        let (code, _, err) = call(
            &dir.path().join("data"),
            &Fixed(body.to_vec()),
            &pin,
            5,
            &["rules", "update"],
        );
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("does not read"), "{err}");
    }

    #[test]
    fn a_damaged_record_is_reported_not_guessed_at() {
        let dir = TempDir::new("loot-record");
        std::fs::create_dir_all(dir.path().join("loot")).unwrap();
        std::fs::write(record_path(dir.path()), "{").unwrap();
        let (code, _, err) = call(
            dir.path(),
            &Fixed(Vec::new()),
            &MasterlistPin::default(),
            0,
            &["rules", "status"],
        );
        assert_eq!(code, crate::FAILED);
        assert!(err.contains("not readable"), "{err}");
    }

    #[test]
    fn other_words_are_a_usage_error_and_a_missing_flag_value_too() {
        let dir = TempDir::new("loot-usage");
        let pin = MasterlistPin::default();
        assert_eq!(
            call(dir.path(), &Fixed(Vec::new()), &pin, 0, &["sort"]).0,
            crate::USAGE
        );
        assert_eq!(
            call(
                dir.path(),
                &Fixed(Vec::new()),
                &pin,
                0,
                &["rules", "update", "--instance"]
            )
            .0,
            crate::USAGE
        );
    }

    #[test]
    fn a_plain_status_line_reads_in_days() {
        let dir = TempDir::new("loot-plain");
        write_record(
            dir.path(),
            &Record {
                updated_unix: 0,
                messages: 4,
                new_messages: 1,
            },
        )
        .unwrap();
        let (code, out, _) = call(
            dir.path(),
            &Fixed(Vec::new()),
            &MasterlistPin::default(),
            2 * 86_400,
            &["rules", "status"],
        );
        assert_eq!(code, 0);
        assert_eq!(out, "the LOOT rules were updated 2 days ago\n");
    }
}
