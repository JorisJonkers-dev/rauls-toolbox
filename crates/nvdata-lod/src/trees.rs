// SPDX-License-Identifier: MPL-2.0
// Ported-From: lodwright-rs/lodwright-lod
//! The lists of far trees: the `.dtl` block files and the list of kinds, `treetypes.lst`.
//!
//! The file layouts are translated from `Core/wbLOD.pas` of xEdit (MPL-2.0, revision
//! 081cd8672bd366306eaafbbc8771f3a72c6cea7a), and every layout fact was re-measured on tree LOD files of the owner's
//! install (rows `xedit-tree-lod-files`, `game-tree-lod-dtl`, `game-tree-lod-lst`).

use crate::Error;

/// Cells per tree block edge in the games with `.dtl` files.
pub const TREE_BLOCK_CELLS: i32 = 8;
/// Size of one `treetypes.lst` entry.
pub const TYPE_LEN: usize = 32;
/// Size of one tree reference in a `.dtl` file.
pub const TREE_LEN: usize = 32;

/// One entry of `treetypes.lst`: a billboard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreeType {
    /// The type index that `.dtl` groups refer to.
    pub index: u32,
    /// Billboard width in world units.
    pub width: f32,
    /// Billboard height in world units.
    pub height: f32,
    /// Atlas rectangle as fractions: left, top, right, bottom.
    pub uv: [f32; 4],
}

// source: xedit-tree-lod-files, game-tree-lod-lst
/// The bytes of a `treetypes.lst`: a count, then one 32-byte entry per type (index, width, height, four atlas
/// fractions and a zero).
#[must_use]
pub fn write_types(types: &[TreeType]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + types.len() * TYPE_LEN);
    out.extend_from_slice(&u32::try_from(types.len()).unwrap_or(u32::MAX).to_le_bytes());
    for t in types {
        out.extend_from_slice(&t.index.to_le_bytes());
        out.extend_from_slice(&t.width.to_le_bytes());
        out.extend_from_slice(&t.height.to_le_bytes());
        for v in t.uv {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&0_u32.to_le_bytes());
    }
    out
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn f32_at(b: &[u8], at: usize) -> f32 {
    f32::from_bits(u32_at(b, at))
}

// source: xedit-tree-lod-files, game-tree-lod-lst
/// Read a `treetypes.lst`.
///
/// # Errors
/// [`Error::Trees`] when the file is shorter than its count says. A file of no bytes at all is a list without kinds.
pub fn parse_types(bytes: &[u8]) -> Result<Vec<TreeType>, Error> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.len() < 4 {
        return Err(Error::Trees("a tree type list ends inside its count"));
    }
    let n = u32_at(bytes, 0) as usize;
    let end = n.checked_mul(TYPE_LEN).and_then(|v| v.checked_add(4));
    if end.is_none_or(|end| end > bytes.len()) {
        return Err(Error::Trees("a tree type list is shorter than its count"));
    }
    Ok((0..n)
        .map(|i| {
            let at = 4 + i * TYPE_LEN;
            TreeType {
                index: u32_at(bytes, at),
                width: f32_at(bytes, at + 4),
                height: f32_at(bytes, at + 8),
                uv: [
                    f32_at(bytes, at + 12),
                    f32_at(bytes, at + 16),
                    f32_at(bytes, at + 20),
                    f32_at(bytes, at + 24),
                ],
            }
        })
        .collect())
}

/// One tree in a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    /// World position.
    pub pos: [f32; 3],
    /// Rotation about the vertical axis in radians, 0 to 2 pi.
    pub rotation: f32,
    /// Scale.
    pub scale: f32,
    /// The reference's form id as the game's own files write it.
    pub reference: u32,
}

/// The trees of one block, grouped by type in the order the types first appear.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeBlock {
    /// Groups: the type index and its trees.
    pub groups: Vec<(u32, Vec<Tree>)>,
}

impl TreeBlock {
    /// Add a tree of `type_index`.
    pub fn push(&mut self, type_index: u32, tree: Tree) {
        if let Some(g) = self.groups.iter_mut().find(|g| g.0 == type_index) {
            g.1.push(tree);
        } else {
            self.groups.push((type_index, vec![tree]));
        }
    }

    /// Number of trees.
    #[must_use]
    pub fn len(&self) -> usize {
        self.groups.iter().map(|g| g.1.len()).sum()
    }

    /// No tree at all (the game still reads such a file: it overrides a block of an earlier archive).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|g| g.1.is_empty())
    }
}

/// A list of far trees as a file has it: its trees, and the bytes whose meaning nobody knows. So a list that was read is written
/// with the same bytes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TreeList {
    block: TreeBlock,
    /// The last eight bytes of each tree.
    ends: Vec<[u8; END]>,
    /// What is behind the last group: whole words of eight bytes, which the count of the groups does not cover.
    rest: Vec<u8>,
    /// Whether the file has no byte at all, not even a count.
    is_bare: bool,
}

/// The bytes of a tree that only [`TreeList`] keeps, and the length that the rest of a list is a multiple of.
const END: usize = 8;

impl TreeList {
    // source: xedit-tree-lod-files, game-tree-lod-dtl
    /// Reads a `.dtl` file. What is behind its groups is no tree of the list, also where it looks like one: in Fallout 3 it is
    /// the end of a longer list that was in the file before (`[observed]`, "Lists with a rest" in the README).
    ///
    /// # Errors
    /// [`Error::Trees`] when the file ends inside its count or a group, or when what is behind its groups is not a multiple of
    /// eight bytes. A file of no bytes at all is a block without trees.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.is_empty() {
            return Ok(Self {
                is_bare: true,
                ..Self::default()
            });
        }
        if bytes.len() < 4 {
            return Err(Error::Trees("a tree block ends inside its count"));
        }
        let mut at = 4;
        let mut list = Self::default();
        for _ in 0..u32_at(bytes, 0) {
            if at + 8 > bytes.len() {
                return Err(Error::Trees("a tree block ends inside a group header"));
            }
            let (index, n) = (u32_at(bytes, at), u32_at(bytes, at + 4) as usize);
            at += 8;
            let end = n.checked_mul(TREE_LEN).and_then(|v| v.checked_add(at));
            let Some(group) = end.and_then(|end| bytes.get(at..end)) else {
                return Err(Error::Trees("a tree block ends inside a group"));
            };
            at += group.len();
            let (trees, _) = group.as_chunks::<TREE_LEN>();
            list.ends
                .extend(trees.iter().filter_map(|tree| tree.last_chunk::<END>()));
            let trees = trees.iter().map(|tree| Tree {
                pos: [f32_at(tree, 0), f32_at(tree, 4), f32_at(tree, 8)],
                rotation: f32_at(tree, 12),
                scale: f32_at(tree, 16),
                reference: u32_at(tree, 20),
            });
            list.block.groups.push((index, trees.collect()));
        }
        let rest = bytes.get(at..).unwrap_or_default();
        if !rest.len().is_multiple_of(END) {
            return Err(Error::Trees("a tree block has a broken rest"));
        }
        list.rest = rest.to_vec();
        Ok(list)
    }

    /// The bytes of the file.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        if self.is_bare {
            return Vec::new();
        }
        let mut bytes = write(&self.block, self.ends.iter().copied());
        bytes.extend_from_slice(&self.rest);
        bytes
    }

    /// The trees.
    #[must_use]
    pub const fn block(&self) -> &TreeBlock {
        &self.block
    }

    /// How many bytes are behind the last group.
    #[must_use]
    pub const fn rest(&self) -> usize {
        self.rest.len()
    }
}

// source: xedit-tree-lod-files, game-tree-lod-dtl
/// The bytes of a `.dtl` block: the number of groups, then for each group its type index, its tree count and its
/// 32-byte trees (x, y, z, rotation, scale, reference, two zeros).
#[must_use]
pub fn write_block(block: &TreeBlock) -> Vec<u8> {
    write(block, std::iter::empty())
}

/// A tree without an end of its own has zeros there.
fn write(block: &TreeBlock, mut ends: impl Iterator<Item = [u8; END]>) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + block.len() * TREE_LEN + block.groups.len() * 8);
    out.extend_from_slice(
        &u32::try_from(block.groups.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for (index, trees) in &block.groups {
        out.extend_from_slice(&index.to_le_bytes());
        out.extend_from_slice(&u32::try_from(trees.len()).unwrap_or(u32::MAX).to_le_bytes());
        for t in trees {
            for v in [t.pos[0], t.pos[1], t.pos[2], t.rotation, t.scale] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(&t.reference.to_le_bytes());
            out.extend_from_slice(&ends.next().unwrap_or_default());
        }
    }
    out
}

/// Reads the trees of a `.dtl` block and nothing else of it.
///
/// # Errors
/// Those of [`TreeList::read`].
pub fn parse_block(bytes: &[u8]) -> Result<TreeBlock, Error> {
    TreeList::read(bytes).map(|list| list.block)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two groups with three trees, and other numbers than zero at the end of each.
    fn list() -> Vec<u8> {
        let tree = |x: f32| Tree {
            pos: [x, 2.0, 3.0],
            rotation: 1.0,
            scale: 1.5,
            reference: 7,
        };
        let mut block = TreeBlock::default();
        for (kind, x) in [(4, 1.0), (9, 2.0), (4, 3.0)] {
            block.push(kind, tree(x));
        }
        let ends = [[1; END], [2; END], [3; END]];
        write(&block, ends.into_iter())
    }

    #[test]
    fn every_type_is_read_where_it_is_written() {
        let types = [
            TreeType {
                index: 5,
                width: 100.0,
                height: 200.0,
                uv: [0.0, 0.25, 0.5, 1.0],
            },
            TreeType {
                index: 6,
                width: 9.0,
                height: 18.0,
                uv: [1.0, 0.75, 0.5, 0.25],
            },
            TreeType {
                index: 7,
                width: 3.5,
                height: 7.0,
                uv: [0.1, 0.2, 0.3, 0.4],
            },
        ];
        assert_eq!(parse_types(&write_types(&types)).unwrap(), types);
    }

    #[test]
    fn a_list_is_written_with_the_bytes_that_were_read() {
        let bytes = list();
        // What is left of a longer list: the end of one tree and a whole one.
        for rest in [0, 8, 40, 48] {
            let bytes = [&bytes[..], &bytes[bytes.len() - rest..]].concat();
            let list = TreeList::read(&bytes).unwrap();
            assert_eq!((list.block().len(), list.rest()), (3, rest));
            assert_eq!(parse_block(&bytes).as_ref(), Ok(list.block()));
            assert_eq!(list.to_bytes(), bytes);
        }
        for bytes in [&[][..], &[0; 4], &[0; 12]] {
            let list = TreeList::read(bytes).unwrap();
            assert!(list.block().is_empty());
            assert_eq!(list.to_bytes(), bytes);
        }
    }

    #[test]
    fn a_list_that_ends_too_soon_or_with_a_part_of_a_word_is_refused() {
        let bytes = list();
        for end in 1..bytes.len() {
            assert!(TreeList::read(&bytes[..end]).is_err(), "{end}");
        }
        let with_rest = [&bytes[..], &[5; 16]].concat();
        for end in bytes.len() + 1..with_rest.len() {
            let is_whole = end == bytes.len() + END;
            assert_eq!(TreeList::read(&with_rest[..end]).is_ok(), is_whole, "{end}");
        }
        // More groups than there are, and more trees than fit into the memory.
        for more in [[3, 0, 0, 0], [255; 4]] {
            assert!(TreeList::read(&[&more, &bytes[4..]].concat()).is_err());
        }
        let many = [&bytes[..8], &[255; 4], &bytes[12..]].concat();
        assert!(TreeList::read(&many).is_err());
    }
}
