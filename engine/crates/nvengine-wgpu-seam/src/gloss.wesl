// SPDX-License-Identifier: GPL-3.0-only
//
// How the gloss of the files becomes the shine of Bevy's `StandardMaterial`. The request `nif-surface-gloss` asks how the
// game does it, and its answer changes this file alone.

/// The `reflectance` of a surface with this gloss, from 0 to 1. A full gloss mirrors 4 of 100 parts of the light that comes
/// straight at it, as polished stone, glass and water do. Half of a gloss mirrors a quarter of that: most textures of the games
/// have a mean gloss of 0.05 to 0.3, and what shall shine is what is polished, wet or of metal, not every wall. Both are a choice
/// of this engine.
fn reflectance_of(gloss: f32) -> f32 {
    return reflectance_by_colour(vec3(gloss)).x;
}

/// The same for a spot of light with a colour, whose gloss differs by colour.
fn reflectance_by_colour(gloss: vec3<f32>) -> vec3<f32> {
    return 0.5 * gloss;
}

/// The `perceptual_roughness` of a surface whose spots of light have this exponent: 1 for an exponent of 0, and less for a
/// higher one, which makes a smaller spot. That it does is claim C27 of `specs/nif/surfaces.md`, a `[hypothesis]`. This curve
/// is the common one that gives the spot of Bevy the width of the one with the exponent.
fn roughness_of(exponent: f32) -> f32 {
    return sqrt(sqrt(2.0 / (exponent + 2.0)));
}
