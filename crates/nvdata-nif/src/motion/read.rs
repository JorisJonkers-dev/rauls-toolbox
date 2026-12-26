// SPDX-License-Identifier: GPL-3.0-only
//! Reads the blocks of an animation.

use super::value::DEGREE;
use super::write::NO_CURVE;
use super::{
    Channel, Curve, Key, LARGEST, Movement, Points, Repeat, Sequence, Spline, Switch, TangentKey,
    Target, TbcKey, TextKey, Track, TransformTrack, Turning,
};
use crate::io::Reader;
use crate::links::{Links, Result, Wrong, ended, wrong};
use crate::model::Why;

type Read<T> = std::result::Result<T, Wrong>;

/// What a track takes in memory besides its lists and texts, in bytes and rounded up.
const TRACK: usize = 512;

/// A sequence and all that it names.
pub(super) fn sequence(links: &mut Links<'_>, block: usize) -> Result<Sequence> {
    let bytes = links.bytes(block)?;
    let fields = Fields::read(bytes, links.profile().user_version2);
    let fields = fields.map_err(|what| what.at(block))?;
    for note in &fields.notes {
        links.leave_out_link(block, *note, Why::Unknown)?;
    }
    links.spend(block, fields.targets.len() * TRACK)?;
    let mut tracks = Vec::new();
    for target in &fields.targets {
        let movement = match links.link(block, target.interpolator)? {
            Some(interpolator) => movement(links, interpolator)?,
            None => None,
        };
        let [node, property, controller, controller_id, interpolator_id] = target.names;
        tracks.push(Track {
            target: Target {
                node: links.text(block, node)?,
                property: links.text(block, property)?,
                controller: links.text(block, controller)?,
                controller_id: links.text(block, controller_id)?,
                interpolator_id: links.text(block, interpolator_id)?,
            },
            priority: target.priority,
            movement,
        });
    }
    let text_keys = match links.link(block, fields.text_keys)? {
        Some(at) => text_keys(links, at)?,
        None => Vec::new(),
    };
    Ok(Sequence {
        name: links.text(block, fields.name)?,
        weight: fields.weight,
        repeat: fields.repeat,
        frequency: fields.frequency,
        start: fields.start,
        stop: fields.stop,
        accumulation_root: links.text(block, fields.accumulation_root)?,
        text_keys,
        tracks,
    })
}

/// The fields of a sequence (claims C15 to C17).
struct Fields {
    name: i32,
    targets: Vec<TargetFields>,
    weight: f32,
    text_keys: i32,
    repeat: Repeat,
    frequency: f32,
    start: f32,
    stop: f32,
    accumulation_root: i32,
    notes: Vec<i32>,
}

struct TargetFields {
    interpolator: i32,
    priority: u8,
    names: [i32; 5],
}

impl Fields {
    fn read(bytes: &[u8], stream: u32) -> Read<Self> {
        let mut r = Reader::new(bytes);
        let name = r.i32()?;
        // The byte of the priority is there in files of these games only.
        let priority = usize::from(stream > 0);
        let count = r.u32()?;
        r.u32()?; // how the list grows
        let count = r.check_count("targets", count, 28 + priority)?;
        let mut targets = Vec::with_capacity(count);
        for _ in 0..count {
            let interpolator = r.i32()?;
            r.i32()?; // the controller, for a sequence in a model
            targets.push(TargetFields {
                interpolator,
                priority: if priority > 0 { r.u8()? } else { 0 },
                names: [r.i32()?, r.i32()?, r.i32()?, r.i32()?, r.i32()?],
            });
        }
        let weight = finite(r.f32()?)?;
        let text_keys = r.i32()?;
        let repeat = match r.u32()? {
            0 => Repeat::Loop,
            1 => Repeat::BackAndForth,
            2 => Repeat::Stay,
            _ => return Err(Wrong("repeats in a way that is not known")),
        };
        let [frequency, start, stop] = [r.f32()?, r.f32()?, r.f32()?];
        for number in [frequency, start, stop] {
            finite(number)?;
        }
        r.i32()?; // the manager, for a sequence in a model
        let accumulation_root = r.i32()?;
        let notes = match stream {
            0..=23 => Vec::new(),
            24..=28 => r.i32s(1)?,
            _ => {
                let count = r.count16("notes", 4)?;
                r.i32s(count)?
            }
        };
        ended(&r)?;
        Ok(Self {
            name,
            targets,
            weight,
            text_keys,
            repeat,
            frequency,
            start,
            stop,
            accumulation_root,
            notes,
        })
    }
}

/// Claim C18.
fn text_keys(links: &mut Links<'_>, block: usize) -> Result<Vec<TextKey>> {
    let mut r = Reader::new(links.bytes_of(block, b"NiTextKeyExtraData")?);
    let mut read = || -> Read<Vec<(f32, i32)>> {
        r.i32()?; // the name of the block
        let count = r.count32("text keys", 8)?;
        let keys = (0..count).map(|_| Ok((finite(r.f32()?)?, r.i32()?)));
        let keys = keys.collect::<Read<Vec<_>>>()?;
        ended(&r)?;
        Ok(keys)
    };
    let keys = read().map_err(|what| what.at(block))?;
    links.spend(block, keys.len() * size_of::<TextKey>())?;
    let text = |(time, text)| {
        Ok(TextKey {
            time,
            text: links.text(block, text)?,
        })
    };
    keys.into_iter().map(text).collect()
}

/// What an interpolator says (claim C19), or nothing when its kind is not known.
pub(crate) fn movement(links: &mut Links<'_>, block: usize) -> Result<Option<Movement>> {
    let kind = links.kind(block);
    let at = |what: Wrong| what.at(block);
    let packed = kind.starts_with(b"NiBSplineComp");
    Ok(Some(match kind {
        b"NiTransformInterpolator" | b"BSRotAccumTransfInterpolator" => {
            let mut r = Reader::new(links.bytes(block)?);
            let mut read = || Ok((pose(&mut r)?, only_link(&mut r)?));
            let (mut track, data) = read().map_err(at)?;
            if let Some(data) = links.link(block, data)? {
                let mut r = Reader::new(links.bytes_of(data, b"NiTransformData")?);
                let mut read = || -> Read<()> {
                    track.rotation.curve = turning(&mut r)?;
                    track.translation.curve = curve(&mut r)?;
                    track.scale.curve = curve(&mut r)?;
                    ended(&r)
                };
                read().map_err(|what| what.at(data))?;
            }
            Movement::Transform(track)
        }
        b"NiFloatInterpolator" => Movement::Number(channel(links, block, b"NiFloatData")?),
        b"NiPoint3Interpolator" => Movement::Point(channel(links, block, b"NiPosData")?),
        b"NiColorInterpolator" => Movement::Colour(channel(links, block, b"NiColorData")?),
        b"NiBoolInterpolator" | b"NiBoolTimelineInterpolator" => {
            let mut r = Reader::new(links.bytes(block)?);
            let mut read = || Ok((r.u8()?, only_link(&mut r)?));
            let (rest, data) = read().map_err(at)?;
            let keys = match links.link(block, data)? {
                Some(data) => {
                    let mut r = Reader::new(links.bytes_of(data, b"NiBoolData")?);
                    switches(&mut r).map_err(|what| what.at(data))?
                }
                None => Vec::new(),
            };
            Movement::Switch(Switch {
                // Claim C20: 2 is what nobody set.
                rest: [false, true].get(usize::from(rest)).copied(),
                keys,
            })
        }
        b"NiBSplineTransformInterpolator" | b"NiBSplineCompTransformInterpolator" => {
            Movement::Transform(spline_track(links, block, packed)?)
        }
        b"NiBSplineFloatInterpolator" | b"NiBSplineCompFloatInterpolator" => {
            Movement::Number(spline_channel(links, block, packed)?)
        }
        b"NiBSplinePoint3Interpolator" | b"NiBSplineCompPoint3Interpolator" => {
            Movement::Point(spline_channel(links, block, packed)?)
        }
        _ => {
            links.leave_out(block, Why::Unknown);
            return Ok(None);
        }
    }))
}

/// The keys of a colour, for one who names them without an interpolator.
pub(crate) fn colours(links: &mut Links<'_>, block: usize) -> Result<Option<Curve<4>>> {
    let mut r = Reader::new(links.bytes_of(block, b"NiColorData")?);
    let read = curve(&mut r).and_then(|curve| ended(&r).map(|()| curve));
    read.map_err(|what| what.at(block))
}

fn finite(number: f32) -> Read<f32> {
    if number.is_finite() {
        Ok(number)
    } else {
        Err(Wrong("has a time or a weight that is no number"))
    }
}

/// A number of a curve.
fn number(r: &mut Reader<'_>) -> Read<f32> {
    let number = r.f32()?;
    if number.abs() <= LARGEST {
        Ok(number)
    } else {
        Err(Wrong(
            "has a number in a curve that is none or is too large",
        ))
    }
}

fn numbers<const N: usize>(r: &mut Reader<'_>) -> Read<[f32; N]> {
    let mut out = [0.0; N];
    for one in &mut out {
        *one = number(r)?;
    }
    Ok(out)
}

/// A value that counts without a curve. The lowest number stands for none (claim C20).
fn rest<const N: usize>(r: &mut Reader<'_>) -> Read<Option<[f32; N]>> {
    let numbers = r.f32s::<N>()?;
    Ok(Some(numbers).filter(|numbers| numbers.iter().all(|n| n.abs() <= LARGEST)))
}

/// The last field of a block.
fn only_link(r: &mut Reader<'_>) -> Read<i32> {
    let link = r.i32()?;
    ended(r)?;
    Ok(link)
}

/// The three values of a pose, as a track without curves.
fn pose(r: &mut Reader<'_>) -> Read<TransformTrack> {
    let mut track = TransformTrack::default();
    track.translation.rest = rest(r)?;
    track.rotation.rest = rest(r)?;
    track.scale.rest = rest(r)?;
    Ok(track)
}

/// A block with one value and a link to its keys.
fn channel<const N: usize>(links: &mut Links<'_>, block: usize, keys: &[u8]) -> Result<Channel<N>> {
    let mut r = Reader::new(links.bytes(block)?);
    let mut read = || Ok((rest(&mut r)?, only_link(&mut r)?));
    let (rest, data) = read().map_err(|what: Wrong| what.at(block))?;
    let mut channel = Channel { rest, curve: None };
    if let Some(data) = links.link(block, data)? {
        let mut r = Reader::new(links.bytes_of(data, keys)?);
        let read = curve(&mut r).and_then(|curve| ended(&r).map(|()| curve));
        channel.curve = read.map_err(|what| what.at(data))?;
    }
    Ok(channel)
}

/// Goes through the keys of a list and gives what `key` reads for each time.
fn keys<K>(
    r: &mut Reader<'_>,
    count: u32,
    size: usize,
    mut key: impl FnMut(&mut Reader<'_>, f32) -> Read<K>,
) -> Read<Vec<K>> {
    let count = r.check_count("keys", count, size)?;
    let mut out = Vec::with_capacity(count);
    let mut last = f32::NEG_INFINITY;
    for _ in 0..count {
        let time = finite(r.f32()?)?;
        if time < last {
            return Err(Wrong("has a key that is before the one in front of it"));
        }
        last = time;
        out.push(key(r, time)?);
    }
    Ok(out)
}

const UNKNOWN_KIND: Wrong = Wrong("has keys of a kind that is not known");

fn plain<const N: usize>(r: &mut Reader<'_>, time: f32) -> Read<Key<N>> {
    let value = numbers(r)?;
    Ok(Key { time, value })
}

fn with_tbc<const N: usize>(r: &mut Reader<'_>, time: f32) -> Read<TbcKey<N>> {
    let value = numbers(r)?;
    let [tension, bias, continuity] = numbers(r)?;
    Ok(TbcKey {
        time,
        value,
        tension,
        bias,
        continuity,
    })
}

/// A group of keys (claims C22 and C23), or nothing when it has none.
fn curve<const N: usize>(r: &mut Reader<'_>) -> Read<Option<Curve<N>>> {
    let count = r.u32()?;
    if count == 0 {
        return Ok(None);
    }
    let size = 4 + 4 * N;
    Ok(Some(match r.u32()? {
        1 => Curve::Linear(keys(r, count, size, plain)?),
        2 => Curve::Hermite(keys(r, count, size + 8 * N, |r, time| {
            Ok(TangentKey {
                time,
                value: numbers(r)?,
                forward: numbers(r)?,
                backward: numbers(r)?,
            })
        })?),
        3 => Curve::Tbc(keys(r, count, size + 12, with_tbc)?),
        5 => Curve::Step(keys(r, count, size, plain)?),
        _ => return Err(UNKNOWN_KIND),
    }))
}

/// The keys of a turn (claim C24).
fn turning(r: &mut Reader<'_>) -> Read<Option<Turning>> {
    let count = r.u32()?;
    if count == 0 {
        return Ok(None);
    }
    Ok(Some(match r.u32()? {
        1 => Turning::Linear(keys(r, count, 20, plain)?),
        2 => Turning::Quadratic(keys(r, count, 20, plain)?),
        3 => Turning::Tbc(keys(r, count, 32, with_tbc)?),
        4 if count == 1 => Turning::Angles([curve(r)?, curve(r)?, curve(r)?]),
        4 => return Err(Wrong("has more than one set of angles")),
        5 => Turning::Step(keys(r, count, 20, plain)?),
        _ => return Err(UNKNOWN_KIND),
    }))
}

/// The keys of a truth value. Between two of them there is nothing, so tangents and the like say nothing.
fn switches(r: &mut Reader<'_>) -> Read<Vec<(f32, bool)>> {
    let count = r.u32()?;
    if count == 0 {
        ended(r)?;
        return Ok(Vec::new());
    }
    let more = match r.u32()? {
        1 | 5 => 0,
        2 => 2,
        3 => 12,
        _ => return Err(UNKNOWN_KIND),
    };
    let keys = keys(r, count, 5 + more, |r, time| {
        let on = r.u8()? != 0;
        r.take(more)?;
        Ok((time, on))
    })?;
    ended(r)?;
    Ok(keys)
}

/// The fields that every interpolator with a spline begins with (claim C33).
struct Splines<'a> {
    start: f32,
    stop: f32,
    numbers: Option<(usize, &'a [u8])>,
    points: usize,
    packed: bool,
}

impl<'a> Splines<'a> {
    fn read(links: &mut Links<'a>, block: usize, r: &mut Reader<'_>, packed: bool) -> Result<Self> {
        let at = |error| Wrong::from(error).at(block);
        let [start, stop] = [r.f32().map_err(at)?, r.f32().map_err(at)?];
        let [data, basis] = [r.i32().map_err(at)?, r.i32().map_err(at)?];
        let numbers = match links.link(block, data)? {
            Some(data) => Some((data, links.look_at(data, b"NiBSplineData")?)),
            None => None,
        };
        let points = match links.link(block, basis)? {
            Some(basis) => {
                let mut r = Reader::new(links.look_at(basis, b"NiBSplineBasisData")?);
                let points = r.u32().map_err(|error| Wrong::from(error).at(basis))?;
                ended(&r).map_err(|what| what.at(basis))?;
                usize::try_from(points).unwrap_or(usize::MAX)
            }
            None => 0,
        };
        Ok(Self {
            start,
            stop,
            numbers,
            points,
            packed,
        })
    }

    /// The curve of a handle (claims C33 to C36), or nothing for the number that means none.
    fn curve<const N: usize>(
        &self,
        links: &mut Links<'_>,
        block: usize,
        handle: u32,
        [offset, half_range]: [f32; 2],
    ) -> Result<Option<Spline<N>>> {
        if handle == NO_CURVE {
            return Ok(None);
        }
        let Some((data, bytes)) = self.numbers else {
            return Err(wrong(block, "has a curve and names no list for it"));
        };
        let at = |what: Wrong| what.at(data);
        let (floats, shorts) = lists(bytes).map_err(at)?;
        let (list, size) = if self.packed {
            (shorts, 2)
        } else {
            (floats, 4)
        };
        if self.points <= DEGREE {
            return Err(wrong(block, "has a curve with fewer than four points"));
        }
        let all = [offset, half_range, self.start, self.stop];
        if !(all.iter().all(|n| n.abs() <= LARGEST) && self.start <= self.stop) {
            return Err(wrong(
                block,
                "has a curve whose times or range are no numbers",
            ));
        }
        let slice = usize::try_from(handle).ok().and_then(|handle| {
            let first = handle.checked_mul(size)?;
            let length = self.points.checked_mul(size * N)?;
            list.get(first..first.checked_add(length)?)
        });
        let slice = slice.ok_or(wrong(block, "has a curve that runs past its list"))?;
        links.spend(block, slice.len())?;
        let mut r = Reader::new(slice);
        let points = if self.packed {
            let mut point = || -> Read<[i16; N]> {
                let mut out = [0; N];
                for one in &mut out {
                    *one = r.u16()?.cast_signed();
                }
                Ok(out)
            };
            let points = (0..self.points).map(|_| point()).collect::<Read<_>>();
            Points::Packed {
                offset,
                half_range,
                points: points.map_err(at)?,
            }
        } else {
            let points = (0..self.points).map(|_| numbers(&mut r));
            Points::Whole(points.collect::<Read<_>>().map_err(at)?)
        };
        Ok(Some(Spline {
            start: self.start,
            stop: self.stop,
            points,
        }))
    }
}

/// The two lists of a block of numbers, as bytes (claim C34).
fn lists(bytes: &[u8]) -> Read<(&[u8], &[u8])> {
    let mut r = Reader::new(bytes);
    let count = r.count32("numbers", 4)?;
    let floats = r.take(count * 4)?;
    let count = r.count32("small numbers", 2)?;
    let shorts = r.take(count * 2)?;
    ended(&r)?;
    Ok((floats, shorts))
}

/// The offset and half the range of a packed curve, for each of the handles in front of them.
fn ranges<const N: usize>(r: &mut Reader<'_>, packed: bool) -> Read<[[f32; 2]; N]> {
    let mut out = [[0.0; 2]; N];
    if packed {
        for one in &mut out {
            *one = r.f32s()?;
        }
    }
    ended(r)?;
    Ok(out)
}

fn spline_track(links: &mut Links<'_>, block: usize, packed: bool) -> Result<TransformTrack> {
    let mut r = Reader::new(links.bytes(block)?);
    let splines = Splines::read(links, block, &mut r, packed)?;
    let mut read = || -> Read<_> {
        let track = pose(&mut r)?;
        let handles = [r.u32()?, r.u32()?, r.u32()?];
        Ok((track, handles, ranges::<3>(&mut r, packed)?))
    };
    let (mut track, handles, ranges) = read().map_err(|what| what.at(block))?;
    let translation = splines.curve(links, block, handles[0], ranges[0])?;
    track.translation.curve = translation.map(Curve::Spline);
    let rotation = splines.curve(links, block, handles[1], ranges[1])?;
    track.rotation.curve = rotation.map(Turning::Spline);
    let scale = splines.curve(links, block, handles[2], ranges[2])?;
    track.scale.curve = scale.map(Curve::Spline);
    Ok(track)
}

fn spline_channel<const N: usize>(
    links: &mut Links<'_>,
    block: usize,
    packed: bool,
) -> Result<Channel<N>> {
    let mut r = Reader::new(links.bytes(block)?);
    let splines = Splines::read(links, block, &mut r, packed)?;
    let mut read = || -> Read<_> { Ok((rest(&mut r)?, r.u32()?, ranges::<1>(&mut r, packed)?)) };
    let (rest, handle, [range]) = read().map_err(|what| what.at(block))?;
    let curve = splines.curve(links, block, handle, range)?;
    Ok(Channel {
        rest,
        curve: curve.map(Curve::Spline),
    })
}
