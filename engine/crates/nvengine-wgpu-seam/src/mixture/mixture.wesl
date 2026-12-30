// SPDX-License-Identifier: GPL-3.0-only
//
// What a thing that one sees through gives to the picture.
//
// While such things are drawn, the picture of a camera with `Hdr` has numbers and not light, and the graphics card mixes those. So smoke
// with an alpha of a tenth hides a tenth of the number behind it, as in the games. That those mix numbers is a `[hypothesis]`, claim
// C32 of `specs/nif/surfaces.md`. `mixture::draw` gives a pipeline the word BY_NUMBERS, and `turn.wesl` turns the picture before
// and after them.

import nvengine_wgpu_seam::numbers::to_number;

/// The colour that goes into the picture for this light. The alpha beside it stays as it is.
fn mixed(light: vec3<f32>) -> vec3<f32> {
    @if(BY_NUMBERS)
    return to_number(max(light, vec3(0.0)));
    @else
    return light;
}
