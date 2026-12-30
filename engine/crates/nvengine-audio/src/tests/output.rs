// SPDX-License-Identifier: GPL-3.0-only

//! What comes out of kira, on a device that is made up.

use bevy::math::Quat;
use kira::backend::{Backend, Renderer};

use super::live::Tap;
use super::made::{tone, wav};
use super::*;
use crate::output::KiraOutput;
use crate::{SHORT, SoundBackend, VoiceState};

const RATE: u32 = 8000;

/// Keeps what a sound device would play, until a test takes it.
struct Tape(Option<std::sync::Mutex<Renderer>>);

impl Backend for Tape {
    type Settings = ();
    type Error = &'static str;

    fn setup((): (), _: usize) -> Result<(Self, u32), &'static str> {
        Ok((Self(None), RATE))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), &'static str> {
        self.0 = Some(renderer.into());
        Ok(())
    }
}

/// A machine without a device.
struct NoDevice;

impl Backend for NoDevice {
    type Settings = ();
    type Error = &'static str;

    fn setup((): (), _: usize) -> Result<(Self, u32), &'static str> {
        Err("there is none")
    }

    fn start(&mut self, _: Renderer) -> Result<(), &'static str> {
        Ok(())
    }
}

struct Player(KiraOutput<Tape>);

const ONE: VoiceId = VoiceId(1);

fn heard(loudness: f32) -> VoiceState {
    VoiceState {
        loudness,
        place: None,
        paused: false,
    }
}

impl Player {
    fn new() -> Self {
        Self(KiraOutput::open(()).unwrap())
    }

    /// Plays on for a twentieth of a second and gives the loudest moment of each side near its end.
    fn play(&mut self) -> [f32; 2] {
        self.loudest(600)
    }

    /// Plays on for a twentieth of a second and gives the loudest moment of each side from this number on.
    fn loudest(&mut self, from: usize) -> [f32; 2] {
        let mut out = [0.0; 800];
        let device = self.0.device().0.as_mut().unwrap().get_mut().unwrap();
        device.on_start_processing();
        device.process(&mut out, 2);
        let mut loudest = [0.0_f32; 2];
        for sides in out[from..].chunks(2) {
            for (loudest, side) in loudest.iter_mut().zip(sides) {
                *loudest = loudest.max(side.abs());
            }
        }
        loudest
    }

    fn start(&mut self, file: &SoundFile, state: VoiceState, repeats: bool) {
        self.0.start(ONE, file, state, repeats).unwrap();
    }
}

/// Whether what was heard is near enough to count as the same.
fn near([left, right]: [f32; 2], [to_left, to_right]: [f32; 2]) -> bool {
    (left - to_left).abs() < 0.01 && (right - to_right).abs() < 0.01
}

fn close(one: [f32; 2], other: [f32; 2]) {
    let [left, right] = one;
    let [to_left, to_right] = other;
    assert!(
        near(one, other),
        "{left}, {right} and not {to_left}, {to_right}"
    );
}

/// Half a second of an even 0.5 on both sides.
fn even() -> SoundFile {
    short(RATE, vec![Frame::from_mono(0.5); 4000])
}

#[test]
fn a_sound_is_as_loud_as_it_is_told_and_is_over_once() {
    let mut player = Player::new();
    player.start(&even(), heard(0.5), false);
    close(player.play(), [0.25, 0.25]);
    player.0.change(ONE, heard(1.0));
    close(player.play(), [0.5, 0.5]);
    player.0.change(ONE, heard(0.0));
    close(player.play(), [0.0, 0.0]);
    let mut ended = Vec::new();
    for _ in 0..20 {
        player.play();
        ended.extend(player.0.ended());
    }
    assert_eq!(ended, [ONE]);
}

#[test]
fn a_sound_comes_from_the_side_where_its_place_is() {
    let mut player = Player::new();
    let at = |place| VoiceState {
        place: Some(place),
        ..heard(1.0)
    };
    player.start(&even(), at(Vec3::X * 5.0), true);
    let [left, right] = player.play();
    assert!(right > left * 2.0, "{left} and {right}");
    player.0.change(ONE, at(Vec3::NEG_X * 5.0));
    let [left, right] = player.play();
    assert!(left > right * 2.0, "{left} and {right}");
    // The ear turns round, and the left is on the right.
    player.0.listen(Ear {
        place: Vec3::ZERO,
        rotation: Quat::from_rotation_y(std::f32::consts::PI),
    });
    let [left, right] = player.play();
    assert!(right > left * 2.0, "{left} and {right}");
}

#[test]
fn a_sound_stands_still_repeats_and_stops() {
    let mut player = Player::new();
    player.start(&even(), heard(1.0), true);
    // Four times as long as it is.
    for _ in 0..40 {
        close(player.play(), [0.5, 0.5]);
    }
    let paused = VoiceState {
        paused: true,
        ..heard(1.0)
    };
    player.0.change(ONE, paused);
    for _ in 0..40 {
        close(player.play(), [0.0, 0.0]);
    }
    assert_eq!(player.0.ended(), []);
    player.0.change(ONE, heard(1.0));
    close(player.play(), [0.5, 0.5]);
    player.0.stop(ONE);
    close(player.play(), [0.0, 0.0]);
    assert_eq!(player.0.ended(), [], "it was stopped and did not end");
}

#[test]
fn a_long_sound_is_heard_and_comes_to_its_end() {
    let mut player = Player::new();
    let file = wav(RATE, &tone(RATE, 100.0, SHORT + 5000));
    let mut sound = SoundFile::read(&file).unwrap();
    if let Content::Long { length, .. } = &mut sound.0 {
        // It is as long as the test needs.
        *length = 8000;
    } else {
        panic!("it is long");
    }
    player.start(&sound, heard(1.0), false);
    // Another thread decodes, and nobody knows how fast.
    let mut loudest = 0.0_f32;
    while player.0.ended().is_empty() {
        loudest = loudest.max(player.play()[0]);
        std::thread::yield_now();
    }
    assert!((0.4..0.6).contains(&loudest), "{loudest}");
}

#[test]
fn a_live_sound_waits_for_its_samples_and_its_position_is_that_of_what_was_heard() {
    let mut player = Player::new();
    let tap = Arc::new(Tap::default());
    let weak = Arc::downgrade(&tap);
    let sound = SoundFile(Content::Live(Arc::clone(&tap) as _));
    player.start(&sound, heard(1.0), false);
    let at = |player: &Player| player.0.position(ONE).unwrap();
    for _ in 0..5 {
        close(player.play(), [0.0, 0.0]);
    }
    assert_eq!(at(&player), Duration::ZERO, "nothing was heard yet");

    // Half a second. Another thread takes it, and nobody knows when and in how many pieces.
    *tap.samples.lock().unwrap() = vec![[0.5, 0.25]; 4000];
    let mut loudest = [0.0_f32; 2];
    while at(&player) < Duration::from_millis(250) {
        let [left, right] = player.loudest(0);
        loudest = [loudest[0].max(left), loudest[1].max(right)];
        std::thread::yield_now();
    }
    // The other thread brings the samples over when it is scheduled, so they are heard only later.
    for _ in 0..1000 {
        if near(loudest, [0.5, 0.25]) {
            break;
        }
        let [left, right] = player.loudest(0);
        loudest = [loudest[0].max(left), loudest[1].max(right)];
        std::thread::yield_now();
    }
    close(loudest, [0.5, 0.25]);
    for _ in 0..20 {
        player.play();
        std::thread::yield_now();
    }
    // It never goes on without samples. kira keeps the last one or two back.
    let half = Duration::from_millis(500);
    assert!(at(&player) <= half, "{:?}", at(&player));

    // After the end there is silence, and the time goes on.
    tap.over.store(true, std::sync::atomic::Ordering::Relaxed);
    while at(&player) <= half * 2 {
        player.play();
        std::thread::yield_now();
    }
    close(player.play(), [0.0, 0.0]);
    assert_eq!(player.0.ended(), []);

    // Nobody holds it after it was stopped, also when it has no samples to give.
    tap.over.store(false, std::sync::atomic::Ordering::Relaxed);
    player.0.stop(ONE);
    assert_eq!(player.0.position(ONE), None);
    drop((tap, sound));
    while weak.strong_count() > 0 {
        player.play();
        std::thread::yield_now();
    }
}

#[test]
fn a_device_that_plays_nothing_refuses_what_is_too_much() {
    let mut player = Player::new();
    let file = even();
    for place in [None, Some(Vec3::X)] {
        let state = VoiceState {
            place,
            ..heard(1.0)
        };
        let refused = (0..1000).filter(|number| {
            let id = VoiceId(*number);
            let refused = player.0.start(id, &file, state, false).is_err();
            player.0.stop(id);
            refused
        });
        assert!(refused.count() > 500);
        // One time for the last sounds to become silent, and two for their places to be free.
        for _ in 0..3 {
            player.play();
        }
        assert_eq!(player.0.start(ONE, &file, state, false), Ok(()));
    }
    let nothing = SoundFile(Content::Nothing);
    assert!(player.0.start(ONE, &nothing, heard(1.0), false).is_err());
}

#[test]
fn a_machine_without_a_device_says_so() {
    assert_eq!(
        KiraOutput::<NoDevice>::open(()).err(),
        Some("there is none")
    );
}
