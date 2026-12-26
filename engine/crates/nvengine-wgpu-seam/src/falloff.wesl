// SPDX-License-Identifier: GPL-3.0-only
//
// How the light of a lamp gets less on its way. The request `lamp-falloff` asks for it, and its answer changes this file
// alone.

/// The part of its light that is left so many metres from the lamp, from 1 at its place to 0 at its radius and past it.
///
/// That it is this curve is a `[hypothesis]`: claim C15 of `specs/light/rooms-and-lamps.md`.
fn lamp_falloff(away: f32, radius: f32, exponent: f32) -> f32 {
    return 1.0 - pow(saturate(away / radius), exponent);
}
