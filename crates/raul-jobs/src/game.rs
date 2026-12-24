// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of `raul game`.

use std::path::PathBuf;
use std::sync::Arc;

use nvplay_install::{FindOutput, FindRequest, Places, find_installs};
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};

use crate::env::Env;
use crate::family::Family;

const HELP: &str = "Looks for installs of the game and lists each one that it finds: a folder that has the game's \
executable (FalloutNV.exe or Fallout3.exe) next to its Data folder. For each install it reports the game, the \
folder, the executable and the file version of the executable. A Data folder without the executable is not an \
install. It looks at the folders it is given, at the game folders of Raul's settings, and in the usual places of \
this machine: Steam libraries, GOG and Heroic folders, and Epic's install locations. Through the tool server it \
looks at the settings and the usual places only.";

/// The words that say what was found, one line per install: the folder, the game and the file version.
fn text(output: &FindOutput) -> String {
    if output.installs.is_empty() {
        return "no install found in the folders given".to_owned();
    }
    output
        .installs
        .iter()
        .map(|install| {
            let game = serde_json::to_value(install.game)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default();
            format!(
                "{}\t{game}\t{}",
                install.root.display(),
                install.version.as_deref().unwrap_or("-")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn verdict(output: &FindOutput) -> Verdict {
    if output.installs.is_empty() {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

/// `game find`: the installs of the game among some folders. `known` are folders that the program knows from its
/// settings and always looks at as well.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub fn find(known: Vec<PathBuf>, places: Option<Places>) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<FindRequest, FindOutput>(
        &["game", "find"],
        "Find installs of the game in the folders given.",
        HELP,
        "game-discovery",
    )
    .path_param("path")
    .param_faces("path", Faces::only(Face::Cli).with(Face::Window))
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        move |request: FindRequest, progress, cancel| {
            find_installs(&request, &known, places.as_ref(), progress, cancel)
        },
        text,
        verdict,
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["game"], "Find and check the game's files.")
        .job(find(env.known_game_folders.clone(), env.places.clone())?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::{CancelToken, Failure, NoProgress, Outcome};
    use nvplay_install::Game;
    use nvplay_testkit::InstallTree;
    use serde_json::json;

    use super::*;

    fn run(job: &dyn Job, request: serde_json::Value) -> Outcome<raul_job::Done, Failure> {
        job.run(request, &mut NoProgress, &CancelToken::new())
    }

    #[test]
    fn the_spec_says_where_the_job_lives_and_who_may_pass_the_path() {
        let job = find(vec![], None).unwrap();
        let spec = job.spec();
        assert_eq!(spec.name, "game_find");
        assert_eq!(spec.command(), "game find");
        assert_eq!(spec.page, "game-discovery");
        assert!(!spec.changes);
        assert_eq!(spec.faces, Faces::ALL);
        let path = spec.param("path").unwrap();
        assert_eq!(path.kind, raul_job::ParamKind::Path);
        assert!(path.repeated);
        assert!(!path.required);
        assert_eq!(path.faces.list(), [Face::Cli, Face::Window]);
        assert!(path.help.starts_with("A folder to look at"));
        assert_eq!(spec.params.len(), 1);
    }

    #[test]
    fn a_synthetic_install_is_found_with_its_game_and_version_and_printed_as_a_line() {
        let temp = tempfile::tempdir().unwrap();
        let game = InstallTree::new(temp.path().join("game"))
            .executable(Game::Fallout3, [1, 7, 0, 3])
            .write();
        let job = find(vec![], None).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({"path": [game.root]})) else {
            panic!("did not complete");
        };
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(
            done.text,
            format!("{}\tfallout3\t1.7.0.3", game.root.display())
        );
        assert_eq!(done.value["installs"][0]["version"], "1.7.0.3");
        assert_eq!(done.value["installs"][0]["game"], "fallout3");
        assert_eq!(done.value["looked_at"], 1);
    }

    #[test]
    fn an_install_without_a_version_prints_a_dash() {
        let output = FindOutput {
            installs: vec![nvplay_install::FoundInstall {
                game: Game::NewVegas,
                store: nvplay_install::StoreKind::Folder,
                root: PathBuf::from("r"),
                data_folder: PathBuf::from("r/Data"),
                executable: PathBuf::from("r/FalloutNV.exe"),
                version: None,
            }],
            looked_at: 1,
        };
        assert_eq!(text(&output), "r\tnew-vegas\t-");
        assert_eq!(verdict(&output), Verdict::Clean);
    }

    #[test]
    fn a_folder_with_data_and_no_executable_is_a_problem_with_the_old_message() {
        let temp = tempfile::tempdir().unwrap();
        let data_only = InstallTree::new(temp.path().join("d"))
            .without_executable()
            .write();
        let job = find(vec![], None).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({"path": [data_only.root]})) else {
            panic!("did not complete");
        };
        assert_eq!(done.verdict, Verdict::Problem);
        assert_eq!(done.text, "no install found in the folders given");
    }

    #[test]
    fn no_folder_is_a_refusal_unless_the_program_knows_some() {
        let job = find(vec![], None).unwrap();
        assert_eq!(
            run(job.as_ref(), json!({})),
            Outcome::Failed(Failure::refused(
                "no folder to look in: give at least one path"
            ))
        );
        let temp = tempfile::tempdir().unwrap();
        let game = InstallTree::new(temp.path().join("game")).write();
        let job = find(vec![game.root.clone()], None).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({})) else {
            panic!("did not complete");
        };
        assert_eq!(done.value["installs"][0]["root"], json!(game.root));
    }

    #[test]
    fn the_places_of_the_machine_are_searched_when_no_path_is_given() {
        use nvplay_install::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("home");
        let _ = InstallTree::new(home.join("Games").join("Fallout New Vegas")).write();
        let job = find(vec![], Some(Places::new(Platform::Linux, &home))).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({})) else {
            panic!("did not complete");
        };
        assert_eq!(done.verdict, Verdict::Clean);
        assert_eq!(
            done.value["installs"][0]["root"],
            json!(home.join("Games").join("Fallout New Vegas"))
        );
        assert_eq!(done.value["installs"][0]["store"], "folder");
        let empty = tempfile::tempdir().unwrap();
        let job = find(vec![], Some(Places::new(Platform::Linux, empty.path()))).unwrap();
        let Outcome::Completed(done) = run(job.as_ref(), json!({})) else {
            panic!("did not complete");
        };
        assert_eq!(
            done.verdict,
            Verdict::Problem,
            "nothing found is a problem, not a refusal"
        );
    }

    #[test]
    fn the_request_refuses_a_field_it_does_not_have() {
        let job = find(vec![], None).unwrap();
        let Outcome::Failed(failure) = run(job.as_ref(), json!({"folder": "x"})) else {
            panic!("did not fail");
        };
        assert_eq!(failure.kind, nvbase_jobs::FailureKind::Invalid);
    }
}
