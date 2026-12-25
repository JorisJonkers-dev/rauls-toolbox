// SPDX-License-Identifier: GPL-3.0-only
//! The file that goes with a bug report: what is taken out of its texts ([`Cleaner`]), which run logs go in
//! ([`logs`]), and the zip itself ([`write`]). Whoever asks for the bundle makes its other items, out of what commands
//! print; no item is a file of the game or of a Mod.
//!
//! The texts are for the eyes of others. So they lose the API key of Nexus Mods and what looks like a password, the home
//! folder, and the name of the account where it is a folder in another path. With hidden names, a stable word stands in
//! for each Mod and plugin that is known. When in doubt, more is taken out than needed: `/home/al` also goes out of
//! `/home/alice`.

use std::collections::{BTreeMap, HashMap};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use nvbase_files::{Atomic, OsFs};
use serde_json::Value;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

use crate::nexus::Secret;
use crate::nexus::redact::{redact, redact_log};

/// How many of the newest runs give their logs.
pub const RUNS: usize = 5;
/// The most files of these runs that go in, the newest first.
pub const FILES: usize = 20;
/// How much of a log goes in, counted from its end, in bytes.
pub const LOG_BYTES: u64 = 1024 * 1024;

/// One file of the bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Its path inside the zip, with `/` between the parts.
    pub name: String,
    /// What it is, in words.
    pub what: String,
    /// Its text, as it goes into the zip.
    pub text: String,
}

/// What a name belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A Mod.
    Mod,
    /// A plugin.
    Plugin,
}

/// The names to hide, each with the word that stands in for it. A name counts without regard to case, and only where it
/// is a whole word: the Mod `Ash` is not in `Ashes`.
#[derive(Debug, Clone, Default)]
struct Names {
    stand_ins: HashMap<String, String>,
    /// The names in lower case by their first byte, the longest first.
    by_first: HashMap<u8, Vec<String>>,
}

impl Names {
    fn new(names: impl IntoIterator<Item = (Kind, String)>) -> Self {
        let mut found = Self::default();
        for (kind, name) in names {
            let name = name.to_ascii_lowercase();
            let Some(first) = name.bytes().next() else {
                continue;
            };
            if found.stand_ins.contains_key(&name) {
                continue;
            }
            let word = match kind {
                Kind::Mod => "mod",
                Kind::Plugin => "plugin",
            };
            let digest = raul_runner::sha256_hex(name.as_bytes());
            found
                .stand_ins
                .insert(name.clone(), format!("{word}-{}", &digest[..8]));
            found.by_first.entry(first).or_default().push(name);
        }
        for names in found.by_first.values_mut() {
            names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        }
        found
    }

    fn hide(&self, text: &str) -> String {
        if self.stand_ins.is_empty() {
            return text.to_owned();
        }
        // Lower case in ASCII only keeps every offset.
        let lower = text.to_ascii_lowercase();
        let mut out = String::with_capacity(text.len());
        let mut before = None;
        let mut at = 0;
        while let Some(letter) = text[at..].chars().next() {
            let starts = |name: &&String| {
                lower[at..].starts_with(name.as_str())
                    && !(joins(before) && joins(name.chars().next()))
                    && !(joins(name.chars().next_back())
                        && joins(text[at + name.len()..].chars().next()))
            };
            let found = self
                .by_first
                .get(&lower.as_bytes()[at])
                .and_then(|names| names.iter().find(starts));
            if let Some(name) = found {
                out.push_str(&self.stand_ins[name]);
                before = name.chars().next_back();
                at += name.len();
            } else {
                out.push(letter);
                before = Some(letter);
                at += letter.len_utf8();
            }
        }
        out
    }
}

/// Whether `letter` belongs to the same word as a letter next to it.
fn joins(letter: Option<char>) -> bool {
    letter.is_some_and(char::is_alphanumeric)
}

/// `text` with every `wanted` replaced, without regard to case.
fn replaced(text: &str, wanted: &str, with: &str) -> String {
    let (lower, wanted) = (text.to_ascii_lowercase(), wanted.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(&wanted) {
        out.push_str(&text[at..at + found]);
        out.push_str(with);
        at += found + wanted.len();
    }
    out.push_str(&text[at..]);
    out
}

/// Takes out of a text what is nobody else's business.
#[derive(Debug, Default)]
pub struct Cleaner {
    /// The home folder in every way it may be written, the longest first.
    homes: Vec<String>,
    /// The name of the account, as the home folder has it.
    account: Option<String>,
    key: Option<Secret>,
    names: Names,
}

impl Cleaner {
    /// Takes out `key` and the home folders `homes`.
    #[must_use]
    pub fn new(homes: &[PathBuf], key: Option<Secret>) -> Self {
        let mut written = Vec::new();
        for home in homes {
            let real = std::fs::canonicalize(home).unwrap_or_else(|_| home.clone());
            for path in [home.clone(), real] {
                let path = path.to_string_lossy();
                let path = path.trim_end_matches(['/', '\\']);
                // The root of a disk is nobody's home folder.
                if path.is_empty() || path.ends_with(':') {
                    continue;
                }
                written.extend([
                    path.to_owned(),
                    path.replace('\\', "\\\\"),
                    path.replace('\\', "/"),
                ]);
            }
        }
        written.sort_by_key(|path| std::cmp::Reverse(path.len()));
        written.dedup();
        let account = homes.first().and_then(|home| {
            let home = home.to_string_lossy();
            let (_, name) = home
                .trim_end_matches(['/', '\\'])
                .rsplit_once(['/', '\\'])?;
            Some(name.to_owned()).filter(|name| !name.is_empty())
        });
        Self {
            homes: written,
            account,
            key,
            names: Names::default(),
        }
    }

    /// Hides `names` as well.
    #[must_use]
    pub fn hiding(mut self, names: impl IntoIterator<Item = (Kind, String)>) -> Self {
        self.names = Names::new(names);
        self
    }

    /// `text` for others.
    #[must_use]
    pub fn text(&self, text: &str) -> String {
        redact_log(&self.piece(text), self.key.as_ref())
    }

    /// `text` without the key, the folders and the names. What looks like a password is a matter of the whole.
    fn piece(&self, text: &str) -> String {
        // The key first: a name that is a part of it must not break it up.
        let mut text = redact(text, self.key.as_ref());
        for home in &self.homes {
            text = replaced(&text, home, "~");
        }
        if let Some(account) = &self.account {
            text = without_account(&text, account);
        }
        self.names.hide(&text)
    }

    fn value(&self, value: &Value) -> Value {
        match value {
            Value::String(text) => Value::String(self.piece(text)),
            Value::Array(items) => items.iter().map(|item| self.value(item)).collect(),
            Value::Object(fields) => {
                let fields = fields.iter().map(|(key, value)| {
                    // The name of a field stays. A key that is data, such as the name of a file, does not look like one.
                    let field = key.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
                    let key = if field { key.clone() } else { self.piece(key) };
                    (key, self.value(value))
                });
                Value::Object(fields.collect())
            }
            other => other.clone(),
        }
    }

    /// `value` for others, as JSON over several lines.
    #[must_use]
    pub fn json(&self, value: &Value) -> String {
        let text = serde_json::to_string_pretty(&self.value(value)).unwrap_or_default();
        redact_log(&text, self.key.as_ref()) + "\n"
    }

    /// The lines of a run log for others. Each is JSON, except one that a crash cut off.
    #[must_use]
    pub fn log(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            let line = match serde_json::from_str::<Value>(line) {
                Ok(value) => self.value(&value).to_string(),
                Err(_) => self.piece(line),
            };
            out.push_str(&redact_log(&line, self.key.as_ref()));
            out.push('\n');
        }
        out
    }
}

/// `text` with `<account>` for each folder that has the name of the account: `/media/al/disk` says who it is as well.
fn without_account(text: &str, account: &str) -> String {
    let separator = |c: char| c == '/' || c == '\\';
    if !text.contains(separator) {
        return text.to_owned();
    }
    text.split_inclusive(separator)
        .enumerate()
        .map(|(at, part)| {
            let name = part.trim_end_matches(separator);
            // The first part has no separator before it, so it is no folder in a path.
            if at > 0 && name.eq_ignore_ascii_case(account) {
                format!("<account>{}", &part[name.len()..])
            } else {
                part.to_owned()
            }
        })
        .collect()
}

/// The home folder of the person, in the variables that name it.
#[must_use]
pub fn homes() -> Vec<PathBuf> {
    ["HOME", "USERPROFILE"]
        .into_iter()
        .filter_map(std::env::var_os)
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// The names of the Mods and the plugins in the folder of an Instance. A folder that cannot be read has none.
#[must_use]
pub fn names_in(instance: &Path) -> Vec<(Kind, String)> {
    let inside = |folder: &Path| {
        std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
    };
    let name = |path: &Path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    };
    let plugin = |path: &Path| {
        path.extension().is_some_and(|ending| {
            ["esm", "esp"]
                .iter()
                .any(|known| ending.eq_ignore_ascii_case(known))
        })
    };
    let mut names = Vec::new();
    for folder in inside(&instance.join("mods")).filter(|path| path.is_dir()) {
        names.extend(name(&folder).map(|name| (Kind::Mod, name)));
        names.extend(
            inside(&folder)
                .filter(|path| plugin(path))
                .filter_map(|path| Some((Kind::Plugin, name(&path)?))),
        );
    }
    names
}

/// The logs in `folder` that go in, as `(file name, text)`: those of the newest [`RUNS`] runs, the newest first, at most
/// [`FILES`] of them, and of a long one the last [`LOG_BYTES`], from the start of a line on. A run that this process has
/// just begun takes nobody's place. A folder that cannot be read has none.
#[must_use]
pub fn logs(folder: &Path) -> Vec<(String, String)> {
    logs_for(folder, std::process::id())
}

fn logs_for(folder: &Path, own: u32) -> Vec<(String, String)> {
    let mut runs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `<run>.ndjson`, and `<run>.<program>-<process>.ndjson` for a program that the run started. A run begins with
        // its time, so the order of the names is that of the runs.
        if let Some((run, _)) = name
            .strip_suffix(".ndjson")
            .map(|log| log.split_once('.').unwrap_or((log, "")))
            && entry.path().is_file()
        {
            runs.entry(run.to_owned()).or_default().push(name);
        }
    }
    let own = format!("-{own}");
    let places = RUNS + usize::from(runs.keys().any(|run| run.ends_with(&own)));
    runs.into_values()
        .rev()
        .take(places)
        .flat_map(|mut names| {
            names.sort();
            names
        })
        .take(FILES)
        .filter_map(|name| Some((name.clone(), end_of(&folder.join(name))?)))
        .collect()
}

/// The last [`LOG_BYTES`] of `file`, from the start of a line on: the half of a line may hold the half of a key.
fn end_of(file: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(file).ok()?;
    let from = file.metadata().ok()?.len().saturating_sub(LOG_BYTES);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.take(LOG_BYTES).read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    if from == 0 {
        return Some(text.into_owned());
    }
    Some(
        text.split_once('\n')
            .map_or("", |(_, rest)| rest)
            .to_owned(),
    )
}

/// The bytes of a zip with `items`. The same items give the same bytes: every file has the time 1980-01-01.
fn zip_of(items: &[Item]) -> Result<Vec<u8>, String> {
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for item in items {
        zip.start_file(item.name.as_str(), options)
            .map_err(|error| error.to_string())?;
        zip.write_all(item.text.as_bytes())
            .map_err(|error| error.to_string())?;
    }
    zip.finish()
        .map(Cursor::into_inner)
        .map_err(|error| error.to_string())
}

/// Where the bundle goes when `file` is asked for: the absolute path.
///
/// # Errors
/// There is something at that path already, or its folder is not there.
pub fn target(file: &Path) -> Result<PathBuf, String> {
    let file = std::path::absolute(file).map_err(|error| format!("{}: {error}", file.display()))?;
    if std::fs::symlink_metadata(&file).is_ok() {
        return Err(format!(
            "{} is there already and is left as it is; name another file",
            file.display()
        ));
    }
    match file.parent() {
        Some(folder) if folder.is_dir() => Ok(file),
        Some(folder) => Err(format!("there is no folder {}", folder.display())),
        None => Err(format!("{} is not a file", file.display())),
    }
}

/// Writes `items` as the zip `file`, in one step.
///
/// # Errors
/// As [`target`], or the file cannot be written.
pub fn write(file: &Path, items: &[Item]) -> Result<(), String> {
    let bytes = zip_of(items)?;
    let file = target(file)?;
    Atomic::new()
        .write(&OsFs, &file, &bytes)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use nvdata_testkit::TempDir;
    use serde_json::json;

    use super::*;

    fn cleaner(home: &str) -> Cleaner {
        Cleaner::new(
            &[PathBuf::from(home)],
            Some(Secret::new("made-up-key-0123").unwrap()),
        )
    }

    #[test]
    fn the_home_folder_and_the_account_go_however_they_are_written() {
        let linux = cleaner("/home/al");
        for (text, want) in [
            ("/home/al/games", "~/games"),
            ("in /home/al.", "in ~."),
            ("file:///home/al/x", "file://~/x"),
            ("/home/alice", "~ice"),
            ("/run/media/al/disk", "/run/media/<account>/disk"),
            ("z:\\media\\AL", "z:\\media\\<account>"),
            ("al dente, /also", "al dente, /also"),
        ] {
            assert_eq!(linux.text(text), want);
        }
        let windows = cleaner("C:\\Users\\Al\\");
        for text in [
            "c:\\users\\al\\x",
            "C:\\\\Users\\\\Al\\\\x",
            "C:/Users/Al/x",
            "\\\\?\\C:\\Users\\Al\\x",
            "/mnt/c/Users/Al/x",
        ] {
            let clean = windows.text(text);
            assert!(!clean.to_lowercase().contains("al"), "{text}: {clean}");
        }
        assert_eq!(cleaner("/").text("/a/b"), "/a/b");
    }

    #[test]
    fn a_key_and_what_looks_like_a_password_are_in_no_text() {
        let clean = cleaner("/home/al").hiding([(Kind::Mod, "made".to_owned())]);
        let value =
            json!({"why": "asked with made-up-key-0123", "token": "abc", "n": [1, "made it"]});
        for text in [
            clean.json(&value),
            clean.log(&value.to_string()),
            clean.log("cut off {\"apikey\": \"made-up-key-0123"),
            clean.text("made-up-key-0123 password=abc"),
        ] {
            assert!(!text.contains("0123") && !text.contains("abc"), "{text}");
        }
        let back: Value = serde_json::from_str(&clean.json(&value)).unwrap();
        assert_eq!(back["n"][0], 1);
        assert!(!format!("{clean:?}").contains("0123"));
    }

    #[test]
    fn a_log_keeps_its_lines_and_each_is_cleaned() {
        let log = cleaner("/home/al").log("{\"at\":\"/home/al/x\"}\ncut off in /home/al/y");
        assert_eq!(log, "{\"at\":\"~/x\"}\ncut off in ~/y\n");
    }

    #[test]
    fn hidden_names_get_a_stable_word_and_other_words_stay() {
        let clean = cleaner("/home/al").hiding([
            (Kind::Mod, "Ash".to_owned()),
            (Kind::Mod, "[MU] Big Ash".to_owned()),
            (Kind::Plugin, "Ash.esp".to_owned()),
        ]);
        let text = clean.text("Ash, ash.esp, Ashes, [MU] Big Ash!, mods/ASH/x");
        let words: Vec<&str> = text.split(", ").collect();
        assert!(
            words[0].starts_with("mod-") && words[1].starts_with("plugin-"),
            "{text}"
        );
        assert_eq!(words[2], "Ashes");
        assert!(
            words[3].starts_with("mod-") && words[3].ends_with('!'),
            "{text}"
        );
        assert_eq!(words[4], format!("mods/{}/x", words[0]));
        let keys = clean.json(&json!({"Ash.esp": 1, "ash": 2}));
        assert!(
            keys.contains(words[1]) && keys.contains("\"ash\""),
            "{keys}"
        );
    }

    #[test]
    fn the_logs_of_the_newest_runs_go_in_from_the_start_of_a_line() {
        let dir = TempDir::new("bundle-logs");
        for day in 1..=7 {
            let name = format!("2026120{day}T000000-{day}.ndjson");
            std::fs::write(dir.path().join(name), "{}\n").unwrap();
        }
        let engine = "20261207T000000-7.engine-8.ndjson";
        let long = "x".repeat(usize::try_from(LOG_BYTES).unwrap() - 2) + "\nlast\n";
        std::fs::write(dir.path().join(engine), &long).unwrap();
        std::fs::write(dir.path().join("20261207T000000-7.live"), "").unwrap();
        let days = |own| -> Vec<String> {
            let found = logs_for(dir.path(), own);
            found
                .into_iter()
                .map(|(name, _)| name[7..8].to_owned())
                .collect()
        };
        assert_eq!(days(99), ["7", "7", "6", "5", "4", "3"]);
        assert_eq!(days(7), ["7", "7", "6", "5", "4", "3", "2"]);
        let found = logs_for(dir.path(), 99);
        assert_eq!(found[0], (engine.to_owned(), "last\n".to_owned()));
        assert_eq!(logs(&dir.path().join("none")).len(), 0);
    }

    #[test]
    fn the_zip_holds_the_items_and_is_never_written_over_a_file() {
        let dir = TempDir::new("bundle-zip");
        let items = ["a.txt", "logs/b.ndjson"].map(|name| Item {
            name: name.to_owned(),
            what: "made up".to_owned(),
            text: name.repeat(40),
        });
        assert_eq!(zip_of(&items).unwrap(), zip_of(&items).unwrap());
        let file = dir.path().join("report.zip");
        write(&file, &items).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&file).unwrap()).unwrap();
        assert_eq!(zip.len(), 2);
        for item in &items {
            let mut text = String::new();
            zip.by_name(&item.name)
                .unwrap()
                .read_to_string(&mut text)
                .unwrap();
            assert_eq!(text, item.text);
        }
        let why = write(&file, &items).unwrap_err();
        assert!(why.contains("is there already"), "{why}");
        let why = write(&dir.path().join("none/x.zip"), &items).unwrap_err();
        assert!(why.contains("there is no folder"), "{why}");
    }

    #[test]
    fn the_names_of_an_instance_are_its_mods_and_their_plugins() {
        let dir = TempDir::new("bundle-names");
        let folder = dir.path().join("mods/Ash");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Ash.ESP"), "").unwrap();
        std::fs::write(folder.join("readme.txt"), "").unwrap();
        let names = names_in(dir.path());
        assert_eq!(
            names,
            [
                (Kind::Mod, "Ash".to_owned()),
                (Kind::Plugin, "Ash.ESP".to_owned())
            ]
        );
    }
}
