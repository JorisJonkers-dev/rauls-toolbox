// SPDX-License-Identifier: GPL-3.0-only
//
// How much of the sun is seen. `count.wesl` works it out before anything of the scene has a colour. Who draws what the sun does to an
// eye has it among its bindings, as `SunBuffer` in `mod.rs` says:
//
//     @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> sun: Seen;

struct Seen {
    /// How much of the disc nothing hides, from 0 to 1.
    share: f32,
    /// How much of the glare is left, from 0 to 1. It is 0 when nothing of the disc is seen.
    glare: f32,
}
