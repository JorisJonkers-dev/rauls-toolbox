// SPDX-License-Identifier: GPL-3.0-only
//
// How the fog of a place grows. The request `fog-curve` asks for it, and its answer changes this file alone.

/// How much of the fog is before what is so many metres away, from 0 to 1.
///
/// That the share grows along a line from `near` to `far` and then with the power of the record is a `[hypothesis]`. With a
/// power of 1 it is the line itself. The distance is the one from the camera, so nothing changes when the camera turns.
fn fog_curve(away: f32, near: f32, far: f32, power: f32) -> f32 {
    return pow(saturate((away - near) / max(far - near, 1e-6)), power);
}
