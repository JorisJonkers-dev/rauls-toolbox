// SPDX-License-Identifier: GPL-3.0-only
//! What an Instance keeps of the installers of its Mods: the answers that each one got. Reads only.

use std::path::Path;

use nvbase_files::{CaseFold, OsFs, Want, find_ci};

use crate::ModList;
use crate::fomod::{Answers, Choices};

/// Where a Mod keeps the answers of its installer, below its folder.
const ANSWERS: &str = ".nvmod/fomod-answers.json";

/// The part of a file with answers that a list needs.
#[derive(serde::Deserialize)]
struct Saved {
    answers: Answers,
}

/// The answers that the installer of the Mod `name` got. None when the Instance has no such Mod, or its files came
/// without an installer.
///
/// # Errors
/// The file with the answers is there and cannot be read.
pub fn saved_answers(root: &Path, name: &str) -> Result<Option<Answers>, String> {
    let mods = root.join("mods");
    let Some(folder) = find_ci(&OsFs, &mods, name, Want::Dir, CaseFold::Ascii) else {
        return Ok(None);
    };
    let path = folder.join(ANSWERS);
    let read = match std::fs::read_to_string(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        text => text.map_err(|error| error.to_string()),
    };
    read.and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
        .map(|saved: Saved| Some(saved.answers))
        .map_err(|why| format!("{}: {why}", path.display()))
}

/// Gives each Mod of an exported `list` the choices that its installer got. A Mod that `notes` has too, a list that
/// the Profile was installed from, keeps the message, the reasons and the locks of that list. Returns the names of the
/// Mods whose answers cannot be read; the list has none for them.
pub fn add_choices(list: &mut ModList, root: &Path, notes: Option<&ModList>) -> Vec<String> {
    let mut damaged = Vec::new();
    for entry in &mut list.mods {
        let answers = match saved_answers(root, &entry.name) {
            Ok(Some(answers)) if !answers.is_empty() => answers,
            Ok(_) => continue,
            Err(_) => {
                damaged.push(entry.name.clone());
                continue;
            }
        };
        let noted = notes
            .and_then(|notes| {
                let same = |other: &&crate::ModEntry| other.name.eq_ignore_ascii_case(&entry.name);
                notes.mods.iter().find(same)
            })
            .and_then(|other| other.fomod.as_ref());
        entry.fomod = Some(Choices::from_answers(&answers, noted));
    }
    damaged
}
