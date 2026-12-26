// SPDX-License-Identifier: GPL-3.0-only

//! How far away lamps still give light.

use nvengine_settings::{SettingDef, SettingKey};

/// So many metres away a lamp is out, and with 0 none is ever out for being far away.
pub const DISTANCE: SettingKey<i64> = SettingKey::new("graphics.light-distance");

/// The part of the way on which a lamp gets darker before it is out.
const LAST: f32 = 0.2;

pub(super) fn defs() -> [SettingDef; 1] {
    [SettingDef::number(
        DISTANCE,
        "Light distance",
        "How far away lamps still light what is around them, in metres. A lamp gets darker on the last part of the \
         way and never goes out at once. With 0 every lamp gives light, however far it is.",
        0..=500,
        0,
    )]
}

/// How much light a lamp still gives whose light begins so many metres from the camera, from 0 to 1. `limit` is the setting.
///
/// It goes by the distance of each lamp alone, and never by how many there are. So no lamp goes out because another one came
/// near.
#[must_use]
pub fn share(limit: f32, away: f32) -> f32 {
    if limit <= 0.0 {
        return 1.0;
    }
    ((limit - away) / (limit * LAST)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_lamp_gets_darker_before_it_is_out() {
        let shares = [0.0, 80.0, 90.0, 100.0, 200.0].map(|away| share(100.0, away));
        assert_eq!(shares, [1.0, 1.0, 0.5, 0.0, 0.0]);
        assert_eq!(share(0.0, 1e6), 1.0);
    }
}
