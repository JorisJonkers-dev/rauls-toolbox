// SPDX-License-Identifier: GPL-3.0-only

//! The record of a grass, and which grasses a texture of the land has.
//!
//! The fields and their names are `[documented]`: fopdoc, GRAS and LTEX, read 2026-12-26, and the layouts of `nvdata-records`.
//! The page has no units. What each number does is with the function that uses it, in [`grow`](super::grow).

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord};

const MODEL: [u8; 4] = *b"MODL";
const DATA: [u8; 4] = *b"DATA";
const GRASS: [u8; 4] = *b"GNAM";

/// The folder that the path in a record counts from. `[hypothesis]`, as for every other model.
const FOLDER: &str = "meshes";

const UNIFORM: u64 = 0x02;
const FITS_TO_SLOPE: u64 = 0x04;

/// What a plugin says about a grass.
#[derive(Debug, Clone, PartialEq)]
pub struct GrassForm {
    /// The file with the model of a tuft, by its path in the game. A grass without one is not seen.
    pub model: Option<Arc<str>>,
    /// How dense it grows, in percent.
    pub density: u8,
    /// On which slopes it grows, in degrees: from the first to the second one.
    pub slopes: [u8; 2],
    /// How far from water it grows.
    pub from_water: FromWater,
    /// How far a tuft can stand from its spot.
    pub place_range: f32,
    /// By how much the heights of the tufts differ. With 0 all are as high as in the file.
    pub height_range: f32,
    /// By how much the colours of the tufts differ.
    pub colour_range: f32,
    /// The period of its wave, as the record has it. No page says what it counts in.
    pub wave_period: f32,
    /// A tuft that is higher is wider too.
    pub is_uniform: bool,
    /// A tuft stands at a right angle to the ground and not upright.
    pub fits_to_slope: bool,
}

/// How far from water a grass grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FromWater {
    /// How far, in units of a plugin.
    pub amount: u16,
    /// Whether that is the least or the most, and on which side of the surface.
    pub side: WaterSide,
}

/// The rule for the distance from water. The names are `[documented]`: fopdoc, GRAS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterSide {
    /// Above the water, at least so far.
    AboveAtLeast,
    /// Above the water, at most so far.
    AboveAtMost,
    /// Below it, at least so far.
    BelowAtLeast,
    /// Below it, at most so far.
    BelowAtMost,
    /// On either side, at least so far.
    EitherAtLeast,
    /// On either side, at most so far.
    EitherAtMost,
    /// On either side, and above it at most so far.
    EitherAtMostAbove,
    /// On either side, and below it at most so far.
    EitherAtMostBelow,
}

impl WaterSide {
    /// In the order of their numbers.
    const ALL: [Self; 8] = [
        Self::AboveAtLeast,
        Self::AboveAtMost,
        Self::BelowAtLeast,
        Self::BelowAtMost,
        Self::EitherAtLeast,
        Self::EitherAtMost,
        Self::EitherAtMostAbove,
        Self::EitherAtMostBelow,
    ];
}

/// The numbers of `DATA`, by their names in the layout.
struct Data(Value);

impl Data {
    fn wrong(reason: String) -> FormError {
        FormError::Value {
            subrecord: DATA,
            reason,
        }
    }

    fn whole(&self, name: &str) -> Result<u64, FormError> {
        match self.0.field(name) {
            Some(Value::Unsigned(value) | Value::Flags { value, .. }) => Ok(*value),
            Some(Value::Enum { raw, .. }) => Ok(raw.cast_unsigned()),
            _ => Err(Self::wrong(format!("has no {name} in its layout"))),
        }
    }

    fn byte(&self, name: &str) -> Result<u8, FormError> {
        Ok(u8::try_from(self.whole(name)?).unwrap_or(u8::MAX))
    }

    /// A number that is one, and not below 0.
    fn range(&self, name: &str) -> Result<f32, FormError> {
        match self.0.field(name) {
            Some(Value::Float32(value)) if value.is_finite() => Ok(value.max(0.0)),
            _ => Err(Self::wrong(format!("has a {name} that is no number"))),
        }
    }
}

impl Form for GrassForm {
    const KIND: FormKind = FormKind::new(*b"GRAS");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let model = match record.value(MODEL)? {
            Some(Value::Text(path)) if !path.is_empty() => Some(format!("{FOLDER}\\{path}").into()),
            _ => None,
        };
        let data = Data(record.need(DATA)?);
        let rule = data.whole("unit_from_water_type")?;
        let side = usize::try_from(rule).ok();
        let side = side.and_then(|rule| WaterSide::ALL.get(rule)).copied();
        let side = side.ok_or_else(|| Data::wrong(format!("has no rule for water {rule}")))?;
        let amount = data.whole("unit_from_water_amount")?;
        let flags = data.whole("flags")?;
        Ok(Self {
            model,
            density: data.byte("density")?,
            slopes: [data.byte("min_slope")?, data.byte("max_slope")?],
            from_water: FromWater {
                amount: u16::try_from(amount).unwrap_or(u16::MAX),
                side,
            },
            place_range: data.range("position_range")?,
            height_range: data.range("height_range")?,
            colour_range: data.range("color_range")?,
            wave_period: data.range("wave_period")?,
            is_uniform: flags & UNIFORM != 0,
            fits_to_slope: flags & FITS_TO_SLOPE != 0,
        })
    }
}

/// The grasses that a texture of the land lists. Everything else of it is in `nvsim-world`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GrassesForm(pub Box<[FormId]>);

impl Form for GrassesForm {
    const KIND: FormKind = FormKind::new(*b"LTEX");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut all: Vec<FormId> = Vec::new();
        for part in record.subrecords().iter().filter(|part| part.sig == GRASS) {
            let grass = record.form_id(GRASS, &record.decode(part)?)?;
            // One that is named twice would grow twice at the very same places.
            all.extend(grass.filter(|grass| !all.contains(grass)));
        }
        Ok(Self(all.into()))
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;

    use super::*;
    use crate::plants::testing::{Data, grass, texture};
    use crate::testing::Game;

    #[test]
    fn a_grass_says_where_it_grows_and_how_it_looks() {
        let data = Data {
            density: 60,
            slopes: [5, 40],
            water: (300, 7),
            ranges: [32.0, 0.25, 0.5],
            period: 4.0,
            flags: 6,
        };
        let game = Game::new(&[
            grass(1, data),
            grass(
                2,
                Data {
                    flags: 1,
                    ranges: [-1.0, 0.0, 0.0],
                    ..data
                },
            ),
        ]);
        assert_eq!(game.problems, []);
        let form = |local| game.table.get::<GrassForm>(id(0, local)).cloned().unwrap();
        let first = GrassForm {
            model: Some("meshes\\made\\tuft.nif".into()),
            density: 60,
            slopes: [5, 40],
            from_water: FromWater {
                amount: 300,
                side: WaterSide::EitherAtMostBelow,
            },
            place_range: 32.0,
            height_range: 0.25,
            colour_range: 0.5,
            wave_period: 4.0,
            is_uniform: true,
            fits_to_slope: true,
        };
        assert_eq!(form(1), first);
        let second = form(2);
        assert_eq!(second.place_range.to_bits(), 0.0_f32.to_bits());
        assert!(!second.is_uniform && !second.fits_to_slope);
    }

    #[test]
    fn a_damaged_grass_is_named_and_the_others_are_there() {
        let sound = grass(1, Data::default());
        let short = |form_id, data: &[u8]| RecordSpec::new(b"GRAS", form_id).sub(b"DATA", data);
        let game = Game::new(&[
            sound,
            short(2, &[1, 2, 3]),
            RecordSpec::new(b"GRAS", 3),
            grass(
                4,
                Data {
                    water: (0, 8),
                    ..Data::default()
                },
            ),
            grass(
                5,
                Data {
                    period: f32::NAN,
                    ..Data::default()
                },
            ),
        ]);
        let left: Vec<_> = game.table.ids_of::<GrassForm>().collect();
        assert_eq!(left, [id(0, 1)]);
        let told: Vec<_> = game.problems.iter().map(ToString::to_string).collect();
        assert_eq!(told.len(), 4, "{told:#?}");
        assert!(told[1].contains("it has no DATA"), "{told:#?}");
        assert!(told[2].contains("no rule for water 8"), "{told:#?}");
        assert!(told[3].contains("wave_period"), "{told:#?}");
    }

    #[test]
    fn a_texture_of_the_land_lists_its_grasses_each_once() {
        let game = Game::new(&[
            texture(1, &[7, 8, 7, 0]),
            texture(2, &[]),
            // The plugin that it counts to is not there.
            texture(3, &[7, 0x0500_0001]),
        ]);
        let grasses = |local| game.table.get::<GrassesForm>(id(0, local)).cloned();
        let both = GrassesForm([7, 8].map(|local| id(0, local)).into());
        assert_eq!(
            [1, 2, 3].map(grasses),
            [Some(both), Some(GrassesForm::default()), None]
        );
        // The texture of the land itself is refused by nobody but this form, so it is still drawn.
        assert_eq!(game.problems.len(), 1);
    }
}
