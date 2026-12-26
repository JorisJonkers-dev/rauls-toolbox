// SPDX-License-Identifier: GPL-3.0-only

//! Which files of far land the worldspaces of a game have.
//!
//! This reads the disk, so a thread does it, once for the files of a game.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use nvdata_lod::files::{FarFiles, WorldFiles};
use nvdata_lod::kinds::TreeKinds;
use nvdata_lod::names::{FarFile, tree_atlas_path};
use nvdata_lod::settings::LodSettings;
use nvdata_vfs::VPath;
use nvengine_assets::{AssetError, AssetProblem, AssetSource};

use super::choose::Blocks;

/// The far land of one worldspace.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FarFilesOf {
    /// The blocks that it has.
    pub blocks: Blocks,
    /// The kinds of its far trees.
    pub trees: TreeKinds,
}

/// The far land of every worldspace that has some, by the name of the worldspace in lower case.
#[derive(Debug, Default)]
pub struct Worlds {
    /// The worldspaces.
    pub all: BTreeMap<String, FarFilesOf>,
    /// The files that cannot be used.
    pub problems: Vec<AssetProblem>,
}

/// A file that is refused, with whoever provides it.
pub fn refused(source: &AssetSource, path: &str, reason: AssetError) -> AssetProblem {
    AssetProblem {
        path: path.to_owned(),
        from: source.provider(path),
        reason,
    }
}

impl Worlds {
    /// Looks for the files among all of the game. What wins over what is the answer of `nvdata-vfs`, so a loose file and one
    /// in an archive are the same here.
    #[must_use]
    pub fn find(source: &AssetSource) -> Self {
        let mut worlds = Self::default();
        let files = FarFiles::among(source.paths().map(VPath::as_str));
        for (name, files) in files.iter() {
            let world = worlds.read(source, name, files.clone());
            worlds.all.insert(name.to_owned(), world);
        }
        worlds
    }

    /// Reads what a worldspace has for all its blocks together.
    fn read(&mut self, source: &AssetSource, name: &str, mut files: WorldFiles) -> FarFilesOf {
        let settings = files.settings.then(|| {
            let parse = |bytes: &[u8]| LodSettings::parse(bytes);
            self.open(source, name, FarFile::Settings, parse)
        });
        let corner = files.corner(settings.flatten().as_ref());
        let strays = files.take_strays(corner);
        if let Some(path) = strays.first().and_then(|file| file.path(name).ok()) {
            let [x, y] = corner;
            let (all, reason) = (strays.len(), "is not on the grid of its worldspace");
            let reason =
                format!("the block {reason}, which begins at {x} and {y}; blocks like it: {all}");
            self.problems
                .push(refused(source, &path, AssetError::Format(reason)));
        }
        let picture = tree_atlas_path(name);
        let trees = if files.trees.is_empty() {
            None
        } else if source.provider(picture).is_none() {
            self.problems
                .push(refused(source, picture, AssetError::Missing));
            None
        } else {
            self.open(source, name, FarFile::TreeKinds, TreeKinds::read)
        };
        if trees.is_none() {
            // Without both nobody knows how large a tree is and what it looks like.
            files.trees.clear();
        }
        FarFilesOf {
            blocks: Blocks { corner, files },
            trees: trees.unwrap_or_default(),
        }
    }

    fn open<T>(
        &mut self,
        source: &AssetSource,
        name: &str,
        file: FarFile,
        read: impl Fn(&[u8]) -> Result<T, nvdata_lod::Error>,
    ) -> Option<T> {
        // The name was in a path, so it gives one.
        let path = file.path(name).ok()?;
        // A reader has no state that a panic could leave half done.
        let read = AssertUnwindSafe(|| {
            let read = read(&source.open(&path)?);
            read.map_err(|error| AssetError::Format(error.to_string()))
        });
        let read = catch_unwind(read).unwrap_or(Err(AssetError::Crashed));
        let problem = |reason| self.problems.push(refused(source, &path, reason));
        read.map_err(problem).ok()
    }
}
