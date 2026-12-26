// SPDX-License-Identifier: GPL-3.0-only
//! A file from animations that were made in code, for tests, examples and tools.

use super::{
    Channel, Curve, Key, Motion, Movement, Points, Repeat, Sequence, Spline, Switch, TbcKey, Track,
    TransformTrack, Turning,
};
use crate::block::Body;
use crate::error::{NifError, Result};
use crate::file::NifFile;
use crate::io::{len32, put_f32s, put_i32, put_u16, put_u32};
use crate::model::write::Blocks;

/// What nobody set (claim C20).
const NOTHING: f32 = f32::MIN;

/// The handle of a curve that is not there (claim C33).
pub(super) const NO_CURVE: u32 = 0xffff;

impl Motion {
    /// A file with these animations: each sequence is a root of it, as in an animation file. [`Motion::of`] gives the
    /// same ones for it, when no list of keys is empty and no number is larger than [`LARGEST`](super::LARGEST). What is [left out](Motion::left_out) is not in it, and what came
    /// from a `BSRotAccumTransfInterpolator` or a `NiBoolTimelineInterpolator` gets the plain type for its values.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when one track has keys and splines, or splines that differ in their times, their
    /// number of points or the way in which the points are written.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        let mut roots = Vec::new();
        for sequence in &self.sequences {
            roots.push(add_sequence(&mut out, sequence)?);
        }
        Ok(out.file(roots))
    }
}

fn add_sequence(out: &mut Blocks, sequence: &Sequence) -> Result<i32> {
    let mut block = Vec::new();
    put_i32(&mut block, out.text(&sequence.name)?);
    put_u32(&mut block, len32(sequence.tracks.len(), "tracks")?);
    put_u32(&mut block, 1); // how the list grows
    for track in &sequence.tracks {
        add_target(out, &mut block, track)?;
    }
    put_f32s(&mut block, &[sequence.weight]);
    let mut texts = Vec::new();
    put_i32(&mut texts, -1);
    put_u32(&mut texts, len32(sequence.text_keys.len(), "text keys")?);
    for key in &sequence.text_keys {
        put_f32s(&mut texts, &[key.time]);
        put_i32(&mut texts, out.text(&key.text)?);
    }
    let texts = if sequence.text_keys.is_empty() {
        -1
    } else {
        out.add(b"NiTextKeyExtraData", Body::Opaque(texts))?
    };
    put_i32(&mut block, texts);
    let repeat = match sequence.repeat {
        Repeat::Loop => 0,
        Repeat::BackAndForth => 1,
        Repeat::Stay => 2,
    };
    put_u32(&mut block, repeat);
    put_f32s(
        &mut block,
        &[sequence.frequency, sequence.start, sequence.stop],
    );
    put_i32(&mut block, -1); // the manager
    put_i32(&mut block, out.text(&sequence.accumulation_root)?);
    put_u16(&mut block, 0); // notes
    out.add(b"NiControllerSequence", Body::Opaque(block))
}

fn add_target(out: &mut Blocks, block: &mut Vec<u8>, track: &Track) -> Result<()> {
    let interpolator = match &track.movement {
        Some(movement) => add_movement(out, movement)?,
        None => -1,
    };
    put_i32(block, interpolator);
    put_i32(block, -1); // the controller
    block.push(track.priority);
    let names = &track.target;
    for name in [
        &names.node,
        &names.property,
        &names.controller,
        &names.controller_id,
        &names.interpolator_id,
    ] {
        put_i32(block, out.text(name)?);
    }
    Ok(())
}

pub(crate) fn add_movement(out: &mut Blocks, movement: &Movement) -> Result<i32> {
    match movement {
        Movement::Transform(track) => add_transform(out, track),
        Movement::Number(channel) => {
            let kinds = Kinds {
                plain: b"NiFloatInterpolator",
                keys: b"NiFloatData",
                whole: Some(b"NiBSplineFloatInterpolator"),
                packed: Some(b"NiBSplineCompFloatInterpolator"),
            };
            add_channel(out, channel, &kinds)
        }
        Movement::Point(channel) => {
            let kinds = Kinds {
                plain: b"NiPoint3Interpolator",
                keys: b"NiPosData",
                whole: Some(b"NiBSplinePoint3Interpolator"),
                packed: Some(b"NiBSplineCompPoint3Interpolator"),
            };
            add_channel(out, channel, &kinds)
        }
        Movement::Colour(channel) => {
            let kinds = Kinds {
                plain: b"NiColorInterpolator",
                keys: b"NiColorData",
                whole: None,
                packed: None,
            };
            add_channel(out, channel, &kinds)
        }
        Movement::Switch(switch) => add_switch(out, switch),
    }
}

/// The names of the blocks for a value.
struct Kinds {
    plain: &'static [u8],
    keys: &'static [u8],
    whole: Option<&'static [u8]>,
    packed: Option<&'static [u8]>,
}

fn put_rest<const N: usize>(block: &mut Vec<u8>, rest: Option<[f32; N]>) {
    put_f32s(block, &rest.unwrap_or([NOTHING; N]));
}

fn add_channel<const N: usize>(
    out: &mut Blocks,
    channel: &Channel<N>,
    kinds: &Kinds,
) -> Result<i32> {
    let mut block = Vec::new();
    if let Some(Curve::Spline(spline)) = &channel.curve {
        let mut splines = Splines::default();
        splines.add(Some(spline))?;
        splines.put_head(out, &mut block)?;
        put_rest(&mut block, channel.rest);
        let kind = if splines.put_tail(&mut block) {
            kinds.packed
        } else {
            kinds.whole
        };
        let kind = kind.ok_or(NifError::Inconsistent("a colour with a spline"))?;
        return out.add(kind, Body::Opaque(block));
    }
    let data = match &channel.curve {
        Some(curve) => {
            let mut data = Vec::new();
            put_curve(&mut data, Some(curve))?;
            out.add(kinds.keys, Body::Opaque(data))?
        }
        None => -1,
    };
    put_rest(&mut block, channel.rest);
    put_i32(&mut block, data);
    out.add(kinds.plain, Body::Opaque(block))
}

fn add_transform(out: &mut Blocks, track: &TransformTrack) -> Result<i32> {
    let mut splines = Splines::default();
    splines.add(spline(track.translation.curve.as_ref()))?;
    splines.add(match &track.rotation.curve {
        Some(Turning::Spline(spline)) => Some(spline),
        _ => None,
    })?;
    splines.add(spline(track.scale.curve.as_ref()))?;
    let mut block = Vec::new();
    let put_pose = |block: &mut Vec<u8>| {
        put_rest(block, track.translation.rest);
        put_rest(block, track.rotation.rest);
        put_rest(block, track.scale.rest);
    };
    let curves = [
        track.translation.curve.is_some(),
        track.rotation.curve.is_some(),
        track.scale.curve.is_some(),
    ];
    let with_curve = curves.iter().filter(|there| **there).count();
    if splines.shape.is_some() {
        if with_curve != splines.curves {
            return Err(NifError::Inconsistent("a track with keys and splines"));
        }
        splines.put_head(out, &mut block)?;
        put_pose(&mut block);
        let kind: &[u8] = if splines.put_tail(&mut block) {
            b"NiBSplineCompTransformInterpolator"
        } else {
            b"NiBSplineTransformInterpolator"
        };
        return out.add(kind, Body::Opaque(block));
    }
    let data = if with_curve > 0 {
        let mut data = Vec::new();
        put_turning(&mut data, track.rotation.curve.as_ref())?;
        put_curve(&mut data, track.translation.curve.as_ref())?;
        put_curve(&mut data, track.scale.curve.as_ref())?;
        out.add(b"NiTransformData", Body::Opaque(data))?
    } else {
        -1
    };
    put_pose(&mut block);
    put_i32(&mut block, data);
    out.add(b"NiTransformInterpolator", Body::Opaque(block))
}

fn spline<const N: usize>(curve: Option<&Curve<N>>) -> Option<&Spline<N>> {
    match curve {
        Some(Curve::Spline(spline)) => Some(spline),
        _ => None,
    }
}

/// The splines of one interpolator, which share their times and their number of points.
#[derive(Default)]
struct Splines {
    /// The start, the stop, the number of points and whether they are packed.
    shape: Option<([f32; 2], usize, bool)>,
    curves: usize,
    /// All numbers one after the other, as bytes.
    numbers: Vec<u8>,
    count: usize,
    handles: Vec<u32>,
    ranges: Vec<f32>,
}

impl Splines {
    fn add<const N: usize>(&mut self, spline: Option<&Spline<N>>) -> Result<()> {
        let Some(spline) = spline else {
            self.handles.push(NO_CURVE);
            self.ranges.extend([0.0; 2]);
            return Ok(());
        };
        let packed = matches!(spline.points, Points::Packed { .. });
        let shape = ([spline.start, spline.stop], spline.points.len(), packed);
        if *self.shape.get_or_insert(shape) != shape {
            return Err(NifError::Inconsistent("splines of one track that differ"));
        }
        let handle = len32(self.count, "splines")?;
        if handle == NO_CURVE {
            return Err(NifError::Inconsistent("a spline at the place of no spline"));
        }
        self.handles.push(handle);
        self.curves += 1;
        self.count += spline.points.len() * N;
        match &spline.points {
            Points::Whole(points) => {
                put_f32s(&mut self.numbers, points.as_flattened());
                self.ranges.extend([0.0; 2]);
            }
            Points::Packed {
                offset,
                half_range,
                points,
            } => {
                for number in points.as_flattened() {
                    self.numbers.extend(number.to_le_bytes());
                }
                self.ranges.extend([*offset, *half_range]);
            }
        }
        Ok(())
    }

    /// The times and the links to the blocks with the numbers, which are added.
    fn put_head(&self, out: &mut Blocks, block: &mut Vec<u8>) -> Result<()> {
        let (times, points, packed) = self.shape.unwrap_or_default();
        let count = len32(self.count, "numbers")?;
        let mut data = Vec::new();
        put_u32(&mut data, if packed { 0 } else { count });
        if packed {
            put_u32(&mut data, count);
        }
        data.extend(&self.numbers);
        if !packed {
            put_u32(&mut data, 0);
        }
        let mut basis = Vec::new();
        put_u32(&mut basis, len32(points, "points")?);
        put_f32s(block, &times);
        put_i32(block, out.add(b"NiBSplineData", Body::Opaque(data))?);
        put_i32(block, out.add(b"NiBSplineBasisData", Body::Opaque(basis))?);
        Ok(())
    }

    /// The handles and the ranges. Says whether the numbers are packed.
    fn put_tail(&self, block: &mut Vec<u8>) -> bool {
        for handle in &self.handles {
            put_u32(block, *handle);
        }
        let packed = self.shape.is_some_and(|(_, _, packed)| packed);
        if packed {
            put_f32s(block, &self.ranges);
        }
        packed
    }
}

fn put_keys<K>(
    out: &mut Vec<u8>,
    kind: u32,
    keys: &[K],
    put: impl Fn(&mut Vec<u8>, &K),
) -> Result<()> {
    put_u32(out, len32(keys.len(), "keys")?);
    if !keys.is_empty() {
        put_u32(out, kind);
    }
    for key in keys {
        put(out, key);
    }
    Ok(())
}

fn put_plain<const N: usize>(out: &mut Vec<u8>, key: &Key<N>) {
    put_f32s(out, &[key.time]);
    put_f32s(out, &key.value);
}

fn put_tbc<const N: usize>(out: &mut Vec<u8>, key: &TbcKey<N>) {
    put_f32s(out, &[key.time]);
    put_f32s(out, &key.value);
    put_f32s(out, &[key.tension, key.bias, key.continuity]);
}

fn put_curve<const N: usize>(out: &mut Vec<u8>, curve: Option<&Curve<N>>) -> Result<()> {
    match curve {
        None => put_keys(out, 0, &[], put_plain::<N>),
        Some(Curve::Linear(keys)) => put_keys(out, 1, keys, put_plain),
        Some(Curve::Hermite(keys)) => put_keys(out, 2, keys, |out, key| {
            put_f32s(out, &[key.time]);
            put_f32s(out, &key.value);
            put_f32s(out, &key.forward);
            put_f32s(out, &key.backward);
        }),
        Some(Curve::Tbc(keys)) => put_keys(out, 3, keys, put_tbc),
        Some(Curve::Step(keys)) => put_keys(out, 5, keys, put_plain),
        Some(Curve::Spline(_)) => Err(NifError::Inconsistent("a spline among keys")),
    }
}

/// Adds a block with the keys of a colour.
pub(crate) fn add_colours(out: &mut Blocks, curve: &Curve<4>) -> Result<i32> {
    let mut data = Vec::new();
    put_curve(&mut data, Some(curve))?;
    out.add(b"NiColorData", Body::Opaque(data))
}

fn put_turning(out: &mut Vec<u8>, curve: Option<&Turning>) -> Result<()> {
    match curve {
        None => put_keys(out, 0, &[], put_plain::<4>),
        Some(Turning::Linear(keys)) => put_keys(out, 1, keys, put_plain),
        Some(Turning::Quadratic(keys)) => put_keys(out, 2, keys, put_plain),
        Some(Turning::Tbc(keys)) => put_keys(out, 3, keys, put_tbc),
        Some(Turning::Step(keys)) => put_keys(out, 5, keys, put_plain),
        Some(Turning::Angles(axes)) => {
            put_u32(out, 1);
            put_u32(out, 4);
            axes.iter()
                .try_for_each(|axis| put_curve(out, axis.as_ref()))
        }
        Some(Turning::Spline(_)) => Err(NifError::Inconsistent("a spline among keys")),
    }
}

fn add_switch(out: &mut Blocks, switch: &Switch) -> Result<i32> {
    let data = if switch.keys.is_empty() {
        -1
    } else {
        let mut data = Vec::new();
        put_u32(&mut data, len32(switch.keys.len(), "keys")?);
        put_u32(&mut data, 5);
        for (time, on) in &switch.keys {
            put_f32s(&mut data, &[*time]);
            data.push(u8::from(*on));
        }
        out.add(b"NiBoolData", Body::Opaque(data))?
    };
    let mut block = vec![switch.rest.map_or(2, u8::from)];
    put_i32(&mut block, data);
    out.add(b"NiBoolInterpolator", Body::Opaque(block))
}
