// SPDX-License-Identifier: GPL-3.0-only

//! A land texture: what a piece of ground is covered with.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const SET: [u8; 4] = *b"TNAM";
const COLOURS: [u8; 4] = *b"TX00";

/// The folder that the path in a record counts from. `[hypothesis]`: no page that was read says it.
const FOLDER: &str = "textures";

/// What a plugin says about a land texture: which set of textures it is made of. The layout of `LTEX` in `nvdata-records`
/// has it as `[documented]` by the definitions of xEdit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LandTextureForm {
    set: Option<FormId>,
}

/// What a plugin says about a set of textures: the file with the colours. The layout of `TXST` in `nvdata-records` has it
/// as `[documented]` by the definitions of xEdit.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TextureSetForm {
    colours: Option<Arc<str>>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<LandTextureForm>();
    kinds.add::<TextureSetForm>();
}

/// The file with the colours of a land texture, by its path in the game. There is none when no plugin has the texture, or
/// its set, or the set names none.
pub(crate) fn colours(forms: Forms<'_>, texture: FormId) -> Option<Arc<str>> {
    let set = forms.get::<LandTextureForm>(texture)?.set?;
    forms.get::<TextureSetForm>(set)?.colours.clone()
}

impl Form for LandTextureForm {
    const KIND: FormKind = FormKind::new(*b"LTEX");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let set = record.value(SET)?;
        let set = set.map(|set| record.form_id(SET, &set)).transpose()?;
        Ok(Self { set: set.flatten() })
    }
}

impl Form for TextureSetForm {
    const KIND: FormKind = FormKind::new(*b"TXST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let colours = match record.value(COLOURS)? {
            Some(Value::Text(path)) if !path.is_empty() => Some(format!("{FOLDER}\\{path}").into()),
            _ => None,
        };
        Ok(Self { colours })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, id, land_texture};
    use nvdata_testkit::plugin_file::RecordSpec;

    #[test]
    fn a_land_texture_names_the_file_with_its_colours() {
        let [sand, set] = land_texture(0x50, "made\\sand.dds");
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                sand,
                set,
                RecordSpec::new(b"LTEX", 1),
                RecordSpec::new(b"TXST", 2),
            ],
        )]);
        assert_eq!(game.problems, []);
        let stores = game.stores();
        let file = |local| colours(stores.forms(), id(0, local));
        assert_eq!(file(0x50).as_deref(), Some("textures\\made\\sand.dds"));
        assert_eq!([file(1), file(2), file(9)], [None, None, None]);
    }
}
