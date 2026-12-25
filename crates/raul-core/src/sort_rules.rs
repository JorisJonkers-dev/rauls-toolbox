// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The LOOT sorting rules (the masterlist) that Raul sorts with: which version it pins, whether that one is on this
//! machine, and the record of the last update: when it was, how many messages the rules hold and how many of them are
//! new. The record is `<data>/loot/rules.json`; the file itself is in the store of [`crate::pinned`].

use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use serde::{Deserialize, Serialize};

use crate::pinned::{
    Lock, MASTERLIST_TOOL, MasterlistPin, PinnedError, Store, masterlist, masterlist_or_stored,
};

/// The record of the last update, in the data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// When the rules were updated, in seconds since the Unix epoch.
    pub updated_unix: u64,
    /// The messages in the rules.
    pub messages: u64,
    /// The messages that were not in the rules before the last update.
    pub new_messages: u64,
    /// The version of the rules. A record of an older Raul has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl Record {
    /// The whole days between the update and `now`, in seconds since the Unix epoch.
    #[must_use]
    pub fn days_ago(&self, now: u64) -> u64 {
        now.saturating_sub(self.updated_unix) / 86_400
    }
}

/// The rules that this Raul pins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    /// Their version.
    pub version: String,
    /// Where they are fetched from.
    pub url: String,
    /// The file, when it is on this machine already. Its checksum is checked when it is used.
    pub file: Option<PathBuf>,
}

/// What `pin` names.
///
/// # Errors
/// [`PinnedError::Refused`] when the lock file cannot be read or pins no masterlist with a checksum.
pub fn pinned(pin: &MasterlistPin) -> Result<Pinned, PinnedError> {
    let refused = PinnedError::Refused;
    let lock = match &pin.lock {
        None => Lock::builtin(),
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| refused(format!("{}: {e}", path.display())))?;
            Lock::parse(&text).map_err(refused)?
        }
    };
    let none = || {
        refused(format!(
            "the lock file pins no file called `{MASTERLIST_TOOL}`"
        ))
    };
    let entry = lock.tool(MASTERLIST_TOOL).ok_or_else(none)?;
    let asset = entry.asset_here().ok_or_else(none)?;
    let store = Store::new(pin.store.clone().unwrap_or_else(Store::default_location));
    Ok(Pinned {
        version: entry.version.clone(),
        url: asset.url.clone(),
        file: asset
            .sha256
            .as_ref()
            .map(|sha256| store.path(sha256, MASTERLIST_TOOL))
            .filter(|file| file.is_file()),
    })
}

/// Where the record is kept: `<data>/loot/rules.json`.
fn record_path(data_root: &Path) -> PathBuf {
    data_root.join("loot").join("rules.json")
}

/// The record of the last update, `None` when there was none.
///
/// # Errors
/// The reason, when the file is there and cannot be read.
pub fn read_record(data_root: &Path) -> Result<Option<Record>, String> {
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

/// The rules after an update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Updated {
    /// The masterlist file, fetched and checked.
    pub file: PathBuf,
    /// The record that was written.
    pub record: Record,
}

/// Fetch the pinned rules when they are not on this machine, count their messages and write the record for `now`
/// (seconds since the Unix epoch). `root` is the folder whose confirmations count (see [`crate::pinned::Trust`]): an
/// Instance, or `data_root`.
///
/// # Errors
/// As [`masterlist`]: with a refusal or a failed check nothing is recorded. [`PinnedError::Failed`] also when the
/// record cannot be read or written.
pub fn update(
    data_root: &Path,
    root: &Path,
    pin: &MasterlistPin,
    fetcher: &dyn Fetcher,
    now: u64,
) -> Result<Updated, PinnedError> {
    let version = pinned(pin)?.version;
    let file = masterlist(root, pin, fetcher)?;
    let messages = nvmod_api::sort_apply::masterlist_messages(&file)
        .map_err(|e| PinnedError::Verification(e.summary))?;
    let previous = read_record(data_root).map_err(PinnedError::Failed)?;
    let record = Record {
        updated_unix: now,
        messages,
        new_messages: previous.map_or(0, |p| messages.saturating_sub(p.messages)),
        version: Some(version),
    };
    write_record(data_root, &record).map_err(PinnedError::Failed)?;
    Ok(Updated { file, record })
}

/// The masterlist that a sort uses: `given` when the person named one, else the pinned one, fetched when it is not on
/// this machine. When the fetch fails, an older one that is here is used, and the note says so.
///
/// # Errors
/// As [`masterlist_or_stored`].
pub fn for_sort(
    given: Option<&Path>,
    root: &Path,
    pin: &MasterlistPin,
    fetcher: &dyn Fetcher,
) -> Result<crate::pinned::Masterlist, PinnedError> {
    match given {
        Some(file) => Ok(crate::pinned::Masterlist {
            file: file.to_path_buf(),
            fallback_note: None,
        }),
        None => masterlist_or_stored(root, pin, fetcher),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{FetchError, ScriptedFetcher, Step};
    use nvdata_testkit::TempDir;
    use std::time::Duration;

    const ONE: &str = "globals:\n  - type: say\n    content: hello\n";
    const TWO: &str =
        "globals:\n  - type: say\n    content: hello\n  - type: warn\n    content: more\n";

    /// A lock file and a store in `dir` that pin `body` as `version`.
    fn pin(dir: &TempDir, version: &str, body: &str) -> MasterlistPin {
        let hash = raul_runner::sha256_hex(body.as_bytes());
        let lock = dir.path().join(format!("{version}.toml"));
        std::fs::write(
            &lock,
            format!(
                "schema_version = 1\n[[tool]]\nname = \"{MASTERLIST_TOOL}\"\nversion = \"{version}\"\nkind = \"third-party\"\n[tool.assets.any]\nurl = \"https://example.test/{version}.yaml\"\nsha256 = \"{hash}\"\n"
            ),
        )
        .unwrap();
        MasterlistPin {
            lock: Some(lock),
            store: Some(dir.path().join("store")),
            retry_delay: Some(Duration::ZERO),
        }
    }

    fn serves(body: &str) -> ScriptedFetcher {
        ScriptedFetcher::new([Step::file(body.as_bytes())])
    }

    #[test]
    fn an_update_fetches_once_records_the_day_and_counts_what_is_new() {
        let dir = TempDir::new("rules-update");
        let data = dir.path().join("data");
        let first = pin(&dir, "v1", ONE);
        assert_eq!(read_record(&data), Ok(None));
        assert_eq!(
            pinned(&first).unwrap(),
            Pinned {
                version: "v1".to_owned(),
                url: "https://example.test/v1.yaml".to_owned(),
                file: None
            }
        );
        let done = update(&data, &data, &first, &serves(ONE), 1_000).unwrap();
        assert_eq!((done.record.messages, done.record.new_messages), (1, 0));
        assert_eq!(pinned(&first).unwrap().file, Some(done.file));
        assert_eq!(read_record(&data), Ok(Some(done.record)));
        let second = pin(&dir, "v2", TWO);
        let done = update(&data, &data, &second, &serves(TWO), 2_000).unwrap();
        assert_eq!((done.record.messages, done.record.new_messages), (2, 1));
        assert_eq!(done.record.version.as_deref(), Some("v2"));
        let offline = ScriptedFetcher::new([]);
        assert!(
            update(&data, &data, &second, &offline, 3_000).is_ok(),
            "a file in the store needs no fetch"
        );
    }

    #[test]
    fn rules_that_fail_their_check_or_are_no_masterlist_are_not_recorded() {
        let dir = TempDir::new("rules-bad");
        let data = dir.path().join("data");
        let wrong = update(&data, &data, &pin(&dir, "v1", ONE), &serves(TWO), 1);
        assert!(
            matches!(wrong, Err(PinnedError::Verification(_))),
            "{wrong:?}"
        );
        let list = "- not\n- a masterlist\n";
        let wrong = update(&data, &data, &pin(&dir, "v2", list), &serves(list), 1);
        assert!(
            matches!(wrong, Err(PinnedError::Verification(_))),
            "{wrong:?}"
        );
        assert_eq!(read_record(&data), Ok(None));
    }

    #[test]
    fn a_record_of_an_older_raul_is_read_and_a_damaged_one_says_so() {
        let dir = TempDir::new("rules-record");
        let path = record_path(dir.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"updated_unix": 86400, "messages": 2, "new_messages": 1}"#,
        )
        .unwrap();
        let record = read_record(dir.path()).unwrap().unwrap();
        assert_eq!(record.version, None);
        assert_eq!(record.days_ago(86_400 * 4 - 1), 2);
        assert_eq!(record.days_ago(0), 0, "a clock that was set back");
        std::fs::write(&path, "{").unwrap();
        assert!(
            read_record(dir.path())
                .unwrap_err()
                .contains("is not readable")
        );
    }

    #[test]
    fn a_sort_takes_the_file_it_is_given_and_an_older_one_when_the_fetch_fails() {
        let dir = TempDir::new("rules-sort");
        let data = dir.path().join("data");
        let mine = Path::new("/made/up/mine.yaml");
        let first = pin(&dir, "v1", ONE);
        let nothing = ScriptedFetcher::new([]);
        let taken = for_sort(Some(mine), &data, &first, &nothing).unwrap();
        assert_eq!((taken.file.as_path(), taken.fallback_note), (mine, None));
        let old = update(&data, &data, &first, &serves(ONE), 1).unwrap().file;
        let refuses = ScriptedFetcher::new([Step::Fails(FetchError::Refused(403))]);
        let taken = for_sort(None, &data, &pin(&dir, "v2", TWO), &refuses).unwrap();
        assert_eq!(taken.file, old);
        assert!(taken.fallback_note.unwrap().contains("older masterlist"));
    }

    #[test]
    fn a_lock_that_pins_no_masterlist_is_refused() {
        let dir = TempDir::new("rules-none");
        let lock = dir.path().join("lock.toml");
        std::fs::write(&lock, "schema_version = 1\n").unwrap();
        let none = MasterlistPin {
            lock: Some(lock),
            ..MasterlistPin::default()
        };
        assert!(matches!(pinned(&none), Err(PinnedError::Refused(_))));
    }
}
