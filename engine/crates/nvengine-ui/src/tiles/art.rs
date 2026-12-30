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
    /// How many times as large the picture is as it is there. The games have some at half their size in the larger one, and the
    /// places for them in the menu files have the size of the file of its own `[observed]` (C64).
    pub times: f32,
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
            let there = self.atlas(&path).and_then(|all| all.find(&name));
            if let Some(InAtlas { file, part }) = there {
                let (file, part) = (format!("{}{}", folder_of(&path), spelled(file)), *part);
                let own = below_textures(&name);
                let times = self.times_as_large(&own, &file, part);
                // The one of its own is sharper. But whoever changes the larger one wants his to be seen.
                let is_of_a_mod = |path: &str| self.files.is_of_a_mod(path);
                if times > 1.0 && (is_of_a_mod(&own) || !is_of_a_mod(&file)) {
                    return Some(Texture::alone(own));
                }
                return Some(Texture {
                    path: file,
                    part: Some(part),
                    times,
                });
            }
        }
        (name != "0").then(|| Texture::alone(below_textures(&name)))
    }

    /// How many times as large a file of its own is as the part of a larger one that has the same picture. It is 1 for one of
    /// another shape, such as a line that is drawn at any length.
    fn times_as_large(&mut self, own: &str, larger: &str, part: [f32; 4]) -> f32 {
        let (Some(own), Some(larger)) = (self.size_of(own), self.size_of(larger)) else {
            return 1.0;
        };
        let there = share_of(larger, part);
        // The larger one can leave out the last dot of each.
        let [across, down] = [0, 1].map(|axis| {
            let times = f64::from(own[axis]) / f64::from(there[axis] + 1);
            #[expect(clippy::cast_possible_truncation, reason = "it is a small number")]
            let times = times as f32;
            times
        });
        let is_shrunk = across > 1.2 && (across / down - 1.0).abs() < 0.1;
        if is_shrunk { across } else { 1.0 }
    }

    fn size_of(&mut self, path: &str) -> Option<[u32; 2]> {
        let files = self.files;
        let size = self.known.sizes.entry(path.to_owned());
        *size.or_insert_with_key(|path| files.picture_size(path))
    }

    /// How large the picture is.
    pub fn size(&mut self, picture: &Picture) -> Option<[u32; 2]> {
        let Texture { path, part, times } = self.texture(picture)?;
        let size = self.size_of(&path)?;
        let Some(part) = part else {
            return Some(size);
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "it is the size of a picture"
        )]
        let whole = share_of(size, part).map(|length| (length as f32 * times).round() as u32);
        Some(whole)
    }
}

impl Texture {
    /// A picture that is a file of its own.
    const fn alone(path: String) -> Self {
        Self {
            path,
            part: None,
            times: 1.0,
        }
    }
}

/// How large this part of a picture is.
fn share_of(size: [u32; 2], [_, _, wide, high]: [f32; 4]) -> [u32; 2] {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "it is a share of a number that small"
    )]
    let share = |of: u32, share: f32| (of as f32 * share).round() as u32;
    [share(size[0], wide), share(size[1], high)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::tests::Folder;

    fn picture(name: &str) -> Picture {
        Picture {
            file: format!("interface\\{name}.dds").as_str().into(),
            atlas: "interface\\all.tai".into(),
            zoom: nvsim_menu::Zoom::Percent(100.0),
            repeat: false,
            from: [0.0; 2],
        }
    }

    fn of_size(wide: u32, high: u32) -> Vec<u8> {
        let mut bytes = vec![0; 128];
        bytes[12..16].copy_from_slice(&high.to_le_bytes());
        bytes[16..20].copy_from_slice(&wide.to_le_bytes());
        bytes
    }

    #[test]
    fn a_picture_that_is_smaller_in_the_larger_one_keeps_the_size_of_its_own_file() {
        const HERE: [&str; 4] = ["bell", "gong", "line", "chime"];
        let folder = Folder::default();
        // Each is 64 by 32 dots there, without its last dot, as the tool leaves them.
        let there = |at: f32| format!("all0.dds, 0, 2D, {at}, 0, 0, 0.24609375, 0.24218750");
        let lines = HERE.iter().zip([0.0, 0.25, 0.5, 0.75]);
        let lines = lines.map(|(name, at)| format!("{name}.dds\t{}\n", there(at)));
        let atlas: String = lines.collect();
        let put = |name: &str, bytes| folder.put(&format!("textures/interface/{name}"), bytes);
        put("all.tai", atlas.into_bytes());
        put("all0.dds", of_size(256, 128));
        put("bell.dds", of_size(128, 64));
        put("gong.dds", of_size(64, 32));
        put("line.dds", of_size(256, 4));
        let mut known = Known::default();
        let mut art = Art {
            files: &folder,
            known: &mut known,
        };
        let own = |name: &str| format!("textures/interface/{name}.dds");
        let bell = art.texture(&picture("bell")).unwrap();
        assert_eq!(bell, Texture::alone(own("bell")));
        assert_eq!(art.size(&picture("bell")), Some([128, 64]));
        // The same size, another shape, and no file of its own: what is in the larger one counts.
        for name in &HERE[1..] {
            let texture = art.texture(&picture(name)).unwrap();
            assert_eq!((texture.path, texture.times), (own("all0"), 1.0), "{name}");
            assert_eq!(art.size(&picture(name)), Some([63, 31]), "{name}");
        }
    }

    #[test]
    fn a_larger_picture_of_a_mod_is_seen_and_not_the_one_that_it_replaces() {
        let folder = Folder::default();
        let line = "bell.dds\tall0.dds, 0, 2D, 0, 0, 0, 0.5, 0.5\n";
        folder.put("textures/interface/all.tai", line.as_bytes().to_vec());
        folder.put_as_a_mod("textures/interface/all0.dds", of_size(128, 64));
        folder.put("textures/interface/bell.dds", of_size(128, 64));
        let mut known = Known::default();
        let mut art = Art {
            files: &folder,
            known: &mut known,
        };
        let bell = art.texture(&picture("bell")).unwrap();
        assert_eq!(bell.path, "textures/interface/all0.dds");
        assert!(bell.part.is_some());
        let [wide, high] = art.size(&picture("bell")).unwrap();
        assert!((124..=128).contains(&wide) && (62..=64).contains(&high));
    }
}
