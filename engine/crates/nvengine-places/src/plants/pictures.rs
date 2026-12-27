// SPDX-License-Identifier: GPL-3.0-only

//! Which part of the picture of far trees shows which kind of tree.
//!
//! No record says it. The list of kinds has numbers of its own, and the blocks of far trees say which placed tree is of
//! which number. So the kind of a record is that of any tree that is placed of it: same number, same place.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bevy::math::Rect;
use nvdata_lod::Error;
use nvdata_lod::kinds::{FarTree, TreeKinds};
use nvdata_lod::names::{FarFile, parse, tree_atlas_path};
use nvdata_lod::trees::parse_block;
use nvdata_resolve::FormId;
use nvdata_vfs::VPath;
use nvengine_assets::{AssetError, AssetProblem, AssetSource};

/// Two places are the same when they are at most so many units of a plugin apart.
const SAME: f32 = 16.0;

/// The far trees of a worldspace, by the id of the placed tree without its plugin.
#[derive(Debug, Default)]
pub struct Pictures {
    /// The file with the picture. There is none when the worldspace has no far trees that can be used.
    pub file: Option<Arc<str>>,
    trees: BTreeMap<u32, Vec<FarTree>>,
    /// The files that cannot be used.
    pub problems: Vec<AssetProblem>,
}

/// The picture of a kind of tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// The part of the picture. Both sides of that go from 0 to 1, from the left and from the top.
    pub part: Rect,
    /// How wide and how high the placed tree is from afar, in units of a plugin.
    pub size: [f32; 2],
}

impl Pictures {
    /// Reads those of the worldspace with this editor id. It reads the disk, so a thread does it.
    pub fn find(source: &AssetSource, world: &str) -> Self {
        let mut pictures = Self::default();
        let name = world.to_ascii_lowercase();
        let mut files = Vec::new();
        for path in source.paths().map(VPath::as_str) {
            if let Some((_, file @ (FarFile::Trees(_) | FarFile::TreeKinds))) =
                parse(path).filter(|(world, _)| *world == name)
            {
                files.push((path, file));
            }
        }
        let list = files.iter().find(|(_, file)| *file == FarFile::TreeKinds);
        let Some(kinds) = list.and_then(|(path, _)| pictures.open(source, path, TreeKinds::read))
        else {
            return pictures;
        };
        let atlas = tree_atlas_path(world);
        if source.provider(atlas).is_none() {
            pictures.refuse(source, atlas, AssetError::Missing);
            return pictures;
        }
        for (path, _) in files.iter().filter(|(_, file)| *file != FarFile::TreeKinds) {
            let Some(block) = pictures.open(source, path, parse_block) else {
                continue;
            };
            for tree in kinds.trees(&block).trees {
                let local = tree.reference & 0x00ff_ffff;
                pictures.trees.entry(local).or_default().push(tree);
            }
        }
        pictures.file = Some(atlas.into());
        pictures
    }

    /// The picture of the tree that a plugin has put at this place.
    pub fn of(&self, reference: FormId, [x, y, _]: [f32; 3]) -> Option<Shown> {
        let mut trees = self.trees.get(&reference.local().get())?.iter();
        // The first two digits of the id count the plugins as they were when the far land was made, so the place decides.
        let is_same =
            |tree: &&FarTree| (tree.pos[0] - x).abs() < SAME && (tree.pos[1] - y).abs() < SAME;
        let tree = trees.find(is_same)?;
        let [left, top, right, bottom] = tree.uv;
        Some(Shown {
            part: Rect::new(left, top, right, bottom),
            size: [tree.width, tree.height],
        })
    }

    fn refuse(&mut self, source: &AssetSource, path: &str, reason: AssetError) {
        self.problems.push(AssetProblem {
            path: path.to_owned(),
            from: source.provider(path),
            reason,
        });
    }

    fn open<T>(
        &mut self,
        source: &AssetSource,
        path: &str,
        read: impl Fn(&[u8]) -> Result<T, Error>,
    ) -> Option<T> {
        // A reader has no state that a panic could leave half done.
        let read = AssertUnwindSafe(|| {
            let read = read(&source.open(path)?);
            read.map_err(|error| AssetError::Format(error.to_string()))
        });
        let read = catch_unwind(read).unwrap_or(Err(AssetError::Crashed));
        read.map_err(|reason| self.refuse(source, path, reason))
            .ok()
    }
}
