// SPDX-License-Identifier: GPL-3.0-only
//! Where people sit, lie and lean on a piece of furniture: the marks in its model, as plain data.
//!
//! What is known of them is in `specs/nif/furniture.md`, and the claims C1 to C6 here are its claims.

use crate::block::{Body, NiNode, names};
use crate::error::NifError;
use crate::file::NifFile;
use crate::io::{Reader, len32, put_f32s, put_i32, put_u16, put_u32};
use crate::links::{Links, Result, Wrong, ended, wrong};
use crate::model::write::{Blocks, av};
use crate::model::{Transform, Walk};
use crate::motion::LARGEST;

/// The type of the block (claim C1).
const KIND: &[u8] = b"BSFurnitureMarker";

/// The marks of a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Furniture {
    /// In the order of the file. A record of furniture counts them in it (claim C5).
    pub marks: Vec<Mark>,
}

/// One place for one person. It is given as the file has it: in the space of the node that it hangs from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// From the space of that node to that of the model.
    pub node: Transform,
    /// Where the feet are of somebody who begins to sit down there (claim C6).
    pub at: [f32; 3],
    /// Which way they look then: an angle in radians, clockwise from +Y as seen from above (claim C3).
    pub turn: f32,
    /// What one does there: the number of its kind (claim C4).
    pub number: u8,
}

impl Furniture {
    /// Reads the marks of a file. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it.
    ///
    /// # Errors
    /// See [`Furniture::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The marks of a file that was read. Most models have none, and that is no error.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`](crate::model::ModelError::LaterGame) for a file of a later game.
    /// [`ModelError::Block`](crate::model::ModelError::Block) when a node is in the tree twice, a block names one that is
    /// not there, a block of marks has more or less than its fields, or a mark is nowhere.
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut walk = Walk::new(file)?;
        let mut marks = Vec::new();
        // The next one is at the end.
        let mut waiting = Vec::new();
        for root in file.roots.iter().rev() {
            if let Some(block) = walk.links.link(0, *root)? {
                waiting.push((block, Transform::default()));
            }
        }
        while let Some((block, outer)) = waiting.pop() {
            walk.enter(block)?;
            let Some(node) = walk.node(block)? else {
                continue;
            };
            let place = outer.after(&Transform::of(&node.av));
            for extra in &node.av.net.extra_data {
                if let Some(extra) = walk.links.link(block, *extra)?
                    && walk.links.kind(extra) == KIND
                {
                    read(&mut walk.links, extra, &place, &mut marks)?;
                }
            }
            for child in node.children.iter().rev() {
                if let Some(child) = walk.links.link(block, *child)? {
                    waiting.push((child, place));
                }
            }
        }
        Ok(Self { marks })
    }

    /// A file with these marks and nothing that is drawn, for tests. [`Furniture::of`] gives the same marks for it, up to
    /// a thousandth of a radian.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when the marks hang from several places, or one is turned by more than 65 radians or
    /// by less than none.
    pub fn to_file(&self) -> crate::error::Result<NifFile> {
        let mut out = Blocks::default();
        let place = self.marks.first().map_or_default(|mark| mark.node);
        let mut root = av(-1, false, &place);
        root.net.extra_data = vec![1];
        let node = NiNode {
            av: root,
            children: Vec::new(),
            effects: Vec::new(),
        };
        out.add(names::NODE, Body::Node(node))?;
        let mut block = Vec::new();
        put_i32(&mut block, -1);
        put_u32(&mut block, len32(self.marks.len(), "marks")?);
        for mark in &self.marks {
            if mark.node != place {
                return Err(NifError::Inconsistent("marks of several nodes"));
            }
            put_f32s(&mut block, &mark.at);
            put_u16(&mut block, thousandths(mark.turn)?);
            block.extend_from_slice(&[mark.number; 2]);
        }
        out.add(KIND, Body::Opaque(block))?;
        Ok(out.file(vec![0]))
    }
}

/// The marks of a block (claims C1 to C4), which hangs from the node with this place.
fn read(
    links: &mut Links<'_>,
    block: usize,
    node: &Transform,
    marks: &mut Vec<Mark>,
) -> Result<()> {
    let mut r = Reader::new(links.bytes(block)?);
    let mut fields = |r: &mut Reader<'_>| {
        // Its name says nothing.
        r.i32()?;
        for _ in 0..r.u32()? {
            let at = [r.f32()?, r.f32()?, r.f32()?];
            let turn = f32::from(r.u16()?) / 1000.0;
            // The second number was always the same as the first (claim C4).
            let (number, _) = (r.u8()?, r.u8()?);
            let node = *node;
            let mark = Mark {
                node,
                at,
                turn,
                number,
            };
            if !node.point(at).iter().all(|n| n.abs() <= LARGEST) {
                return Err(Wrong("has a mark at a place that is no number"));
            }
            marks.push(mark);
        }
        ended(r)
    };
    fields(&mut r).map_err(|Wrong(what)| wrong(block, what))
}

/// An angle as a file has it (claim C3).
fn thousandths(radians: f32) -> crate::error::Result<u16> {
    let thousandths = (radians * 1000.0).round();
    if !(0.0..=65_535.0).contains(&thousandths) {
        return Err(NifError::Inconsistent("an angle that a file cannot hold"));
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a whole number from 0 to 65,535"
    )]
    let thousandths = thousandths as u16;
    Ok(thousandths)
}

#[cfg(test)]
mod tests;
