// SPDX-License-Identifier: GPL-3.0-only

//! The menus of a game that this engine shows out of their files: how far each comes with the files of the player, in
//! counts. Unlike [`super::menus`] this fills them with the entries of ours. Nothing is drawn.

use nvdata_testkit::game_data::RootKind;
use nvengine_assets::{AssetError, AssetSource};
use nvengine_ui::bindings::survey;
use nvengine_ui::screens::wrist::Section;
use nvengine_ui::screens::{display, pause, settings, start};
use nvengine_ui::tiles::{MenuFiles, NoFile};
use nvplay_contract::game::Game;

use super::menus::EXTENSION;
use super::{MADE_ROWS, Part, REFUSED_ROWS, Seen, UNUSED_ROWS};

#[derive(Debug)]
struct Mounted<'a>(&'a AssetSource);

impl MenuFiles for Mounted<'_> {
    fn open(&self, path: &str) -> Result<Vec<u8>, NoFile> {
        self.0.open(path).map_err(|why| match why {
            AssetError::Missing => NoFile::Missing,
            _ => NoFile::Unreadable,
        })
    }

    fn is_of_a_mod(&self, _: &str) -> bool {
        false
    }

    /// `[documented]` for a texture in Microsoft's page on `DDS_HEADER`, `[observed]` for the letters of a font in claim C13 of
    /// `specs/menus/fonts.md`.
    fn picture_size(&self, path: &str) -> Option<[u32; 2]> {
        let file = self.0.open(path).ok()?;
        let number = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
        if file.starts_with(b"DDS ") {
            Some([number(16)?, number(12)?])
        } else {
            Some([number(0)?, number(4)?])
        }
    }
}

/// Counts what is missing of each menu, by reason. A mod has no menu without its game.
pub fn menus(part: &Part, seen: &mut Seen) {
    let game = match part.root {
        RootKind::Game => Game::NewVegas,
        RootKind::Fallout3 => Game::Fallout3,
        RootKind::Mods => return,
    };
    let menus = [
        ("the first screen, out of its file", start::id()),
        ("the pause, out of its file", pause::id()),
        ("the settings, out of their file", settings::id()),
        ("the display while playing, out of its file", display::id()),
        (
            "the state of the player in the wrist computer, out of its file",
            Section::Stats.id(),
        ),
        (
            "the things in the wrist computer, out of their file",
            Section::Items.id(),
        ),
        (
            "the map and the notes in the wrist computer, out of their file",
            Section::Data.id(),
        ),
    ];
    for (what, menu) in menus {
        let Some(found) = survey(game, &menu, &Mounted(&part.source)) else {
            continue;
        };
        let row = [MADE_ROWS, what, EXTENSION, ""];
        let table = &mut seen.table;
        table.add(part.root, row, "made", found.refused.is_none().into());
        table.add(part.root, row, "refused", found.refused.is_some().into());
        if let Some(why) = found.refused {
            table.add(part.root, [REFUSED_ROWS, what, why, ""], "files", 1);
        }
        let not_there = "no file of the game has it";
        let missing = [
            ("a piece of this menu", not_there, found.pieces_missing),
            ("a font of this menu", not_there, found.fonts_missing),
            ("a picture of this menu", not_there, found.textures_missing),
            (
                "a file with several pictures of this menu",
                not_there,
                found.atlases_missing,
            ),
            (
                "a model of this menu",
                "no menu shows a model yet",
                found.models,
            ),
            (
                "an entry of this menu",
                "the file has no tile for it",
                found.parts_without_a_tile,
            ),
            (
                "a value for a tile of this menu",
                "the file has no such tile",
                found.given_in_vain,
            ),
            (
                "a font, a bar, an arrow or a line that our settings wear",
                "the file has no such tile, or no file of the game has it",
                found.outfit_missing,
            ),
            (
                "an entry of this menu",
                "it stands outside of the screen",
                found.parts_outside,
            ),
            (
                "two entries of this menu",
                "they lie over each other",
                found.parts_over_each_other,
            ),
            (
                "a trait of this menu",
                "it depends on itself",
                found.circles,
            ),
        ];
        for (thing, why, times) in missing.into_iter().filter(|(.., times)| *times > 0) {
            let row = [UNUSED_ROWS, thing, why, what];
            table.add(part.root, row, "files", 1);
            table.add(part.root, row, "times", times as u64);
        }
        // Each by its name, so that whoever builds the missing part finds it. The names are those of our binding, which is a text
        // of the program, and there are a few of them once.
        for absent in found.absent {
            let row = [UNUSED_ROWS, absent.leak(), "nothing says it yet", what];
            table.add(part.root, row, "files", 1);
        }
    }
}
