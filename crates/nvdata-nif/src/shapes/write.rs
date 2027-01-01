// SPDX-License-Identifier: GPL-3.0-only
//! A file from shapes that change that were made in code, for tests, examples and tools.

use super::{Mover, Shapes};
use crate::block::{Body, names};
use crate::error::{NifError, Result};
use crate::file::NifFile;
use crate::io::{len32, put_f32s, put_i32, put_u16, put_u32};
use crate::model::write::{Blocks, av, data, shape_of};
use crate::model::{ModelPart, Transform};
use crate::motion::{Movement, write::add_movement};

/// What nobody set: the largest number, as the reader of the fields of a controller takes it.
const NOTHING: f32 = f32::MAX;

impl Shapes {
    /// A file with these shapes: one shape for each mover, with its controller. [`Shapes::of`] gives the same ones for
    /// it, when no number is larger than [`LARGEST`](crate::motion::LARGEST) and no morph has more than 65,535
    /// corners. What is [left out](Shapes::left_out) is not in it, and [`Mover::block`] names nothing: the file
    /// gives each shape its own place, which [`Shapes::of`] reads into the number.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when the morphs of one mover do not name the same number of corners.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        let mut roots = Vec::new();
        for mover in &self.movers {
            roots.push(add_mover(&mut out, mover)?);
        }
        Ok(out.file(roots))
    }
}

/// One mover: its data, the keys of its morphs, its controller and its shape.
fn add_mover(out: &mut Blocks, mover: &Mover) -> Result<i32> {
    let corners = mover.morphs.first().map_or(0, |morph| morph.vectors.len());
    if mover
        .morphs
        .iter()
        .any(|morph| morph.vectors.len() != corners)
    {
        return Err(NifError::Inconsistent(
            "the morphs of one shape with another number of corners",
        ));
    }
    let mut bytes = Vec::new();
    put_u32(&mut bytes, len32(mover.morphs.len(), "morphs")?);
    put_u32(&mut bytes, len32(corners, "corners")?);
    // Claim C6: the byte says whether the vectors are ways.
    bytes.push(u8::from(mover.relative));
    for morph in &mover.morphs {
        put_i32(&mut bytes, out.text(&morph.name)?);
        for vector in &morph.vectors {
            put_f32s(&mut bytes, vector);
        }
    }
    let morph_data = out.add(b"NiMorphData", Body::Opaque(bytes))?;
    let mut weights = Vec::new();
    for morph in &mover.morphs {
        let interpolator = match &morph.keys {
            Some(keys) => add_movement(out, &Movement::Number(keys.clone()))?,
            None => -1,
        };
        weights.push((interpolator, morph.weight));
    }
    let mut controller = Vec::new();
    put_i32(&mut controller, -1); // the next controller
    put_u16(&mut controller, mover.timing.flags);
    put_f32s(
        &mut controller,
        &[
            mover.timing.frequency,
            mover.timing.phase,
            mover.timing.start.unwrap_or(NOTHING),
            mover.timing.stop.unwrap_or(NOTHING),
        ],
    );
    put_i32(&mut controller, -1); // the shape, which the file gives as it is made
    // Claim C7: the first flag says that the directions are worked out anew.
    put_u16(&mut controller, u16::from(mover.update_normals));
    put_i32(&mut controller, morph_data);
    controller.push(u8::from(mover.always));
    put_u32(
        &mut controller,
        len32(weights.len(), "weights of the morphs")?,
    );
    for (interpolator, weight) in &weights {
        put_i32(&mut controller, *interpolator);
        put_f32s(&mut controller, &[*weight]);
    }
    let controller = out.add(b"NiGeomMorpherController", Body::Opaque(controller))?;
    // A shape that stands still, with as many corners as the morphs name, that the controller moves.
    let part = ModelPart {
        positions: vec![[0.0; 3]; corners],
        ..ModelPart::default()
    };
    let mut shape = shape_of(
        av(out.text(&mover.shape)?, false, &Transform::default()),
        out.add(names::TRI_SHAPE_DATA, Body::TriShapeData(data(&part)?))?,
        -1,
    );
    shape.av.net.controller = controller;
    out.add(names::TRI_SHAPE, Body::TriShape(shape))
}
