// SPDX-License-Identifier: GPL-3.0-only
//! A file from a figure that was made in code, for tests, examples and tools.

use super::{FASTENED, Figure, FigurePart, Partition, Skin};
use crate::block::{Body, NiNode, names};
use crate::error::{NifError, Result};
use crate::file::NifFile;
use crate::io::{len16, len32, put_f32s, put_i32, put_i32s_counted, put_u16, put_u32};
use crate::links::TEXT;
use crate::model::Transform;
use crate::model::write::{Blocks, av};

impl Figure {
    /// A file with this figure. [`Figure::of`] gives the same figure for it when its lists are in the order that they
    /// have there, and its parts are as [`Model::to_file`](crate::model::Model::to_file) asks for. What is
    /// [left out](Figure::left_out) is not in it.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when a node does not come after the one above it, a part or a skin names what is not
    /// there, or the lists of a part or of a partition do not fit together.
    pub fn to_file(&self) -> Result<NifFile> {
        let (blocks, roots) = self.to_blocks()?;
        Ok(blocks.file(roots))
    }

    /// The blocks of that file and its roots. The first blocks are the nodes, in their order.
    pub(crate) fn to_blocks(&self) -> Result<(Blocks, Vec<i32>)> {
        let mut out = Blocks::default();
        let mut roots = Vec::new();
        let mut children = vec![Vec::new(); self.nodes.len()];
        for (number, node) in self.nodes.iter().enumerate() {
            let link = link(number, self.nodes.len())?;
            match node.parent {
                None => roots.push(link),
                Some(parent) if parent < number => children[parent].push(link),
                Some(_) => return Err(NifError::Inconsistent("a node before the one above it")),
            }
            let made = NiNode {
                av: av(out.text(&node.name)?, node.hidden, &node.transform),
                children: Vec::new(),
                effects: Vec::new(),
            };
            out.add(names::NODE, Body::Node(made))?;
        }
        for part in &self.parts {
            let shape = self.part(&mut out, part)?;
            match part.node {
                None => roots.push(shape),
                Some(node) => children
                    .get_mut(node)
                    .ok_or(NifError::Inconsistent("a part of a node that is not there"))?
                    .push(shape),
            }
        }
        let fastened = match &self.hangs_from {
            Some(_) if self.nodes.is_empty() => {
                return Err(NifError::Inconsistent(
                    "a figure that hangs and has no node",
                ));
            }
            Some(bone) => {
                let both = [out.text(FASTENED)?, out.text(bone)?];
                let block = both.map(i32::to_le_bytes).concat();
                Some(out.add(TEXT, Body::Opaque(block))?)
            }
            None => None,
        };
        if let Some(Body::Node(node)) = out.list.first_mut().map(|block| &mut block.body) {
            node.av.net.extra_data.extend(fastened);
        }
        for (block, children) in out.list.iter_mut().zip(children) {
            if let Body::Node(node) = &mut block.body {
                node.children = children;
            }
        }
        Ok((out, roots))
    }

    fn part(&self, out: &mut Blocks, part: &FigurePart) -> Result<i32> {
        let skin = match &part.skin {
            Some(skin) if holds_together(skin, part.part.positions.len()) => {
                self.skin(out, skin)?
            }
            Some(_) => {
                return Err(NifError::Inconsistent(
                    "a skin that names what is not there",
                ));
            }
            None => -1,
        };
        let own = av(out.text(&part.name)?, part.hidden, &part.part.transform);
        out.shape(&part.part, own, skin)
    }

    fn skin(&self, out: &mut Blocks, skin: &Skin) -> Result<i32> {
        let data = out.add(b"NiSkinData", Body::Opaque(data(skin)?))?;
        let partitions = if skin.partitions.is_empty() {
            -1
        } else {
            let mut block = Vec::new();
            put_u32(&mut block, len32(skin.partitions.len(), "partitions")?);
            for piece in &skin.partitions {
                partition(&mut block, piece)?;
            }
            out.add(b"NiSkinPartition", Body::Opaque(block))?
        };
        let nodes = self.nodes.len();
        let bones = skin.bones.iter().map(|bone| link(bone.node, nodes));
        let mut block = Vec::new();
        put_i32(&mut block, data);
        put_i32(&mut block, partitions);
        put_i32(
            &mut block,
            skin.root.map_or(Ok(-1), |root| link(root, nodes))?,
        );
        put_i32s_counted(&mut block, &bones.collect::<Result<Vec<_>>>()?, "bones")?;
        let body = skin.partitions.iter().map_while(|piece| piece.body_part);
        let body: Vec<_> = body.collect();
        let named = skin.partitions.iter().filter(|p| p.body_part.is_some());
        if named.count() != body.len() {
            return Err(NifError::Inconsistent(
                "a partition without a body part before one with it",
            ));
        }
        if body.is_empty() {
            return out.add(b"NiSkinInstance", Body::Opaque(block));
        }
        put_u32(&mut block, len32(body.len(), "body parts")?);
        for part in body {
            put_u16(&mut block, part.flags);
            put_u16(&mut block, part.number);
        }
        out.add(b"BSDismemberSkinInstance", Body::Opaque(block))
    }
}

/// The block of a node: the nodes are the first blocks of the file.
fn link(node: usize, nodes: usize) -> Result<i32> {
    let link = i32::try_from(node).ok().filter(|_| node < nodes);
    link.ok_or(NifError::Inconsistent("a bone that is no node"))
}

/// Whether every number of a bone, a vertex or a corner is one that is there, as the reader asks for.
fn holds_together(skin: &Skin, vertices: usize) -> bool {
    let below = |numbers: &[u16], count: usize| numbers.iter().all(|n| usize::from(*n) < count);
    let weights = skin.bones.iter().flat_map(|bone| &bone.weights);
    let mut weights = weights.map(|(vertex, _)| usize::from(*vertex));
    weights.all(|vertex| vertex < vertices)
        && skin.partitions.iter().all(|piece| {
            let mut of_weights = piece.weight_bones.iter();
            below(&piece.bones, skin.bones.len())
                && below(&piece.vertices, vertices)
                && below(piece.triangles.as_flattened(), piece.vertices.len())
                && of_weights.all(|bone| usize::from(*bone) < piece.bones.len())
        })
}

fn transform(out: &mut Vec<u8>, transform: &Transform) {
    put_f32s(out, transform.rotation.as_flattened());
    put_f32s(out, &transform.translation);
    put_f32s(out, &[transform.scale]);
}

fn data(skin: &Skin) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    transform(&mut out, &skin.transform);
    put_u32(&mut out, len32(skin.bones.len(), "bones")?);
    let weighted = skin.bones.iter().any(|bone| !bone.weights.is_empty());
    out.push(u8::from(weighted));
    for bone in &skin.bones {
        transform(&mut out, &bone.transform);
        put_f32s(&mut out, &bone.centre);
        put_f32s(&mut out, &[bone.radius]);
        put_u16(&mut out, len16(bone.weights.len(), "weights")?);
        for (vertex, weight) in &bone.weights {
            put_u16(&mut out, *vertex);
            put_f32s(&mut out, &[*weight]);
        }
    }
    Ok(out)
}

fn partition(out: &mut Vec<u8>, piece: &Partition) -> Result<()> {
    let all = piece.vertices.len() * usize::from(piece.weights_per_vertex);
    if [piece.weights.len(), piece.weight_bones.len()]
        .iter()
        .any(|length| ![0, all].contains(length))
    {
        return Err(NifError::Inconsistent("the weights of a partition"));
    }
    let shorts = |out: &mut Vec<u8>, numbers: &[u16]| {
        for number in numbers {
            put_u16(out, *number);
        }
    };
    put_u16(out, len16(piece.vertices.len(), "vertices")?);
    put_u16(out, len16(piece.triangles.len(), "triangles")?);
    put_u16(out, len16(piece.bones.len(), "bones")?);
    put_u16(out, 0); // strips
    put_u16(out, piece.weights_per_vertex);
    shorts(out, &piece.bones);
    out.push(1);
    shorts(out, &piece.vertices);
    out.push(u8::from(!piece.weights.is_empty()));
    put_f32s(out, &piece.weights);
    out.push(u8::from(!piece.triangles.is_empty()));
    shorts(out, piece.triangles.as_flattened());
    out.push(u8::from(!piece.weight_bones.is_empty()));
    out.extend_from_slice(&piece.weight_bones);
    Ok(())
}
