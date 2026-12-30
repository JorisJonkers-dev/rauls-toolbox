// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of a menu file: which texture a tile shows, and which part of it.

use std::collections::HashMap;
use std::sync::Arc;

use nvsim_menu::{Picture, Zoom};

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
    /// Whether a list of parts of a larger one has it, also when a file of its own is shown.
    pub is_shared: bool,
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
                // The one of its own is sharper when it is larger. But whoever changes the larger one wants his to be seen.
                let is_of_a_mod = |path: &str| self.files.is_of_a_mod(path);
                let is_there_to_be_seen = is_of_a_mod(&own) || !is_of_a_mod(&file);
                if is_there_to_be_seen && self.is_larger(&own, &file, part) {
                    return Some(Texture {
                        path: own,
                        part: None,
                        is_shared: true,
                    });
                }
                return Some(Texture {
                    path: file,
                    part: Some(part),
                    is_shared: true,
                });
            }
        }
        (name != "0").then(|| Texture {
            path: below_textures(&name),
            part: None,
            is_shared: false,
        })
    }

    /// Whether a file of its own is larger than the part of a larger one that has the same picture. One of another shape is not,
    /// such as a line that is drawn at any length.
    fn is_larger(&mut self, own: &str, larger: &str, part: [f32; 4]) -> bool {
        let (Some(own), Some(larger)) = (self.size_of(own), self.size_of(larger)) else {
            return false;
        };
        let there = share_of(larger, part);
        // The larger one can leave out the last dot of each.
        let [across, down] = [0, 1].map(|axis| f64::from(own[axis]) / f64::from(there[axis] + 1));
        across > 1.2 && (across / down - 1.0).abs() < 0.1
    }

    /// All of a strip of which a tile shows a piece, and how many times as wide as the part it is that the list names. A much used
    /// mod for the display names only as much of the points of the compass as is seen at once, and the game goes on over the rest
    /// beside it. How wide the strip is says the file of its own that the game has (C77).
    pub fn strip(&mut self, picture: &Picture) -> Option<([f32; 4], f32)> {
        let Texture { path, part, .. } = self.texture(picture)?;
        let part = part?;
        let own = self.size_of(&below_textures(&spelled(&picture.file)))?;
        let larger = self.size_of(&path)?;
        let there = share_of(larger, part);
        #[expect(clippy::cast_possible_truncation, reason = "it is a share of 1")]
        let wide = {
            // So many times as sharp as the file of its own it is there.
            let times = (f64::from(there[1] + 1) / f64::from(own[1].max(1)))
                .round()
                .max(1.0);
            (f64::from(own[0]) * times / f64::from(larger[0])) as f32
        };
        let wide = wide.min(1.0 - part[0]);
        let times = wide / part[2];
        (times > 1.2).then_some(([part[0], part[1], wide, part[3]], times))
    }

    fn size_of(&mut self, path: &str) -> Option<[u32; 2]> {
        let files = self.files;
        let size = self.known.sizes.entry(path.to_owned());
        *size.or_insert_with_key(|path| files.picture_size(path))
    }

    /// How large the picture is.
    pub fn size(&mut self, picture: &Picture) -> Option<[u32; 2]> {
        let Texture { path, part, .. } = self.texture(picture)?;
        let size = self.size_of(&path)?;
        let Some(part) = part else {
            return Some(size);
        };
        Some(share_of(size, part))
    }
}

impl Texture {
    /// How large the picture is drawn. When the file does not say it, a part of a larger one fills its place `[observed]`
    /// (C77), and a picture that is a file of its own is as large as that is `[observed]` (C57).
    pub fn zoom(&self, picture: &Picture) -> Zoom {
        let is_from_its_corner = picture.from.iter().all(|from| *from <= 0.0);
        match picture.zoom {
            Zoom::Unsaid if self.is_shared && is_from_its_corner => Zoom::Fit,
            Zoom::Unsaid => Zoom::Percent(100.0),
            zoom => zoom,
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
            zoom: Zoom::Percent(100.0),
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
    fn the_file_of_its_own_is_seen_when_it_is_sharper() {
        const HERE: [&str; 4] = ["bell", "gong", "line", "chime"];
        let folder = Folder::default();
        // Each is 64 by 32 dots there, without its last dot, as the tool leaves them.
        let there = |at: f32| format!("all0.dds, 0, 2D, {at}, 0, 0, 0.24609375, 0.24218750");
        let lines = HERE.iter().zip([0.0, 0.25, 0.5, 0.75]);
        let lines = lines.map(|(name, at)| format!("{name}.dds\t{}\n", there(at)));
        let put = |name: &str, bytes| folder.put(&format!("textures/interface/{name}"), bytes);
        put("all.tai", lines.collect::<String>().into_bytes());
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
        assert_eq!((bell.path, bell.part), (own("bell"), None));
        assert_eq!(art.size(&picture("bell")), Some([128, 64]));
        // The same size, another shape, and no file of its own: what is in the larger one counts.
        for name in &HERE[1..] {
            let texture = art.texture(&picture(name)).unwrap();
            assert_eq!(texture.path, own("all0"), "{name}");
            assert_eq!(art.size(&picture(name)), Some([63, 31]), "{name}");
        }
    }

    #[test]
    fn c77_a_part_of_a_larger_picture_fills_its_place_when_the_file_says_no_zoom() {
        let folder = Folder::default();
        let line = "bell.dds\tall0.dds, 0, 2D, 0, 0, 0, 0.5, 0.5\n";
        folder.put("textures/interface/all.tai", line.as_bytes().to_vec());
        folder.put("textures/interface/all0.dds", of_size(128, 64));
        let mut known = Known::default();
        let mut art = Art {
            files: &folder,
            known: &mut known,
        };
        let unsaid = |name: &str| Picture {
            zoom: Zoom::Unsaid,
            ..picture(name)
        };
        let mut zoom = |picture: Picture| art.texture(&picture).unwrap().zoom(&picture);
        assert_eq!(zoom(unsaid("bell")), Zoom::Fit);
        // A file of its own, a zoom that is said, and a point that goes to the corner.
        assert_eq!(zoom(unsaid("gong")), Zoom::Percent(100.0));
        assert_eq!(zoom(picture("bell")), Zoom::Percent(100.0));
        let from = [1.0, 0.0];
        assert_eq!(
            zoom(Picture {
                from,
                ..unsaid("bell")
            }),
            Zoom::Percent(100.0)
        );
    }

    #[test]
    fn c77_a_strip_goes_on_beyond_the_piece_that_the_list_names() {
        let folder = Folder::default();
        // A strip of 128 by 8 dots, at four times that, of which the list names a quarter.
        let line = "bell.dds\tall0.dds, 0, 2D, 0, 0.5, 0, 0.25, 0.0615234375\n";
        folder.put("textures/interface/all.tai", line.as_bytes().to_vec());
        folder.put("textures/interface/all0.dds", of_size(512, 512));
        folder.put("textures/interface/bell.dds", of_size(128, 8));
        let strip = |folder: &Folder| {
            let mut known = Known::default();
            let mut art = Art {
                files: folder,
                known: &mut known,
            };
            art.strip(&picture("bell"))
        };
        let (part, times) = strip(&folder).unwrap();
        assert_eq!((part, times), ([0.0, 0.5, 1.0, 0.061_523_437], 4.0));
        // All of it is there, and then there is no more.
        folder.put("textures/interface/bell.dds", of_size(32, 8));
        assert_eq!(strip(&folder), None);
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
        assert_eq!(art.size(&picture("bell")), Some([64, 32]));
    }
}
