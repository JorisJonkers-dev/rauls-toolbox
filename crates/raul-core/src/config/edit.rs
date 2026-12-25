// SPDX-License-Identifier: GPL-3.0-only
//! Changes to single keys of a settings file. The file is the player's: only the line of the key changes, so the
//! comments, the order and the keys that this build does not know stay as they are.
//!
//! A line editor knows the usual way to write such a file, not every way that TOML allows. So the result is read back,
//! and a file where it is not exactly the change that was meant is left alone, with an error that says what to write.

use std::ops::Range;
use std::path::{Path, PathBuf};

use nvbase_files::{Atomic, OsFs};
use toml::{Table, Value};

use super::ConfigError;

/// A settings file as it was read, and its text with the changes so far. Nothing is written before
/// [`SettingsText::write`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsText {
    file: PathBuf,
    before: Option<String>,
    text: String,
    changed: bool,
}

impl SettingsText {
    /// Reads `file`. A file that is not there is read as `new`, and is made by [`SettingsText::write`]. When `file` is a
    /// link, the file it points to is read and later replaced, and the link stays.
    ///
    /// # Errors
    /// [`ConfigError::Unreadable`] when it cannot be read.
    pub fn read(file: &Path, new: &str) -> Result<Self, ConfigError> {
        let file = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_owned());
        let before = text_of(&file)?;
        let text = before.clone().unwrap_or_else(|| new.to_owned());
        Ok(Self {
            file,
            before,
            text,
            changed: false,
        })
    }

    /// The file it was read from.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The text, with the changes so far.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Sets `key` of `table` (`[instances]` is `Some("instances")`, the keys before any table are `None`), or takes it
    /// out when `value` is None. Taking out a key that is not there changes nothing.
    ///
    /// # Errors
    /// [`ConfigError::Unreadable`] when the text is not TOML, or is written in a way that a change of one line does not
    /// fit. The text then stays as it was.
    pub fn put(
        &mut self,
        table: Option<&str>,
        key: &str,
        value: Option<&Value>,
    ) -> Result<(), ConfigError> {
        let unreadable =
            |why: &str| ConfigError::Unreadable(format!("{}: {why}", self.file.display()));
        let mut wanted: Table = self
            .text
            .parse()
            .map_err(|error| unreadable(&format!("{error}")))?;
        let cannot = || {
            let line = value.map_or_else(
                || format!("take `{key}` out"),
                |value| format!("write `{key} = {value}`"),
            );
            let place = table.map_or_else(
                || "above the first table".to_owned(),
                |table| format!("under [{table}]"),
            );
            unreadable(&format!(
                "it is written in a way that raul cannot change without losing something. It was left as it is; {line} \
                 {place} yourself"
            ))
        };
        apply(&mut wanted, table, key, value).ok_or_else(cannot)?;
        let changed = with_line(&self.text, table, key, value);
        if changed.parse::<Table>().ok().as_ref() != Some(&wanted) {
            return Err(cannot());
        }
        self.changed |= self.text != changed;
        self.text = changed;
        Ok(())
    }

    /// Writes the text in one step, when something was changed. Returns whether it wrote.
    ///
    /// # Errors
    /// [`ConfigError::Unreadable`] when another program changed the file since it was read; it is left as it is then.
    /// [`ConfigError::WriteFailed`] when it cannot be written.
    pub fn write(&self) -> Result<bool, ConfigError> {
        if !self.changed {
            return Ok(false);
        }
        if text_of(&self.file)? != self.before {
            return Err(ConfigError::Unreadable(format!(
                "{} was changed in the meantime, so it was left as it is",
                self.file.display()
            )));
        }
        Atomic::new()
            .write(&OsFs, &self.file, self.text.as_bytes())
            .map_err(|error| ConfigError::WriteFailed(error.to_string()))
    }
}

/// The text of `file`, or None when there is no such file.
fn text_of(file: &Path) -> Result<Option<String>, ConfigError> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ConfigError::Unreadable(format!(
            "{}: {error}",
            file.display()
        ))),
    }
}

/// The change to what the file means. None when something that is no table is in the way.
fn apply(root: &mut Table, table: Option<&str>, key: &str, value: Option<&Value>) -> Option<()> {
    let mut inside = root;
    for name in table.into_iter().flat_map(|table| table.split('.')) {
        if value.is_none() && !inside.contains_key(name) {
            return Some(());
        }
        inside = inside
            .entry(name)
            .or_insert_with(|| Table::new().into())
            .as_table_mut()?;
    }
    match value {
        Some(value) => inside.insert(key.to_owned(), value.clone()),
        None => inside.remove(key),
    };
    Some(())
}

/// The name of the table that `line` begins, when it is a header.
fn header(line: &str) -> Option<&str> {
    let (name, _) = line.trim_start().strip_prefix('[')?.split_once(']')?;
    Some(name.trim())
}

/// The lines of `table`: from after its header, or from the start of the file, to the next header.
fn lines_of(lines: &[String], table: Option<&str>) -> Option<Range<usize>> {
    let start = match table {
        None => 0,
        Some(name) => 1 + lines.iter().position(|line| header(line) == Some(name))?,
    };
    let length = lines[start..]
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .unwrap_or(lines.len() - start);
    Some(start..start + length)
}

/// The comment at the end of `line`, with the space before it. It begins at the first `#` that has a whole value
/// before it.
fn comment(line: &str) -> String {
    line.match_indices('#')
        .map(|(at, _)| at)
        .find(|at| line[..*at].parse::<Table>().is_ok())
        .map_or_else(String::new, |at| format!(" {}", line[at..].trim_end()))
}

fn with_line(text: &str, table: Option<&str>, key: &str, value: Option<&Value>) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    let part = lines_of(&lines, table);
    let found = part.clone().and_then(|mut part| {
        part.find(|at| {
            lines[*at]
                .split_once('=')
                .is_some_and(|(name, _)| name.trim() == key)
        })
    });
    match (found, value) {
        (None, None) => {}
        (Some(at), None) => {
            lines.remove(at);
        }
        (Some(at), Some(value)) => {
            let line = &lines[at];
            let ending = &line[line.trim_end_matches(['\r', '\n']).len()..];
            lines[at] = format!("{key} = {value}{}{ending}", comment(line));
        }
        (None, Some(value)) => {
            if let Some(last) = lines.last_mut().filter(|last| !last.ends_with('\n')) {
                last.push_str(end);
            }
            let line = format!("{key} = {value}{end}");
            if let Some(part) = part {
                // After the last key, so that a comment above the next table stays with that table.
                let after = part
                    .clone()
                    .rev()
                    .find(|at| !matches!(lines[*at].trim_start().chars().next(), None | Some('#')))
                    .map_or(part.start, |at| at + 1);
                lines.insert(after, line);
            } else {
                if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                    lines.push(end.to_owned());
                }
                lines.push(format!("[{}]{end}", table.unwrap_or_default()));
                lines.push(line);
            }
        }
    }
    lines.concat()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;

    use super::*;

    fn word(text: &str) -> Value {
        Value::String(text.to_owned())
    }

    fn changed(text: &str, table: Option<&str>, key: &str, value: Option<&Value>) -> String {
        let mut read = SettingsText {
            file: PathBuf::from("settings.toml"),
            before: None,
            text: text.to_owned(),
            changed: false,
        };
        match read.put(table, key, value) {
            Ok(()) => read.text,
            Err(why) => {
                assert_eq!(read.text, text, "a refusal changes nothing");
                format!("refused: {why}")
            }
        }
    }

    #[test]
    fn a_key_is_changed_in_its_line_and_everything_else_stays() {
        let text = "# mine\nschema_version = 1\n\n[game]\n  newvegas = \"/old#1\"  # the good one\nother = 3\n";
        assert_eq!(
            changed(text, Some("game"), "newvegas", Some(&word("/new"))),
            "# mine\nschema_version = 1\n\n[game]\nnewvegas = \"/new\" # the good one\nother = 3\n"
        );
        assert_eq!(
            changed(text, Some("game"), "newvegas", None),
            "# mine\nschema_version = 1\n\n[game]\nother = 3\n"
        );
        assert_eq!(changed(text, Some("game"), "fallout3", None), text);
        assert_eq!(changed(text, Some("none"), "fallout3", None), text);
    }

    #[test]
    fn a_new_key_goes_after_the_last_of_its_table_and_a_new_table_to_the_end() {
        let text = "a = 1\n\n# the game\n[game]\nnewvegas = \"/g\"\n\n# more\n[more]\nb = 2";
        assert_eq!(
            changed(text, None, "z", Some(&Value::Boolean(true))),
            "a = 1\nz = true\n\n# the game\n[game]\nnewvegas = \"/g\"\n\n# more\n[more]\nb = 2\n"
        );
        assert_eq!(
            changed(text, Some("game"), "fallout3", Some(&word("/f"))),
            "a = 1\n\n# the game\n[game]\nnewvegas = \"/g\"\nfallout3 = \"/f\"\n\n# more\n[more]\nb = 2\n"
        );
        assert_eq!(
            changed("a = 1\r\n", Some("instances"), "current", Some(&word("x"))),
            "a = 1\r\n\r\n[instances]\r\ncurrent = \"x\"\r\n"
        );
        assert_eq!(
            changed("", None, "z", Some(&Value::Boolean(false))),
            "z = false\n"
        );
        let list = "[instances.folders]\nx = \"/x\"\n";
        assert_eq!(
            changed(list, Some("instances"), "current", Some(&word("x"))),
            "[instances.folders]\nx = \"/x\"\n\n[instances]\ncurrent = \"x\"\n"
        );
    }

    #[test]
    fn a_file_written_another_way_is_left_alone_with_the_line_to_write() {
        for text in [
            "game = { newvegas = \"/old\" }\n",
            "game.newvegas = \"/old\"\n",
            "game = 3\n",
            "[game]\nnewvegas = \"\"\"/old\n\"\"\"\n",
            "not toml",
        ] {
            let why = changed(text, Some("game"), "newvegas", Some(&word("/new")));
            assert!(why.starts_with("refused: "), "{text}: {why}");
        }
        let why = changed("game = 3\n", Some("game"), "newvegas", Some(&word("/new")));
        assert!(
            why.contains("write `newvegas = \"/new\"` under [game] yourself"),
            "{why}"
        );
    }

    #[test]
    fn a_file_is_made_changed_and_never_written_over_a_change_of_somebody_else() {
        let dir = TempDir::new("settings-text");
        let file = dir.path().join("deep/settings.toml");
        let mut new = SettingsText::read(&file, "schema_version = 1\n").unwrap();
        new.put(None, "on", Some(&Value::Boolean(true))).unwrap();
        assert!(
            !SettingsText::read(&file, "a = 1\n")
                .unwrap()
                .write()
                .unwrap()
        );
        assert!(!file.exists());
        assert!(new.write().unwrap());
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(text, "schema_version = 1\non = true\n");
        assert!(!SettingsText::read(&file, "").unwrap().write().unwrap());
        let mut late = SettingsText::read(&file, "").unwrap();
        late.put(None, "on", None).unwrap();
        std::fs::write(&file, "theirs = 1\n").unwrap();
        let why = late.write().unwrap_err().to_string();
        assert!(why.contains("changed in the meantime"), "{why}");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "theirs = 1\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_file_stays_a_link() {
        let dir = TempDir::new("settings-link");
        let target = dir.path().join("target.toml");
        let link = dir.path().join("link.toml");
        std::fs::write(&target, "on = false\n").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let mut read = SettingsText::read(&link, "").unwrap();
        read.put(None, "on", Some(&Value::Boolean(true))).unwrap();
        read.write().unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "on = true\n");
        assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    }
}
