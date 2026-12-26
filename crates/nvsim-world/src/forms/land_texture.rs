// SPDX-License-Identifier: GPL-3.0-only

//! A land texture: what a piece of ground is covered with.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const SET: [u8; 4] = *b"TNAM";
const EXPONENT: [u8; 4] = *b"SNAM";
const COLOURS: [u8; 4] = *b"TX00";
const DIRECTIONS: [u8; 4] = *b"TX01";
const MARKS: [u8; 4] = *b"DNAM";

/// The mark of a set whose directions hold no gloss. `[documented]` by fopdoc, TXST.
const NO_GLOSS: u64 = 1;

/// The folder that the path in a record counts from. `[hypothesis]`: no page that was read says it.
const FOLDER: &str = "textures";

/// The files of a land texture, by their paths in the game, and how it shines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandTexture {
    /// The file with the colours.
    pub colours: Arc<str>,
    /// The file that says where each spot faces. Without one all of them face as the land does, and nothing shines.
    pub directions: Option<LandDirections>,
}

/// Where each spot of a land texture faces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandDirections {
    /// The file. Its red, green and blue are a direction.
    pub file: Arc<str>,
    /// The exponent of the shine: with a higher one the spots of light are smaller. How strongly each spot of the texture
    /// shines is in the alpha of the file: claim C17 of `specs/nif/surfaces.md`, `[documented]`. Without a number that
    /// alpha says nothing, and nothing shines.
    pub gloss: Option<u8>,
}

/// What a plugin says about a land texture: which set of textures it is made of, and the exponent of its shine. The
/// layout of `LTEX` in `nvdata-records` has both as `[documented]` by the definitions of xEdit, and fopdoc names them too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LandTextureForm {
    set: Option<FormId>,
    exponent: u8,
}

/// What a plugin says about a set of textures. The layout of `TXST` in `nvdata-records` has all of it as `[documented]` by
/// the definitions of xEdit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TextureSetForm {
    colours: Option<Arc<str>>,
    directions: Option<Arc<str>>,
    has_gloss: bool,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<LandTextureForm>();
    kinds.add::<TextureSetForm>();
}

/// The files of a land texture. There are none when no plugin has the texture, or its set, or the set names no colours.
pub(crate) fn files(forms: Forms<'_>, texture: FormId) -> Option<LandTexture> {
    let LandTextureForm { set, exponent } = *forms.get(texture)?;
    let set: &TextureSetForm = forms.get(set?)?;
    let directions = set.directions.as_ref().map(|file| LandDirections {
        file: Arc::clone(file),
        gloss: set.has_gloss.then_some(exponent),
    });
    Some(LandTexture {
        colours: set.colours.clone()?,
        directions,
    })
}

impl Form for LandTextureForm {
    const KIND: FormKind = FormKind::new(*b"LTEX");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let set = record.value(SET)?;
        let set = set.map(|set| record.form_id(SET, &set)).transpose()?;
        let exponent = match record.value(EXPONENT)? {
            Some(Value::Unsigned(exponent)) => u8::try_from(exponent).unwrap_or(u8::MAX),
            _ => 0,
        };
        Ok(Self {
            set: set.flatten(),
            exponent,
        })
    }
}

impl Form for TextureSetForm {
    const KIND: FormKind = FormKind::new(*b"TXST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let file = |name| match record.value(name)? {
            Some(Value::Text(path)) if !path.is_empty() => {
                Ok(Some(format!("{FOLDER}\\{path}").into()))
            }
            _ => Ok(None),
        };
        let marks = match record.value(MARKS)? {
            Some(Value::Flags { value, .. }) => value,
            _ => 0,
        };
        Ok(Self {
            colours: file(COLOURS)?,
            directions: file(DIRECTIONS)?,
            has_gloss: marks & NO_GLOSS == 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, id, land_texture};
    use nvdata_testkit::plugin_file::RecordSpec;

    /// A game with these records.
    fn game(records: &[RecordSpec]) -> Game {
        let game = Game::new(&[("Base.esm", &[], records)]);
        assert_eq!(game.problems, []);
        game
    }

    #[test]
    fn a_land_texture_names_the_file_with_its_colours() {
        let [sand, set] = land_texture(0x50, "made\\sand.dds");
        let game = game(&[
            sand,
            set,
            RecordSpec::new(b"LTEX", 1),
            RecordSpec::new(b"TXST", 2),
        ]);
        let stores = game.stores();
        let files = |local| files(stores.forms(), id(0, local));
        let sand = LandTexture {
            colours: "textures\\made\\sand.dds".into(),
            directions: None,
        };
        assert_eq!(files(0x50), Some(sand));
        assert_eq!([files(1), files(2), files(9)], [None, None, None]);
    }

    #[test]
    fn a_set_names_the_directions_and_can_say_that_they_have_no_gloss() {
        let made = |id, exponent: Option<u8>, marks: Option<u16>| {
            let [mut texture, mut set] = land_texture(id, "made\\sand.dds");
            set = set.sub(b"TX01", b"made\\sand_n.dds\0");
            if let Some(exponent) = exponent {
                texture = texture.sub(b"SNAM", &[exponent]);
            }
            if let Some(marks) = marks {
                set = set.sub(b"DNAM", &marks.to_le_bytes());
            }
            [texture, set]
        };
        let records = [
            made(0x50, Some(30), None),
            made(0x51, Some(30), Some(0)),
            made(0x52, Some(30), Some(1)),
            made(0x53, None, None),
        ];
        let game = game(&records.concat());
        let stores = game.stores();
        let gloss = [0x50, 0x51, 0x52, 0x53].map(|local| {
            let LandDirections { file, gloss } = files(stores.forms(), id(0, local))
                .and_then(|files| files.directions)
                .unwrap();
            assert_eq!(&*file, "textures\\made\\sand_n.dds");
            gloss
        });
        assert_eq!(gloss, [Some(30), Some(30), None, Some(0)]);
    }
}
