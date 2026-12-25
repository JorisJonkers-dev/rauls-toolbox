// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of `raul game`.

mod offer;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::downloads::downloads_dir;
use nvplay_install::{FindOutput, FindRequest, Places, find_installs};
use raul_core::space::{SpaceError, Storage, storage_of};
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::family::Family;
use crate::packages::size;

pub use offer::Offered;
pub(crate) use offer::{NAME, offered};

const HELP: &str = "Looks for installs of the game and lists each one that it finds: a folder that has the game's \
executable (FalloutNV.exe or Fallout3.exe) next to its Data folder. For each install it reports the game, the \
folder, the executable, the file version of the executable, and the DLC that the copy lacks. A Data folder without \
the executable is not an install. It looks at the folders it is given, at the game folders of Raul's settings, and in \
the usual places of this machine: Steam libraries, GOG and Heroic folders, Epic's install locations, and the Wine and \
Proton prefixes of the game. In a prefix, also one given with --path, it looks only where a store puts the game. \
Through the tool server it looks at the settings and the usual places only.";

/// The words that say what was found, one line per install: the folder, the game, the file version, and the DLC that it
/// lacks when there are any.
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
            let mut line = format!(
                "{}\t{game}\t{}",
                install.root.display(),
                install.version.as_deref().unwrap_or("-")
            );
            if !install.missing_dlc.is_empty() {
                line.push_str("\tlacks ");
                line.push_str(&install.missing_dlc.join(", "));
            }
            line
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

/// What `game space` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct GameSpaceRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The folder of a copy of the game. With it, the answer is about a new Instance for that copy: the folder that fits
    /// when nobody chooses one, and a name that is free when there is none.
    pub game: Option<PathBuf>,
}

/// The room that the folders of an Instance have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct GameSpace {
    /// The name of the Instance.
    pub instance: String,
    /// Why this folder is offered for a new Instance. None for an Instance that the settings know.
    pub offered: Option<Offered>,
    /// The folder of the Instance itself, with its Mods, its Profiles and its Staging trees.
    pub folder: FolderSpace,
    /// The folder of its downloads, which can be on another storage.
    pub downloads: FolderSpace,
    /// Whether both are on the same storage, so that they share the free space. None when that is not known.
    pub shared: Option<bool>,
}

/// The room that one folder has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FolderSpace {
    /// The folder. It need not exist yet.
    pub folder: PathBuf,
    /// Bytes that a new file can use there. None when that is not known.
    pub free_bytes: Option<u64>,
    /// The size of the storage in bytes.
    pub total_bytes: Option<u64>,
    /// Why the free space is not known.
    pub problem: Option<String>,
}

/// Looks up the storage that a folder is on.
type Look = fn(&Path) -> Result<Storage, SpaceError>;

fn space_of(instance: &str, folder: &Path, look: Look) -> GameSpace {
    let (downloads, _) = downloads_dir(folder, None);
    let (here, there) = (look(folder), look(&downloads));
    let shared = match (&here, &there) {
        (Ok(here), Ok(there)) => Some(here.mount == there.mount),
        _ => None,
    };
    let told = |folder: PathBuf, found: Result<Storage, SpaceError>| match found {
        Ok(storage) => FolderSpace {
            folder,
            free_bytes: Some(storage.free_bytes),
            total_bytes: Some(storage.total_bytes),
            problem: None,
        },
        Err(why) => FolderSpace {
            folder,
            free_bytes: None,
            total_bytes: None,
            problem: Some(why.to_string()),
        },
    };
    GameSpace {
        instance: instance.to_owned(),
        offered: None,
        folder: told(folder.to_owned(), here),
        downloads: told(downloads, there),
        shared,
    }
}

impl FolderSpace {
    fn text(&self) -> String {
        let room = match (self.free_bytes, self.total_bytes, &self.problem) {
            (Some(free), Some(total), _) => format!("{} free of {}", size(free), size(total)),
            (_, _, Some(why)) => format!("not known: {why}"),
            _ => "not known".to_owned(),
        };
        format!("{}: {room}", self.folder.display())
    }
}

fn space_text(space: &GameSpace) -> String {
    let (start, why) = match space.offered {
        None => ("the Instance", None),
        Some(Offered::NextToTheGame) => (
            "a new Instance",
            Some(
                "that is next to the game, on the same storage, so the files of the game can be linked and need no room twice",
            ),
        ),
        Some(Offered::DataFolder) => (
            "a new Instance",
            Some(
                "that is in the data folder of Raul: next to the game there is no place on the same storage",
            ),
        ),
    };
    let mut lines = vec![
        format!("{start} `{}` in {}", space.instance, space.folder.text()),
        format!("its downloads in {}", space.downloads.text()),
    ];
    if space.shared == Some(true) {
        lines.push("both are on the same storage, so they share the free space".to_owned());
    }
    lines.splice(1..1, why.map(str::to_owned));
    lines.join("\n")
}

fn space_verdict(space: &GameSpace) -> Verdict {
    if space.shared.is_some() {
        Verdict::Clean
    } else {
        Verdict::Problem
    }
}

/// The room of the Instance that `request` is about, or of a new one.
fn space_for(env: &Env, request: &GameSpaceRequest, look: Look) -> Result<GameSpace, Failure> {
    let name = request.instance.as_deref();
    let Some(game) = &request.game else {
        let known = env.resolve_instance(name)?;
        return Ok(space_of(&known.name, &known.folder, look));
    };
    let offer = offered(env, name, game, look)?;
    Ok(GameSpace {
        offered: Some(offer.why),
        ..space_of(&offer.name, &offer.folder, look)
    })
}

/// `game space`, with what looks up the storage of a folder.
fn space(env: &Env, look: Look) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<GameSpaceRequest, GameSpace>(
        &["game", "space"],
        "Show how much free space an Instance and its downloads have.",
        "Shows how much space is free where the folder of the Instance is and where its downloads are, for a look before \
         a large install such as Tale of Two Wastelands. The downloads can be on another storage. A folder that does not \
         exist yet is looked up by the nearest one above it. With `--game` it says the same of a new Instance for that copy \
         of the game, in the folder that fits when nobody chooses one: next to the game, or in the data folder of Raul \
         when that is on another storage. `raul setup` takes the name and the folder. Ends as a problem when the free \
         space is not known. It reads only.",
        "game-discovery",
    )
    .path_param("game")
    .param_faces("game", Faces::only(Face::Cli).with(Face::Window))
    .report(true)
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: GameSpaceRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            Outcome::from_result(space_for(&env, &request, look))
        },
        space_text,
        space_verdict,
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["game"], "Find and check the game's files.")
        .job(find(env.known_game_folders.clone(), env.places.clone())?)
        .job(space(env, storage_of)?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::{CancelToken, Failure, NoProgress, Outcome};
    use nvplay_install::Game;
    use nvplay_testkit::InstallTree;
    use serde_json::json;

    use super::*;
    use crate::instance::tests::World;
    use crate::on_instance::new::tests::{never_seen, read_again};

    const SPACE: &[&str] = &["game", "space"];

    #[test]
    fn space_tells_the_room_of_an_instance_and_of_downloads_that_are_elsewhere() {
        let world = World::new();
        let one = |_: &Path| {
            Ok(Storage {
                mount: PathBuf::from("one"),
                free_bytes: 3 << 30,
                total_bytes: 10 << 30,
            })
        };
        let shown = space_of("main", &world.folder(), one);
        let folder = world.folder();
        assert_eq!(
            space_text(&shown),
            format!(
                "the Instance `main` in {}: 3.0 GiB free of 10.0 GiB\nits downloads in {}: 3.0 GiB free of 10.0 GiB\n\
                 both are on the same storage, so they share the free space",
                folder.display(),
                folder.join("downloads").display()
            )
        );
        let two = |folder: &Path| {
            let of_the_downloads = folder.ends_with("downloads");
            Ok(Storage {
                mount: PathBuf::from(if of_the_downloads { "two" } else { "one" }),
                free_bytes: 5,
                total_bytes: 9,
            })
        };
        let shown = space_of("main", &folder, two);
        assert_eq!(
            (shown.shared, shown.downloads.free_bytes),
            (Some(false), Some(5))
        );
        assert_eq!(space_text(&shown).lines().count(), 2);
        assert_eq!(space_verdict(&shown), Verdict::Clean);
        let shown = space_of("main", &folder, |_| Err(SpaceError::Unknown));
        assert_eq!(space_verdict(&shown), Verdict::Problem);
        let why = "not known: the free space of that storage is not known";
        assert!(space_text(&shown).ends_with(why), "{}", space_text(&shown));
    }

    #[test]
    fn space_works_on_a_known_instance_that_need_not_exist_yet() {
        let world = World::empty();
        let done = world.ok(SPACE, json!({"instance": "second"}));
        assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
        assert_eq!(done.value["shared"], true);
        assert!(done.value["folder"]["total_bytes"].as_u64().unwrap() > 0);
        let why = world.refused(SPACE, json!({"instance": "third"}));
        assert!(why.contains("no Instance is called `third`"), "{why}");
    }

    #[test]
    fn space_offers_a_folder_for_a_new_instance_and_says_why_there() {
        let mut world = never_seen();
        let named = |name: &str| json!({"game": world.game(), "instance": name});
        let new = json!({"game": world.game()});
        let done = world.ok(SPACE, new.clone());
        assert_eq!(done.value["instance"], "main");
        assert_eq!(done.value["offered"], "next-to-the-game");
        let folder = world.root().join("raul-main");
        assert_eq!(done.value["folder"]["folder"], json!(folder));
        let start = "a new Instance `main` in ";
        assert!(done.text.starts_with(start), "{}", done.text);
        let why = done.text.lines().nth(1).unwrap();
        assert!(why.contains("can be linked"), "{why}");
        let init = json!({"game": world.game(), "instance": "main", "folder": folder});
        let again = named("main");
        world.ok(&["instance", "init"], init);
        read_again(&mut world);
        // Without a name it is not about the current one.
        let done = world.ok(SPACE, new);
        assert_eq!(done.value["instance"], "main-2", "{}", done.text);
        let why = world.refused(SPACE, again);
        assert!(why.contains("already an Instance `main`"), "{why}");
        let known = world.ok(SPACE, json!({}));
        assert_eq!(known.value["offered"], json!(null));
    }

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
            format!(
                "{}\tfallout3\t1.7.0.3\tlacks {}",
                game.root.display(),
                Game::Fallout3.dlc().join(", ")
            )
        );
        assert_eq!(
            done.value["installs"][0]["missing_dlc"],
            json!(Game::Fallout3.dlc())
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
                missing_dlc: vec![],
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
