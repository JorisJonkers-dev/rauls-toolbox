// SPDX-License-Identifier: GPL-3.0-only

//! What two plugins or two Mods both change.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvdata_records::Game;
use nvdata_resolve::{FormId, PluginSlot};
use nvmod_conflicts::{Kind, Layer, analyze};

use crate::failure::Failure;
use crate::folder;
use crate::loaded::{Loaded, Version};
use crate::record::Walk;

/// A record that two or more plugins change. The plugin that the record comes from does not count: to change a record of
/// its master is what a plugin is for.
#[derive(Debug, Clone)]
pub struct Conflict {
    from: Arc<Loaded>,
    id: FormId,
    /// One of each plugin that changes the record, in load order.
    changed: Vec<Version>,
}

impl Conflict {
    /// The form id as text.
    #[must_use]
    pub fn form_id(&self) -> String {
        self.from.text_of(self.id)
    }

    /// The record type in the version that wins.
    #[must_use]
    pub fn kind(&self) -> String {
        let winner = self.from.winning(self.id);
        winner.map_or_else(String::new, |version| version.kind.to_string())
    }

    /// The plugins that change the record, in load order.
    #[must_use]
    pub fn plugins(&self) -> Vec<&str> {
        let slots = self.changed.iter().map(|version| version.plugin);
        slots.map(|slot| self.from.plugin(slot)).collect()
    }

    /// The plugin whose version wins.
    #[must_use]
    pub fn winner(&self) -> &str {
        let winner = self.from.winning(self.id);
        winner.map_or("", |version| self.from.plugin(version.plugin))
    }

    /// The record as each of these plugins has it.
    #[must_use]
    pub fn records(&self) -> Walk {
        Walk::new(Arc::clone(&self.from), self.changed.clone())
    }
}

impl Loaded {
    /// The records that two or more plugins change, by id. With `parties` only those that every party changes; a party
    /// is one plugin, or the plugins of a Mod.
    #[must_use]
    pub fn conflicts(self: &Arc<Self>, parties: &[BTreeSet<PluginSlot>]) -> Vec<Conflict> {
        let mut found = Vec::new();
        for versions in self.versions_by_record() {
            let mut changed: Vec<Version> = Vec::new();
            for version in versions.iter().filter(|one| one.plugin != one.id.slot()) {
                // Of two records with one id in one plugin the later one counts.
                changed.pop_if(|before| before.plugin == version.plugin);
                changed.push(*version);
            }
            let takes_part = |party: &BTreeSet<PluginSlot>| {
                changed
                    .iter()
                    .any(|version| party.contains(&version.plugin))
            };
            if changed.len() > 1 && parties.iter().all(takes_part) {
                found.push(Conflict {
                    from: Arc::clone(self),
                    id: changed[0].id,
                    changed,
                });
            }
        }
        found
    }
}

/// A file that two Mods both have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileConflict {
    /// The path below the folder of the Mod, with `/`, as the Mod that wins spells it.
    pub path: String,
    /// The Mod whose file is used.
    pub winner: String,
    /// The Mod whose file is not.
    pub loser: String,
}

/// What two Mods both change.
#[derive(Debug, Clone)]
pub struct ModConflicts {
    /// The files, by path.
    pub files: Vec<FileConflict>,
    /// The records, by id.
    pub records: Vec<Conflict>,
    /// The plugins of both that the load order does not have. Their records are not compared.
    pub missing_plugins: Vec<String>,
}

/// Compares the folders of two Mods. The files of `second` win. Which record wins is said by `order`; without one the
/// plugins of `second` load after those of `first`, and all masters before the others.
///
/// # Errors
/// A [`Failure`] with the folder or the plugin that cannot be read.
pub fn between(
    first: &Path,
    second: &Path,
    order: Option<&Arc<Loaded>>,
    game: Game,
) -> Result<ModConflicts, Failure> {
    let later = folder::plugins_in(second)?;
    let mut earlier = folder::plugins_in(first)?;
    // Of two plugins with one name the game gets one file: that of the second Mod.
    earlier.retain(|path| !later.iter().any(|other| folder::same_name(path, other)));

    let loaded = if let Some(order) = order {
        Arc::clone(order)
    } else {
        let both = earlier.iter().chain(&later).cloned().collect();
        Arc::new(Loaded::read(&folder::masters_first(both)?, game)?)
    };
    let mut missing_plugins = Vec::new();
    let mut party = |paths: &[PathBuf]| -> BTreeSet<PluginSlot> {
        let mut slots = BTreeSet::new();
        for path in paths {
            let name = folder::name_of(path);
            match loaded.slot(&name) {
                Ok(slot) => _ = slots.insert(slot),
                Err(_) => missing_plugins.push(name.into_owned()),
            }
        }
        slots
    };
    let records = loaded.conflicts(&[party(&earlier), party(&later)]);
    Ok(ModConflicts {
        files: files_of_both(first, second),
        records,
        missing_plugins,
    })
}

/// The loose files that both have, found as `nvmod-conflicts` finds them for a Profile.
fn files_of_both(first: &Path, second: &Path) -> Vec<FileConflict> {
    let name = |path: &Path| match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    };
    // The layers are named by their place, because two Mods in two places can have one name.
    let layer = |place: &str, path: &Path| {
        let mut seen = HashSet::new();
        let files = nvmod_deploy::mod_files(path)
            .into_iter()
            .map(|(file, _)| file);
        Layer {
            name: place.to_owned(),
            kind: Kind::Mod,
            files: files
                .filter(|file| seen.insert(file.to_lowercase()))
                .collect(),
        }
    };
    // The strongest layer comes first.
    let report = analyze("", vec![layer("second", second), layer("first", first)]);
    let contested = report.conflicts.into_iter().map(|one| FileConflict {
        path: one.winner.path,
        winner: name(second),
        loser: name(first),
    });
    contested.collect()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvdata_testkit::modfolder::ModFolder;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};

    use super::*;

    /// A plugin that changes these records of a master that is not there.
    fn changes(ids: &[u32]) -> Vec<u8> {
        let records = ids.iter().fold(GroupSpec::top(b"MISC"), |group, id| {
            group.record(RecordSpec::new(b"MISC", *id).sub(b"EDID", b"MadeUp\0"))
        });
        PluginFile::new().master("Away.esm").group(records).build()
    }

    #[test]
    fn two_mods_share_a_file_and_a_record_of_a_master_that_is_away() {
        let place = TempDir::new("python-conflicts");
        let first = ModFolder::new(place.path().join("First"))
            .file("First.esp", &changes(&[0x801, 0x802]))
            .file("Meshes/One.nif", b"one")
            .file("only/first.txt", b"one")
            .write();
        let second = ModFolder::new(place.path().join("Second"))
            .file("Second.esp", &changes(&[0x802, 0x803]))
            .file("meshes/one.nif", b"two")
            .write();
        let game = Game::FalloutNewVegas;
        let found = between(&first, &second, None, game).unwrap();
        let file = FileConflict {
            path: "meshes/one.nif".to_owned(),
            winner: "Second".to_owned(),
            loser: "First".to_owned(),
        };
        assert_eq!(found.files, [file]);
        let [record] = found.records.as_slice() else {
            panic!("{:?}", found.records)
        };
        assert_eq!(record.form_id(), "Away.esm:000802");
        assert_eq!(record.plugins(), ["First.esp", "Second.esp"]);
        assert_eq!(record.winner(), "Second.esp");

        // The load order says otherwise about the record, and nothing about the file.
        let paths = [second.join("Second.esp"), first.join("First.esp")];
        let order = Arc::new(Loaded::read(&paths, game).unwrap());
        let found = between(&first, &second, Some(&order), game).unwrap();
        assert_eq!(found.records[0].winner(), "First.esp");
        assert_eq!(found.files[0].winner, "Second");
    }
}
