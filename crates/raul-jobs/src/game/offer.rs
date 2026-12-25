// SPDX-License-Identifier: GPL-3.0-only

//! The folder of a new Instance when nobody chooses one: next to the copy of the game, so that the Staging trees can link
//! its files, or else in the data folder of Raul.

use std::path::{Path, PathBuf};

use nvbase_jobs::Failure;
use nvmod_instance::check_profile_name;
use schemars::JsonSchema;
use serde::Serialize;

use super::Look;
use crate::config_file::{NewInstance, whole};
use crate::env::Env;

/// The name of a new Instance that got none.
pub(crate) const NAME: &str = "main";
/// How many numbers are tried after a name that is taken.
const TRIES: u32 = 9;

/// Why a folder is offered for a new Instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Offered {
    /// It is next to the copy of the game, on the same storage: the files of the game can be linked there and need no
    /// room of their own.
    NextToTheGame,
    /// It is in the data folder of Raul: next to the game there is no place on the same storage.
    DataFolder,
}

/// A name and a folder for a new Instance, which the settings take.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Offer {
    pub name: String,
    pub folder: PathBuf,
    pub why: Offered,
}

/// `name`, and the same with a number.
fn numbered(name: &str) -> impl Iterator<Item = String> {
    let more = (2..=TRIES).map(move |number| format!("{name}-{number}"));
    std::iter::once(name.to_owned()).chain(more)
}

/// Whether `folder` is in a folder of Mod Organizer 2, as the game of a portable one is.
fn is_in_mo2(folder: &Path) -> bool {
    let mut above = folder.ancestors();
    above.any(|folder| folder.join("ModOrganizer.ini").is_file())
}

/// Where a new Instance for the copy of the game in `game` goes when nobody chooses: as `name`, or without one as a
/// name that is free. It writes nothing, and does not try whether it could.
///
/// # Errors
/// A refusal when `game` is no folder, when the settings do not take the name, and when no folder is free.
pub(crate) fn offered(
    env: &Env,
    name: Option<&str>,
    game: &Path,
    look: Look,
) -> Result<Offer, Failure> {
    let game = whole(game)?;
    if !game.is_dir() {
        return Err(Failure::refused(format!(
            "there is no folder {}; name the folder of the copy of the game",
            game.display()
        )));
    }
    let is_free = |name: &String| env.instances.iter().all(|known| known.name != *name);
    let name = name.map(str::to_owned);
    let name = name
        .or_else(|| numbered(NAME).find(is_free))
        .unwrap_or_else(|| NAME.to_owned());
    let folder = match check_profile_name(&name) {
        Ok(()) => name.as_str(),
        Err(_) => "instance",
    };
    let same_storage = |beside: &&Path| {
        let both = (look(beside), look(&game));
        matches!(both, (Ok(one), Ok(other)) if one.mount == other.mount)
    };
    let beside = game.parent().filter(same_storage);
    let beside = beside.filter(|beside| !is_in_mo2(beside));
    let beside = beside.map(|beside| (beside.to_owned(), "raul-", Offered::NextToTheGame));
    let own = env.data.as_ref();
    let own = own.map(|data| (data.join("instances"), "", Offered::DataFolder));
    let mut refusal = Failure::refused("no folder is free for a new Instance; choose one");
    for (above, start, why) in beside.into_iter().chain(own) {
        for folder in numbered(&format!("{start}{folder}")).map(|folder| above.join(folder)) {
            if folder.exists() {
                continue;
            }
            match NewInstance::plan(env, &name, &folder) {
                Ok(_) => return Ok(Offer { name, folder, why }),
                Err(failure) => refusal = failure,
            }
        }
    }
    Err(refusal)
}

#[cfg(test)]
mod tests {
    use raul_core::space::{SpaceError, Storage};

    use super::*;
    use crate::env::KnownInstance;
    use crate::instance::tests::World;
    use crate::on_instance::new::tests::never_seen;

    /// One storage for everything.
    #[expect(clippy::unnecessary_wraps, reason = "it stands for `storage_of`")]
    fn one(_: &Path) -> Result<Storage, SpaceError> {
        Ok(Storage {
            mount: PathBuf::from("one"),
            free_bytes: 5,
            total_bytes: 9,
        })
    }

    /// The folder with the game is a storage of its own.
    fn game_elsewhere(folder: &Path) -> Result<Storage, SpaceError> {
        one(folder).map(|storage| Storage {
            mount: PathBuf::from(if folder.ends_with("game") {
                "game"
            } else {
                "one"
            }),
            ..storage
        })
    }

    fn with_data() -> World {
        let mut world = never_seen();
        world.env.data = Some(world.root().join("data"));
        world
    }

    fn found(world: &World, name: Option<&str>, look: Look) -> Offer {
        offered(&world.env, name, &world.game(), look).unwrap()
    }

    #[test]
    fn it_is_next_to_the_game_on_the_same_storage_and_else_in_the_data_folder() {
        let world = with_data();
        let (root, own) = (world.root(), world.root().join("data").join("instances"));
        let offer = found(&world, None, one);
        assert_eq!(offer.name, "main");
        assert_eq!(offer.folder, root.join("raul-main"));
        assert_eq!(offer.why, Offered::NextToTheGame);
        let offer = found(&world, Some("Modded"), one);
        assert_eq!(offer.folder, root.join("raul-Modded"));
        for look in [game_elsewhere as Look, |_| Err(SpaceError::Unknown)] {
            let offer = found(&world, None, look);
            assert_eq!(offer.folder, own.join("main"));
            assert_eq!(offer.why, Offered::DataFolder);
        }
        // An import refuses a folder inside of the one that it reads.
        std::fs::write(root.join("ModOrganizer.ini"), "").unwrap();
        assert_eq!(found(&world, None, one).why, Offered::DataFolder);
        assert!(!own.exists(), "nothing is made");
    }

    #[test]
    fn what_is_taken_gets_a_number_and_a_name_that_is_no_folder_another_one() {
        let mut world = with_data();
        let root = world.root();
        std::fs::create_dir(root.join("raul-main")).unwrap();
        assert_eq!(
            found(&world, Some("main"), one).folder,
            root.join("raul-main-2")
        );
        world.env.instances = vec![KnownInstance {
            name: "main".to_owned(),
            folder: root.join("raul-main"),
        }];
        let offer = found(&world, None, one);
        assert_eq!(offer.name, "main-2");
        assert_eq!(offer.folder, root.join("raul-main-2"));
        let offer = found(&world, Some("Old: roads"), one);
        assert_eq!(offer.name, "Old: roads");
        assert_eq!(offer.folder, root.join("raul-instance"));
    }

    #[test]
    fn it_says_why_there_is_none() {
        let mut world = with_data();
        let game = world.root().join("no game");
        let why = offered(&world.env, None, &game, one).unwrap_err();
        assert!(why.summary.starts_with("there is no folder "), "{why}");
        world.env.data = None;
        let none = |env| offered(env, None, &world.game(), game_elsewhere).unwrap_err();
        assert!(none(&world.env).summary.starts_with("no folder is free"));
        let file = world.env.settings_file.clone().unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "[instances").unwrap();
        let broken = offered(&world.env, None, &world.game(), one).unwrap_err();
        let named = file.display().to_string();
        assert!(broken.summary.contains(&named), "{broken}");
    }
}
