// SPDX-License-Identifier: GPL-3.0-only

//! The entries of the job registry, and the runner the window calls.
//!
//! [`registry`] returns every job of this build, sorted and without global state. Every family of commands has a file
//! with a function `family` that returns its jobs and its groups, and one line in [`registry`]. Adding a job means
//! writing its request and outcome types in the crate that does the work, and one entry with its spec in the file of
//! its family; the command line, the tool server and the window show it with no further code.
//!
//! A job that changes an Instance is made with [`on_instance()`], which takes the lock and refuses a plan that is out
//! of date. The module `nvmod` carries a job of `nvmod-api` over. What a job needs of the machine is in [`Env`].

#![forbid(unsafe_code)]

mod account;
mod backup;
mod config_file;
mod doctor;
mod engine;
mod env;
mod family;
mod game;
mod inspect;
mod instance;
mod lod;
mod logs;
#[cfg(test)]
mod mod_manager_tests;
mod modlist;
mod mods;
mod nvmod;
mod on_instance;
mod packages;
mod picks;
mod play;
mod plugins;
mod profile;
mod report;
mod runner;
mod saves;
mod seams;
mod settings;
mod setup;
mod sort;
mod tools;
mod ttw;
mod update;
mod verify;
mod version;

use raul_job::{Registry, RegistryError, SpecError};

use crate::family::Family;

pub use account::{Answers, TypedKey};
pub use config_file::{
    FILE_NAME, FOLDER_ENV, INSTANCE_NAME, NewInstance, Settings, config_folder, env_from, load_env,
    parse,
};
pub use doctor::{Checked, CommandReady, CommandState, DoctorRequest, FailOn, check_request};
pub use env::{Env, KnownInstance};
pub use nvplay_install::{Places, Platform};
pub use on_instance::{NamesInstance, on_instance};
/// The version of Raul, for the drivers that show it (docs/features/releases.md).
pub use raul_core::build_info::VERSION;
pub use raul_job::Plan;
pub use runner::{RunEvent, RunHandle, RunResult, Runner, StartError, run_event_schema};
pub use seams::{
    Engines, Exit, Fetches, Held, InstanceLocks, NexusKeys, Program, Programs, Stores, Typing,
};
pub use verify::{VerifyRequestIn, verify_request};

/// Why the registry cannot be built. A test of this crate shows that it can.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// A spec is malformed.
    Spec(SpecError),
    /// The jobs do not fit together.
    Registry(RegistryError),
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Spec(error) => write!(f, "a job spec is malformed: {error}"),
            Self::Registry(error) => write!(f, "the registry is wrong: {error}"),
        }
    }
}

impl std::error::Error for BuildError {}

/// What each family brings, one line for each.
fn families(env: &Env) -> Result<Vec<Family>, SpecError> {
    Ok(vec![
        account::family(env)?,
        backup::family(env)?,
        doctor::family(env)?,
        engine::family(env)?,
        game::family(env)?,
        inspect::family(env)?,
        instance::family(env)?,
        lod::family(env)?,
        logs::family(env)?,
        modlist::family(env)?,
        mods::family(env)?,
        packages::family(env)?,
        picks::family(env)?,
        play::family(env)?,
        plugins::family(env)?,
        profile::family(env)?,
        report::family(env)?,
        saves::family(env)?,
        settings::family(env)?,
        setup::family(env)?,
        sort::family(env)?,
        tools::family(env)?,
        ttw::family(env)?,
        update::family(env)?,
        verify::family(env)?,
        version::family()?,
    ])
}

/// The registry of `families`. A group that no job is in is left out, so it shows nowhere.
fn build(families: Vec<Family>) -> Result<Registry, RegistryError> {
    let (mut jobs, mut groups) = (Vec::new(), Vec::new());
    for family in families {
        jobs.extend(family.jobs);
        groups.extend(family.groups);
    }
    groups.retain(|(group, _)| {
        jobs.iter().any(|job| {
            let path = &job.spec().path;
            path.len() > group.len() && path.starts_with(group)
        })
    });
    Registry::new(jobs, groups)
}

/// Every job of the player's build, sorted by command path.
///
/// # Errors
///
/// Fails when an entry's spec is malformed or two entries clash.
pub fn registry(env: &Env) -> Result<Registry, BuildError> {
    build(families(env).map_err(BuildError::Spec)?).map_err(BuildError::Registry)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use nvbase_jobs::{Failure, Outcome};
    use raul_job::{Entry, Face, JobSpec, ToolSet, Verdict};

    use super::*;

    #[derive(serde::Serialize, schemars::JsonSchema)]
    struct Out {}

    /// A family with one made-up job at `path`.
    fn made_up(path: &[&str]) -> Family {
        let spec = JobSpec::of::<DoctorRequest, Out>(path, "S.", "H.", "p").finish();
        Family::new().job(Arc::new(Entry::new(
            spec.unwrap(),
            |_: DoctorRequest, _, _| Outcome::<Out, Failure>::Completed(Out {}),
            |_| String::new(),
            |_| Verdict::Clean,
        )))
    }

    #[test]
    fn the_registry_has_every_job_of_every_family_once_and_by_its_command() {
        let env = Env::default();
        let given: BTreeSet<Vec<String>> = families(&env)
            .unwrap()
            .into_iter()
            .flat_map(|family| family.jobs)
            .map(|job| job.spec().path.clone())
            .collect();
        let listed: Vec<Vec<String>> = registry(&env)
            .unwrap()
            .specs()
            .map(|spec| spec.path.clone())
            .collect();
        assert_eq!(listed, given.into_iter().collect::<Vec<_>>());
    }

    #[test]
    fn every_job_is_documented_and_has_a_page() {
        for spec in registry(&Env::default()).unwrap().specs() {
            assert!(
                !spec.summary.is_empty() && !spec.help.is_empty(),
                "{}",
                spec.name
            );
            assert!(!spec.page.is_empty(), "{}", spec.name);
            assert!(
                spec.params.iter().all(|param| !param.help.is_empty()),
                "{}",
                spec.name
            );
        }
    }

    #[test]
    fn the_same_entry_twice_is_refused_by_name_and_path() {
        let family = || made_up(&["toys", "find"]).group(&["toys"], "Toys.");
        let error = build(vec![family(), family()]).unwrap_err();
        assert_eq!(error, RegistryError::DuplicatePath("toys find".to_owned()));
    }

    #[test]
    fn a_group_without_a_job_is_nowhere_and_shows_when_another_family_puts_a_job_in_it() {
        let toys = || Family::new().group(&["toys"], "Made-up toys.");
        let empty = build(vec![toys(), made_up(&["other"])]).unwrap();
        assert_eq!(empty.groups(), []);
        let schema = empty.schema_document().to_string();
        assert!(!schema.contains("Made-up toys."), "{schema}");
        let filled = build(vec![toys(), made_up(&["toys", "find"])]).unwrap();
        assert_eq!(filled.groups(), toys().groups);
    }

    #[test]
    fn no_two_families_give_a_summary_for_the_same_group() {
        let mut seen = BTreeSet::new();
        for (path, _) in families(&Env::default())
            .unwrap()
            .into_iter()
            .flat_map(|family| family.groups)
        {
            assert!(seen.insert(path.clone()), "{path:?}");
        }
    }

    /// The tool server lists a job that changes nothing by its name, and one that changes something by its plan.
    #[test]
    fn a_job_for_the_tool_server_changes_nothing_or_has_a_plan_to_list() {
        for job in registry(&Env::default()).unwrap().jobs() {
            let spec = job.spec();
            if spec.tool_set == ToolSet::Player && spec.faces.contains(Face::Mcp) {
                assert!(
                    !spec.changes || job.plans(),
                    "{} changes something and has no plan, so no tool lists it: leave the tool server out of its faces",
                    spec.name
                );
            }
        }
    }

    #[test]
    fn the_build_error_says_what_failed() {
        let spec = BuildError::Spec(SpecError("x".to_owned()));
        assert_eq!(spec.to_string(), "a job spec is malformed: x");
        let clash = BuildError::Registry(RegistryError::DuplicateName("n".to_owned()));
        assert_eq!(
            clash.to_string(),
            "the registry is wrong: two jobs are named `n`"
        );
    }

    #[test]
    fn a_group_at_the_path_of_a_job_with_nothing_below_it_is_left_out() {
        let family = made_up(&["toys"]).group(&["toys"], "Made-up toys.");
        assert_eq!(build(vec![family]).unwrap().groups(), []);
    }

    /// The words that the ticket replaced, as they stand in a text. Each is built from parts, so that no literal of this
    /// file trips the scan of `no_text_in_the_sources_uses_an_old_word_or_a_wrong_plural`. A phrase that right English
    /// uses too is not here: "has to go back to the middle" is allowed, and only "go back to the version" is an old word.
    const OLD_WORDS: &[&str] = &[
        concat!("snap", "shot"),
        concat!("make ", "active"),
        concat!("makes ", "active"),
        concat!("made ", "active"),
        concat!("make ", "inactive"),
        concat!("makes ", "inactive"),
        concat!("made ", "inactive"),
        concat!("move a mod ", "to the trash"),
        concat!("moves a mod ", "to the trash"),
        concat!("install ", "again"),
        concat!("installs ", "again"),
        concat!("install it ", "again"),
        concat!("installs it ", "again"),
        concat!("get the ", "archives"),
        concat!("gets the ", "archives"),
        concat!("got the ", "archives"),
        concat!("fe", "tch"),
        concat!("add the ", "separator"),
        concat!("adds the ", "separator"),
        concat!("record ", "as stable"),
        concat!("records ", "as stable"),
        concat!("recorded ", "as stable"),
        concat!("drop what ", "changed"),
        concat!("drops what ", "changed"),
        concat!("staging ", "tree"),
        concat!("staging ", "run"),
        concat!("staged ", "data"),
        concat!("go back to ", "the version"),
        concat!("goes back to ", "the version"),
        concat!("get a ", "newer"),
        concat!("take one ", "setting"),
        concat!("takes one ", "setting"),
        concat!("(", "s)"),
        concat!("(", "es)"),
        concat!("(", "ies)"),
    ];

    /// The verbs that mean "restore" or "undo" when "back" follows them, also with words between.
    const BACK_VERBS: &[&str] = &[
        "take", "takes", "took", "taken", "put", "puts", "bring", "brings", "brought",
    ];

    /// How many words may stand between such a verb and its "back".
    const BETWEEN: usize = 4;

    /// The first old word or old phrase of `text`.
    fn old_word(text: &str) -> Option<String> {
        let cleaned = without_command_names(text).to_lowercase();
        if let Some(old) = OLD_WORDS.iter().find(|old| cleaned.contains(**old)) {
            return Some((*old).to_owned());
        }
        cleaned
            .split(['.', ';', ':', '!', '?', ','])
            .find_map(|sentence| {
                let words: Vec<&str> = sentence
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .filter(|word| !word.is_empty())
                    .collect();
                words.iter().enumerate().find_map(|(at, verb)| {
                    let near = words.iter().skip(at + 1).take(BETWEEN + 1);
                    (BACK_VERBS.contains(verb) && near.into_iter().any(|word| *word == "back"))
                        .then(|| format!("{verb} ... back"))
                })
            })
    }

    #[test]
    fn an_old_phrase_is_found_with_words_between_and_right_english_is_not_refused() {
        assert!(old_word(concat!("One undo takes the whole sort ", "back.")).is_some());
        assert!(old_word(concat!("it puts the lists ", "back")).is_some());
        assert_eq!(old_word("the backup is pinned"), None);
        assert_eq!(old_word("the stick goes to the middle again"), None);
        assert_eq!(old_word("put it here. Then go on, and look back"), None);
        assert_eq!(old_word("has to go back to the middle"), None);
    }

    #[test]
    fn a_text_that_a_concat_builds_is_read_as_one() {
        let source = r#"format!(concat!("the ", "snapshot is gone"))"#;
        assert_eq!(
            concat_texts(source),
            [(1, "the snapshot is gone".to_owned())]
        );
        assert_eq!(concat_texts("concat!(\"\", \"\")"), []);
    }

    /// A text that names a command may use its name, even when it holds an old word.
    fn without_command_names(text: &str) -> String {
        let mut cleaned = text.to_owned();
        for command in [
            "raul backup restore",
            "raul backup list",
            "raul backup create",
            "raul backup prune",
            "raul backup pin",
            "raul backup unpin",
            "raul engine rollback",
            "raul engine update",
            "raul modlist fetch",
            "raul tools fetch",
            "raul profile stage",
            "raul profile stable record",
            "raul profile stable revert",
            "raul profile versions revert",
            "raul profile versions discard",
            "raul instance undo",
            "raul mods enable",
            "raul mods remove",
            "raul modlist install",
            // The doc comments of a command and of a state name them without `raul`.
            "`modlist fetch`",
            "`tools fetch`",
            "`not-fetched`",
        ] {
            cleaned = cleaned.replace(command, "");
        }
        cleaned
    }

    /// The texts under the keys of `value` that a person reads: the help and the descriptions, which the doc comments
    /// of a request and of an outcome become.
    fn read_texts(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, value) in map {
                    match value.as_str() {
                        // A title of one word is the name of a type, not a text.
                        Some(text)
                            if matches!(
                                key.as_str(),
                                "summary" | "help" | "description" | "no_plan"
                            ) || (key == "title" && text.contains(' ')) =>
                        {
                            out.push(text.to_owned());
                        }
                        _ => read_texts(value, out),
                    }
                }
            }
            serde_json::Value::Array(list) => {
                for value in list {
                    read_texts(value, out);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn no_help_or_title_of_a_command_uses_an_old_word() {
        let registry = registry(&Env::default()).unwrap();
        for spec in registry.specs() {
            let mut texts = Vec::new();
            read_texts(&serde_json::to_value(spec).unwrap(), &mut texts);
            for text in texts {
                let old = old_word(&text);
                assert_eq!(old, None, "`{}` says: {text}", spec.name);
            }
        }
        for (_, title) in registry.groups() {
            assert_eq!(old_word(title), None, "a group says: {title}");
        }
    }

    /// Whether `literal` is one small word, which names code and not a thing for people: a
    /// field of `--json`, a command word, a status code, a path. The ticket keeps those.
    /// A text for people of one lowercase word cannot be told from such a name by its
    /// shape alone, so the scan passes those by: it sees every other text, also one that
    /// a `concat!` builds from parts.
    fn is_code_word(literal: &str) -> bool {
        !literal.is_empty()
            && literal.chars().all(|c| {
                c.is_ascii_lowercase()
                    || c.is_ascii_digit()
                    || matches!(c, '_' | '.' | '-' | '/' | '{' | '}')
            })
    }

    /// The crates whose texts Raul prints: this one, and those whose texts it passes on.
    fn crates_with_texts() -> Vec<PathBuf> {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut out = vec![here.to_path_buf()];
        for entry in std::fs::read_dir(here.parent().unwrap()).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let passed_on = matches!(name.as_str(), "raul-core" | "raul-drivers" | "raul-modlist")
                || (name.starts_with("nvmod-") && name != "nvmod-testkit");
            if passed_on {
                out.push(path);
            }
        }
        out.sort();
        out
    }

    /// `source` up to its test module. The tests of another crate may name the old words.
    fn without_test_module(source: &str) -> &str {
        source
            .match_indices("#[cfg(test)]\n")
            .find(|(at, mark)| {
                let next = source[at + mark.len()..].lines().next().unwrap_or_default();
                next.trim_start_matches("pub(crate) ").starts_with("mod ") && next.ends_with('{')
            })
            .map_or(source, |(at, _)| &source[..at])
    }

    /// The `.rs` files under `root`, sorted by their path against `root`.
    fn rs_files_under(root: &Path) -> Vec<(String, PathBuf)> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                    let name = path
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned();
                    out.push((name, path));
                }
            }
        }
        out.sort();
        out
    }

    /// The string literals of `source` and the line each starts on. Line and block comments
    /// are left out, a `\` at the end of a line skips the whitespace of the next line, as
    /// Rust does, and a char literal is told from a lifetime.
    fn string_literals(source: &str) -> Vec<(usize, String)> {
        let bytes = source.as_bytes();
        let n = bytes.len();
        let (mut i, mut line) = (0usize, 1usize);
        let mut out = Vec::new();
        while i < n {
            match bytes[i] {
                b'\n' => {
                    line += 1;
                    i += 1;
                }
                b'/' if i + 1 < n && bytes[i + 1] == b'/' => {
                    while i < n && bytes[i] != b'\n' {
                        i += 1;
                    }
                }
                b'/' if i + 1 < n && bytes[i + 1] == b'*' => {
                    let mut depth = 1usize;
                    i += 2;
                    while i < n && depth > 0 {
                        match bytes[i] {
                            b'\n' => {
                                line += 1;
                                i += 1;
                            }
                            b'/' if i + 1 < n && bytes[i + 1] == b'*' => {
                                depth += 1;
                                i += 2;
                            }
                            b'*' if i + 1 < n && bytes[i + 1] == b'/' => {
                                depth -= 1;
                                i += 2;
                            }
                            _ => i += 1,
                        }
                    }
                }
                b'r' => {
                    i = raw_string(bytes, i, &mut line, &mut out).unwrap_or(i + 1);
                }
                b'b' if i + 1 < n && bytes[i + 1] == b'r' => {
                    i = raw_string(bytes, i + 1, &mut line, &mut out).unwrap_or(i + 1);
                }
                b'"' => {
                    i = plain_string(bytes, i, &mut line, &mut out);
                }
                b'b' if i + 1 < n && bytes[i + 1] == b'"' => {
                    i = plain_string(bytes, i + 1, &mut line, &mut out);
                }
                b'\'' => {
                    i = char_or_lifetime(bytes, i);
                }
                _ => i += 1,
            }
        }
        out
    }

    /// The end of a raw string whose `r` stands at `start`, its content pushed to `out`;
    /// `None` when the `r` is only a letter of a word.
    fn raw_string(
        bytes: &[u8],
        start: usize,
        line: &mut usize,
        out: &mut Vec<(usize, String)>,
    ) -> Option<usize> {
        let n = bytes.len();
        let j = start + 1;
        if j >= n {
            return None;
        }
        let (hashes, open) = if bytes[j] == b'"' {
            (0usize, j)
        } else {
            let mut h = j;
            while h < n && bytes[h] == b'#' {
                h += 1;
            }
            if h < n && bytes[h] == b'"' && h > j {
                (h - j, h)
            } else {
                return None;
            }
        };
        let mut terminator = vec![b'"'];
        terminator.extend(std::iter::repeat_n(b'#', hashes));
        let start_line = *line;
        let content_start = open + 1;
        let mut k = content_start;
        while k + terminator.len() <= n {
            if bytes[k..k + terminator.len()] == terminator[..] {
                let content = String::from_utf8_lossy(&bytes[content_start..k]).into_owned();
                *line += content.matches('\n').count();
                out.push((start_line, content));
                return Some(k + terminator.len());
            }
            k += 1;
        }
        let content = String::from_utf8_lossy(&bytes[content_start..]).into_owned();
        *line += content.matches('\n').count();
        out.push((start_line, content));
        Some(n)
    }

    /// The end of a plain string whose first `"` stands at `open`, its content pushed to
    /// `out`. Escapes stay as they are written; a `\` before a newline skips the newline
    /// and the whitespace that follows it, as Rust does.
    fn plain_string(
        bytes: &[u8],
        open: usize,
        line: &mut usize,
        out: &mut Vec<(usize, String)>,
    ) -> usize {
        let n = bytes.len();
        let start_line = *line;
        let mut buf: Vec<u8> = Vec::new();
        let mut k = open + 1;
        while k < n {
            match bytes[k] {
                b'\\' if k + 1 < n && bytes[k + 1] == b'\n' => {
                    *line += 1;
                    k += 2;
                    while k < n && matches!(bytes[k], b' ' | b'\t' | b'\r') {
                        k += 1;
                    }
                }
                b'\\' => {
                    buf.push(bytes[k]);
                    if k + 1 < n {
                        buf.push(bytes[k + 1]);
                    }
                    k += 2;
                }
                b'"' => {
                    out.push((start_line, String::from_utf8_lossy(&buf).into_owned()));
                    return k + 1;
                }
                b'\n' => {
                    *line += 1;
                    buf.push(b'\n');
                    k += 1;
                }
                c => {
                    buf.push(c);
                    k += 1;
                }
            }
        }
        out.push((start_line, String::from_utf8_lossy(&buf).into_owned()));
        n
    }

    /// The end of a char literal whose `'` stands at `quote`, or just past the `'` of a
    /// lifetime. One char between two quotes is a char literal, a longer name a lifetime.
    fn char_or_lifetime(bytes: &[u8], quote: usize) -> usize {
        let n = bytes.len();
        if quote + 1 < n && bytes[quote + 1] == b'\\' {
            // an escaped char, like '\n' or '\''
            let mut k = quote + 2;
            if k < n {
                k += 1;
            }
            while k < n && bytes[k] != b'\'' {
                k += 1;
            }
            return if k < n { k + 1 } else { n };
        }
        let mut k = quote + 1;
        if k < n {
            k += if bytes[k] >= 0xF0 {
                4
            } else if bytes[k] >= 0xE0 {
                3
            } else if bytes[k] >= 0x80 {
                2
            } else {
                1
            };
        }
        if k < n && bytes[k] == b'\'' {
            return k + 1;
        }
        quote + 1
    }

    /// The text of each `concat!` of `source`: its string arguments joined as the macro
    /// joins them, with the line the call starts on. A text that is split across the
    /// arguments of a `concat!` is one text for people, so the scan reads it as one.
    fn concat_texts(source: &str) -> Vec<(usize, String)> {
        let bytes = source.as_bytes();
        let n = bytes.len();
        let mut out = Vec::new();
        let mut at = 0;
        while let Some(found) = source[at..].find("concat!") {
            let start = at + found;
            at = start + "concat!".len();
            let mut line = 1 + source[..start].matches('\n').count();
            let mut k = at;
            while k < n && bytes[k].is_ascii_whitespace() {
                if bytes[k] == b'\n' {
                    line += 1;
                }
                k += 1;
            }
            if k >= n || bytes[k] != b'(' {
                continue;
            }
            let (mut depth, mut parts) = (1usize, Vec::new());
            let mut i = k + 1;
            while i < n && depth > 0 {
                match bytes[i] {
                    b'(' => {
                        depth += 1;
                        i += 1;
                    }
                    b')' => {
                        depth -= 1;
                        i += 1;
                    }
                    b'"' => {
                        let mut literals = Vec::new();
                        i = plain_string(bytes, i, &mut line, &mut literals);
                        if let Some((_, text)) = literals.pop() {
                            parts.push(text);
                        }
                    }
                    b'\n' => {
                        line += 1;
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            if parts.iter().any(|part| !part.is_empty()) {
                out.push((line, parts.concat()));
            }
        }
        out
    }

    /// No text for people uses a word of the ticket or a wrong plural, in this crate and in those whose texts it
    /// passes on. The scan reads every string literal of their `src/`, so it sees the plans, the questions, the
    /// results, the warnings and the errors, which no test sees unless it runs that path; the help and the titles are
    /// checked above, at runtime. Two kinds of literal are left out: one small word (code, which the ticket keeps) and
    /// a command name inside a text (the ticket keeps the names).
    #[test]
    fn no_text_in_the_sources_uses_an_old_word_or_a_wrong_plural() {
        let mut failures = Vec::new();
        let roots = crates_with_texts();
        assert!(roots.len() > 10, "{roots:?}");
        for root in roots {
            let own = root == Path::new(env!("CARGO_MANIFEST_DIR"));
            for (name, path) in rs_files_under(&root.join("src")) {
                if !own && (name.contains("test") || name.contains("golden")) {
                    continue;
                }
                let source = std::fs::read_to_string(&path).unwrap();
                let read = if own && name == "lib.rs" {
                    // This file's test module is the scan itself, and it names the old words.
                    without_test_module(&source)
                } else if own {
                    source.as_str()
                } else {
                    without_test_module(&source)
                };
                let literals = string_literals(read).into_iter().chain(concat_texts(read));
                for (line, literal) in literals {
                    if is_code_word(&literal) {
                        continue;
                    }
                    if let Some(old) = old_word(&literal) {
                        let path = path.display();
                        failures.push(format!(
                            "{path}:{line}: a text for people uses `{old}`: {literal}"
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
