// SPDX-License-Identifier: GPL-3.0-only
//! The skin of a shape: which bones move which vertex, and how much.

use crate::block::triangles;
use crate::io::Reader;
use crate::links::{Links, Result, Wrong, ended, wrong};
use crate::model::{Broken, Transform};

/// What a partition and a bone take in memory besides their lists, in bytes and rounded up.
const OVERHEAD: usize = 160;

/// The bones of a part.
///
/// `[hypothesis]`, claim C6: a vertex is where its bones put it. For each bone it goes through [`Bone::transform`] and
/// then through the place of the bone's node, and the results are added, each times its weight.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skin {
    /// The root of the skeleton, as a number in [`Figure::nodes`](super::Figure::nodes).
    pub root: Option<usize>,
    /// From the space of that root to that of the part, as both stood when the part was bound to its bones (claim C5).
    pub transform: Transform,
    /// The bones.
    pub bones: Vec<Bone>,
    /// The part again, in pieces that need few bones each.
    pub partitions: Vec<Partition>,
}

/// One bone of a skin.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bone {
    /// The number of its node in [`Figure::nodes`](super::Figure::nodes).
    pub node: usize,
    /// From the space of the part to that of the bone, as both stood when the part was bound to it (claim C5).
    pub transform: Transform,
    /// The middle of a sphere around what it moves.
    pub centre: [f32; 3],
    /// The radius of that sphere.
    pub radius: f32,
    /// The vertices of the part that it moves, each with its weight. Empty for all bones when the file has the weights
    /// in the partitions only.
    pub weights: Vec<(u16, f32)>,
}

/// A piece of a part that needs few bones (claims C7 to C10).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Partition {
    /// What it belongs to on a body, when the file says so (claim C12).
    pub body_part: Option<BodyPart>,
    /// The bones that it needs, as numbers in [`Skin::bones`].
    pub bones: Vec<u16>,
    /// Its vertices, as numbers of those of the part.
    pub vertices: Vec<u16>,
    /// How many weights each vertex has.
    pub weights_per_vertex: u16,
    /// The weights of the first vertex, then those of the second, and so on. Empty when the file has none here.
    pub weights: Vec<f32>,
    /// The bone of each weight, as a number in [`Partition::bones`]. Empty when the file has none here.
    pub weight_bones: Vec<u8>,
    /// Its triangles. Every number is a place in [`Partition::vertices`] (claim C9).
    pub triangles: Vec<[u16; 3]>,
}

/// Which piece of a body a partition is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BodyPart {
    /// Marks for the editor (claim C11).
    pub flags: u16,
    /// The number of the body part. Claim C13 says what each stands for.
    pub number: u16,
}

impl Skin {
    /// The bones of each vertex of a part that has this many, with their weights, as numbers in [`Skin::bones`]. They
    /// come from the bones, or from the partitions for a vertex that no bone names. A weight of 0 is left out. The
    /// weights of a vertex are those of the file, whatever their sum is.
    #[must_use]
    pub fn influences(&self, vertices: usize) -> Vec<Vec<(usize, f32)>> {
        let mut out = vec![Vec::new(); vertices];
        for (number, bone) in self.bones.iter().enumerate() {
            for (vertex, weight) in bone.weights.iter().filter(|(_, weight)| *weight != 0.0) {
                if let Some(of_vertex) = out.get_mut(usize::from(*vertex)) {
                    of_vertex.push((number, *weight));
                }
            }
        }
        for piece in &self.partitions {
            let each = usize::from(piece.weights_per_vertex).max(1);
            let weights = piece.weights.chunks(each);
            let bones = piece.weight_bones.chunks(each);
            for ((vertex, weights), bones) in piece.vertices.iter().zip(weights).zip(bones) {
                // Its bones have named it, or it is on the edge between two pieces and so in both, with the same weights.
                let Some(of_vertex) = out.get_mut(usize::from(*vertex)) else {
                    continue;
                };
                if !of_vertex.is_empty() {
                    continue;
                }
                for (weight, bone) in weights.iter().zip(bones) {
                    let bone = piece.bones.get(usize::from(*bone));
                    if let Some(bone) = bone.filter(|_| *weight != 0.0) {
                        of_vertex.push((usize::from(*bone), *weight));
                    }
                }
            }
        }
        out
    }

    /// Makes the broken corners of the part go with the bones of the sound one that they are the same as, and leaves their
    /// triangles out of the pieces.
    pub(super) fn put_right(
        &mut self,
        links: &mut Links<'_>,
        block: usize,
        broken: &Broken,
        vertices: usize,
    ) -> Result<()> {
        if broken.corners.is_empty() {
            return Ok(());
        }
        let mut is_broken = vec![false; vertices];
        for corner in &broken.corners {
            is_broken[usize::from(*corner)] = true;
        }
        let is_sound = |vertex: u16| is_broken.get(usize::from(vertex)) == Some(&false);
        for piece in &mut self.partitions {
            let of_part = |corner: &u16| piece.vertices.get(usize::from(*corner)).copied();
            piece
                .triangles
                .retain(|corners| corners.iter().filter_map(of_part).all(is_sound));
        }
        let sound = self
            .influences(vertices)
            .swap_remove(usize::from(broken.same_as));
        // Many bones can name the sound one, and each gets all the broken ones.
        let each = broken.corners.len() * size_of::<(u16, f32)>();
        links.spend(block, sound.len().saturating_mul(each))?;
        for bone in &mut self.bones {
            bone.weights.retain(|(vertex, _)| is_sound(*vertex));
        }
        for (bone, weight) in sound {
            let corners = broken.corners.iter().map(|corner| (*corner, weight));
            self.bones[bone].weights.extend(corners);
        }
        Ok(())
    }
}

/// Reads the skin that a shape with this many vertices names. The bones have the numbers of their blocks. Nothing when
/// it is a skin of another kind.
pub(super) fn read(links: &mut Links<'_>, block: usize, vertices: usize) -> Result<Option<Skin>> {
    let dismembered = match links.kind(block) {
        b"NiSkinInstance" => false,
        b"BSDismemberSkinInstance" => true,
        _ => return Ok(None),
    };
    let bytes = links.bytes(block)?;
    let instance = instance(bytes, dismembered).map_err(|what| what.at(block))?;
    let data = links
        .link(block, instance.data)?
        .ok_or(wrong(block, "is a skin without its data"))?;
    let bytes = links.bytes_of(data, b"NiSkinData")?;
    links.spend(data, instance.bones.len() * OVERHEAD)?;
    let (transform, mut bones) =
        skin_data(bytes, instance.bones.len(), vertices).map_err(|what| what.at(data))?;
    for (bone, link) in bones.iter_mut().zip(&instance.bones) {
        bone.node = links
            .link(block, *link)?
            .ok_or(wrong(block, "is a skin with a bone that names no node"))?;
    }
    let mut partitions = Vec::new();
    if let Some(at) = links.link(block, instance.partitions)? {
        let bytes = links.bytes_of(at, b"NiSkinPartition")?;
        let mut r = Reader::new(bytes);
        // The five numbers and the four bytes that every partition has.
        let count = r.count32("partitions", 14);
        let count = count.map_err(|error| Wrong::from(error).at(at))?;
        links.spend(at, count * OVERHEAD)?;
        for number in 0..count {
            let piece = partition(links, &mut r, bones.len(), vertices);
            let piece = piece.map_err(|what| what.at(at))?;
            partitions.push(Partition {
                body_part: instance.body_parts.get(number).copied(),
                ..piece
            });
        }
        ended(&r).map_err(|what| what.at(at))?;
    }
    Ok(Some(Skin {
        root: links.link(block, instance.root)?,
        transform,
        bones,
        partitions,
    }))
}

/// The links of a skin block (claims C2 and C11).
struct Instance {
    data: i32,
    partitions: i32,
    root: i32,
    bones: Vec<i32>,
    body_parts: Vec<BodyPart>,
}

type Read<T> = std::result::Result<T, Wrong>;

fn finite(numbers: &[f32]) -> Read<()> {
    if numbers.iter().all(|number| number.is_finite()) {
        Ok(())
    } else {
        Err(Wrong("has something in a skin that is no number"))
    }
}

fn instance(bytes: &[u8], dismembered: bool) -> Read<Instance> {
    let mut r = Reader::new(bytes);
    let [data, partitions, root] = [r.i32()?, r.i32()?, r.i32()?];
    let count = r.count32("bones", 4)?;
    let bones = r.i32s(count)?;
    let mut body_parts = Vec::new();
    if dismembered {
        let count = r.count32("body parts", 4)?;
        for _ in 0..count {
            body_parts.push(BodyPart {
                flags: r.u16()?,
                number: r.u16()?,
            });
        }
    }
    ended(&r)?;
    Ok(Instance {
        data,
        partitions,
        root,
        bones,
        body_parts,
    })
}

/// Claim C3: here the turn comes first, and then the move.
fn transform(r: &mut Reader<'_>) -> Read<Transform> {
    let rotation = [r.f32s()?, r.f32s()?, r.f32s()?];
    let transform = Transform {
        rotation,
        translation: r.f32s()?,
        scale: r.f32()?,
    };
    if transform.is_finite() {
        Ok(transform)
    } else {
        Err(Wrong("has something in a skin that is no number"))
    }
}

/// The transform of the skin and its bones, for as many as the skin block names.
fn skin_data(bytes: &[u8], names: usize, vertices: usize) -> Read<(Transform, Vec<Bone>)> {
    let mut r = Reader::new(bytes);
    let whole = transform(&mut r)?;
    let count = r.count32("bones", 70)?;
    if count != names {
        return Err(Wrong("has another number of bones than the skin names"));
    }
    let weighted = r.u8()? != 0;
    let mut bones = Vec::with_capacity(count);
    for _ in 0..count {
        let mut bone = Bone {
            transform: transform(&mut r)?,
            centre: r.f32s()?,
            radius: r.f32()?,
            ..Bone::default()
        };
        finite(&bone.centre)?;
        finite(&[bone.radius])?;
        let count = r.u16()?;
        if weighted {
            r.check_count("weights", u32::from(count), 6)?;
            for _ in 0..count {
                let (vertex, weight) = (r.u16()?, r.f32()?);
                if usize::from(vertex) >= vertices {
                    return Err(Wrong("has a weight for a vertex that is not there"));
                }
                finite(&[weight])?;
                bone.weights.push((vertex, weight));
            }
        }
        bones.push(bone);
    }
    ended(&r)?;
    Ok((whole, bones))
}

/// Claims C7 to C9.
fn partition(
    links: &mut Links<'_>,
    r: &mut Reader<'_>,
    bones: usize,
    vertices: usize,
) -> Read<Partition> {
    let [own_vertices, own_triangles, own_bones, strips, each] =
        [r.u16()?, r.u16()?, r.u16()?, r.u16()?, r.u16()?];
    let mut out = Partition {
        bones: r.u16s("bones", own_bones)?,
        weights_per_vertex: each,
        ..Partition::default()
    };
    if out.bones.iter().any(|bone| usize::from(*bone) >= bones) {
        return Err(Wrong("has a partition with a bone that is not there"));
    }
    out.vertices = if r.u8()? != 0 {
        r.u16s("vertices", own_vertices)?
    } else {
        // The file has no byte for these.
        links.count(usize::from(own_vertices) * 2)?;
        (0..own_vertices).collect()
    };
    if out.vertices.iter().any(|one| usize::from(*one) >= vertices) {
        return Err(Wrong("has a partition with a vertex that is not there"));
    }
    let all = u32::from(own_vertices) * u32::from(each);
    if r.u8()? != 0 {
        out.weights = r.floats("weights", all)?;
        finite(&out.weights)?;
    }
    let lengths = r.u16s("strips", strips)?;
    if r.u8()? != 0 {
        if strips == 0 {
            r.check_count("triangles", u32::from(own_triangles), 6)?;
            for _ in 0..own_triangles {
                out.triangles.push([r.u16()?, r.u16()?, r.u16()?]);
            }
        } else {
            let strips = lengths.iter().map(|length| r.u16s("corners", *length));
            let strips = strips.collect::<std::result::Result<Vec<_>, _>>()?;
            // Each corner of 2 bytes can end a triangle of 6.
            links.count(strips.iter().map(|strip| strip.len() * 6).sum())?;
            out.triangles = triangles(&strips);
        }
    }
    let corners = out.triangles.as_flattened();
    if corners.iter().any(|corner| *corner >= own_vertices) {
        return Err(Wrong("has a partition with a corner that is not there"));
    }
    if r.u8()? != 0 {
        let count = r.check_count("bones of weights", all, 1)?;
        out.weight_bones = r.take(count)?.to_vec();
    }
    for (at, bone) in out.weight_bones.iter_mut().enumerate() {
        if u16::from(*bone) >= own_bones {
            // A weight of 0 can have any bone, so what stands there says nothing.
            if own_bones == 0 || out.weights.get(at) != Some(&0.0) {
                return Err(Wrong("has a weight for a bone that is not there"));
            }
            *bone = 0;
        }
    }
    Ok(out)
}
