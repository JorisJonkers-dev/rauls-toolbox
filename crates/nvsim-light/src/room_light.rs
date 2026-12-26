// SPDX-License-Identifier: GPL-3.0-only

//! [`RoomLight`]: the ten values that a cell and a template can state.

use nvdata_records::Value;
use nvsim_core::{FormError, HashState, StateHash};

use crate::Marks;
use crate::numbered::{Fields, Numbered, hash_colour, part, whole};

/// The light of a room, as a cell or a template states it: claims C1 and C8.
///
/// The last three can be missing in a record, and then the room does not say them: claim C4.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RoomLight {
    /// The colour of the light around: red, green and blue.
    pub ambient: [u8; 3],
    /// The colour of the one directed light.
    pub directional: [u8; 3],
    /// The colour of the fog.
    pub fog: [u8; 3],
    /// From how far the fog is seen.
    pub fog_near: f32,
    /// From how far nothing but fog is seen.
    pub fog_far: f32,
    /// The first of the two numbers for the direction of the directed light. What they mean is open: claim C3.
    pub rotation_xy: i32,
    /// The second one.
    pub rotation_z: i32,
    /// How strong the directed light is.
    pub directional_fade: Option<f32>,
    /// How far away drawing ends.
    pub clip_distance: Option<f32>,
    /// How the fog grows between near and far.
    pub fog_power: Option<f32>,
}

/// One part of a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The first.
    Red,
    /// The second.
    Green,
    /// The third.
    Blue,
}

/// One number of a [`RoomLight`]. A script reads and sets each by itself: claim C26.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomValue {
    /// A part of [`RoomLight::ambient`].
    Ambient(Part),
    /// A part of [`RoomLight::directional`].
    Directional(Part),
    /// A part of [`RoomLight::fog`].
    Fog(Part),
    /// [`RoomLight::fog_near`].
    FogNear,
    /// [`RoomLight::fog_far`].
    FogFar,
    /// [`RoomLight::rotation_xy`].
    RotationXy,
    /// [`RoomLight::rotation_z`].
    RotationZ,
    /// [`RoomLight::directional_fade`].
    DirectionalFade,
    /// [`RoomLight::clip_distance`].
    ClipDistance,
    /// [`RoomLight::fog_power`].
    FogPower,
}

impl Numbered for RoomValue {
    const ALL: &'static [Self] = &[
        Self::Ambient(Part::Red),
        Self::Ambient(Part::Green),
        Self::Ambient(Part::Blue),
        Self::Directional(Part::Red),
        Self::Directional(Part::Green),
        Self::Directional(Part::Blue),
        Self::Fog(Part::Red),
        Self::Fog(Part::Green),
        Self::Fog(Part::Blue),
        Self::FogNear,
        Self::FogFar,
        Self::RotationXy,
        Self::RotationZ,
        Self::DirectionalFade,
        Self::ClipDistance,
        Self::FogPower,
    ];
}

impl RoomLight {
    /// The light in the one subrecord that has it: `XCLL` of a cell, `DATA` of a template.
    pub(crate) fn of(subrecord: [u8; 4], value: &Value) -> Result<Self, FormError> {
        let fields = Fields { subrecord, value };
        Ok(Self {
            ambient: fields.colour("ambient_color")?,
            directional: fields.colour("directional_color")?,
            fog: fields.colour("fog_color")?,
            fog_near: fields.need_float("fog_near")?,
            fog_far: fields.need_float("fog_far")?,
            rotation_xy: fields.whole("directional_rotation_xy")?,
            rotation_z: fields.whole("directional_rotation_z")?,
            directional_fade: fields.float("directional_fade")?,
            clip_distance: fields.float("fog_clip_dist")?,
            fog_power: fields.float("fog_power")?,
        })
    }

    /// One of its numbers. One that the room does not say is 0: claim C4.
    #[must_use]
    pub fn get(&self, which: RoomValue) -> f64 {
        let of = |colour: [u8; 3], part| f64::from(colour[part as usize]);
        let said = |number: Option<f32>| number.unwrap_or_default().into();
        match which {
            RoomValue::Ambient(part) => of(self.ambient, part),
            RoomValue::Directional(part) => of(self.directional, part),
            RoomValue::Fog(part) => of(self.fog, part),
            RoomValue::FogNear => self.fog_near.into(),
            RoomValue::FogFar => self.fog_far.into(),
            RoomValue::RotationXy => self.rotation_xy.into(),
            RoomValue::RotationZ => self.rotation_z.into(),
            RoomValue::DirectionalFade => said(self.directional_fade),
            RoomValue::ClipDistance => said(self.clip_distance),
            RoomValue::FogPower => said(self.fog_power),
        }
    }

    /// Sets one of its numbers. A whole one drops the fraction, and what is too small or too large becomes the nearest
    /// number that fits: claim C29.
    pub fn set(&mut self, which: RoomValue, to: f32) {
        match which {
            RoomValue::Ambient(at) => self.ambient[at as usize] = part(to),
            RoomValue::Directional(at) => self.directional[at as usize] = part(to),
            RoomValue::Fog(at) => self.fog[at as usize] = part(to),
            RoomValue::FogNear => self.fog_near = to,
            RoomValue::FogFar => self.fog_far = to,
            RoomValue::RotationXy => self.rotation_xy = whole(to),
            RoomValue::RotationZ => self.rotation_z = whole(to),
            RoomValue::DirectionalFade => self.directional_fade = Some(to),
            RoomValue::ClipDistance => self.clip_distance = Some(to),
            RoomValue::FogPower => self.fog_power = Some(to),
        }
    }

    /// The same light with what these marks take from a template: claims C9 and C10. They are numbered as in `LNAM`.
    #[must_use]
    pub const fn with_template(mut self, template: &Self, marks: Marks) -> Self {
        if marks.has(0) {
            self.ambient = template.ambient;
        }
        if marks.has(1) {
            self.directional = template.directional;
        }
        if marks.has(2) {
            self.fog = template.fog;
        }
        if marks.has(3) {
            self.fog_near = template.fog_near;
        }
        if marks.has(4) {
            self.fog_far = template.fog_far;
        }
        if marks.has(5) {
            self.rotation_xy = template.rotation_xy;
            self.rotation_z = template.rotation_z;
        }
        if marks.has(6) {
            self.directional_fade = template.directional_fade;
        }
        if marks.has(7) {
            self.clip_distance = template.clip_distance;
        }
        if marks.has(8) {
            self.fog_power = template.fog_power;
        }
        self
    }
}

impl HashState for RoomLight {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            ambient,
            directional,
            fog,
            fog_near,
            fog_far,
            rotation_xy,
            rotation_z,
            directional_fade,
            clip_distance,
            fog_power,
        } = self;
        for colour in [ambient, directional, fog] {
            hash_colour(*colour, hash);
        }
        hash.put(fog_near);
        hash.put(fog_far);
        hash.put(rotation_xy);
        hash.put(rotation_z);
        hash.put(directional_fade);
        hash.put(clip_distance);
        hash.put(fog_power);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::light;

    /// The numbers in which two lights differ.
    fn differ(one: &RoomLight, other: &RoomLight) -> Vec<RoomValue> {
        let all = RoomValue::ALL.iter().copied();
        all.filter(|which| one.get(*which).to_bits() != other.get(*which).to_bits())
            .collect()
    }

    #[test]
    fn a_template_gives_exactly_the_values_of_its_marks() {
        let (own, template) = (light(1), light(100));
        assert_eq!(differ(&own, &template).len(), 16, "all of them differ");
        let whole = |of: fn(Part) -> RoomValue| [Part::Red, Part::Green, Part::Blue].map(of);
        let of_each_mark: [Vec<RoomValue>; 9] = [
            whole(RoomValue::Ambient).to_vec(),
            whole(RoomValue::Directional).to_vec(),
            whole(RoomValue::Fog).to_vec(),
            vec![RoomValue::FogNear],
            vec![RoomValue::FogFar],
            vec![RoomValue::RotationXy, RoomValue::RotationZ],
            vec![RoomValue::DirectionalFade],
            vec![RoomValue::ClipDistance],
            vec![RoomValue::FogPower],
        ];
        for (mark, values) in (0..).zip(&of_each_mark) {
            let room = own.with_template(&template, Marks::default().with(mark, true));
            assert_eq!(&differ(&own, &room), values, "mark {mark}");
            assert_eq!(differ(&template, &room).len(), 16 - values.len());
        }
        assert_eq!(own.with_template(&template, Marks(0x1FF)), template);
        // No other mark takes anything.
        assert_eq!(own.with_template(&template, Marks(!0x1FF)), own);
    }

    #[test]
    fn a_number_that_is_set_is_there_and_no_other_changes() {
        for which in RoomValue::ALL {
            let mut room = light(1);
            room.set(*which, 77.0);
            assert_eq!(room.get(*which).to_bits(), 77_f64.to_bits(), "{which:?}");
            assert_eq!(differ(&light(1), &room), [*which]);
        }
        let mut room = RoomLight::default();
        assert_eq!(room.get(RoomValue::FogPower).to_bits(), 0_f64.to_bits());
        room.set(RoomValue::Ambient(Part::Green), 300.0);
        room.set(RoomValue::RotationZ, -12.7);
        room.set(RoomValue::FogNear, -12.5);
        assert_eq!(room.ambient, [0, 255, 0]);
        assert_eq!((room.rotation_z, room.fog_near), (-12, -12.5));
    }
}
