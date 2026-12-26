// SPDX-License-Identifier: GPL-3.0-only

//! Which copies of the games the Instances use, and which games somebody has to own to start each. It only reads.

use std::io::ErrorKind;

use nvmod_instance::NvmodInstance;
use nvplay_contract::game::{Game, Played};
use raul_store::folder_id;

use crate::env::{Env, KnownInstance};

/// A copy of a game that an Instance uses.
pub(super) struct Copy {
    pub instance: String,
    /// The games that somebody has to own to start it.
    pub needs: Vec<Game>,
    /// The identity of its data folder, or why nobody knows.
    pub folder: Result<String, String>,
}

/// Which copy `instance` uses. Reads only.
fn copy_of(instance: &KnownInstance) -> Copy {
    let mut copy = Copy {
        instance: instance.name.clone(),
        needs: Vec::new(),
        folder: Err("its folder cannot be read".to_owned()),
    };
    let opened = match NvmodInstance::open_read_only(&instance.folder) {
        Ok(opened) => opened,
        Err(error) => {
            copy.folder = Err(error.to_string());
            return copy;
        }
    };
    let root = &opened.config.base;
    let Some((game, _)) = nvplay_install::executable_of(root) else {
        copy.folder = Err(format!("there is no game at {}", root.display()));
        return copy;
    };
    // One Profile with both games in one is enough to need both. The list can have names that are no UTF-8.
    let mut plugins = Vec::new();
    let profiles = match opened.profile_names() {
        Ok(profiles) => profiles,
        Err(error) => {
            copy.folder = Err(format!("its Profiles cannot be read: {error}"));
            return copy;
        }
    };
    for profile in profiles {
        let list = opened.profile_dir(&profile).join("plugins.txt");
        let list = match std::fs::read(&list) {
            Ok(list) => list,
            // A new Profile has none.
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            // Without the list nobody can say whether both games are needed.
            Err(error) => {
                copy.folder = Err(format!("{} cannot be read: {error}", list.display()));
                return copy;
            }
        };
        let list = String::from_utf8_lossy(&list);
        let names = list.lines().map(|line| line.trim_matches(['*', ' ', '\t']));
        plugins.extend(names.map(str::to_owned));
    }
    copy.needs = Played::with(game, &plugins).games.to_vec();
    copy.folder = folder_id(root, game);
    copy
}

/// The copies of every Instance that the settings know.
pub(super) fn copies(env: &Env) -> Vec<Copy> {
    env.instances.iter().map(copy_of).collect()
}
