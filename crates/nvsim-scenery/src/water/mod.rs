// SPDX-License-Identifier: GPL-3.0-only

//! How a kind of water looks: its colours, what it hides, how it mirrors, its fog and its waves.
//!
//! The fields and their names are in the layout of `WATR`. What the numbers mean is in `specs/records/water.md`, from claim C12 on,
//! and most of it is a `[hypothesis]`. It stands in this file and nowhere else, so that one change corrects it. Where water is, and of
//! which kind, says [`nvsim_world::water`].
//!
//! A number that is none, enormous or never set counts as not said, and then the usual one stands in for it (claim C21).

use std::sync::Arc;

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_world::water::picture;

const LOOK: [u8; 4] = *b"DNAM";
/// Older records have the look here. All others have only the harm that the water does (claim C22).
const OLDER_LOOK: [u8; 4] = *b"DATA";
const OPACITY: [u8; 4] = *b"ANAM";
const MARKS: [u8; 4] = *b"FNAM";
const NOISE: [u8; 4] = *b"NNAM";

/// The mark of water that mirrors: claim C13.
const MIRRORS: u64 = 0x02;

/// A number of a record that is larger than this, or as far below 0, was never set or is damaged: claim C21.
const LARGEST: f32 = 1.0e6;
/// So many points has a picture of waves along each side: claim C20.
const POINTS: f32 = 256.0;
/// How strong the three layers are when a record does not say it: claim C19.
const USUAL_STRENGTH: [f32; 3] = [1.0, 0.5, 0.25];
/// The names of the fields that each layer of waves has.
const LAYERS: [[&str; 4]; 3] = [
    [
        "noise_layer1_wind_direction",
        "noise_layer1_wind_speed",
        "noise_layer1_uv_scale",
        "noise_layer1_amplitude",
    ],
    [
        "noise_layer2_wind_direction",
        "noise_layer2_wind_speed",
        "noise_layer2_uv_scale",
        "noise_layer2_amplitude",
    ],
    [
        "noise_layer3_wind_direction",
        "noise_layer3_wind_speed",
        "noise_layer3_uv_scale",
        "noise_layer3_amplitude",
    ],
];

/// The look of a kind of water. Lengths are in units of a plugin.
///
/// The one that [`Default`] gives is that of water whose record has no look, cannot be read or is not there. It is a choice of this
/// engine.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterForm {
    /// How much of what is below the surface it hides by itself, from 0 to 1.
    pub opacity: f32,
    /// Its colour where it is shallow: red, green and blue.
    pub shallow: [u8; 3],
    /// Its colour where it is deep.
    pub deep: [u8; 3],
    /// The colour that is mixed with the mirror image.
    pub mirror: [u8; 3],
    /// How much of that mix is the image, from 0 to 1: claim C14.
    pub image: f32,
    /// Whether it is marked as water that mirrors.
    pub mirrors: bool,
    /// How much of the light it mirrors for somebody who looks straight down on it, from 0 to 1.
    pub mirrored: f32,
    /// How much more that is for somebody who looks along it.
    pub mirrored_from_side: f32,
    /// How narrow the light of the sun on it is, as the exponent of a highlight.
    pub sun: f32,
    /// How it gets thicker, seen from above.
    pub above: Fog,
    /// The same for somebody who is in it.
    pub below: Fog,
    /// The file with the picture of its waves.
    pub noise: Option<Arc<str>>,
    /// The three layers in which that picture goes over it.
    pub layers: [Layer; 3],
}

/// How water gets thicker with the way through it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fog {
    /// Where it begins. It can lie before the surface, below 0, and then the water is thick from its edge on.
    pub near: f32,
    /// Where it is thickest. That is never before `near`.
    pub far: f32,
    /// How thick it is there, from 0 to 1.
    pub amount: f32,
}

/// One layer of waves.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Layer {
    /// Where they go to, in degrees: 0 is north and 90 east.
    pub degrees: f32,
    /// How fast they go, in units for each second.
    pub speed: f32,
    /// How long and wide one picture of them is. A layer with 0 has no waves.
    pub size: f32,
    /// How far they lift the surface.
    pub height: f32,
}

impl Default for WaterForm {
    fn default() -> Self {
        let layer = |degrees, size| Layer {
            degrees,
            speed: 30.0,
            size,
            height: 5.0,
        };
        Self {
            opacity: 0.5,
            shallow: [52, 72, 60],
            deep: [22, 36, 34],
            mirror: [22, 36, 34],
            image: 0.8,
            mirrors: true,
            mirrored: 0.1,
            mirrored_from_side: 0.9,
            sun: 400.0,
            above: Fog {
                near: 0.0,
                far: 600.0,
                amount: 0.9,
            },
            below: Fog {
                near: 0.0,
                far: 1000.0,
                amount: 1.0,
            },
            noise: None,
            layers: [layer(170.0, 1000.0), layer(20.0, 700.0), layer(80.0, 500.0)],
        }
    }
}

impl Form for WaterForm {
    const KIND: FormKind = FormKind::new(*b"WATR");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let noise = picture(record, NOISE)?;
        let look = match record.value(LOOK)? {
            Some(look) => Some(look),
            None => record.value(OLDER_LOOK)?,
        };
        let Some(look @ Value::Struct(_)) = look else {
            return Ok(Self {
                noise,
                ..Self::default()
            });
        };
        let numbers = Numbers(&look);
        let share = |name, usual| numbers.or(name, usual).clamp(0.0, 1.0);
        let from_above = share("fresnel_amount", 0.1);
        let opacity = match record.value(OPACITY)? {
            Some(Value::Unsigned(percent)) => percent.min(100),
            _ => 100,
        };
        let marks = match record.value(MARKS)? {
            Some(Value::Flags { value, .. }) => value,
            _ => 0,
        };
        Ok(Self {
            #[expect(clippy::cast_precision_loss, reason = "it is at most 100")]
            opacity: opacity as f32 / 100.0,
            shallow: numbers.colour("shallow_color"),
            deep: numbers.colour("deep_color"),
            mirror: numbers.colour("reflection_color"),
            image: share("reflectivity_amount", 0.5),
            mirrors: marks & MIRRORS != 0,
            mirrored: from_above,
            mirrored_from_side: 1.0 - from_above,
            sun: numbers.or("sun_power", 100.0).max(0.0),
            above: numbers.fog(["above_fog_near", "above_fog_far", "above_fog_amount"]),
            below: numbers.fog(["under_fog_near", "under_fog_far", "under_fog_amount"]),
            noise,
            layers: numbers.layers(),
        })
    }
}

/// The fields of the look by their names.
struct Numbers<'a>(&'a Value);

impl Numbers<'_> {
    /// A number, or nothing when it is not there or cannot be right: claim C21.
    fn get(&self, name: &str) -> Option<f32> {
        match self.0.field(name) {
            // It is not so for a number that is none.
            Some(Value::Float32(number)) if number.abs() <= LARGEST => Some(*number),
            _ => None,
        }
    }

    fn or(&self, name: &str, usual: f32) -> f32 {
        self.get(name).unwrap_or(usual)
    }

    fn colour(&self, name: &str) -> [u8; 3] {
        let colour = self.0.field(name);
        ["red", "green", "blue"].map(|part| match colour.and_then(|colour| colour.field(part)) {
            Some(Value::Unsigned(part)) => u8::try_from(*part).unwrap_or(u8::MAX),
            _ => 0,
        })
    }

    /// Claims C16 and C17.
    fn fog(&self, [near, far, amount]: [&str; 3]) -> Fog {
        let near = self.or(near, 0.0);
        Fog {
            near,
            far: self.or(far, 1000.0).max(near),
            amount: self.or(amount, 1.0).clamp(0.0, 1.0),
        }
    }

    /// Claims C18 to C20.
    fn layers(&self) -> [Layer; 3] {
        let size = self.or("noise_normals_uv_scale", 0.0).max(0.0);
        let steep = self.or("noise_normals_scale", 0.0).max(0.0);
        let mut usual = USUAL_STRENGTH.into_iter();
        LAYERS.map(|[direction, speed, part, strength]| {
            let usual = usual.next().unwrap_or_default();
            let percent = self.get(part).filter(|part| *part > 0.0).unwrap_or(100.0);
            let size = size * percent / 100.0;
            Layer {
                degrees: self.or(direction, 0.0).rem_euclid(360.0),
                speed: self.or(speed, 0.0) * size,
                size,
                // The slope between two points of the picture is what they differ by, times both numbers.
                height: size * steep * self.or(strength, usual).max(0.0) / (2.0 * POINTS),
            }
        })
    }
}

/// Adds the kinds of this folder. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<WaterForm>();
}

#[cfg(test)]
mod tests;
