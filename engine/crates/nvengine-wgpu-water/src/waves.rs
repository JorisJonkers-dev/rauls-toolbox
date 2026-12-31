// SPDX-License-Identifier: GPL-3.0-only

//! Where the waves are.
//!
//! It follows from the time of the scene alone, so the same time has the same waves. The time is counted here and not in the
//! shader, because after some hours its numbers would be too coarse for a wave of a few centimetres.

use std::time::Duration;

use nvengine_render::place::WaveState;

/// On each layer there are small waves that are so many times shorter. It is no whole number, so the two do not repeat together.
/// It is `SMALLER` in `water.wesl` too.
const SMALLER: f64 = 3.7;

/// Far away a layer has the same picture once more, so many times larger. It is `LARGER` in `water.wesl` too, and no whole number
/// either.
const LARGER: f64 = 2.618;

/// The numbers of `Wave` in `water.wesl`, in the same order.
pub fn numbers(wave: &WaveState, time: Duration) -> [[f32; 4]; 2] {
    let WaveState {
        direction,
        speed,
        scale,
        height,
    } = *wave;
    if scale <= 0.0 {
        // A picture without a size is seen nowhere.
        return [[1.0, 0.0, 0.0, 0.0], [0.0; 4]];
    }
    // How far a picture of this size has gone, without the whole pictures.
    let gone = |speed: f64, scale: f64| {
        let times = speed * time.as_secs_f64() / scale;
        #[allow(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
        let part = times.rem_euclid(1.0) as f32;
        part
    };
    let [speed, size] = [speed, scale].map(f64::from);
    // On deep water a wave is as fast as the root of its length.
    let slower = speed / SMALLER.sqrt();
    let faster = speed * LARGER.sqrt();
    [
        [direction.x, direction.y, scale.recip(), height],
        [
            gone(speed, size),
            gone(slower, size / SMALLER),
            gone(faster, size * LARGER),
            0.0,
        ],
    ]
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec2;

    use super::*;

    const WAVE: WaveState = WaveState {
        direction: Vec2::X,
        speed: 0.5,
        scale: 4.0,
        height: 0.1,
    };

    #[test]
    fn a_wave_goes_as_fast_as_its_speed_says() {
        let gone = |seconds: f64| numbers(&WAVE, Duration::from_secs_f64(seconds))[1][0];
        assert_eq!([gone(0.0), gone(2.0), gone(8.0)], [0.0, 0.25, 0.0]);
        assert_eq!(numbers(&WAVE, Duration::ZERO)[0], [1.0, 0.0, 0.25, 0.1]);
    }

    /// The step of a sixtieth of a second stays as long as it was, so nothing jerks.
    #[test]
    fn after_a_thousand_hours_the_waves_still_go_smoothly() {
        let later = Duration::from_hours(1000);
        let gone = |frame: u32| numbers(&WAVE, later + Duration::from_secs(1) * frame / 60)[1][0];
        let expected = 0.5 / 60.0 / 4.0;
        for frame in 0..60 {
            let step = gone(frame + 1) - gone(frame);
            assert!((step - expected).abs() < 1.0e-6, "{step}");
        }
    }

    #[test]
    fn a_wave_without_a_size_is_no_wave() {
        let none = WaveState { scale: 0.0, ..WAVE };
        let [first, second] = numbers(&none, Duration::from_secs(5));
        assert_eq!((first[3], second), (0.0, [0.0; 4]));
    }
}
