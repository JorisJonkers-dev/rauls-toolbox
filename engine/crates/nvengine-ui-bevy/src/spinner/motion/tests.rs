// SPDX-License-Identifier: GPL-3.0-only

use super::*;

const SIXTIETH: Duration = Duration::from_nanos(16_666_667);

/// A spinner after so many pictures that were on the screen for so long each.
fn after(spinner: Spinner, pictures: u32, each: Duration, share: f32) -> Motion {
    let mut motion = Motion::new(spinner, 7);
    for _ in 0..pictures {
        motion.step(each, share, false);
    }
    motion
}

fn near(one: f32, other: f32, by: f32) -> bool {
    // An angle that is a whole turn on is the same one.
    let off = (one - other).rem_euclid(TAU);
    off.min(TAU - off) <= by
}

fn is_other(one: f32, other: f32) -> bool {
    (one - other).abs() > 1e-5
}

#[test]
fn it_moves_with_the_time_of_the_screen_alone() {
    for (word, spinner) in Spinner::ALL {
        let slow = after(spinner, 60, Duration::from_millis(40), 0.5).pose();
        let fast = after(spinner, 480, Duration::from_millis(5), 0.5).pose();
        for (one, other) in [
            (slow.state[0], fast.state[0]),
            (slow.more[0][0], fast.more[0][0]),
        ] {
            assert!(near(one, other, 0.08), "{word}: {one} and {other}");
        }
        // Something of it moved, whatever it is.
        let start = after(spinner, 1, SIXTIETH, 0.5).pose();
        assert!(
            is_other(start.state[0], slow.state[0]) || start.more != slow.more,
            "{word}"
        );
    }
}

#[test]
fn a_late_picture_moves_the_wheel_on_by_a_little_and_never_makes_it_jump() {
    let mut wheel = after(Spinner::Wheel, 90, SIXTIETH, 0.5);
    let usual = {
        let before = wheel.turn;
        wheel.step(SIXTIETH, 0.5, false);
        (wheel.turn - before).rem_euclid(TAU)
    };
    for late in [200, 900, 60_000] {
        let before = wheel.turn;
        wheel.step(Duration::from_millis(late), 0.5, false);
        let moved = (wheel.turn - before).rem_euclid(TAU);
        // Three usual steps, which is less than half a pocket, and the picture after it goes on as before.
        assert!(
            moved < 3.3 * usual && moved < 0.5 * TAU / 37.0,
            "{late}: {moved}"
        );
        let before = wheel.turn;
        wheel.step(SIXTIETH, 0.5, false);
        let next = (wheel.turn - before).rem_euclid(TAU);
        assert!((next - usual).abs() < 0.3 * usual, "{next} after {usual}");
        // Nor is the picture after it blurred as if the wheel had raced.
        assert!(wheel.pose().state[1] <= fast(Spinner::Wheel) * OPEN * 0.0167 + 1e-4);
    }
}

#[test]
fn with_less_motion_it_stands_still_and_only_its_light_changes() {
    for (word, spinner) in Spinner::ALL {
        let mut motion = Motion::new(spinner, 7);
        motion.step(SIXTIETH, 0.5, true);
        let first = motion.pose();
        for _ in 0..90 {
            motion.step(SIXTIETH, 0.5, true);
        }
        let later = motion.pose();
        assert_eq!(first.state[..2], later.state[..2], "{word}");
        assert!(is_other(first.state[3], later.state[3]), "{word}");
        assert_eq!(later.state[1], 0.0, "{word}");
        // The wire of a valve and the light behind the sign are light.
        if !matches!(
            spinner,
            Spinner::Radiation | Spinner::Valve | Spinner::Geiger
        ) {
            assert_eq!(first.more, later.more, "{word}");
        }
    }
    let mut wheel = Motion::new(Spinner::Wheel, 7);
    wheel.step(SIXTIETH, 0.5, true);
    assert_eq!(wheel.ball.pocket(), Some(0));
}

#[test]
fn the_ball_lies_in_a_pocket_when_everything_is_loaded() {
    // Whenever loading ends: while it runs, falls, rattles, lies or is thrown again.
    for tenths in 0..90_u64 {
        let mut wheel = Motion::new(Spinner::Wheel, tenths * 31 + 5);
        for _ in 0..tenths * 6 {
            wheel.step(SIXTIETH, 0.9, false);
        }
        let mut before = wheel.pose().more[0];
        for _ in 0..20 {
            wheel.step(SIXTIETH, 1.0, false);
            let now = wheel.pose().more[0];
            // It gets there on a way, and not at once.
            assert!(
                (now[2] - before[2]).abs() < 0.16,
                "{tenths}: {before:?} {now:?}"
            );
            before = now;
        }
        let pocket = wheel
            .ball
            .pocket()
            .unwrap_or_else(|| panic!("{tenths}: {:?}", wheel.ball));
        // It turns with the wheel from now on, and is not thrown again.
        for _ in 0..240 {
            wheel.step(SIXTIETH, 1.0, false);
        }
        assert_eq!(wheel.ball.pocket(), Some(pocket));
        let [angle, _, away, high] = wheel.pose().more[0];
        let number = u8::try_from(pocket).unwrap();
        let middle = wheel.turn + f32::from(number) * TAU / 37.0;
        assert!(near(angle, middle, 1e-3), "{angle} in {middle}");
        assert!((0.86..1.04).contains(&away) && high < -0.28);
    }
}

#[test]
fn the_ball_runs_against_the_wheel_falls_rattles_and_lies() {
    let mut pockets = std::collections::BTreeSet::new();
    for chance in 0..40 {
        let mut wheel = Motion::new(Spinner::Wheel, chance * 977 + 3);
        let mut ran = 0;
        let mut found = None;
        for picture in 0..600 {
            let before = wheel.turn;
            let was = wheel.pose().more[0][0];
            wheel.step(SIXTIETH, 0.5, false);
            assert!(
                (wheel.turn - before).rem_euclid(TAU) < 1.0,
                "the wheel goes forward"
            );
            let [angle, _, away, high] = wheel.pose().more[0];
            assert!(
                (0.8..=1.75).contains(&away) && (-0.30..1.2).contains(&high),
                "{away} {high}"
            );
            if away > 1.69 {
                // The other way round, and faster than the wheel.
                assert!((was - angle).rem_euclid(TAU) < 1.0);
                ran += 1;
            }
            if found.is_none() {
                found = wheel.ball.pocket().map(|pocket| (pocket, picture));
            }
        }
        let (pocket, picture) = found.expect("it lies after ten seconds at most");
        assert!(ran > 60, "{ran}");
        assert!(picture > 90, "{picture}");
        pockets.insert(pocket);
    }
    // It is not the same one each time.
    assert!(pockets.len() > 12, "{pockets:?}");
}

#[test]
fn the_reels_end_with_three_sevens_and_the_dial_runs_back() {
    for pictures in [3, 50, 90, 130, 200] {
        let mut reels = after(Spinner::Reels, pictures, SIXTIETH, 0.6);
        let mut dial = after(Spinner::Dial, pictures, SIXTIETH, 0.6);
        for _ in 0..24 {
            reels.step(SIXTIETH, 1.0, false);
            dial.step(SIXTIETH, 1.0, false);
        }
        let [reels, fast] = reels.pose().more;
        for (at, fast) in reels[..3].iter().zip(fast) {
            // The picture before the first one is the last one.
            let off = at.rem_euclid(6.0);
            assert!(off.min(6.0 - off) < 0.01 && fast.abs() < 0.01, "{reels:?}");
        }
        assert_eq!(dial.pose().more[0][0], 0.0);
    }
}
