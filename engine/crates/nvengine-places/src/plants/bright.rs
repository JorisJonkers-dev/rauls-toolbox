// SPDX-License-Identifier: GPL-3.0-only

//! How much brighter the leaves of a tree are than the picture of the whole tree.
//!
//! The tree program drew the picture of the whole tree in a light of its own, with the shadows of the leaves on each other. So it is
//! darker than the leaves, which the game draws near the player: `[observed]` 1.5 to 4.9 times for the twelve kinds of tree of both
//! games, as linear light, by this file over the pictures in the archives on 2026-12-27. The scene gives the tree its light again, so
//! without a correction every tree would stand in the shadow twice.

use nvdata_dds::{Image, Texture};
use nvengine_assets::AssetSource;

/// So much of the light on a leaf is that on the whole crown, because leaves shade each other. A choice of this engine.
const IN_CROWN: f32 = 0.8;
/// No picture is made more than so many times as bright. The darkest one of both games needs 3.9 times. Beyond that nothing but the
/// noise of its blocks would be seen, which already shows in that one from close by.
const MOST: f32 = 4.0;
/// A small copy of a picture has the same brightness as the large one, so none is looked at that is larger than this.
const ENOUGH: u32 = 64;

/// By what the picture of a whole tree has to be multiplied. It reads the disk, so a thread does it. A tree with a file that is missing
/// or cannot be read stays as it is.
pub fn brightness(source: &AssetSource, tree: &str, leaves: &str) -> f32 {
    let of = |path: &str| {
        let bytes = source.open(path).ok()?;
        let levels = Texture::read(&bytes).ok()?.decode(0).ok()?;
        let is_small = |level: &&Image| level.width().max(level.height()) <= ENOUGH;
        middle(levels.iter().find(is_small).or(levels.last())?)
    };
    match (of(tree), of(leaves)) {
        (Some(tree), Some(leaves)) => (IN_CROWN * leaves / tree.max(1e-4)).clamp(1.0, MOST),
        _ => 1.0,
    }
}

/// The brightness of what is no hole, as linear light.
fn middle(image: &Image) -> Option<f32> {
    let (mut sum, mut count) = (0.0_f32, 0.0_f32);
    for [red, green, blue, alpha] in image.rgba().as_chunks::<4>().0 {
        if *alpha < 128 {
            continue;
        }
        let [red, green, blue] =
            [red, green, blue].map(|part| (f32::from(*part) / 255.0).powf(2.2));
        sum += 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        count += 1.0;
    }
    (count > 0.0).then(|| sum / count)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvdata_testkit::dds::{Layout, masked_file};
    use nvdata_testkit::modfolder::ModFolder;
    use nvengine_assets::Layers;

    use super::*;

    #[test]
    fn a_tree_gets_the_brightness_of_its_leaves_and_never_less_than_its_own() {
        // The left half is grey and the right half a white hole.
        let picture = |grey: u32| {
            masked_file(128, 8, 8, &Layout::ARGB8888, move |level, x, _| {
                let is_hole = x << level >= 64;
                if is_hole {
                    0x00ff_ffff
                } else {
                    0xff00_0000 | grey << 16 | grey << 8 | grey
                }
            })
        };
        let folder = TempDir::new("bright");
        let game = ModFolder::new(folder.path().join("Data"))
            .file("textures/dark.dds", &picture(60))
            .file("textures/leaves.dds", &picture(90))
            .file("textures/white.dds", &picture(250))
            .file("textures/broken.dds", b"no picture");
        let source = AssetSource::mount(&Layers {
            folders: vec![("Game".to_owned(), game.write())],
            ..Layers::default()
        });
        let of = |tree: &str, leaves: &str| {
            let path = |name: &str| format!("textures\\{name}.dds");
            brightness(&source, &path(tree), &path(leaves))
        };
        let expected = 0.8 * 1.5_f32.powf(2.2);
        assert!((of("dark", "leaves") - expected).abs() < 0.01);
        for (tree, leaves, expected) in [
            ("leaves", "dark", 1.0),
            ("dark", "white", MOST),
            ("dark", "broken", 1.0),
            ("nobody", "leaves", 1.0),
        ] {
            assert_eq!(
                of(tree, leaves).to_bits(),
                expected.to_bits(),
                "{tree} {leaves}"
            );
        }
    }
}
