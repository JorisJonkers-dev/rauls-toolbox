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

// source: xedit-tree-lod-files, game-tree-lod-dtl
/// The bytes of a `.dtl` block: the number of groups, then for each group its type index, its tree count and its
/// 32-byte trees (x, y, z, rotation, scale, reference, two zeros).
#[must_use]
pub fn write_block(block: &TreeBlock) -> Vec<u8> {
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
            out.extend_from_slice(&[0_u8; 8]);
        }
    }
    out
}

// source: xedit-tree-lod-files, game-tree-lod-dtl
/// Read a `.dtl` block.
///
/// # Errors
/// [`Error::Trees`] when the file ends inside its count or a group, or has bytes left over. A file of no bytes at all is a
/// block without trees.
pub fn parse_block(bytes: &[u8]) -> Result<TreeBlock, Error> {
    if bytes.is_empty() {
        return Ok(TreeBlock::default());
    }
    if bytes.len() < 4 {
        return Err(Error::Trees("a tree block ends inside its count"));
    }
    let groups = u32_at(bytes, 0) as usize;
    let mut at = 4;
    let mut block = TreeBlock::default();
    for _ in 0..groups {
        if at + 8 > bytes.len() {
            return Err(Error::Trees("a tree block ends inside a group header"));
        }
        let (index, n) = (u32_at(bytes, at), u32_at(bytes, at + 4) as usize);
        at += 8;
        let end = n.checked_mul(TREE_LEN).and_then(|v| v.checked_add(at));
        if end.is_none_or(|end| end > bytes.len()) {
            return Err(Error::Trees("a tree block ends inside a group"));
        }
        let trees = (0..n)
            .map(|i| {
                let a = at + i * TREE_LEN;
                Tree {
                    pos: [f32_at(bytes, a), f32_at(bytes, a + 4), f32_at(bytes, a + 8)],
                    rotation: f32_at(bytes, a + 12),
                    scale: f32_at(bytes, a + 16),
                    reference: u32_at(bytes, a + 20),
                }
            })
            .collect();
        at += n * TREE_LEN;
        block.groups.push((index, trees));
    }
    if at != bytes.len() {
        return Err(Error::Trees("a tree block has bytes after its groups"));
    }
    Ok(block)
}
