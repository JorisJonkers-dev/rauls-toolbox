// SPDX-License-Identifier: GPL-3.0-only
//! A model that can move, as plain data: the tree of its nodes, its parts with the node that each hangs from, and the
//! skin of a part that bones move. A file that holds only a skeleton is one without parts.
//!
//! What is known of these blocks is in `specs/nif/skins-and-animations.md`, and the claims C1 to C13 and C38 here are
//! its claims. [`Model`](crate::model::Model) is for what stands still: it gives the parts in the space of the model.

mod skin;
mod write;

use std::collections::HashMap;

use crate::block::Body;
use crate::file::NifFile;
use crate::links::{Result, wrong};
use crate::model::{LeftOut, ModelPart, Shown, Transform, Walk, Why};
pub use skin::{BodyPart, Bone, Partition, Skin};

/// A model with its nodes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Figure {
    /// The nodes. Each comes after the one above it, and with all that is below it before the next one beside it.
    pub nodes: Vec<Node>,
    /// The parts, in the order of their nodes.
    pub parts: Vec<FigurePart>,
    /// The name of the bone of another figure from which this one hangs as a whole, when the file says one (claim C38).
    pub hangs_from: Option<String>,
    /// What the file has besides them, each block once, in the order in which it was come upon.
    pub left_out: Vec<LeftOut>,
}

/// A place that others hang from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Node {
    /// Its name, by which an animation finds it (claim C1). It can be empty.
    pub name: String,
    /// The number of the node above it in [`Figure::nodes`], or nothing for one at the top.
    pub parent: Option<usize>,
    /// From its space to that of the node above it.
    pub transform: Transform,
    /// Whether the file says not to show it, and all that is below it.
    pub hidden: bool,
}

/// One shape of a figure.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FigurePart {
    /// Its name. It can be empty.
    pub name: String,
    /// The number of the node that it hangs from, or nothing for one at the top.
    pub node: Option<usize>,
    /// What can be drawn of it. Its transform goes from its own space to that of its node, not to that of the model.
    pub part: ModelPart,
    /// Whether the file says not to show it, or a node above it.
    pub hidden: bool,
    /// The bones that move it, when it has any.
    pub skin: Option<Skin>,
}

impl Figure {
    /// Reads the figure of a file. Bytes behind the footer are ignored, as [`NifFile::read_ignoring_trailing_bytes`]
    /// does it.
    ///
    /// # Errors
    /// See [`Figure::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The figure of a file that was read.
    ///
    /// # Errors
    /// Those of [`Model::of`](crate::model::Model::of). [`ModelError::Block`](crate::model::ModelError::Block) also
    /// when a skin names a bone that is not in the tree, a weight belongs to a bone or a vertex that is not there, the
    /// two lists of bones differ in length, a triangle of a partition has a corner that is not there, or the skins of
    /// the file are larger than [`MAX_BYTES`](crate::MAX_BYTES).
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut walk = Walk::new(file)?;
        let mut figure = Self::default();
        let mut numbers = HashMap::new();
        // The next one is at the end.
        let mut waiting = Vec::new();
        for root in file.roots.iter().rev() {
            if let Some(block) = walk.links.link(0, *root)? {
                waiting.push(Next::top(block));
            }
        }
        figure.hangs_from = waiting
            .last()
            .and_then(|first| fastened(&walk, first.block));
        while let Some(next) = waiting.pop() {
            figure.visit(&mut walk, &next, &mut numbers, &mut waiting)?;
        }
        figure.find_bones(&numbers)?;
        figure.parts.sort_by_key(|part| part.node);
        figure.left_out = walk.links.left_out;
        Ok(figure)
    }

    /// From the space of each node to that of the figure, when each stands above the one before it as `moved` says. The
    /// pose of the file itself is `places(|_, node| node.transform)`.
    #[must_use]
    pub fn places(&self, moved: impl Fn(usize, &Node) -> Transform) -> Vec<Transform> {
        let mut places: Vec<Transform> = Vec::with_capacity(self.nodes.len());
        for (number, node) in self.nodes.iter().enumerate() {
            let above = node.parent.and_then(|parent| places.get(parent));
            let own = moved(number, node);
            places.push(above.map_or(own, |above| above.after(&own)));
        }
        places
    }

    fn visit(
        &mut self,
        walk: &mut Walk<'_>,
        next: &Next,
        numbers: &mut HashMap<usize, usize>,
        waiting: &mut Vec<Next>,
    ) -> Result<()> {
        let block = next.block;
        walk.enter(block)?;
        if let Some(node) = walk.node(block)? {
            let (outer, shown) = walk.whole(block, &node.av, &next.outer, next.shown)?;
            for property in &node.av.properties {
                walk.links.leave_out_link(block, *property, Why::Property)?;
            }
            if walk.billboard(block)?.is_some() {
                walk.links.leave_out(block, Why::Movement);
            }
            let own_hidden = walk.is_hidden(&node.av);
            let number = self.nodes.len();
            numbers.insert(block, number);
            self.nodes.push(Node {
                name: walk.links.text(block, node.av.net.name)?,
                parent: next.above,
                transform: Transform::of(&node.av),
                hidden: own_hidden,
            });
            for child in node.children.iter().rev() {
                if let Some(child) = walk.links.link(block, *child)? {
                    waiting.push(Next {
                        block: child,
                        above: Some(number),
                        outer,
                        shown,
                        hidden: next.hidden || own_hidden,
                    });
                }
            }
        } else if let Some(shape) = walk.shape(block)? {
            let (_, shown) = walk.whole(block, &shape.av, &next.outer, next.shown)?;
            let transform = Transform::of(&shape.av);
            let Some((mut part, broken)) = walk.part(block, &shape, transform)? else {
                return Ok(());
            };
            walk.show(block, &mut part, shown)?;
            let skin = match walk.links.link(block, shape.skin_instance)? {
                None => None,
                Some(skin) => {
                    let vertices = part.positions.len();
                    let Some(mut skin) = skin::read(&mut walk.links, skin, vertices)? else {
                        walk.links.leave_out(block, Why::Skin);
                        return Ok(());
                    };
                    skin.put_right(&mut walk.links, block, &broken, vertices)?;
                    Some(skin)
                }
            };
            self.parts.push(FigurePart {
                name: walk.links.text(block, shape.av.net.name)?,
                node: next.above,
                part,
                hidden: next.hidden || walk.is_hidden(&shape.av),
                skin,
            });
        } else {
            walk.links.leave_out(block, Why::Unknown);
        }
        Ok(())
    }

    /// Makes numbers of nodes from the numbers of blocks by which the skins name them: a bone can come after its shape.
    fn find_bones(&mut self, numbers: &HashMap<usize, usize>) -> Result<()> {
        let find = |block: &mut usize| -> Result<()> {
            *block = *numbers
                .get(block)
                .ok_or(wrong(*block, "is a bone of a skin and no node of the tree"))?;
            Ok(())
        };
        for skin in self.parts.iter_mut().filter_map(|part| part.skin.as_mut()) {
            skin.root.as_mut().map_or(Ok(()), find)?;
            for bone in &mut skin.bones {
                find(&mut bone.node)?;
            }
        }
        Ok(())
    }
}

/// The name of the text at the root of a file that says from which bone it hangs.
const FASTENED: &str = "Prn";

/// The text of this name at a node. One that is damaged says nothing: the model is as whole without it.
fn fastened(walk: &Walk<'_>, node: usize) -> Option<String> {
    let Body::Node(node) = walk.links.body(node) else {
        return None;
    };
    let mut extra = node.av.net.extra_data.iter();
    extra.find_map(|extra| {
        let block = usize::try_from(*extra).ok()?;
        let text = walk.links.named_text(block)?;
        (text.0 == FASTENED && !text.1.is_empty()).then_some(text.1)
    })
}

/// A block that waits for its turn.
struct Next {
    block: usize,
    above: Option<usize>,
    outer: Transform,
    shown: Shown,
    hidden: bool,
}

impl Next {
    fn top(block: usize) -> Self {
        Self {
            block,
            above: None,
            outer: Transform::default(),
            shown: None,
            hidden: false,
        }
    }
}

#[cfg(test)]
mod tests;
