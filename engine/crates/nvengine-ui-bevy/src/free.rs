// SPDX-License-Identifier: GPL-3.0-only

//! The letters and the pictures of our own. This is the one place that says which file is used for what.
//!
//! The files are free, and `notices/free-fonts` and `notices/free-pictures` have their makers. The letters are in the
//! program. The pictures are files beside it, because they are large.

use std::collections::BTreeMap;
use std::path::Path;

use bevy::app::App;
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::text::Font as File;
use nvengine_ui::Font;
use nvengine_ui::looks::{PICTURE_OF_NEW_VEGAS, PICTURES_OF_FALLOUT_3};

/// The file for each kind of letters. Inter has every letter that the others lack. A kind that is not here has the first
/// one.
const FONTS: [(Font, &[u8]); 4] = [
    (Font::Plain, include_bytes!("../font/InterVariable.ttf")),
    (
        Font::Display,
        include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf"),
    ),
    (
        Font::Heading,
        include_bytes!("../assets/fonts/LeagueGothic.ttf"),
    ),
    (
        Font::Computer,
        include_bytes!("../assets/fonts/VT323-Regular.ttf"),
    ),
];

/// For each role of a picture its file in `assets/pictures`, and the point of it that stays in sight on every screen: from the
/// left and from the top, as parts of 1. The list there has the same point.
///
/// These are in the public domain. Whoever takes one with a licence that asks for the name of its maker also has to show that
/// name in the program, and there is no page for it yet.
const PICTURES: [(&str, &str, [f32; 2]); 5] = [
    (PICTURE_OF_NEW_VEGAS, "storm-over-the-desert", [0.65, 0.6]),
    (
        PICTURES_OF_FALLOUT_3[0],
        "memorial-in-the-snow",
        [0.5, 0.45],
    ),
    (
        PICTURES_OF_FALLOUT_3[1],
        "reactor-control-room",
        [0.6, 0.45],
    ),
    (
        PICTURES_OF_FALLOUT_3[2],
        "obelisk-over-the-city",
        [0.8, 0.5],
    ),
    (
        PICTURES_OF_FALLOUT_3[3],
        "two-men-in-a-tunnel",
        [0.55, 0.55],
    ),
];

/// The fonts of the menus. Whoever draws letters beside the world takes them from here too, so that both look the same.
#[derive(Resource, Debug)]
// state: presentation
pub struct Fonts(BTreeMap<Font, Handle<File>>);

impl Fonts {
    /// The file with these letters.
    #[must_use]
    pub fn of(&self, font: Font) -> Handle<File> {
        let file = self.0.get(&in_place_of(font));
        let file = file.or(self.0.get(&Font::Plain));
        file.cloned().unwrap_or_default()
    }
}

/// Our letters for a font of the game, by its number in a menu file: those of a computer for 5, those of a heading for 8, and
/// those of the display for the others. `[hypothesis]`, claim C43 of `specs/menus/menu-files.md`, which goes by the names of
/// the font files. Nothing reads those files yet.
const fn in_place_of(font: Font) -> Font {
    match font {
        Font::Game(5) => Font::Computer,
        Font::Game(8) => Font::Heading,
        Font::Game(_) => Font::Display,
        ours => ours,
    }
}

/// Puts the fonts into the app.
pub fn add(app: &mut App) {
    let mut files = app.world_mut().resource_mut::<Assets<File>>();
    let fonts = FONTS.map(|(font, file)| (font, files.add(File::from_bytes(file.to_vec()))));
    app.insert_resource(Fonts(fonts.into()))
        .init_resource::<Pictures>();
}

/// The pictures of this project and of a made-up world, each by its role. A menu shows a role without a picture as if nothing
/// were there, so what lies behind it is seen.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Pictures(BTreeMap<String, (Handle<Image>, [f32; 2])>);

impl Pictures {
    /// Gives a role its picture, of which this point stays in sight. It takes the place of the one before.
    pub fn put(&mut self, role: &str, picture: Handle<Image>, stays: [f32; 2]) {
        self.0.insert(role.to_owned(), (picture, stays));
    }

    /// Takes the pictures of this project out of their folder. One that cannot be read stays away, and the log says why.
    pub fn read(&mut self, folder: &Path, images: &mut Assets<Image>) {
        for (role, name, stays) in PICTURES {
            let file = folder.join(name).with_extension("jpg");
            match picture(&file) {
                Ok(picture) => self.put(role, images.add(picture), stays),
                Err(problem) => {
                    tracing::warn!(file = %file.display(), %problem, "a picture of the menus is missing");
                }
            }
        }
    }

    pub(crate) fn of(&self, role: &str) -> Option<(Handle<Image>, [f32; 2])> {
        self.0.get(role).cloned()
    }
}

fn picture(file: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(file).map_err(|problem| problem.to_string())?;
    let picture = Image::from_buffer(
        &bytes,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    );
    picture.map_err(|problem| problem.to_string())
}

#[cfg(test)]
mod tests {
    use nvengine_ui::GameLook;

    use super::*;

    fn folder() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("pictures")
    }

    #[test]
    fn every_role_has_a_picture_and_the_list_of_them_names_the_same_point() {
        let list = std::fs::read_to_string(folder().with_extension("toml")).unwrap();
        for (_, name, stays) in PICTURES {
            let start = list.find(&format!("name = \"{name}\"")).unwrap();
            let about = list[start..].split("[[picture]]").next().unwrap();
            assert!(about.contains(&format!("focus = {stays:?}")), "{name}");
            assert!(about.contains("\"first\""), "{name}");
        }
        let mut images = Assets::default();
        let mut pictures = Pictures::default();
        pictures.read(&folder(), &mut images);
        for role in GameLook::ALL
            .iter()
            .flat_map(|(_, look)| look.first_screen())
        {
            let (image, _) = pictures.of(role).unwrap();
            let size = images.get(&image).unwrap().size();
            assert!(size.x >= 1600 && size.y >= 900, "{role}: {size}");
        }
    }

    #[test]
    fn a_picture_that_is_not_there_is_no_fault() {
        let mut pictures = Pictures::default();
        pictures.read(Path::new("no such folder"), &mut Assets::default());
        assert_eq!(pictures.of("first screen new-vegas"), None);
    }
}
