// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of a menu file: which texture a tile shows, and which part of it.

use std::collections::HashMap;
use std::sync::Arc;

use nvsim_menu::Picture;

use super::atlas::{Atlas, InAtlas};
use super::fonts::{self, GameFont};
use super::read::{MenuFiles, folder_of, spelled};

/// The folder of textures. A menu file counts from it: `[documented]`, claim C14 of `specs/menus/menu-files.md`.
const TEXTURES: &str = "textures/";

/// What is known of the pictures, from one menu to the next.
#[derive(Debug, Default)]
pub struct Known {
    atlases: HashMap<String, Option<Atlas>>,
    sizes: HashMap<String, Option<[u32; 2]>>,
    pub fonts: fonts::Read,
}

impl Known {
    /// How many files with several pictures were asked for, and how many of those are not there.
    pub fn atlases(&self) -> [usize; 2] {
        let missing = self.atlases.values().filter(|atlas| atlas.is_none());
        [self.atlases.len(), missing.count()]
    }
}

/// Finds pictures in the files of the player.
#[derive(Debug)]
pub struct Art<'a> {
    pub files: &'a dyn MenuFiles,
    pub known: &'a mut Known,
}

/// The texture of a picture, and which part of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    pub path: String,
    pub part: Option<[f32; 4]>,
}

impl Art<'_> {
    /// A font of the game, when the player has it.
    pub fn font(&mut self, number: u16) -> Option<Arc<GameFont>> {
        self.known.fonts.get(number, self.files).cloned()
    }

    fn atlas(&mut self, path: &str) -> Option<&Atlas> {
        let files = self.files;
        let atlas = self.known.atlases.entry(path.to_owned());
        let read = || files.open(path).ok().map(|bytes| Atlas::read(&bytes));
        atlas.or_insert_with(read).as_ref()
    }

    /// The texture that a tile shows. A picture that is in no larger one is a file of its own.
    pub fn texture(&mut self, picture: &Picture) -> Option<Texture> {
        let name = spelled(&picture.file);
        if name.is_empty() {
            return None;
        }
        let atlas = spelled(&picture.atlas);
        // A trait that nobody gave is a 0.
        if !atlas.is_empty() && atlas != "0" {
            let path = below_textures(&atlas);
            if let Some(InAtlas { file, part }) = self.atlas(&path).and_then(|all| all.find(&name))
            {
                return Some(Texture {
                    path: format!("{}{}", folder_of(&path), spelled(file)),
                    part: Some(*part),
                });
            }
        }
        (name != "0").then(|| Texture {
            path: below_textures(&name),
            part: None,
        })
    }

    /// How large the picture is.
    pub fn size(&mut self, picture: &Picture) -> Option<[u32; 2]> {
        let Texture { path, part } = self.texture(picture)?;
        let files = self.files;
        let size = self.known.sizes.entry(path);
        let size = (*size.or_insert_with_key(|path| files.picture_size(path)))?;
        let Some([_, _, wide, high]) = part else {
            return Some(size);
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "it is a share of a number that small"
        )]
        let share = |of: u32, share: f32| (of as f32 * share).round() as u32;
        Some([share(size[0], wide), share(size[1], high)])
    }
}

/// The path of a texture in the data folder. Somebody can have written the folder of textures too.
pub fn below_textures(name: &str) -> String {
    let has = name
        .get(..TEXTURES.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(TEXTURES));
    if has {
        name.to_owned()
    } else {
        format!("{TEXTURES}{name}")
    }
}
