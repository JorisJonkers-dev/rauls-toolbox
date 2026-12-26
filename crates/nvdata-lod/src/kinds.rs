// SPDX-License-Identifier: GPL-3.0-only
//! The far trees of a block, each with the picture and the size of its kind.

use std::collections::BTreeMap;

use crate::Error;
use crate::trees::{TreeBlock, TreeType, parse_types};

/// The kinds of far trees, by the number that the lists of trees name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TreeKinds(BTreeMap<u32, TreeType>);

/// A far tree, ready to be shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarTree {
    /// Its place, in the axes and the unit of a plugin.
    pub pos: [f32; 3],
    /// How wide its picture is, with the scale of the tree.
    pub width: f32,
    /// How high its picture is, with the scale of the tree.
    pub height: f32,
    /// The part of the shared picture that shows its kind: left, top, right, bottom, from 0 to 1.
    pub uv: [f32; 4],
    /// The placed tree for which it stands, as the file has its id.
    pub reference: u32,
}

/// The far trees of a block.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FarTrees {
    /// The trees, in the order of the file.
    pub trees: Vec<FarTree>,
    /// How many are left out, because the list of kinds lacks theirs or a number of them is none.
    pub left_out: usize,
}

impl TreeKinds {
    /// The kinds of a `treetypes.lst`. Of two with one number the first counts.
    ///
    /// # Errors
    /// [`Error::Trees`] when the file is shorter than its count says.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        let mut kinds = BTreeMap::new();
        for kind in parse_types(bytes)? {
            kinds.entry(kind.index).or_insert(kind);
        }
        Ok(Self(kinds))
    }

    /// How many kinds there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The trees of a block, each with what its kind says.
    #[must_use]
    pub fn trees(&self, block: &TreeBlock) -> FarTrees {
        let mut all = FarTrees::default();
        for (index, trees) in &block.groups {
            let kind = self.0.get(index);
            for tree in trees {
                let shown = kind.map(|kind| FarTree {
                    pos: tree.pos,
                    width: kind.width * tree.scale,
                    height: kind.height * tree.scale,
                    uv: kind.uv,
                    reference: tree.reference,
                });
                match shown.filter(FarTree::is_sound) {
                    Some(tree) => all.trees.push(tree),
                    None => all.left_out += 1,
                }
            }
        }
        all
    }
}

impl FarTree {
    fn is_sound(&self) -> bool {
        let [left, top, right, bottom] = self.uv;
        let places = [self.pos.as_slice(), &self.uv].concat();
        places.iter().all(|number| number.is_finite())
            && [self.width, self.height]
                .iter()
                .all(|size| size.is_finite() && *size > 0.0)
            && left < right
            && top < bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trees::{Tree, parse_block, write_block, write_types};

    fn kind(index: u32, width: f32) -> TreeType {
        TreeType {
            index,
            width,
            height: 2.0 * width,
            uv: [0.0, 0.25, 0.5, 1.0],
        }
    }

    fn tree(x: f32, scale: f32) -> Tree {
        Tree {
            pos: [x, 2.0, 3.0],
            rotation: 1.0,
            scale,
            reference: 7,
        }
    }

    #[test]
    fn a_tree_has_the_size_of_its_kind_and_its_own() {
        let kinds = TreeKinds::read(&write_types(&[kind(5, 100.0), kind(5, 9.0)])).unwrap();
        assert_eq!((kinds.len(), kinds.is_empty()), (1, false));
        let mut block = TreeBlock::default();
        block.push(5, tree(1.0, 1.5));
        // Nobody has the kind 6, and the others have no place, no size or a number that is none.
        block.push(6, tree(1.0, 1.0));
        block.push(5, tree(f32::NAN, 1.0));
        block.push(5, tree(1.0, 0.0));
        block.push(5, tree(1.0, f32::INFINITY));
        let block = parse_block(&write_block(&block)).unwrap();
        let expected = FarTree {
            pos: [1.0, 2.0, 3.0],
            width: 150.0,
            height: 300.0,
            uv: [0.0, 0.25, 0.5, 1.0],
            reference: 7,
        };
        let expected = FarTrees {
            trees: vec![expected],
            left_out: 4,
        };
        assert_eq!(kinds.trees(&block), expected);
    }

    #[test]
    fn a_kind_without_a_piece_of_the_picture_shows_no_tree() {
        let uv = [0.5, 0.0, 0.5, 1.0];
        let flat = TreeType {
            uv,
            ..kind(1, 10.0)
        };
        let kinds = TreeKinds::read(&write_types(&[flat])).unwrap();
        let mut block = TreeBlock::default();
        block.push(1, tree(0.0, 1.0));
        assert_eq!(kinds.trees(&block).left_out, 1);
        assert!(TreeKinds::read(&[1, 0, 0, 0]).is_err());
        assert!(TreeKinds::read(&[]).unwrap().is_empty());
    }
}
