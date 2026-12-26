// SPDX-License-Identifier: GPL-3.0-only

//! Sounds that are made while they play.

use std::sync::Mutex;

use super::made::{ogg, tone};
use super::*;
use crate::{Live, LiveSound, SoundSamples};

/// Gives what a test puts in.
#[derive(Default)]
pub struct Tap {
    pub samples: Mutex<Vec<[f32; 2]>>,
    pub over: std::sync::atomic::AtomicBool,
}

impl LiveSound for Tap {
    fn rate(&self) -> u32 {
        8000
    }

    fn next(&self, out: &mut Vec<[f32; 2]>) -> Live {
        out.append(&mut self.samples.lock().unwrap());
        if !out.is_empty() {
            Live::Samples
        } else if self.over.load(std::sync::atomic::Ordering::Relaxed) {
            Live::Over
        } else {
            Live::Later
        }
    }
}

fn film(room: &mut Room) -> VoiceId {
    let request = SoundRequest::new("video/made/up.film", Group::Films);
    let request = repeating(request);
    room.sounds.play_live(request, Arc::new(Tap::default()))
}

#[test]
fn a_live_sound_needs_no_file_and_tells_how_far_it_got() {
    let mut room = Room::default();
    room.files.missing.insert("video/made/up.film");
    let id = film(&mut room);
    assert_eq!(room.sounds.position(id), None);
    assert_eq!(room.begun(), [(id, 1.0)]);
    let far = Duration::from_millis(80);
    room.backend.reach(id, far);
    room.frame();
    assert_eq!(room.sounds.position(id), Some(far));
    room.sounds.stop(id);
    assert_eq!(room.sounds.position(id), None, "it is over at once");
    assert_eq!(room.frame(), [Told::Stop(id)]);
    assert_eq!(room.sounds.position(id), None);
}

#[test]
fn a_live_sound_is_over_at_once_where_nothing_plays() {
    let mut room = Room {
        speaker: Speaker::default(),
        ..Room::default()
    };
    let id = film(&mut room);
    assert!(room.sounds.is_on(id));
    room.frame();
    assert!(!room.sounds.is_on(id));
}

#[test]
fn one_group_is_heard_alone_and_the_others_go_on_after_it() {
    let mut room = Room::default();
    let music = SoundRequest::new("music/made/up.mp3", Group::Music);
    let music = room.sounds.play(music);
    room.frame();
    room.sounds.alone(Some(Group::Films));
    let film = film(&mut room);
    let late = room.sounds.play(effect(0.0));
    let wind = room.sounds.play(repeating(effect(0.0)));
    let told = room.frame();
    assert!(
        matches!(told[..], [Told::Change(first, held), Told::Start(second, ..)]
            if (first, second) == (music, film) && held.paused),
        "{told:?}"
    );
    assert!(!room.sounds.is_on(late), "it would come too late");

    room.sounds.stop(film);
    room.sounds.alone(None);
    let told = room.frame();
    assert!(
        matches!(told[..], [Told::Stop(first), Told::Change(second, on), Told::Start(third, ..)]
            if (first, second, third) == (film, music, wind) && !on.paused),
        "{told:?}"
    );
}

#[test]
fn the_samples_of_a_file_are_those_that_were_put_into_it() {
    let rate = 8000;
    let mut samples = SoundSamples::open(ogg(rate, &tone(rate, 100.0, 8000))).unwrap();
    assert_eq!(samples.rate(), rate);
    let mut all = Vec::new();
    while samples.read(&mut all) {}
    assert_eq!(all.len(), 8000);
    let loudest = all.iter().map(|[left, _]| left.abs()).fold(0.0, f32::max);
    assert!((0.4..0.6).contains(&loudest), "{loudest}");
    assert!(SoundSamples::open(b"no sound".to_vec()).is_err());
}
