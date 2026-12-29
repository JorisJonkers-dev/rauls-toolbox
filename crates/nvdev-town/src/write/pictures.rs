// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of the surfaces. Each different order is made once, however many pieces have it.

use std::collections::BTreeMap;
use std::thread;

use crate::kit::Surface;

/// The orders that were asked for, by the names of their files.
#[derive(Debug, Default)]
pub(super) struct Pictures(BTreeMap<String, Surface>);

impl Pictures {
    /// The paths of the colours and of the bumps with the shine. Two wears that nobody can tell apart are one.
    pub(super) fn of(&mut self, surface: &Surface) -> [String; 2] {
        let facts = surface.kind.facts();
        let [red, green, blue] = surface.colour.unwrap_or(facts.colour);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a wear is from 0 to 1"
        )]
        let wear = (surface.wear.clamp(0.0, 1.0) * 20.0).round() as u8 * 5;
        let name = format!(
            "{}_{wear}_{}_{red:02x}{green:02x}{blue:02x}",
            facts.name, surface.seed
        );
        let paths = ["", "_n"].map(|end| format!(r"textures\town\{name}{end}.dds"));
        let wear = f32::from(wear) / 100.0;
        self.0.entry(name).or_insert(Surface { wear, ..*surface });
        paths
    }

    /// How many there are.
    pub(super) fn count(&self) -> usize {
        self.0.len()
    }

    /// Makes them, each with so many pixels along its longer side: the path and the bytes of each file, in the order of the
    /// paths.
    pub(super) fn files(&self, pixels: u32) -> Vec<(String, Vec<u8>)> {
        let all: Vec<_> = self.0.iter().collect();
        // Every processor makes some, and the order stays.
        let hands = thread::available_parallelism().map_or(1, usize::from);
        let each = all.len().div_ceil(hands).max(1);
        thread::scope(|scope| {
            let parts = all.chunks(each).map(|some| {
                scope.spawn(move || {
                    let made = some.iter().flat_map(|(name, surface)| {
                        let pictures = surface.order(pixels).make();
                        [("", pictures.colour_file()), ("_n", pictures.bumps_file())]
                            .map(|(end, bytes)| (format!(r"textures\town\{name}{end}.dds"), bytes))
                    });
                    made.collect::<Vec<_>>()
                })
            });
            let parts: Vec<_> = parts.collect();
            let parts = parts.into_iter();
            parts
                .flat_map(|part| part.join().expect("a material is made without a panic"))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Material, State};

    #[test]
    fn the_same_order_is_made_once_and_another_seed_is_another_picture() {
        let mut pictures = Pictures::default();
        let brick = Surface::new(Material::Brick, State::Worn).colour([0x92, 0x52, 0x3e]);
        let first = pictures.of(&brick);
        assert_eq!(
            first,
            [
                r"textures\town\brick_40_1_92523e.dds",
                r"textures\town\brick_40_1_92523e_n.dds"
            ]
        );
        assert_eq!(
            pictures.of(&Surface {
                wear: 0.41,
                ..brick
            }),
            first
        );
        assert_ne!(pictures.of(&brick.seed(2)), first);
        assert_eq!(pictures.count(), 2);
        let files = pictures.files(16);
        assert_eq!(files.len(), 4);
        assert_eq!([&files[0].0, &files[1].0], [&first[0], &first[1]]);
        for (path, bytes) in files {
            assert_eq!(&bytes[..4], b"DDS ", "{path}");
        }
    }
}
