// SPDX-License-Identifier: GPL-3.0-only

//! The menus of the engine out of the menu files of the game that is played, where the setting [`MENU_FILES`] and the mods of the
//! player want them so.
//!
//! What a file says and which tile is which part of a menu is in `nvengine-ui`. Here the files come from: those of
//! [`GameFiles`], where the copy that wins is the same as for a model or a sound, so a mod replaces a menu as it does anything
//! else.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;

use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use nvdata_font::Sheet;
use nvengine_assets::{AssetError, AssetSource, GameFiles};
use nvengine_settings::Settings;
use nvengine_ui::bindings::Bindings;
use nvengine_ui::tiles::{FileMenus, FontFiles, MenuFiles, NoFile, Note};
use nvengine_ui::{Game, MenuId, Palette, StandIns, UiModel};

use crate::engine_menus::Playing;
use crate::measure;
use crate::menus::Menus;
use crate::settings::{MENU_FILES, face};

/// The colours that the settings files of the game say, which `nvengine_ui::tiles::palette` reads. Whoever knows where those
/// files are puts them here. They count until the player chooses a colour in this engine.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
// state: presentation
pub struct ColoursOfTheGame(pub Option<Palette>);

/// The files of the fonts that the settings files of the game name, which [`FontFiles::of`] reads. Whoever knows where those
/// files are puts them here.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
// state: presentation
pub struct FontsOfTheGame(pub FontFiles);

/// Which part of a menu is which tile, in place of what this engine says about its two games. A made-up game has its own.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct BindingsOfMenus(pub Option<Bindings>);

/// The files of the game, as the menus ask for them.
#[derive(Debug)]
struct Mounted(Arc<AssetSource>);

impl MenuFiles for Mounted {
    fn open(&self, path: &str) -> Result<Vec<u8>, NoFile> {
        self.0.open(path).map_err(|why| match why {
            AssetError::Missing => NoFile::Missing,
            _ => NoFile::Unreadable,
        })
    }

    fn is_of_a_mod(&self, path: &str) -> bool {
        self.0.is_of_a_mod(path)
    }

    fn picture_size(&self, path: &str) -> Option<[u32; 2]> {
        let file = self.0.open(path).ok()?;
        // Letters of a font come in a file of their own kind.
        if path.to_ascii_lowercase().ends_with(".tex") {
            let sheet = Sheet::read(&file).ok()?;
            return Some([sheet.width, sheet.height]);
        }
        size_of_a_dds(&file)
    }
}

/// How wide and how high the picture in a DDS file is. `[documented]` in Microsoft's page on `DDS_HEADER`: after the four
/// letters of the file and the size of the header come the flags, the height and the width.
fn size_of_a_dds(file: &[u8]) -> Option<[u32; 2]> {
    let number = |at: usize| {
        let bytes = file.get(at..at + 4)?;
        Some(u32::from_le_bytes(bytes.try_into().ok()?))
    };
    let size = [number(16)?, number(12)?];
    let is_a_size = size.iter().all(|length| (1..=16_384).contains(length));
    (file.starts_with(b"DDS ") && is_a_size).then_some(size)
}

/// Makes the menus anew when the player plays another game or has other files.
pub fn follow_the_files(
    files: Option<Res<'_, GameFiles>>,
    playing: Res<'_, Playing>,
    bindings: Res<'_, BindingsOfMenus>,
    fonts: Res<'_, FontsOfTheGame>,
    settings: Res<'_, Settings>,
    mut menus: ResMut<'_, Menus>,
    mut last: Local<'_, Option<Game>>,
) {
    // Without any file there is nothing to say about one. But when all of them go, the menus lose what was from them.
    let source = files.as_ref().map(|files| &files.0);
    let source = source.filter(|files| menus.1.is_some() || files.paths().next().is_some());
    let has_other_files = files.as_ref().is_some_and(DetectChanges::is_changed);
    let is_other = last.replace(playing.game) != Some(playing.game);
    if has_other_files || is_other || bindings.is_changed() || fonts.is_changed() {
        let own = source.map(|files| {
            let bindings = bindings.0.clone();
            let bindings = bindings.unwrap_or_else(|| Bindings::of(playing.game));
            let files = Arc::new(Mounted(Arc::clone(files)));
            let ours = Arc::new(StandIns::default());
            let own = FileMenus::new(playing.game, files, bindings, ours);
            let own = own.with_fonts(fonts.0.clone(), measure::letter);
            own.choose(face(&settings.get(MENU_FILES)));
            Arc::new(own)
        });
        // Whoever gave the menus other places keeps those as long as no files are there.
        if let Some(own) = own {
            menus.take(own);
        }
    }
}

/// Has the menus arranged anew when the player chose another face for them, or when a tile was clicked: it knows that for one
/// frame, so this comes after everybody followed what the player did. And it says in the log where each menu came from.
pub fn follow_the_tiles(settings: Res<'_, Settings>, mut menus: ResMut<'_, Menus>) {
    let Some(own) = menus.1.clone() else { return };
    own.notes().iter().for_each(log);
    for (file, why) in own.refused_fonts() {
        tracing::warn!(file, %why, "a font of the game is left out, and free letters stand for it");
    }
    let has_other_face = own.choose(face(&settings.get(MENU_FILES)));
    if own.tick() || has_other_face {
        menus.0.use_faces(own);
    }
}

fn log(note: &Note) {
    let Note {
        menu,
        file,
        why,
        is_dressed,
    } = note;
    match why {
        None if *is_dressed => {
            tracing::info!(%menu, file, "a menu is arranged by us, in the look of its file");
        }
        None => tracing::info!(%menu, file, "a menu comes from its file"),
        // A made-up world has none, and nothing is wrong with it.
        Some(why) if why.is_no_file() => {
            tracing::debug!(%menu, file, "a menu is our own, because there is no file for it");
        }
        Some(why) => {
            tracing::warn!(%menu, file, %why, "a menu is our own and not that of its file");
        }
    }
}

impl Menus {
    fn take(&mut self, own: Arc<FileMenus>) {
        self.0.use_faces(Arc::clone(&own) as _);
        self.1 = Some(own);
    }

    /// A menu of the engine that opens. Its tiles begin anew.
    pub(crate) fn begins(&self, menu: UiModel) -> UiModel {
        if let Some(own) = &self.1 {
            own.opens(&menu.id);
        }
        self.with_added(menu)
    }

    /// A menu of the engine with the buttons that its file adds.
    pub(crate) fn with_added(&self, menu: UiModel) -> UiModel {
        match &self.1 {
            Some(own) => own.with_added(menu),
            None => menu,
        }
    }

    pub(crate) fn has_other_buttons(&self, menu: &MenuId) -> bool {
        let own = self.1.as_ref();
        own.is_some_and(|own| own.has_other_buttons(menu))
    }

    /// Tells the tile of a part that the player used it, and says whether nothing else follows from that.
    pub(crate) fn press(&self, answer: &nvengine_ui::UiAnswer) -> bool {
        let nvengine_ui::Did::Used { node, .. } = &answer.did else {
            return false;
        };
        let own = self.1.as_ref();
        let is_ours = answer.owner == nvengine_ui::Owner::Engine;
        is_ours && own.is_some_and(|own| own.press(&answer.menu, node))
    }
}

#[cfg(test)]
mod tests;
