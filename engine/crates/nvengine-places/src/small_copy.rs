// SPDX-License-Identifier: GPL-3.0-only

//! What a whole picture is like, from a small copy of it in the same file.

use nvdata_dds::{Image, Texture};
use nvengine_assets::AssetSource;

/// A small copy has the same middle as the large picture, so none is looked at that is larger than this.
const ENOUGH: u32 = 64;

/// The first copy of this picture that is small enough, or the smallest that there is. Nothing for a file that is missing or cannot be
/// read. It reads the disk, so a thread does it.
pub fn small_copy(source: &AssetSource, path: &str) -> Option<Image> {
    let bytes = source.open(path).ok()?;
    let mut levels = Texture::read(&bytes).ok()?.decode(0).ok()?;
    let is_small = |level: &Image| level.width().max(level.height()) <= ENOUGH;
    let small = levels.iter().position(is_small);
    let small = small.or(levels.len().checked_sub(1))?;
    Some(levels.swap_remove(small))
}
