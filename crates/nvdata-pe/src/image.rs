// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Synthetic PE images that hold a version resource, for tests and for the one caller that wraps a validated version
//! block in a minimal image (`loot-api`, which hands that image to `loot-condition-interpreter`). No game files are
//! needed.

/// A synthetic PE32 image whose only content is a version resource, for tests.
#[derive(Debug, Clone)]
pub struct PeSpec {
    /// The version block (`VS_VERSIONINFO`), see [`version_block_bytes`].
    pub block: Vec<u8>,
    /// Value of `NumberOfRvaAndSizes`.
    pub directories: u32,
    /// Size written in the resource data directory, `None` for the real size.
    pub directory_size: Option<u32>,
    /// Size written in the version data entry, `None` for the length of `block`.
    pub leaf_size: Option<u32>,
    /// File offset of the `PE` signature (at least `0x40`).
    pub pe_offset: usize,
    /// Bytes in the section before the resource directory, so that the directory does not start its section.
    pub lead: usize,
}

impl PeSpec {
    /// A well-formed image with the given file version and `ProductVersion` string.
    #[must_use]
    pub fn new(file: [u16; 4], product: &str) -> Self {
        Self::with_block(version_block_bytes(file, product))
    }

    /// A well-formed image around a version block.
    #[must_use]
    pub fn with_block(block: Vec<u8>) -> Self {
        Self {
            block,
            directories: 16,
            directory_size: None,
            leaf_size: None,
            pe_offset: 0x40,
            lead: 0,
        }
    }

    /// The bytes of the image.
    ///
    /// # Panics
    /// When the block is larger than a `u32` (a test input that big is a mistake).
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let tree = resource_tree(&self.block, self.leaf_size, self.lead);
        let small = |n: usize| u32::try_from(n).expect("small");
        let pe = self.pe_offset;
        let optional = pe + 24;
        let section = optional + 224;
        let raw_at = (section + 40).next_multiple_of(0x200);
        let mut image = vec![0u8; raw_at];
        image[..2].copy_from_slice(b"MZ");
        image[0x3C..0x40].copy_from_slice(&small(pe).to_le_bytes());
        image[pe..pe + 4].copy_from_slice(b"PE\0\0");
        image[pe + 4..pe + 6].copy_from_slice(&0x14Cu16.to_le_bytes()); // machine
        image[pe + 6..pe + 8].copy_from_slice(&1u16.to_le_bytes()); // sections
        image[pe + 20..pe + 22].copy_from_slice(&224u16.to_le_bytes()); // optional header size
        image[optional..optional + 2].copy_from_slice(&0x10Bu16.to_le_bytes());
        image[optional + 92..optional + 96].copy_from_slice(&self.directories.to_le_bytes());
        let resource_dir = optional + 96 + 16;
        image[resource_dir..resource_dir + 4]
            .copy_from_slice(&small(0x1000 + self.lead).to_le_bytes());
        let size = self.directory_size.unwrap_or(small(tree.len()));
        image[resource_dir + 4..resource_dir + 8].copy_from_slice(&size.to_le_bytes());
        image[section..section + 6].copy_from_slice(b".rsrc\0");
        let raw = small(self.lead + tree.len());
        image[section + 8..section + 12].copy_from_slice(&raw.to_le_bytes());
        image[section + 12..section + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        image[section + 16..section + 20].copy_from_slice(&raw.to_le_bytes());
        image[section + 20..section + 24].copy_from_slice(&small(raw_at).to_le_bytes());
        image.resize(raw_at + self.lead, 0);
        image.extend_from_slice(&tree);
        image
    }
}

fn resource_tree(block: &[u8], leaf_size: Option<u32>, lead: usize) -> Vec<u8> {
    fn directory(out: &mut Vec<u8>, id: u32, target: u32) {
        out.extend_from_slice(&[0; 12]);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&target.to_le_bytes());
    }
    let mut tree = Vec::new();
    directory(&mut tree, 16, 0x8000_0018); // root: RT_VERSION -> table at 0x18
    directory(&mut tree, 1, 0x8000_0030); // names: 1 -> table at 0x30
    directory(&mut tree, 0x409, 0x48); // languages: 0x409 -> data entry at 0x48
    let size = leaf_size.unwrap_or(u32::try_from(block.len()).expect("small"));
    let rva = u32::try_from(0x1000 + lead + 0x58).expect("small");
    tree.extend_from_slice(&rva.to_le_bytes()); // data RVA
    tree.extend_from_slice(&size.to_le_bytes());
    tree.extend_from_slice(&[0; 8]); // code page, reserved
    tree.extend_from_slice(block);
    tree
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn pad4(bytes: &mut Vec<u8>) {
    while !bytes.len().is_multiple_of(4) {
        bytes.push(0);
    }
}

fn node(key: &str, value_length: u16, kind: u16, value: &[u8], children: &[u8]) -> Vec<u8> {
    let mut out = vec![0, 0];
    out.extend_from_slice(&value_length.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&utf16(key));
    pad4(&mut out);
    out.extend_from_slice(value);
    pad4(&mut out);
    out.extend_from_slice(children);
    let length = u16::try_from(out.len()).expect("small block");
    out[..2].copy_from_slice(&length.to_le_bytes());
    out
}

/// A `VS_VERSIONINFO` block with `file` (major, minor, patch, build) as the fixed file version and a
/// `StringFileInfo` holding `ProductVersion`.
///
/// # Panics
/// When `product` is longer than a version block can hold.
#[must_use]
pub fn version_block_bytes(file: [u16; 4], product: &str) -> Vec<u8> {
    let mut fixed = Vec::new();
    fixed.extend_from_slice(&0xFEEF_04BDu32.to_le_bytes());
    fixed.extend_from_slice(&0x0001_0000u32.to_le_bytes());
    fixed.extend_from_slice(&((u32::from(file[0]) << 16) | u32::from(file[1])).to_le_bytes());
    fixed.extend_from_slice(&((u32::from(file[2]) << 16) | u32::from(file[3])).to_le_bytes());
    fixed.resize(52, 0);
    let value = utf16(product);
    let wide_chars = u16::try_from(value.len() / 2).expect("short");
    let string = node("ProductVersion", wide_chars, 1, &value, &[]);
    let table = node("040904b0", 0, 1, &[], &string);
    let info = node("StringFileInfo", 0, 1, &[], &table);
    node("VS_VERSION_INFO", 52, 0, &fixed, &info)
}
