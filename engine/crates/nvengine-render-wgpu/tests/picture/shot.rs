// SPDX-License-Identifier: GPL-3.0-only

//! The step with the small picture for a save.

use nvengine_render_wgpu::Shots;

use super::{HEIGHT, Shown, WIDTH};

/// The picture of the test is so small that the small one has the same size. So the two are the same, pixel by pixel. What draws may
/// round once more on the way.
pub fn is_what_was_seen(shown: &mut Shown) {
    let shots = |shown: &Shown| shown.app.world().resource::<Shots>().take();
    let _ = shown.picture();
    assert_eq!(shots(shown), None, "nobody asked for one");
    shown.app.world_mut().resource_mut::<Shots>().ask();
    let whole = shown.picture();
    let shot = shots(shown).expect("the card is through with it");
    assert_eq!(shot.size(), [WIDTH, HEIGHT]);
    let differ = |one: [u8; 4], other: [u8; 4]| {
        let mut parts = one.into_iter().zip(other).take(3);
        parts.any(|(one, other)| one.abs_diff(other) > 2)
    };
    let pixels = whole.pixels().zip(shot.pixels());
    let others = pixels.filter(|((_, one), other)| differ(*one, *other));
    assert_eq!(others.count(), 0);
    let _ = shown.picture();
    assert_eq!(shots(shown), None, "it was asked for once");
}
