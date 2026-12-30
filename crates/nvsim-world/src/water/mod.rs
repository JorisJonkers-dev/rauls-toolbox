// SPDX-License-Identifier: GPL-3.0-only

//! Where water is: in which cell, how high it stands there and of which kind it is.
//!
//! Nothing in play changes it yet, so it is in no store and no save. The claims are in
//! `specs/records/water.md`, and what no page says stands in this folder and nowhere else. How a kind of water looks is in
//! `nvsim-scenery`, because no rule asks for it.
//!
//! | Question | Function |
//! | --- | --- |
//! | Which cells have water, and where are they? | [`cells_with_water`] |
//! | What is the water of this cell? | [`water_of_cell`] |
//! | What is its water for somebody who is far away? | [`far_water_of_cell`] |
//! | What does a worldspace say of the water far away? | [`far_water`] |
//! | How much of a body is in it? | [`share_in_water`] |

mod cell;
mod kind;
#[cfg(test)]
mod tests;
mod world;

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::{FormId, LocalId, PluginSlot};
use nvsim_core::{FormError, FormKinds, FormRecord, Forms};

pub use cell::CellWaterForm;
pub use kind::WaterKindForm;
pub use world::WorldWaterForm;

use crate::CellPlace;
use crate::forms::cell::CellForm;

/// No water is higher or lower than this, in units of a plugin: 256 cells. A number beyond it is damaged, or it says that
/// there is none. It is a choice of this engine: claims C3 and C4.
const FURTHEST: f32 = 1_048_576.0;

/// The kind of water where no plugin names one, by its number in the first file of a game: claim C7.
const PLAIN: u32 = 0x18;

/// The folder that every picture is in, and the one that the paths of these pictures begin with besides: claim C9.
const PICTURES: &str = "textures\\";
const GAME_FILES: &str = "data\\";

/// The water of a cell or of what is far away.
#[derive(Debug, Clone, PartialEq)]
pub struct Water {
    /// How high it stands, in units of a plugin.
    pub height: f32,
    /// Its kind. It is a kind that a plugin has. There is none only when a game has not even the plain one.
    pub kind: Option<FormId>,
    /// The picture of its waves that the cell names.
    noise_of_cell: Option<Arc<str>>,
    /// The one that the worldspace names.
    noise_of_world: Option<Arc<str>>,
}

impl Water {
    /// The file with the picture of its waves, by its path in the game: that of the cell, or else that of its kind, or else that
    /// of its worldspace (claim C8).
    #[must_use]
    pub fn noise(&self, of_kind: Option<&Arc<str>>) -> Option<Arc<str>> {
        let first = self.noise_of_cell.as_ref().or(of_kind);
        first.or(self.noise_of_world.as_ref()).cloned()
    }
}

/// The places of all cells that are marked as having water, each with its cell. A cell whose place nobody says is left out. Of
/// two at one place the one with the higher id comes last.
pub fn cells_with_water(forms: Forms<'_>) -> impl Iterator<Item = (CellPlace, FormId)> {
    forms.ids_of::<CellWaterForm>().filter_map(move |id| {
        let is_marked = forms.get::<CellWaterForm>(id)?.is_marked;
        let place = is_marked.then(|| forms.get::<CellForm>(id)?.place(id));
        Some((place.flatten()?, id))
    })
}

/// The water of a cell, or nothing when it has none: claims C1 to C8.
#[must_use]
pub fn water_of_cell(forms: Forms<'_>, cell: FormId) -> Option<Water> {
    let form = forms.get::<CellWaterForm>(cell)?;
    if !form.is_marked {
        return None;
    }
    let height = match (form.height, form.world) {
        (Height::At(height), _) => height,
        (Height::NotSaid, Some(world)) => world::usual_height(forms, world)?,
        (Height::NotSaid | Height::Nowhere, _) => return None,
    };
    let world = form.world.and_then(|world| world::source(forms, world));
    Some(Water {
        height,
        kind: kind::first_there(forms, [form.kind, world.and_then(|world| world.kind)]),
        noise_of_cell: form.noise.clone(),
        noise_of_world: world.and_then(|world| world.noise.clone()),
    })
}

/// The water of a cell as somebody sees it who is far away, or nothing when none is seen then: claim C10. What the cell says
/// itself is the same from near by and from afar. What it does not say its worldspace says for the two apart.
#[must_use]
pub fn far_water_of_cell(forms: Forms<'_>, cell: FormId) -> Option<Water> {
    let form = forms.get::<CellWaterForm>(cell)?;
    let far = (form.is_marked && !form.has_no_far).then_some(form.world?)?;
    let far = far_water(forms, far)?;
    let height = match form.height {
        Height::At(height) => height,
        Height::NotSaid => far.height,
        Height::Nowhere => return None,
    };
    Some(Water {
        height,
        kind: kind::first_there(forms, [form.kind, far.kind]),
        noise_of_cell: form.noise.clone(),
        ..far
    })
}

/// What a worldspace says of the water beyond the cells near the camera, or nothing when it has none there: claim C10.
#[must_use]
pub fn far_water(forms: Forms<'_>, world: FormId) -> Option<Water> {
    let own = forms.get::<WorldWaterForm>(world)?;
    let form = world::source(forms, world)?;
    if own.has_no_far || form.has_no_far {
        return None;
    }
    let height = match form.far_height {
        Height::At(height) => height,
        Height::NotSaid => world::usual_height(forms, world)?,
        Height::Nowhere => return None,
    };
    Some(Water {
        height,
        kind: kind::first_there(forms, [form.far_kind, form.kind]),
        noise_of_cell: None,
        noise_of_world: form.noise.clone(),
    })
}

/// How much of a body is in water, from 0 to 1: the part of its height that is below the surface (claim C11). `feet` is how high
/// its place is, and `tall` how tall it is. A body without a height is in the water or not.
#[must_use]
pub fn share_in_water(water: f32, feet: f32, tall: f32) -> f32 {
    // It is 0 for a number that is none.
    let deep = (water - feet).max(0.0);
    if tall > 0.0 {
        (deep / tall).min(1.0)
    } else if deep > 0.0 {
        1.0
    } else {
        0.0
    }
}

/// What a record says of a height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Height {
    /// Nothing, or a number that cannot be a height: claim C2 and C4.
    #[default]
    NotSaid,
    /// That there is none: claim C3.
    Nowhere,
    /// This one.
    At(f32),
}

impl Height {
    fn read(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Self, FormError> {
        Ok(Self::of(match record.value(name)? {
            Some(Value::Float32(height)) => Some(height),
            _ => None,
        }))
    }

    fn of(stated: Option<f32>) -> Self {
        match stated {
            Some(height) if height < -FURTHEST => Self::Nowhere,
            // It is not so for a number that is none.
            Some(height) if height <= FURTHEST => Self::At(height),
            _ => Self::NotSaid,
        }
    }
}

/// The file of a picture that a record of water names, from the folder with all files of the game: claim C9. Records of other
/// kinds name one from the folder with the pictures, so a path of that form is right here too.
///
/// # Errors
///
/// As [`FormRecord::value`].
pub fn picture(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<Arc<str>>, FormError> {
    let Some(Value::Text(path)) = record.value(name)? else {
        return Ok(None);
    };
    let path = path.to_ascii_lowercase().replace('/', "\\");
    let path = path.trim_start_matches('\\');
    let path = path.strip_prefix(GAME_FILES).unwrap_or(path);
    let path = path.strip_prefix(PICTURES).unwrap_or(path);
    Ok((!path.is_empty()).then(|| format!("{PICTURES}{path}").into()))
}

/// The bits of a subrecord. Without one none is set.
fn flags(record: &FormRecord<'_>, name: [u8; 4]) -> Result<u64, FormError> {
    Ok(match record.value(name)? {
        Some(Value::Flags { value, .. }) => value,
        _ => 0,
    })
}

/// The form that a record names in this subrecord. One whose plugin is not there is none.
fn named(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<FormId>, FormError> {
    let value = record.value(name)?;
    Ok(value.and_then(|value| record.form_id(name, &value).ok().flatten()))
}

/// Adds the kinds of this folder.
pub(crate) fn register(kinds: &mut FormKinds) {
    kinds.add::<CellWaterForm>();
    kinds.add::<WaterKindForm>();
    kinds.add::<WorldWaterForm>();
}

/// The plain kind.
fn plain() -> Option<FormId> {
    let number = LocalId::new(PLAIN).ok()?;
    Some(FormId::new(PluginSlot::new(0).ok()?, number))
}
