// SPDX-License-Identifier: GPL-3.0-only
//! The rule for a title a reader sees: it says more than the id, and it names no file, crate or function.
//!
//! The rule reads the title only, so it finds names by their form. A name that looks like an ordinary word (a crate
//! without a `-`, a function without its brackets) is left to the review, as is whether a title starts with a verb.

use crate::catalogue::Catalogue;
use crate::check::{Finding, Level};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Where the packages of a workspace are, relative to the repository root.
const CRATE_FOLDERS: &[&str] = &["crates", "engine/crates"];

/// The endings that make a word a file name. A word such as `e.g.` or `0.29.7` is none.
const FILE_ENDINGS: &[&str] = &[
    "bsa", "cfg", "css", "csv", "dds", "dll", "esm", "esp", "exe", "fos", "html", "ini", "js",
    "json", "kf", "lock", "log", "md", "nif", "ps1", "py", "rs", "sh", "sql", "svg", "toml", "ts",
    "tsv", "txt", "vue", "wgsl", "wit", "xml", "yaml", "yml", "zip",
];

/// What may close a word or a title without being part of a name.
const CLOSING: &[char] = &['.', '?', '!', ',', ';', ':'];

/// Checks the title of every feature in the total: a warning, or an error with `check.strict_titles`.
pub fn check(cat: &Catalogue, out: &mut Vec<Finding>) {
    let level = if cat.settings.check.strict_titles {
        Level::Error
    } else {
        Level::Warning
    };
    let crates = crate_names(&cat.root);
    for it in cat.items().filter(|i| i.in_total()) {
        if let Some(problem) = problem(&it.id, &it.title, &crates) {
            out.push(Finding {
                level,
                code: "title",
                message: format!(
                    "{}: the title of `{}` {problem}; say what a player can do",
                    it.file, it.id
                ),
            });
        }
    }
}

/// The names of the packages in the crate folders of a repository; the single words among them (`raul`) are left
/// out, because a title may use such a word.
fn crate_names(root: &Path) -> BTreeSet<String> {
    let folders = CRATE_FOLDERS
        .iter()
        .filter_map(|f| fs::read_dir(root.join(f)).ok());
    folders
        .flatten()
        .filter_map(|e| crate::catalogue::package_from_cargo(&e.ok()?.path()))
        .filter(|name| name.contains('-'))
        .collect()
}

/// What is wrong with the title of the feature with this full id, or nothing.
fn problem(id: &str, title: &str, crates: &BTreeSet<String>) -> Option<String> {
    let bare = title.trim_matches(|c: char| c.is_whitespace() || c == '`' || CLOSING.contains(&c));
    if bare.is_empty() {
        return Some("is empty".into());
    }
    let local = id.rsplit('.').next().unwrap_or(id);
    if bare.eq_ignore_ascii_case(local) || bare.eq_ignore_ascii_case(id) {
        return Some("is only its id".into());
    }
    for word in title.split(|c: char| c.is_whitespace() || "`'\",;".contains(c)) {
        let word = word.trim_end_matches(CLOSING);
        if let Some(name) = function(word) {
            return Some(format!("names the function `{name}`"));
        }
        for part in word.split(['/', '\\', '(', ')', ':']) {
            let part = part.trim_end_matches(CLOSING);
            if is_file(part) {
                return Some(format!("names the file `{part}`"));
            }
            if crates.contains(part) || crates.contains(&part.replace('_', "-")) {
                return Some(format!("names the crate `{part}`"));
            }
        }
    }
    None
}

/// `name(...)` and `a::b`. The plural of `plugin(s)` is no call.
fn function(word: &str) -> Option<&str> {
    let head = word.split('(').next().unwrap_or(word);
    if head.contains("::") {
        return Some(head);
    }
    let rest = &word[head.len()..];
    let plural = rest.starts_with("(s)") || rest.starts_with("(es)");
    let name = !head.is_empty() && head.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    (name && !rest.is_empty() && !plural).then_some(head)
}

/// `name.ending` with one of the known endings; `*.esp` and `.esp` name a kind of file, not a file.
fn is_file(word: &str) -> bool {
    word.rsplit_once('.').is_some_and(|(name, ending)| {
        name.contains(|c: char| c.is_ascii_alphanumeric())
            && FILE_ENDINGS.iter().any(|e| e.eq_ignore_ascii_case(ending))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    fn find(id: &str, title: &str) -> Option<String> {
        let crates = BTreeSet::from(["loot-core".to_string()]);
        problem(id, title, &crates)
    }

    #[test]
    fn a_title_that_says_what_a_player_can_do_is_accepted() {
        for title in [
            "Sort the load order",
            "Install plugin(s) from an archive (zip or 7z), e.g. by hand.",
            "Read *.esp and .esm plugins",
            "Play on Linux/Windows with version 1.4.0",
            "Update raul",
            "Sort core plugins",
        ] {
            assert_eq!(find("sorting.order.sort", title), None, "{title}");
        }
    }

    #[test]
    fn a_title_that_is_only_the_id_is_found() {
        covers(&[ids::check::titles::ID]);
        for title in [
            "globals",
            "`globals`",
            "Globals",
            "metadata.lists.globals",
            "Globals!",
            "`globals`:",
        ] {
            let p = find("metadata.lists.globals", title).unwrap();
            assert_eq!(p, "is only its id", "{title}");
        }
        assert_eq!(find("a.b.c", " ").unwrap(), "is empty");
    }

    #[test]
    fn a_title_that_names_a_file_a_crate_or_a_function_is_found() {
        covers(&[ids::check::titles::NAMES]);
        for (title, says) in [
            ("Read src/state.rs", "the file `state.rs`"),
            ("Write `Plugins.TXT`.", "the file `Plugins.TXT`"),
            ("Sort with loot-core", "the crate `loot-core`"),
            ("Sort (loot_core)", "the crate `loot_core`"),
            ("Check `file(path)`", "the function `file`"),
            ("Call state::of", "the function `state::of`"),
            ("Where is plugins.txt?", "the file `plugins.txt`"),
            ("Read (plugins.txt!) first", "the file `plugins.txt`"),
            ("Sort with loot-core!", "the crate `loot-core`"),
            ("Is it state::of?", "the function `state::of`"),
        ] {
            let p = find("a.b.c", title).unwrap();
            assert_eq!(p, format!("names {says}"), "{title}");
        }
    }

    #[test]
    fn crate_names_come_from_the_crate_folders_without_single_words() {
        let names = crate_names(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        assert!(names.contains("raul-core"), "{names:?}");
        assert!(!names.contains("raul"), "{names:?}");
        assert!(crate_names(Path::new("no/such/folder")).is_empty());
    }
}
