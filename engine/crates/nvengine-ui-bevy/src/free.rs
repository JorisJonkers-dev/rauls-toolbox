// SPDX-License-Identifier: GPL-3.0-only

//! The letters and the pictures of our own. This is the one place that says which file is used for what.
//!
//! The files are free, and `notices/free-fonts` and `notices/free-pictures` have their makers. The letters are in the
//! program. The pictures are files beside it, because they are large.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

use bevy::app::App;
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::ecs::resource::Resource;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on, poll_once};
use bevy::text::{Font as File, FontSource};
use nvengine_ui::looks::{PICTURE_OF_NEW_VEGAS, PICTURES_OF_FALLOUT_3, WHILE_LOADING};
use nvengine_ui::{Font, Moon, Tones};

use crate::tones;

/// The file for each kind of letters. Inter has every letter that the others lack, such as the arrows on keys. A kind that is
/// not here has the first one.
pub const FONTS: [(Font, &[u8]); 5] = [
    (Font::Plain, include_bytes!("../font/InterVariable.ttf")),
    (
        Font::Display,
        include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf"),
    ),
    (
        Font::Strong,
        include_bytes!("../assets/fonts/BarlowSemiCondensed-SemiBold.ttf"),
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
/// Most are in the public domain. For one with a licence that asks for the name of its maker,
/// [`nvengine_ui::looks::credit_of`] has the words that a menu shows beside it.
const PICTURES: [(&str, &str, [f32; 2]); 15] = [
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
    (WHILE_LOADING[0], "broken-road", [0.55, 0.5]),
    (WHILE_LOADING[1], "river-bridge", [0.65, 0.45]),
    ("settings play", "petrol-station", [0.4, 0.5]),
    ("settings display", "joshua-tree-evening", [0.68, 0.5]),
    ("settings sound", "lunch-counter", [0.4, 0.5]),
    ("settings interface", "street-of-signs", [0.45, 0.6]),
    ("settings controls", "control-room", [0.6, 0.5]),
    ("settings session", "new-houses", [0.5, 0.5]),
    ("settings engine", "computers", [0.35, 0.45]),
    ("settings of a mod", "old-store", [0.7, 0.5]),
];

/// So many pictures of saves stay in the memory. One of them has about a megabyte.
const OF_SAVES: usize = 16;

/// The fonts of the menus. Whoever draws letters beside the world takes them from here too, so that both look the same.
#[derive(Resource, Debug)]
// state: presentation
pub struct Fonts(BTreeMap<Font, Handle<File>>);

impl Fonts {
    /// The file with these letters, and after it the one that has what it lacks.
    pub(crate) fn source(&self, font: Font) -> FontSource {
        let own = self.of(font);
        let all = self.of(Font::Plain);
        if own == all {
            return all.into();
        }
        FontSource::List(vec![own.into(), all.into()])
    }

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
pub const fn in_place_of(font: Font) -> Font {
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
///
/// The files are read beside the frames, when a menu wants them for the first time.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Pictures {
    roles: BTreeMap<String, (From, [f32; 2])>,
    /// Those that were read, or that are read now, with their tones.
    files: BTreeMap<(PathBuf, Option<Tones>), Handle<Image>>,
    reading: Vec<Reading>,
    /// The roles of the pictures of saves, and the files of those that were read, the last one at the end.
    of_saves: (BTreeSet<String>, VecDeque<PathBuf>),
    moons: BTreeMap<(u8, bool), Handle<Image>>,
    /// The roles that got another picture, or none, since the boxes were looked at.
    changed: BTreeSet<String>,
}

#[derive(Debug, Clone)]
enum From {
    File(PathBuf),
    Picture(Handle<Image>),
}

/// A file that is read beside the frames.
#[derive(Debug)]
struct Reading {
    file: PathBuf,
    /// The place that is free for it.
    image: Handle<Image>,
    task: Task<Result<Image, String>>,
}

impl Pictures {
    /// Gives a role its picture, of which this point stays in sight. It takes the place of the one before, also in a menu that
    /// is open.
    pub fn put(&mut self, role: &str, picture: Handle<Image>, stays: [f32; 2]) {
        let old = self.roles.get(role);
        if old.is_none_or(|(from, _)| !matches!(from, From::Picture(old) if *old == picture)) {
            self.changed.insert(role.to_owned());
        }
        self.roles
            .insert(role.to_owned(), (From::Picture(picture), stays));
    }

    /// A role has no picture any more, so what lies behind it is seen.
    pub fn take_away(&mut self, role: &str) {
        if self.roles.remove(role).is_some() {
            self.changed.insert(role.to_owned());
        }
    }

    /// The roles that got another picture since the last time that somebody asked.
    pub(crate) fn take_changed(&mut self) -> BTreeSet<String> {
        std::mem::take(&mut self.changed)
    }

    pub(crate) fn has_changed(&self) -> bool {
        !self.changed.is_empty()
    }

    /// The pictures of this project are in this folder. One that is not there stays away, and the log says so.
    pub fn read(&mut self, folder: &Path) {
        for (role, name, stays) in PICTURES {
            let file = folder.join(name).with_extension("jpg");
            if file.is_file() {
                self.roles
                    .insert(role.to_owned(), (From::File(file), stays));
            } else {
                tracing::warn!(file = %file.display(), "a picture of the menus is missing");
            }
        }
    }

    /// The pictures of the saves are these files, each with its role. They take the place of those from the call before. A role
    /// stands for one picture for ever, so a file that was written anew comes with another one.
    pub fn put_saves(&mut self, all: impl IntoIterator<Item = (String, PathBuf)>) {
        let mut before = std::mem::take(&mut self.of_saves.0);
        for (role, file) in all {
            if !before.remove(&role) {
                self.files.retain(|(read, _), _| *read != file);
                self.roles
                    .insert(role.clone(), (From::File(file), [0.5, 0.5]));
                self.changed.insert(role.clone());
            }
            self.of_saves.0.insert(role);
        }
        for role in before {
            self.take_away(&role);
        }
    }

    /// Notes that the picture of a save is seen, and forgets the one that was not seen for the longest time.
    fn sees_save(&mut self, file: &Path) {
        let seen = &mut self.of_saves.1;
        seen.retain(|one| one != file);
        seen.push_back(file.to_owned());
        if seen.len() > OF_SAVES
            && let Some(last) = seen.pop_front()
        {
            self.files.retain(|(read, _), _| *read != last);
        }
    }

    /// The picture of a role and the point of it that stays in sight. One out of a file gets these tones. It is in its place as
    /// soon as it was read.
    pub(crate) fn of(
        &mut self,
        role: &str,
        tones: Option<&Tones>,
        images: &mut Assets<Image>,
    ) -> Option<(Handle<Image>, [f32; 2])> {
        let (from, stays) = self.roles.get(role)?;
        let file = match from {
            From::Picture(picture) => return Some((picture.clone(), *stays)),
            From::File(file) => file.clone(),
        };
        let stays = *stays;
        if self.of_saves.0.contains(role) {
            self.sees_save(&file);
        }
        let key = (file, tones.copied());
        if let Some(image) = self.files.get(&key) {
            return Some((image.clone(), stays));
        }
        let image = images.reserve_handle();
        let (from, tones) = key.clone();
        let read = async move { picture(&from, tones.as_ref()) };
        // The pool is there when Bevy's own plugin made it, and made here otherwise.
        let task = IoTaskPool::get_or_init(TaskPool::default).spawn(read);
        self.reading.push(Reading {
            file: key.0.clone(),
            image: image.clone(),
            task,
        });
        self.files.insert(key, image.clone());
        Some((image, stays))
    }

    /// Whether a picture is still read that a menu wants.
    #[must_use]
    pub const fn is_reading(&self) -> bool {
        !self.reading.is_empty()
    }

    /// Puts the pictures that were read into their places.
    pub(crate) fn arrive(&mut self, images: &mut Assets<Image>) {
        self.reading.retain_mut(|one| {
            let Some(read) = block_on(poll_once(&mut one.task)) else {
                return true;
            };
            let file = one.file.display();
            match read {
                Ok(picture) => {
                    if images.insert(&one.image, picture).is_err() {
                        tracing::warn!(%file, "a picture of the menus has no place any more");
                    }
                }
                Err(problem) => {
                    tracing::warn!(%file, %problem, "a picture of the menus cannot be read");
                }
            }
            false
        });
    }

    /// The moon as it is lit. It is drawn once for each of its shapes.
    pub(crate) fn moon(&mut self, moon: Moon, images: &mut Assets<Image>) -> Handle<Image> {
        let one = self.moons.entry((moon.lit.min(100), moon.grows));
        let image = one.or_insert_with(|| images.add(tones::moon(moon)));
        image.clone()
    }
}

fn picture(file: &Path, tones: Option<&Tones>) -> Result<Image, String> {
    let bytes = std::fs::read(file).map_err(|problem| problem.to_string())?;
    let picture = Image::from_buffer(
        &bytes,
        ImageType::Extension("jpg"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::default(),
    );
    let mut picture = picture.map_err(|problem| problem.to_string())?;
    if let Some(tones) = tones {
        tones::tone(&mut picture, tones);
    }
    Ok(picture)
}

#[cfg(test)]
mod tests {
    use nvengine_ui::GameLook;
    use nvengine_ui::looks::credit_of;

    use super::*;

    fn folder() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("pictures")
    }

    #[test]
    fn every_role_has_a_picture_and_the_list_of_them_names_the_same_point() {
        let list = std::fs::read_to_string(folder().with_extension("toml")).unwrap();
        for (role, name, stays) in PICTURES {
            let start = list.find(&format!("name = \"{name}\"")).unwrap();
            let about = list[start..].split("[[picture]]").next().unwrap();
            assert!(about.contains(&format!("focus = {stays:?}")), "{name}");
            // Whoever has to be named is named beside the picture, with the licence.
            let value = |key: &str| {
                let line = about.lines().find_map(|line| line.strip_prefix(key));
                line.unwrap().trim_matches([' ', '=', '"'])
            };
            let licence = value("licence");
            let named = credit_of(role);
            assert_eq!(named.is_none(), licence == "public domain", "{name}");
            if let Some(named) = named {
                let maker = value("credit").rsplit("by ").next().unwrap();
                let licence = licence.replace("-BY-", " BY ");
                assert!(named.contains(maker) && named.contains(&licence), "{named}");
            }
            let place = role.split(' ').next().unwrap();
            assert!(about.contains(&format!("\"{place}\"")), "{name}");
        }
        let mut pictures = Pictures::default();
        pictures.read(&folder());
        let of = |role: &str| pictures.roles.get(role).map(|(from, _)| from.clone());
        for role in GameLook::ALL
            .iter()
            .flat_map(|(_, look)| look.first_screen())
        {
            let Some(From::File(file)) = of(role) else {
                panic!("{role} has no file");
            };
            let size = picture(&file, None).unwrap().size();
            assert!(size.x >= 1600 && size.y >= 900, "{role}: {size}");
        }
    }

    #[test]
    fn a_save_that_was_written_anew_has_its_new_picture_and_few_stay_in_the_memory() {
        let mut pictures = Pictures::default();
        let mut images = Assets::default();
        let file = |at: usize| (format!("save {at}"), folder().join(format!("{at}.jpg")));
        pictures.put_saves((0..OF_SAVES + 5).map(file));
        let mut of = |pictures: &mut Pictures, role: &str| pictures.of(role, None, &mut images);
        let first = of(&mut pictures, "save 0").unwrap();
        assert_eq!(of(&mut pictures, "save 0").unwrap(), first);
        for at in 1..OF_SAVES + 5 {
            of(&mut pictures, &format!("save {at}")).unwrap();
        }
        assert_eq!(pictures.files.len(), OF_SAVES);
        // Another save has the file of the first one now, and all others are gone.
        let anew = [("save 0 anew".to_owned(), file(0).1)];
        let before = of(&mut pictures, "save 0").unwrap();
        pictures.put_saves(anew);
        assert_ne!(of(&mut pictures, "save 0 anew").unwrap(), before);
        assert_eq!(of(&mut pictures, "save 0"), None);
        // A page that is open looks at these again.
        assert_eq!(pictures.take_changed().len(), OF_SAVES + 6);
        assert_eq!(of(&mut pictures, "save 3"), None);
    }

    #[test]
    fn a_picture_that_is_not_there_is_no_fault() {
        let mut pictures = Pictures::default();
        let mut images = Assets::default();
        pictures.read(Path::new("no such folder"));
        let picture = pictures.of("first screen new-vegas", None, &mut images);
        assert_eq!(picture, None);
        assert!(!pictures.is_reading());
    }
}
