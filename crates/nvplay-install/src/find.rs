// SPDX-License-Identifier: GPL-3.0-only

//! The job that finds installs of the game in folders it is given.
//!
//! It has the uniform shape of `nvbase-jobs`: a request, progress events, a cancel token and an
//! outcome. A registry wraps [`find_installs`]; the job itself knows nothing of a command line.

use std::path::PathBuf;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::discover::{discover, in_prefix};
use crate::locate::{Game, Install, StoreKind, inspect_folder, missing_dlc};
use crate::places::Places;

/// What to look at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct FindRequest {
    /// A folder to look at. Repeat it for more folders. A Wine or Proton prefix is searched for a game in it. Without
    /// it, the folders of the settings and the usual places of the machine are looked at.
    pub path: Vec<PathBuf>,
}

/// One install that was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FoundInstall {
    /// Which game it is.
    pub game: Game,
    /// Where it came from.
    pub store: StoreKind,
    /// The folder that holds the game.
    pub root: PathBuf,
    /// The folder that holds the game's data files.
    pub data_folder: PathBuf,
    /// The game's executable.
    pub executable: PathBuf,
    /// The file version of the executable, as `a.b.c.d`, or none when it has no version resource.
    pub version: Option<String>,
    /// The DLC that the copy lacks, by main file.
    #[serde(default)]
    pub missing_dlc: Vec<String>,
}

impl From<Install> for FoundInstall {
    fn from(install: Install) -> Self {
        Self {
            missing_dlc: missing_dlc(install.game, Some(&install.data_folder)),
            game: install.game,
            store: install.store,
            root: install.root,
            data_folder: install.data_folder,
            executable: install.executable,
            version: install.version,
        }
    }
}

/// What the job found.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FindOutput {
    /// The installs found, in the order of the folders, each root once.
    pub installs: Vec<FoundInstall>,
    /// How many folders were looked at. The usual places of the machine count as one.
    pub looked_at: u64,
}

/// Looks at `request.path`. Without one, it looks at `known` (the folders the program knows from its settings) and
/// then, when `places` is given, in the usual places of the machine ([`discover`]). A folder that is named is the
/// only one looked at. A folder that is a Wine prefix is searched where a store puts a game ([`in_prefix`]).
///
/// Stops at the next folder when `cancel` is cancelled. Refuses when there is nothing to look at: no folder given,
/// none known and no places.
pub fn find_installs(
    request: &FindRequest,
    known: &[PathBuf],
    places: Option<&Places>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<FindOutput, Failure> {
    let named = !request.path.is_empty();
    let folders: Vec<&PathBuf> = if named {
        request.path.iter().collect()
    } else {
        known.iter().collect()
    };
    let places = places.filter(|_| !named);
    if folders.is_empty() && places.is_none() {
        return Outcome::Failed(Failure::refused(
            "no folder to look in: give at least one path",
        ));
    }
    let total = u64::try_from(folders.len()).unwrap_or(u64::MAX) + u64::from(places.is_some());
    let mut output = FindOutput::default();
    let mut done = 0;
    for folder in folders {
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        progress.report(&Event::new("looking in a folder", done, total));
        done += 1;
        if output.installs.iter().any(|found| found.root == *folder) {
            continue;
        }
        let found = match inspect_folder(folder) {
            Some(install) => vec![install],
            None => in_prefix(folder),
        };
        for install in found.into_iter().map(FoundInstall::from) {
            if !output.installs.iter().any(|one| one.root == install.root) {
                output.installs.push(install);
            }
        }
    }
    if let Some(places) = places {
        if cancel.is_cancelled() {
            return Outcome::Cancelled;
        }
        progress.report(&Event::new("looking in the usual places", done, total));
        for install in discover(places) {
            if !output
                .installs
                .iter()
                .any(|found| found.root == install.root)
            {
                output.installs.push(FoundInstall::from(install));
            }
        }
    }
    progress.report(&Event::new("looked in every folder", total, total));
    output.looked_at = total;
    Outcome::Completed(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_jobs::NoProgress;
    use nvdata_testkit::PeBuilder;
    use std::fs;
    use std::path::Path;

    fn install(root: &Path, version: [u16; 4]) {
        fs::create_dir_all(root.join("Data")).unwrap();
        fs::write(
            root.join("FalloutNV.exe"),
            PeBuilder::exe().versions(version, version).build(),
        )
        .unwrap();
    }

    fn request(folders: &[&Path]) -> FindRequest {
        FindRequest {
            path: folders.iter().map(|folder| folder.to_path_buf()).collect(),
        }
    }

    #[test]
    fn it_finds_the_installs_among_the_folders_and_reports_the_version() {
        let temp = tempfile::tempdir().unwrap();
        let (game, bare) = (temp.path().join("game"), temp.path().join("bare"));
        install(&game, [1, 4, 0, 525]);
        fs::create_dir_all(bare.join("Data")).unwrap();
        let outcome = find_installs(
            &request(&[&bare, &game, &game]),
            &[],
            None,
            &mut NoProgress,
            &CancelToken::new(),
        );
        let Outcome::Completed(output) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(output.looked_at, 3);
        assert_eq!(output.installs.len(), 1);
        assert_eq!(output.installs[0].root, game);
        assert_eq!(output.installs[0].game, Game::NewVegas);
        assert_eq!(output.installs[0].version.as_deref(), Some("1.4.0.525"));
    }

    #[test]
    fn a_named_prefix_is_searched_and_the_missing_dlc_are_said() {
        let temp = tempfile::tempdir().unwrap();
        let folder = ["drive_c", "GOG Games", "Fallout New Vegas"];
        let game = folder
            .iter()
            .fold(temp.path().join("pfx"), |at, part| at.join(part));
        install(&game, [1, 4, 0, 525]);
        for dlc in Game::NewVegas.dlc().iter().skip(1) {
            fs::write(game.join("Data").join(dlc), b"made up").unwrap();
        }
        let outcome = find_installs(
            &request(&[temp.path(), &temp.path().join("pfx")]),
            &[],
            None,
            &mut NoProgress,
            &CancelToken::new(),
        );
        let Outcome::Completed(output) = outcome else {
            panic!("{outcome:?}");
        };
        // Two folders lead to it, by one path.
        assert_eq!(output.installs.len(), 1);
        assert_eq!(output.installs[0].root, game);
        assert_eq!(output.installs[0].store, StoreKind::Gog);
        assert_eq!(output.installs[0].missing_dlc, ["DeadMoney.esm"]);
    }

    #[test]
    fn a_named_folder_is_the_only_one_looked_at_and_without_one_the_known_folders_are() {
        let temp = tempfile::tempdir().unwrap();
        let (one, two) = (temp.path().join("one"), temp.path().join("two"));
        install(&one, [1, 0, 0, 1]);
        install(&two, [1, 0, 0, 2]);
        let roots_of = |request: &FindRequest| {
            let outcome = find_installs(
                request,
                std::slice::from_ref(&one),
                None,
                &mut NoProgress,
                &CancelToken::new(),
            );
            let Outcome::Completed(output) = outcome else {
                panic!("{outcome:?}");
            };
            output
                .installs
                .into_iter()
                .map(|found| found.root)
                .collect::<Vec<_>>()
        };
        assert_eq!(roots_of(&request(&[&two])), std::slice::from_ref(&two));
        assert_eq!(
            roots_of(&FindRequest::default()),
            std::slice::from_ref(&one)
        );
    }

    #[test]
    fn no_folder_at_all_is_a_refusal() {
        let outcome = find_installs(
            &FindRequest::default(),
            &[],
            None,
            &mut NoProgress,
            &CancelToken::new(),
        );
        assert_eq!(
            outcome,
            Outcome::Failed(Failure::refused(
                "no folder to look in: give at least one path"
            ))
        );
    }

    #[test]
    fn a_folder_that_is_not_an_install_gives_an_empty_result_and_not_a_failure() {
        let temp = tempfile::tempdir().unwrap();
        let outcome = find_installs(
            &request(&[temp.path()]),
            &[],
            None,
            &mut NoProgress,
            &CancelToken::new(),
        );
        assert_eq!(
            outcome,
            Outcome::Completed(FindOutput {
                installs: vec![],
                looked_at: 1
            })
        );
    }

    #[test]
    fn progress_counts_the_folders_and_ends_complete() {
        let temp = tempfile::tempdir().unwrap();
        let folders = [temp.path().join("a"), temp.path().join("b")];
        let mut events = Vec::new();
        let mut sink = |event: &Event| events.push((event.done, event.total));
        let request = FindRequest {
            path: folders.to_vec(),
        };
        let _ = find_installs(&request, &[], None, &mut sink, &CancelToken::new());
        assert_eq!(events, [(0, 2), (1, 2), (2, 2)]);
    }

    #[test]
    fn a_cancelled_token_stops_before_the_next_folder() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("game");
        install(&game, [1, 0, 0, 1]);
        let token = CancelToken::new();
        token.cancel();
        assert_eq!(
            find_installs(&request(&[&game]), &[], None, &mut NoProgress, &token),
            Outcome::Cancelled
        );
        let token = CancelToken::new();
        let stopper = token.clone();
        let mut sink = move |event: &Event| {
            if event.done == 1 {
                stopper.cancel();
            }
        };
        let (a, b) = (temp.path().join("a"), temp.path().join("b"));
        assert_eq!(
            find_installs(&request(&[&game, &a, &b]), &[], None, &mut sink, &token),
            Outcome::Cancelled
        );
    }

    #[test]
    fn the_usual_places_are_looked_in_after_the_known_folders_and_count_as_one() {
        use crate::places::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let (given, home) = (temp.path().join("given"), temp.path().join("home"));
        install(&given, [1, 0, 0, 1]);
        install(&home.join("Games/Fallout New Vegas"), [1, 4, 0, 525]);
        let places = Places::new(Platform::Linux, &home);
        let mut events = Vec::new();
        let mut sink = |event: &Event| events.push((event.label.clone(), event.done, event.total));
        let outcome = find_installs(
            &FindRequest::default(),
            std::slice::from_ref(&given),
            Some(&places),
            &mut sink,
            &CancelToken::new(),
        );
        let Outcome::Completed(output) = outcome else {
            panic!("{outcome:?}");
        };
        let roots: Vec<&Path> = output.installs.iter().map(|f| f.root.as_path()).collect();
        assert_eq!(
            roots,
            [
                given.as_path(),
                home.join("Games/Fallout New Vegas").as_path()
            ]
        );
        assert_eq!(output.looked_at, 2);
        assert_eq!(
            events.last().unwrap(),
            &("looked in every folder".to_owned(), 2, 2)
        );
        assert!(events.iter().any(|e| e.0 == "looking in the usual places"));
    }

    #[test]
    fn with_places_and_nothing_else_an_empty_machine_is_a_result_and_not_a_refusal() {
        use crate::places::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let places = Places::new(Platform::Linux, temp.path());
        let outcome = find_installs(
            &FindRequest::default(),
            &[],
            Some(&places),
            &mut NoProgress,
            &CancelToken::new(),
        );
        assert_eq!(
            outcome,
            Outcome::Completed(FindOutput {
                installs: vec![],
                looked_at: 1
            })
        );
    }

    #[test]
    fn a_named_folder_switches_the_places_off() {
        use crate::places::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let (given, home) = (temp.path().join("given"), temp.path().join("home"));
        install(&given, [1, 0, 0, 1]);
        install(&home.join("Games/Fallout New Vegas"), [1, 4, 0, 525]);
        let places = Places::new(Platform::Linux, &home);
        let outcome = find_installs(
            &request(&[&given]),
            &[],
            Some(&places),
            &mut NoProgress,
            &CancelToken::new(),
        );
        let Outcome::Completed(output) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(output.installs.len(), 1);
        assert_eq!(output.looked_at, 1);
    }

    #[test]
    fn an_install_given_and_found_in_the_places_is_listed_once() {
        use crate::places::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("home/Games/Fallout New Vegas");
        install(&game, [1, 4, 0, 525]);
        let places = Places::new(Platform::Linux, &temp.path().join("home"));
        let outcome = find_installs(
            &FindRequest::default(),
            std::slice::from_ref(&game),
            Some(&places),
            &mut NoProgress,
            &CancelToken::new(),
        );
        let Outcome::Completed(output) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(output.installs.len(), 1);
    }

    #[test]
    fn a_cancel_before_the_places_stops_the_search() {
        use crate::places::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let places = Places::new(Platform::Linux, temp.path());
        let token = CancelToken::new();
        token.cancel();
        assert_eq!(
            find_installs(
                &FindRequest::default(),
                &[],
                Some(&places),
                &mut NoProgress,
                &token
            ),
            Outcome::Cancelled
        );
    }

    #[test]
    fn the_request_refuses_unknown_fields_and_defaults_to_no_folder() {
        assert_eq!(
            serde_json::from_str::<FindRequest>("{}").unwrap(),
            FindRequest::default()
        );
        assert!(serde_json::from_str::<FindRequest>(r#"{"folder":"x"}"#).is_err());
    }
}
