// SPDX-License-Identifier: GPL-3.0-only
//
// How the picture of the normals has them.

/// A normal as the picture has it. A material with a shader of its own for the pixels before the picture writes this.
fn to_picture(normal: vec3<f32>) -> vec4<f32> {
    return vec4(normalize(normal) * 0.5 + 0.5, 1.0);
}

/// The normal in the world of what a pixel shows, one long. It is nothing where nothing is but the sky.
fn from_picture(stored: vec4<f32>) -> vec3<f32> {
    // No normal is stored as black, which is what the picture has before anything is drawn.
    let normal = stored.xyz * 2.0 - 1.0;
    return select(vec3(0.0), normalize(normal), any(stored.xyz > vec3(0.0)));
}
