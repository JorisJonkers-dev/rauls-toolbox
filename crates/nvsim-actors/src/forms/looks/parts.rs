// SPDX-License-Identifier: GPL-3.0-only

//! Hair, eyes, other parts of a head, and the sets of textures that a record puts in the place of those of a model.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

use super::read::{forms, found, model, texture};

const MODEL: [u8; 4] = *b"MODL";
const TEXTURE: [u8; 4] = *b"ICON";
const EXTRA: [u8; 4] = *b"HNAM";
const OTHERS: [u8; 4] = *b"MODS";
const COLOURS: [u8; 4] = *b"TX00";

/// A hair (`HAIR`): claim C4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HairLook {
    /// The model.
    pub model: Option<Arc<str>>,
    /// Its texture, which takes the colour of the hair of a person.
    pub texture: Option<Arc<str>>,
}

impl Form for HairLook {
    const KIND: FormKind = FormKind::new(*b"HAIR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let (model, texture) = (model(record, MODEL)?, texture(record, TEXTURE)?);
        Ok(Self { model, texture })
    }
}

/// Eyes (`EYES`). The two models are those of the race.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EyesLook {
    /// The texture of both.
    pub texture: Option<Arc<str>>,
}

impl Form for EyesLook {
    const KIND: FormKind = FormKind::new(*b"EYES");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let texture = texture(record, TEXTURE)?;
        Ok(Self { texture })
    }
}

/// Something else on a head (`HDPT`), such as a beard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadPartLook {
    /// The model.
    pub model: Option<Arc<str>>,
    /// What it has instead of the textures of the model.
    pub textures: Vec<OtherTexture>,
    /// Parts that come with it.
    pub extra: Vec<FormId>,
}

impl Form for HeadPartLook {
    const KIND: FormKind = FormKind::new(*b"HDPT");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        Ok(Self {
            model: model(record, MODEL)?,
            textures: others(record, OTHERS)?,
            extra: forms(record, EXTRA)?,
        })
    }
}

/// A set of textures that one shape of a model has instead of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherTexture {
    /// The name of the shape in the file.
    pub shape: Arc<str>,
    /// The [`TextureSet`].
    pub set: FormId,
}

/// The other textures that a subrecord names for the model beside it. A set of a plugin that is not there changes nothing.
pub(super) fn others(
    record: &FormRecord<'_>,
    name: [u8; 4],
) -> Result<Vec<OtherTexture>, FormError> {
    let Some(Value::Array(list)) = record.value(name)? else {
        return Ok(Vec::new());
    };
    let other = |value: &Value| {
        // The layouts of the single records and the one that all share have other words for the two.
        let field = |one, other| value.field(one).or_else(|| value.field(other));
        let Some(Value::Text(shape)) = field("model_3d_name", "shape_name") else {
            return None;
        };
        let set = found(record, name, field("new_texture", "texture_set")?)?;
        let shape = shape.as_str().into();
        Some(OtherTexture { shape, set })
    };
    Ok(list.iter().filter_map(other).collect())
}

/// A set of textures (`TXST`), as far as a person needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureSet {
    /// The colours.
    pub colours: Option<Arc<str>>,
}

impl Form for TextureSet {
    const KIND: FormKind = FormKind::new(*b"TXST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let colours = texture(record, COLOURS)?;
        Ok(Self { colours })
    }
}
