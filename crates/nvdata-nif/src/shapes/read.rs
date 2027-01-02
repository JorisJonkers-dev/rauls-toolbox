// SPDX-License-Identifier: GPL-3.0-only
//! Reads the shapes of a model that change: the tree of the model, and the controller of each shape that moves its
//! corners.

use super::{Morph, Mover, Shapes};
use crate::block::NiTriShape;
use crate::fields::{Fields, number};
use crate::file::NifFile;
use crate::io::Reader;
use crate::links::{Links, Result};
use crate::model::{Walk, Why};
use crate::motion::{Channel, Movement, read::movement};
use crate::surface::read::{CONTROLLER, Step, chain};

/// The block that moves the corners of a shape (claim C1).
const KIND: &[u8] = b"NiGeomMorpherController";
/// The block with the shapes that it can take (claim C3).
const MORPHS: &[u8] = b"NiMorphData";

/// The most controllers of one shape. There is one of each kind as a rule, and no chain of the game is longer.
const MAX_CONTROLLERS: usize = 64;

/// What one block of morphs holds, as far as it reads: its shapes, whether all was there, and whether their vectors
/// are ways and not places.
#[derive(Default)]
struct Read {
    /// The shapes that it can take, with the name of each as its place in the string table.
    morphs: Vec<i32>,
    /// One vector for each corner of each shape, in the same order.
    vectors: Vec<Vec<[f32; 3]>>,
    /// Whether the vectors of each shape are ways and not places (claim C6).
    relative: bool,
}

pub(super) fn shapes(file: &NifFile) -> Result<Shapes> {
    let mut walk = Walk::new(file)?;
    let mut reading = Reading { movers: Vec::new() };
    // The next one is at the end.
    let mut waiting = Vec::new();
    for root in file.roots.iter().rev() {
        if let Some(block) = walk.links.link(0, *root)? {
            waiting.push(block);
        }
    }
    while let Some(block) = waiting.pop() {
        reading.visit(&mut walk, block, &mut waiting)?;
    }
    Ok(Shapes {
        movers: reading.movers,
        left_out: walk.links.left_out,
    })
}

struct Reading {
    movers: Vec<Mover>,
}

impl Reading {
    /// One block of the tree, and what is below it. What is wrong with the tree refuses the file; what is wrong with a
    /// controller or its data is named.
    fn visit(&mut self, walk: &mut Walk<'_>, block: usize, waiting: &mut Vec<usize>) -> Result<()> {
        walk.enter(block)?;
        if let Some(node) = walk.node(block)? {
            for child in node.children.iter().rev() {
                if let Some(child) = walk.links.link(block, *child)? {
                    waiting.push(child);
                }
            }
        } else if let Some(shape) = walk.shape(block)? {
            self.shape(walk, block, &shape)?;
        } else {
            walk.links.leave_out(block, Why::Unknown);
        }
        Ok(())
    }

    /// The controllers of one shape. Every other controller is named: what it moves is the business of another reader.
    fn shape(&mut self, walk: &mut Walk<'_>, block: usize, shape: &NiTriShape) -> Result<()> {
        let name = walk.links.text(block, shape.av.net.name)?;
        let mut movers = std::mem::take(&mut self.movers);
        chain(
            &mut walk.links,
            block,
            shape.av.net.controller,
            MAX_CONTROLLERS,
            |links, step| {
                if links.kind(step.block) == KIND {
                    // Every copy of the name is paid before it is made (see the Limits of the spec): one long name
                    // that many controllers copy costs what its copies cost. The corners are paid right after they are
                    // read, one controller at a time.
                    if links
                        .spend(step.block, size_of::<Mover>() + name.len())
                        .is_err()
                    {
                        links.leave_out(step.block, Why::Damaged);
                        return;
                    }
                    let mut mover = mover(links, &step, &name);
                    let taken = mover
                        .morphs
                        .iter()
                        .map(|morph| {
                            size_of::<Morph>()
                                + morph.name.len()
                                + morph.vectors.len() * size_of::<[f32; 3]>()
                        })
                        .sum::<usize>();
                    if links.spend(step.block, taken).is_err() {
                        links.leave_out(step.block, Why::Damaged);
                        return;
                    }
                    mover.block = block;
                    movers.push(mover);
                } else {
                    links.leave_out(step.block, Why::Movement);
                }
            },
        );
        self.movers = movers;
        Ok(())
    }
}

/// One controller that moves the corners of a shape (claims C1 and C2). What is damaged is named, and what read is
/// there as far as it goes.
fn mover(links: &mut Links<'_>, step: &Step<'_>, shape: &str) -> Mover {
    let block = step.block;
    let mut sound = step.sound;
    let mut f = Fields::new(step.bytes.get(CONTROLLER..).unwrap_or_default());
    let flags = f.or(0, Reader::u16);
    let data = f.or(-1, Reader::i32);
    let always = f.or(0, Reader::u8) != 0;
    let weights = f.or(Vec::new(), |r| {
        let count = r.count32("weights of the morphs", 8)?;
        (0..count)
            .map(|_| Ok((r.i32()?, r.f32()?)))
            .collect::<crate::error::Result<Vec<_>>>()
    });
    sound &= f.ended();
    // One weight for each morph is what no page says, and what the reader asks for.
    sound &= weights
        .iter()
        .all(|(_, weight)| weight.is_finite() && weight.abs() <= crate::motion::LARGEST);
    let data = match links.link(block, data) {
        Ok(None) => None,
        Ok(Some(data)) => Some(data),
        Err(_) => {
            sound = false;
            None
        }
    };
    let (read, whole) =
        match data.map(|data| links.bytes_of(data, MORPHS).map(|bytes| (data, bytes))) {
            Some(Ok((data, bytes))) => morphs(links, data, bytes),
            Some(Err(_)) => {
                links.leave_out(data.unwrap_or(block), Why::Damaged);
                sound = false;
                (Read::default(), false)
            }
            None => (Read::default(), true),
        };
    sound &= whole && weights.len() == read.morphs.len();
    let mut morphs = Vec::new();
    for (at, one) in read.morphs.iter().enumerate() {
        let (interpolator, weight) = weights.get(at).copied().unwrap_or((-1, 0.0));
        let keys = channel(links, block, interpolator);
        let mut name = String::new();
        if let Ok(read) = links.text(data.unwrap_or(block), *one) {
            name = read;
        } else {
            sound = false;
        }
        morphs.push(Morph {
            name,
            weight: number(weight, 0.0, &mut sound),
            keys,
            vectors: read.vectors[at].clone(),
        });
    }
    if !sound {
        links.leave_out(block, Why::Damaged);
    }
    Mover {
        // The number of the block of the shape, which the caller knows and sets.
        block: 0,
        shape: shape.to_owned(),
        timing: step.timing,
        // Claim C7: the first flag says that the directions are worked out anew.
        update_normals: flags & 1 == 1,
        always,
        relative: read.relative,
        morphs,
    }
}

/// What one block of data holds (claim C3): its shapes as far as they read, and whether all was there and every number
/// was one. The number of corners of each is checked before its bytes are taken, so a file that has less than it says
/// costs no memory.
fn morphs(links: &mut Links<'_>, data: usize, bytes: &[u8]) -> (Read, bool) {
    let mut r = Reader::new(bytes);
    let Ok(count) = r.count32("morphs", 4) else {
        return (Read::default(), false);
    };
    let corners = r
        .u32()
        .and_then(|corners| r.check_count("the corners of a morph", corners, 12));
    let Ok(corners) = corners else {
        return (Read::default(), false);
    };
    let relative = r.u8().is_ok_and(|byte| byte != 0);
    // The product cannot run past what a number can hold before it is checked against the limit.
    let one = corners
        .saturating_mul(size_of::<[f32; 3]>())
        .saturating_add(size_of::<i32>());
    if links.spend(data, count.saturating_mul(one)).is_err() {
        return (Read::default(), false);
    }
    let mut read = Read {
        morphs: Vec::new(),
        vectors: Vec::new(),
        relative,
    };
    let mut sound = true;
    for _ in 0..count {
        let Ok(name) = r.i32() else {
            return (read, false);
        };
        let Ok(vectors) = r.vecs::<3>(corners) else {
            return (read, false);
        };
        let mut all = true;
        let vectors = vectors
            .into_iter()
            .map(|mut vector| {
                for one in &mut vector {
                    *one = number(*one, 0.0, &mut all);
                }
                vector
            })
            .collect::<Vec<_>>();
        sound &= all;
        read.morphs.push(name);
        read.vectors.push(vectors);
    }
    (read, sound && r.remaining() == 0)
}

/// The keys of one morph (claim C4): one number by the time, as a track of an animation gives it. Nothing when the
/// file names no interpolator there, or one that does not read, which is then named.
fn channel(links: &mut Links<'_>, block: usize, interpolator: i32) -> Option<Channel<1>> {
    let Ok(there) = links.link(block, interpolator) else {
        links.leave_out(block, Why::Damaged);
        return None;
    };
    let block = there?;
    match movement(links, block) {
        Ok(Some(Movement::Number(channel))) => Some(channel),
        // One that gives more than one number, or one that does not read, is named: the weight of a morph is one.
        Ok(Some(_)) | Err(_) => {
            links.leave_out(block, Why::Damaged);
            None
        }
        // One of a kind that is not known is named by the reader of movements.
        Ok(None) => None,
    }
}
