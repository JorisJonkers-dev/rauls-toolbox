// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! A read-only INI reader for `ModOrganizer.ini`, `meta.ini` and `settings.ini` (Qt `QSettings` files). It never
//! writes: Qt-written files are edited line by line by the installer, not re-serialised (research, 2.12 item 5).
#![forbid(unsafe_code)]

mod default_land;

use std::collections::HashMap;

pub use default_land::DefaultLand;

/// Parsed sections and keys, in file order. Section and key lookups ignore case.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ini {
    sections: Vec<(String, Vec<(String, String)>)>,
}

impl Ini {
    /// Parse `text`. Lines starting with `;` or `#` are comments; a `key=value` before any section belongs to
    /// `General` (as `QSettings` has it); a value is everything after the first `=`, trimmed.
    #[must_use]
    pub fn parse(text: &str) -> Ini {
        let mut ini = Ini::default();
        // Where each section is, by its name in lower case. Without it every line would look through all the
        // sections before it, and a long file would take time that grows with the square of its length.
        let mut places: HashMap<String, usize> = HashMap::new();
        let mut place_of = |ini: &mut Ini, name: &str| {
            *places.entry(name.to_ascii_lowercase()).or_insert_with(|| {
                ini.sections.push((name.to_owned(), Vec::new()));
                ini.sections.len() - 1
            })
        };
        // The section the keys go to; none before the first header.
        let mut current = None;
        for line in nvdata_text::lines(text) {
            let line = line.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
            {
                current = Some(place_of(&mut ini, name.trim()));
            } else if let Some((key, value)) = line.split_once('=') {
                let at = match current {
                    Some(at) => at,
                    None => *current.insert(place_of(&mut ini, "General")),
                };
                ini.sections[at]
                    .1
                    .push((key.trim().to_owned(), value.trim().to_owned()));
            }
        }
        ini
    }

    fn section_index(&self, name: &str) -> Option<usize> {
        self.sections
            .iter()
            .position(|(n, _)| n.eq_ignore_ascii_case(name))
    }

    /// The raw value of `key` in `section` (the last one when repeated).
    #[must_use]
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let (_, keys) = &self.sections[self.section_index(section)?];
        keys.iter()
            .rev()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// The raw value of the first `key` in `section`: the line a game reading its own INI uses when the key
    /// is repeated.
    #[must_use]
    pub fn get_first(&self, section: &str, key: &str) -> Option<&str> {
        let (_, keys) = &self.sections[self.section_index(section)?];
        keys.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    /// The value of `key` in `section` as a string with Qt's wrappers removed (see [`qt_string`]).
    #[must_use]
    pub fn get_string(&self, section: &str, key: &str) -> Option<String> {
        self.get(section, key).map(qt_string)
    }

    /// True when the file has the section (even if it is empty).
    #[must_use]
    pub fn has_section(&self, section: &str) -> bool {
        self.section_index(section).is_some()
    }
}

/// A Qt string value as text: `@ByteArray(x)` becomes `x`, surrounding double quotes are removed, and the doubled
/// backslashes Qt writes for a single one are folded (`Z:\\home` is `Z:\home`). Other `@Variant(...)` values are
/// returned unchanged: they are opaque.
#[must_use]
pub fn qt_string(raw: &str) -> String {
    let raw = raw.trim();
    if raw.starts_with("@Variant(") {
        return raw.to_owned();
    }
    let inner = raw
        .strip_prefix("@ByteArray(")
        .and_then(|r| r.strip_suffix(')'))
        .unwrap_or(raw);
    let inner = inner
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .unwrap_or(inner);
    inner.replace("\\\\", "\\")
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{covers, ids};
    use proptest::prelude::*;
    use std::fmt::Write as _;

    const SAMPLE: &str = "[General]\r\ngameName=TTW\r\ngamePath=@ByteArray(Z:\\\\home\\\\u\\\\Game)\r\n; comment\r\n\r\n[Settings]\r\nbase_directory=\r\n[General]\r\nextra=1\r\n";

    #[test]
    fn sections_keys_and_wrappers() {
        covers(&[ids::formats::data_files::INI_READER]);
        let ini = Ini::parse(SAMPLE);
        assert_eq!(ini.get("general", "GAMENAME"), Some("TTW"));
        assert_eq!(
            ini.get_string("General", "gamePath").unwrap(),
            "Z:\\home\\u\\Game"
        );
        assert_eq!(ini.get("Settings", "base_directory"), Some(""));
        assert_eq!(
            ini.get("General", "extra"),
            Some("1"),
            "a repeated section is merged"
        );
        assert!(ini.has_section("settings") && !ini.has_section("Nope"));
        assert_eq!(ini.get("Nope", "x"), None);
        assert_eq!(ini.get("General", "missing"), None);
    }

    #[test]
    fn keys_before_a_section_belong_to_general_and_the_last_value_wins() {
        let ini = Ini::parse("a=1\nb = two = three\na=2\n");
        assert_eq!(ini.get("General", "a"), Some("2"));
        assert_eq!(ini.get("General", "b"), Some("two = three"));
    }

    #[test]
    fn qt_strings() {
        covers(&[ids::formats::data_files::INI_READER]);
        assert_eq!(
            qt_string("@ByteArray(TTW Wasteland Survival Guide)"),
            "TTW Wasteland Survival Guide"
        );
        assert_eq!(qt_string("\"quoted \\\\ value\""), "quoted \\ value");
        assert_eq!(qt_string("@Variant(\\0\\0\\0)"), "@Variant(\\0\\0\\0)");
        assert_eq!(qt_string("plain"), "plain");
    }

    /// A reader of the same rules that does nothing clever: it looks through all it has for every line.
    fn simple_reader(text: &str) -> Vec<(String, Vec<(String, String)>)> {
        let mut found: Vec<(String, Vec<(String, String)>)> = Vec::new();
        let mut section = "General".to_owned();
        for line in text.split('\n').map(str::trim) {
            let header = line.starts_with('[') && line.ends_with(']') && line.len() > 1;
            if header {
                line[1..line.len() - 1].trim().clone_into(&mut section);
            }
            let pair = if header || line.starts_with([';', '#']) {
                None
            } else {
                line.split_once('=')
            };
            if !header && pair.is_none() {
                continue;
            }
            if !found
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(&section))
            {
                found.push((section.clone(), Vec::new()));
            }
            let (_, keys) = found
                .iter_mut()
                .find(|(name, _)| name.eq_ignore_ascii_case(&section))
                .unwrap();
            keys.extend(pair.map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned())));
        }
        found
    }

    /// A line of an INI file: headers that differ only in case, keys with and without a section, and lines that
    /// are neither.
    fn line() -> impl Strategy<Value = String> {
        prop_oneof![
            "\\[ ?(General|general|A|a|\u{c4}|\u{e4}|)?\\] ?",
            "[ab]{0,2} ?= ?[a-c=\\[]{0,3}",
            "[;#\\[\\]=A \t\r]{0,4}",
        ]
    }

    #[test]
    fn a_long_file_is_read_in_time() {
        const COUNT: usize = 160_000;
        covers(&[ids::formats::data_files::INI_READER]);
        // The reader that looked through all sections for every line took 20 s for this in a release build; the
        // one that does not takes a tenth of a second. The limit is far from both, so a busy machine passes.
        let mut text = String::new();
        for n in 0..COUNT {
            let _ = writeln!(text, "[Section{n}]\nkey={n}");
        }
        let start = std::time::Instant::now();
        let ini = Ini::parse(&text);
        let took = start.elapsed();
        assert_eq!(ini.sections.len(), COUNT);
        assert_eq!(ini.get("section159999", "KEY"), Some("159999"));
        assert!(took.as_secs() < 10, "took {took:?}");
    }

    proptest! {
        #[test]
        fn any_text_reads_as_the_simple_reader_has_it(
            lines in proptest::collection::vec(line(), 0..24),
            crlf in any::<bool>(),
        ) {
            let text = lines.join(if crlf { "\r\n" } else { "\n" });
            prop_assert_eq!(Ini::parse(&text).sections, simple_reader(&text));
        }

        #[test]
        fn parsing_never_panics(text in ".{0,300}") {
            let ini = Ini::parse(&text);
            let _ = ini.get("General", "a");
            let _ = qt_string(&text);
        }
    }
}
