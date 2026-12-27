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

/// How high the fog goes, in metres, as far as the sky behind it is concerned.
///
/// The files say nothing of it. What stands out of the ground by less than half of this has at least as much fog before the sky
/// behind it as before itself, up to 17 degrees above the horizon. So a far hill of the night is never lighter than the sky.
const HEIGHT: f32 = 150.0;

/// How much of the fog is before the sky in one direction, from 0 to 1. `up` is the sine of its angle with the horizon.
///
/// Low down one looks a long way through the fog, and in the last degrees above the horizon it hides the sky. A thin one leaves the
/// sky straight up as it is, and a thick one goes up all the way. Where the sky begins to show there is no edge. All of this
/// is a choice of this engine: a file has a fog by the distance, and the sky has none.
fn fog_of_sky(up: f32, near: f32, far: f32, power: f32) -> f32 {
    let height = min(abs(up), 1.0);
    let there = fog_curve(HEIGHT / max(height, 1e-4), near, far, power);
    // This is never less, and it comes to 1 without a corner, which one would see as a line in the sky.
    let share = there + there * there * there * (1.0 - there);
    return share * mix(1.0 - height, 1.0, share);
}

/// The same for a sky that is brighter than the fog, such as that of the evening.
///
/// It goes down to the dark fog over many degrees, as through a layer of even fog, or a dark bank with an edge would lie on the
/// horizon.
fn fog_of_bright_sky(up: f32, near: f32, far: f32, power: f32) -> f32 {
    // How much there is straight up. A fog that begins far away closes the horizon too.
    let over = clamp(fog_curve(HEIGHT, near, far, power), 0.05, 0.9999);
    return 1.0 - pow(1.0 - over, 1.0 / clamp(abs(up), 1e-4, 1.0));
}
