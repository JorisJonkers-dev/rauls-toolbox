// SPDX-License-Identifier: GPL-3.0-only

//! In how large blocks this engine takes memory of the graphics card.
//!
//! What the processor writes for the card lies in memory that both see. Without resizable BAR that is a window of 256 MiB for all
//! programs together, and when it is full the driver moves memory at every hand-over of a frame, which makes a frame six times as
//! long. What the last frames handed over took 1.4 MiB, but wgpu takes the memory for it in blocks of 64 and 128 MiB when nobody
//! says something else, and it keeps the last one.

use bevy::render::RenderPlugin;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use wgpu::MemoryHints;

const MIB: u64 = 1 << 20;
/// The first block for what only the card sees. That for what the processor writes has half of it, and wgpu has no words to say one
/// without the other.
const FIRST: u64 = 32 * MIB;
/// Each block has twice as much as the one before it, up to this. Many small ones would make each frame longer to hand over.
const LARGEST: u64 = 256 * MIB;

/// The renderer of Bevy with these blocks.
pub fn renderer() -> RenderPlugin {
    renderer_with(crate::adapter::settings())
}

/// The renderer of Bevy with these blocks and these settings of the card.
#[must_use]
pub fn renderer_with(base: WgpuSettings) -> RenderPlugin {
    let memory_hints = MemoryHints::Manual {
        suballocated_device_memory_block_size: FIRST..LARGEST,
    };
    let settings = WgpuSettings {
        memory_hints,
        ..base
    };
    RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(settings)),
        ..RenderPlugin::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_block_that_the_processor_writes_is_a_small_part_of_what_it_sees() {
        let RenderCreation::Automatic(settings) = renderer().render_creation else {
            panic!("Bevy chooses the card");
        };
        let MemoryHints::Manual {
            suballocated_device_memory_block_size: blocks,
        } = settings.memory_hints
        else {
            panic!("the sizes are our own");
        };
        // wgpu takes half of it for what the processor writes, and a multiple of 4 MiB.
        let first = blocks.start / 2;
        assert_eq!((first, first % (4 * MIB)), (16 * MIB, 0));
        assert_eq!(blocks.end, 256 * MIB);
    }
}
