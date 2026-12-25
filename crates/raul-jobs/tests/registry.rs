// SPDX-License-Identifier: GPL-3.0-only
//! The rules every registered job meets: help, a feature page that shows its command, and schemas. And the rule for the
//! texts of the crates: a command that one names is there.

use std::path::{Path, PathBuf};

use raul_job::JobSpec;
use raul_jobs::{Env, registry};

fn docs() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/features")
}

#[test]
fn every_job_has_help_a_feature_page_that_names_its_command_and_schemas() {
    let registry = registry(&Env::default()).unwrap();
    assert!(registry.specs().count() > 0);
    for spec in registry.specs() {
        let command = spec.command();
        assert!(
            !spec.summary.trim().is_empty() && !spec.help.trim().is_empty(),
            "{command}: help"
        );
        let page = std::fs::read_to_string(docs().join(format!("{}.md", spec.page)))
            .unwrap_or_else(|_| {
                panic!(
                    "{command}: the page docs/features/{}.md does not exist",
                    spec.page
                )
            });
        assert!(
            page.contains(&format!("raul {command}")),
            "{command}: its page {} does not show the command",
            spec.page
        );
        for schema in [&spec.request_schema, &spec.outcome_schema] {
            assert_eq!(schema["type"], "object", "{command}: schema");
        }
        for param in &spec.params {
            assert!(
                !param.help.trim().is_empty(),
                "{command}: {} has no help",
                param.name
            );
        }
    }
}

/// The first words of a command: up to an option, a placeholder or another word that no command has.
fn command_words(text: &str) -> Vec<&str> {
    let is_word = |word: &&str| {
        word.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !word.starts_with('-')
    };
    text.split_whitespace().take_while(is_word).collect()
}

/// What a line says between backticks: the text, and whether it ends on this line.
fn quoted(line: &str) -> impl Iterator<Item = (&str, bool)> {
    let ends = line.matches('`').count();
    line.split('`')
        .enumerate()
        .filter(|(index, _)| index % 2 == 1)
        .map(move |(index, text)| (text, index < ends))
}

/// Why no player can type `text`, a command that a text of a crate names. `jobs` are the commands of `raul`.
fn not_there(text: &str, ended: bool, jobs: &[Vec<&str>]) -> bool {
    let Some((program, rest)) = text.split_once(' ') else {
        return false;
    };
    let words = command_words(rest);
    let Some(first) = words.first() else {
        return false;
    };
    match program {
        "raul" => {
            let whole = ended && words.len() == rest.split_whitespace().count();
            let known = jobs.iter().any(|job| {
                words.starts_with(job) || ((whole || !ended) && job.starts_with(&words))
            });
            // What the program has besides its jobs.
            !known && !["help", "lab", "mcp", "schema"].contains(first)
        }
        "raul-legacy" => !["bench", "run", "scene", "stability", "version"].contains(first),
        // The programs that are gone. `nvmod` joins them when no text of the mod manager's crates names it any more.
        "loot-rs" | "lodwright" | "ttwright" => true,
        _ => false,
    }
}

fn sources(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|end| end == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn a_command_that_a_text_of_a_crate_names_is_there() {
    let registry = registry(&Env::default()).unwrap();
    let commands: Vec<String> = registry.specs().map(JobSpec::command).collect();
    let jobs: Vec<Vec<&str>> = commands
        .iter()
        .map(|command| command.split(' ').collect())
        .collect();

    for (text, wrong) in [
        ("raul ttw install --resume", false),
        ("raul ttw", false),
        ("raul ttw --resume", true),
        ("raul ttw uninstall", true),
        ("raul-legacy run game", false),
        ("raul-legacy setup", true),
        ("lodwright verify --json", true),
    ] {
        assert_eq!(not_there(text, true, &jobs), wrong, "{text}");
    }

    let mut files = Vec::new();
    for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("..")).unwrap() {
        for part in ["examples", "src", "tests"] {
            let folder = entry.as_ref().unwrap().path().join(part);
            if folder.is_dir() {
                sources(&folder, &mut files);
            }
        }
    }
    assert!(files.len() > 500, "{}", files.len());
    let mut found = Vec::new();
    for file in files {
        // A text that goes on in the next line of the source is one line.
        let mut line = String::new();
        for part in std::fs::read_to_string(&file).unwrap().lines() {
            line.push_str(part.trim_start());
            if line.ends_with('\\') {
                line.pop();
                continue;
            }
            for (text, ended) in quoted(&line) {
                if not_there(text, ended, &jobs) {
                    found.push(format!("{}: `{text}`", file.display()));
                }
            }
            line.clear();
        }
    }
    assert!(found.is_empty(), "these commands are not there: {found:#?}");
}
