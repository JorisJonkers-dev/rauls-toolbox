// SPDX-License-Identifier: GPL-3.0-only

//! The fonts of the game that is played, out of the files of the player.
//!
//! A menu file names a font by its number, and the settings files of the game say which file that is. `nvdata-font` reads it.
//! What such a font lacks comes from the free one that stands for it, and whoever draws says how wide its letters are.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use nvdata_font::Font as Table;
use nvdata_ini::Ini;

use super::read::{MenuFiles, NoFile, spelled};
use crate::arrange::Font;

const SECTION: &str = "Fonts";
/// The highest number of a font that is looked for: the games have eight or nine, and an extender adds 10 to 89
/// `[documented]` (C31 of `specs/menus/menu-files.md`).
const MOST: u8 = 89;

/// The files of the fonts by their number, where no settings file says it: those that both games ship with `[documented]`:
/// <https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/>.
const SHIPPED: [&str; 8] = [
    "glow_monofonto_large",
    "monofonto_large",
    "glow_monofonto_medium",
    "monofonto_verylarge02_dialogs2",
    "fixedsys_comp_uniform_width",
    "glow_monofonto_vl_dialogs",
    "baked-in_monofonto_large",
    "glow_futura_caps_large",
];

/// The font whose letters stand higher in a line than its table says, and by how much, in the unit of the table
/// `[documented]`: claim C17 of `specs/menus/fonts.md`, measured in the pictures of the manual. The menu files of both games
/// make up for it wherever they use this font.
const RAISED: (u8, f32) = (2, 5.0);

/// Which file each font is, by its number in a menu file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontFiles(BTreeMap<u8, String>);

impl Default for FontFiles {
    /// Those that both games ship with.
    fn default() -> Self {
        let all = (1..).zip(SHIPPED);
        Self(
            all.map(|(number, name)| (number, format!("textures/fonts/{name}.fnt")))
                .collect(),
        )
    }
}

impl FontFiles {
    /// What these settings files of the game say, the weakest file first. A font that none names is the one that the games
    /// ship with.
    #[must_use]
    pub fn of(files: &[&str]) -> Self {
        let mut all = Self::default();
        for ini in files.iter().map(|text| Ini::parse(text)) {
            for number in 1..=MOST {
                let file = ini.get(SECTION, &format!("sFontFile_{number}"));
                let file = file.map(|file| spelled(file.trim_matches('"')));
                if let Some(file) = file.filter(|file| !file.is_empty()) {
                    all.0.insert(number, file);
                }
            }
        }
        all
    }

    /// The same ones, and this file for a number.
    #[must_use]
    pub fn with(mut self, number: u8, file: &str) -> Self {
        self.0.insert(number, spelled(file));
        self
    }

    /// The files with their numbers.
    pub fn iter(&self) -> impl Iterator<Item = (u8, &str)> {
        self.0.iter().map(|(number, file)| (*number, &**file))
    }
}

/// How wide a letter is in the free font that stands for a font of the game, as a part of how high those letters are. Whoever
/// draws knows it.
pub type StandsIn = fn(Font, char) -> f32;

/// A font of the game: where its letters are in their picture, and how much room they take.
#[derive(Clone)]
pub struct GameFont {
    number: u8,
    table: Table,
    sheet: String,
    stands_in: StandsIn,
}

impl fmt::Debug for GameFont {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GameFont({}, {:?})", self.number, self.table)
    }
}

impl GameFont {
    /// How high a capital is, as a part of the height of the free letters that stand in.
    const CAPITAL: f32 = 0.7;

    /// The table of its letters.
    #[must_use]
    pub const fn table(&self) -> &Table {
        &self.table
    }

    /// The picture with its letters, by its path in the data folder.
    #[must_use]
    pub fn sheet(&self) -> &str {
        &self.sheet
    }

    /// How far below the upper end of a text the letters of its first line stand, in the unit of the table.
    #[must_use]
    pub fn stands(&self) -> f32 {
        let (raised, by) = RAISED;
        let baseline = self.table.baseline();
        if self.number == raised {
            baseline - by
        } else {
            baseline
        }
    }

    /// How far down a line of text has to go so that the middle of its capitals is where the middle of the line was, in the unit
    /// of the table.
    #[must_use]
    pub fn to_the_middle(&self) -> f32 {
        f32::midpoint(self.table.height(), self.table.baseline()) - self.stands()
    }

    /// How high the letters of the free font are where they stand in for one that is lacking, in the unit of the table.
    #[must_use]
    pub fn stand_in_size(&self) -> f32 {
        self.table.baseline() / Self::CAPITAL
    }

    /// How wide a letter is that this font lacks, in the unit of the table.
    #[must_use]
    pub fn lacking(&self, letter: char) -> f32 {
        self.stand_in_size() * (self.stands_in)(Font::Game(self.number), letter)
    }
}

/// The fonts of the game that a menu has, by their number.
#[derive(Debug, Clone, Default)]
pub struct GameFonts(BTreeMap<u8, Arc<GameFont>>);

impl PartialEq for GameFonts {
    /// They are read once, so the same fonts are the same ones in memory.
    fn eq(&self, other: &Self) -> bool {
        self.0.len() == other.0.len()
            && self
                .0
                .iter()
                .zip(&other.0)
                .all(|((one, font), (two, same))| one == two && Arc::ptr_eq(font, same))
    }
}

impl GameFonts {
    /// The font with this number, when the player has it.
    #[must_use]
    pub fn get(&self, number: u8) -> Option<&GameFont> {
        self.0.get(&number).map(Arc::as_ref)
    }

    pub(crate) fn put(&mut self, font: &Arc<GameFont>) {
        self.0.insert(font.number, Arc::clone(font));
    }
}

/// The fonts that were asked for, and what is wrong with those that are not there.
#[derive(Debug)]
pub struct Read {
    files: FontFiles,
    stands_in: StandsIn,
    fonts: BTreeMap<u8, Option<Arc<GameFont>>>,
    /// What to say of the fonts that were refused: the file, and why.
    pub refused: Vec<(String, String)>,
}

impl Default for Read {
    fn default() -> Self {
        Self::new(FontFiles::default(), |_, _| 0.5)
    }
}

impl Read {
    /// No font is read yet. `files` says where they are, and `stands_in` which letters a font has not.
    #[must_use]
    pub const fn new(files: FontFiles, stands_in: StandsIn) -> Self {
        Self {
            files,
            stands_in,
            fonts: BTreeMap::new(),
            refused: Vec::new(),
        }
    }

    /// How many fonts were asked for, and how many of those are not there or refused.
    #[must_use]
    pub fn count(&self) -> [usize; 2] {
        let missing = self.fonts.values().filter(|font| font.is_none());
        [self.fonts.len(), missing.count()]
    }

    /// The font with this number. It is read when it is asked for the first time.
    pub fn get(&mut self, number: u16, files: &dyn MenuFiles) -> Option<&Arc<GameFont>> {
        let number = u8::try_from(number).ok()?;
        let Self {
            files: all,
            stands_in,
            fonts,
            refused,
        } = self;
        let font = fonts.entry(number).or_insert_with(|| {
            let file = all.0.get(&number)?;
            match read(files, file) {
                Ok((table, sheet)) => Some(Arc::new(GameFont {
                    number,
                    table,
                    sheet,
                    stands_in: *stands_in,
                })),
                Err(why) => {
                    refused.extend(why.map(|why| (file.clone(), why)));
                    None
                }
            }
        });
        font.as_ref()
    }
}

/// Reads a font. The error has no text when nobody has the file, which is nothing to complain about.
fn read(files: &dyn MenuFiles, file: &str) -> Result<(Table, String), Option<String>> {
    let table = files.open(file).map_err(|why| match why {
        NoFile::Missing => None,
        NoFile::Unreadable => Some("it is there and cannot be read".to_owned()),
    })?;
    let table = Table::read(&table).map_err(|why| Some(why.to_string()))?;
    let sheet = table.sheet(file);
    if files.picture_size(&sheet).is_none() {
        return Err(Some(
            "the picture with its letters is missing or damaged".to_owned(),
        ));
    }
    Ok((table, sheet))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_settings_file_says_which_file_a_font_is() {
        let weak = "[Fonts]\nsFontFile_2=Textures\\Fonts\\Made_Up.fnt\nsFontFile_9=textures/fonts/nine.fnt\n";
        let strong = "[fonts]\nsfontfile_2 = \"Textures\\Fonts\\Other.fnt\"\nsFontFile_3=\n";
        let files = FontFiles::of(&[weak, strong]);
        let of = |number: u8| {
            let mut all = files.iter();
            all.find(|(one, _)| *one == number).map(|(_, file)| file)
        };
        assert_eq!(of(2), Some("Textures/Fonts/Other.fnt"));
        assert_eq!(of(9), Some("textures/fonts/nine.fnt"));
        assert_eq!(
            of(3),
            FontFiles::default().iter().nth(2).map(|(_, file)| file)
        );
        assert_eq!(files.iter().count(), 9);
        assert_eq!(FontFiles::of(&[]), FontFiles::default());
    }
}
