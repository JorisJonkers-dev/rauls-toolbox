// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask site-data`: writes what the site shows of GitHub, `roadmap.json` and
//! `releases.json`, next to the progress that `tally site` wrote.
//!
//! The site is built from files, so that the browser of a visitor asks GitHub nothing
//! (docs/adr/0058). The forms of both files are in docs/features/site.md. Titles and texts of
//! issues come from strangers: here they are text, and the pages show them as text.

mod github;
mod issue;
mod releases;
mod roadmap;
pub mod version;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Args;
use serde::Serialize;

use github::{Api, Curl};

/// The repository of the project on GitHub.
const REPOSITORY: &str = "JorisJonkers-dev/rauls-toolbox";

/// Arguments of `cargo xtask site-data`.
#[derive(Debug, Args)]
pub struct SiteDataArgs {
    /// The site folder: `tally site --out <dir>` has written its progress there, and both files
    /// go next to it.
    #[arg(long)]
    out: PathBuf,
    /// The repository on GitHub, as `owner/name`.
    #[arg(long, default_value = REPOSITORY)]
    repo: String,
}

/// Runs the command.
pub fn run(args: &SiteDataArgs) -> Result<()> {
    let api = Curl::new(&args.repo, github::token())?;
    for note in write(&args.out, &args.repo, &api)? {
        eprintln!("note: {note}");
    }
    Ok(())
}

/// Reads everything first and writes after that, so that a failed request leaves no half site.
/// Returns what somebody should look at.
fn write(out: &Path, repo: &str, api: &dyn Api) -> Result<Vec<String>> {
    let progress = out.join("progress").join("progress.json");
    let progress = std::fs::read_to_string(&progress).with_context(|| {
        format!(
            "cannot read {}: run `cargo xtask tally site --out {} --date <day>` first",
            progress.display(),
            out.display()
        )
    })?;
    let progress = roadmap::read_progress(&progress)?;
    let milestones = github::pages(api, "milestones?state=all")?;
    let issues = github::pages(api, "issues?state=all")?;
    let (roadmap, notes) = roadmap::build(repo, &progress, &milestones, &issues);
    let releases = releases::build(repo, &github::pages(api, "releases")?);
    write_json(&out.join("roadmap.json"), &roadmap)?;
    write_json(&out.join("releases.json"), &releases)?;
    println!(
        "wrote the roadmap ({} versions) and {} releases to {}",
        roadmap.versions(),
        releases.len(),
        out.display()
    );
    Ok(notes)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string_pretty(value).context("cannot write JSON")?;
    std::fs::write(path, text + "\n").with_context(|| format!("cannot write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// GitHub, with answers made up here.
    struct Fake;

    impl Api for Fake {
        fn get(&self, path: &str) -> Result<Value> {
            Ok(match path {
                "milestones?state=all&per_page=100&page=1" => json!([
                    {"title": "Raul 0.1", "state": "open", "description": "The first one."}
                ]),
                "issues?state=all&per_page=100&page=1" => json!([{
                    "number": 7, "title": "feat(raul): sort", "state": "open",
                    "milestone": {"title": "Raul 0.1"}, "labels": [{"name": "release:raul-0.1"}],
                    "body": "### Features\n\n```text\nraul.play.launch.start\n```\n"
                }]),
                "releases?per_page=100&page=1" => json!([]),
                other => panic!("nobody should ask for {other}"),
            })
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-site-{name}-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(dir.join("progress")).unwrap();
        dir
    }

    #[test]
    fn both_files_stand_next_to_the_progress() {
        let dir = folder("both");
        let progress = json!({"schema": "tally-progress.v1", "tracks": [
            {"id": "raul", "title": "Raul", "capabilities": [{"feature_sets": [
                {"id": "play.launch", "catalogue": "raul", "features": [
                    {"id": "play.launch.start", "title": "Start the game", "stage": "not_built"}
                ]}
            ]}]}
        ]});
        std::fs::write(dir.join("progress/progress.json"), progress.to_string()).unwrap();
        assert_eq!(write(&dir, "o/r", &Fake).unwrap(), Vec::<String>::new());
        let read = |name: &str| -> Value {
            serde_json::from_str(&std::fs::read_to_string(dir.join(name)).unwrap()).unwrap()
        };
        assert_eq!(
            read("roadmap.json")["products"][0]["versions"][0]["features"][0]["title"],
            "Start the game"
        );
        assert_eq!(read("releases.json"), json!([]));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_without_progress_names_the_command_that_writes_it() {
        let dir = folder("none");
        let error = write(&dir, "o/r", &Fake).unwrap_err();
        assert!(format!("{error:#}").contains("tally site --out"));
        assert!(!dir.join("roadmap.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
