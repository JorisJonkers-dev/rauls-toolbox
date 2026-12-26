// SPDX-License-Identifier: GPL-3.0-only

//! Which sounds have a voice, and how loud they are.

use super::*;
use crate::{MOST_REPEATING, MOST_VOICES, VoiceState};

fn state(loudness: f32, place: Option<Vec3>) -> VoiceState {
    VoiceState {
        loudness,
        place,
        paused: false,
    }
}

#[test]
fn a_sound_reaches_the_backend_once_with_what_its_distance_leaves() {
    let mut room = Room::default();
    let quiet = SoundRequest {
        loudness: 0.5,
        ..effect(75.0)
    };
    let id = room.sounds.play(quiet);
    let told = Told::Start(id, state(0.125, Some(Vec3::X * 75.0)), false);
    assert_eq!(room.frame(), [told]);
    assert_eq!(room.frame(), []);

    // The ear goes nearer, and the sound ends by itself.
    room.ear.place = Vec3::X * 25.0;
    let told = Told::Change(id, state(0.25, Some(Vec3::X * 75.0)));
    assert_eq!(room.frame(), [told]);
    assert_eq!(room.backend.ear(), room.ear);
    room.backend.end(&[id]);
    assert_eq!((room.frame(), room.sounds.is_on(id)), (Vec::new(), false));
}

#[test]
fn what_is_too_far_away_or_has_no_file_or_no_place_is_not_begun() {
    let mut room = Room::default();
    room.files.missing.insert("sound/gone.wav");
    let gone = SoundRequest::new("sound/gone.wav", Group::Effects);
    let nowhere = SoundRequest {
        place: Place::On(form(1)),
        ..effect(0.0)
    };
    let silent = SoundRequest {
        loudness: f32::NAN,
        ..effect(0.0)
    };
    let asked = [effect(100.0), gone, nowhere, silent].map(|one| room.sounds.play(one));
    assert_eq!(room.frame(), []);
    assert!(asked.iter().all(|id| !room.sounds.is_on(*id)));
}

#[test]
fn a_sound_follows_its_reference_and_only_one_that_repeats_stops_with_it() {
    let mut room = Room::default();
    room.places.insert(form(1), Vec3::X * 50.0);
    let on = SoundRequest {
        place: Place::On(form(1)),
        ..effect(0.0)
    };
    let once = room.sounds.play(on.clone());
    let again = room.sounds.play(repeating(on));
    assert_eq!(room.begun(), [(once, 0.5), (again, 0.5)]);

    room.places.insert(form(1), Vec3::X * 25.0);
    let nearer = state(0.75, Some(Vec3::X * 25.0));
    let told = [once, again].map(|id| Told::Change(id, nearer));
    assert_eq!(room.frame(), told);

    room.places.clear();
    assert_eq!(room.frame(), [Told::Stop(again)]);
    assert!(room.sounds.is_on(once) && !room.sounds.is_on(again));
}

/// Asks for these sounds in this order and gives which of them, by their number in the list, begin.
fn heard(asked: &[SoundRequest]) -> Vec<usize> {
    let mut room = Room::default();
    let ids: Vec<_> = asked
        .iter()
        .map(|one| room.sounds.play(one.clone()))
        .collect();
    let begun = room.begun();
    let number = |id| ids.iter().position(|asked| *asked == id).unwrap();
    begun.into_iter().map(|(id, _)| number(id)).collect()
}

#[test]
fn with_too_many_sounds_the_most_important_and_then_the_loudest_are_heard() {
    let voices = Group::Effects.rules().voices;
    // Every second one is more important, and each is quieter than the one before.
    let asked: Vec<_> = (0_u8..200)
        .map(|number| SoundRequest {
            importance: i32::from(number % 2),
            ..effect(f32::from(number) / 4.0)
        })
        .collect();
    let expected: Vec<_> = (0..200).filter(|n| n % 2 == 1).take(voices).collect();
    assert_eq!(heard(&asked), expected);
    assert_eq!(heard(&asked), expected, "the same on every run");

    // Of sounds that are alike, those that were asked for first.
    let alike = vec![effect(10.0); 200];
    assert_eq!(heard(&alike), (0..voices).collect::<Vec<_>>());
}

#[test]
fn a_group_never_takes_the_voices_of_another() {
    let of = |group| vec![SoundRequest::new("sound/made/up.wav", group); 100];
    let asked: Vec<_> = Group::ALL.into_iter().rev().flat_map(of).collect();
    let heard = heard(&asked);
    assert_eq!(heard.len(), MOST_VOICES);
    let count = |group: Group| {
        let first = (Group::ALL.len() - 1 - group.index()) * 100;
        let of_group = heard.iter().filter(|n| (first..first + 100).contains(*n));
        of_group.count()
    };
    // The effects have what the others leave.
    assert_eq!(Group::ALL.map(count), [8, 2, 4, 8, MOST_VOICES - 22]);
}

#[test]
fn ten_thousand_requests_in_one_frame_leave_nothing_behind() {
    let mut room = Room::default();
    for number in 0_u16..10_000 {
        room.sounds.play(effect(f32::from(number % 100)));
        room.sounds.play(repeating(effect(f32::from(number % 100))));
    }
    let voices = Group::Effects.rules().voices;
    assert_eq!(room.begun().len(), voices);
    let left = MOST_REPEATING..=MOST_REPEATING + voices;
    assert!(left.contains(&room.sounds.len()));
    assert_eq!(room.frame(), []);
}

#[test]
fn a_sound_that_repeats_waits_for_a_voice_and_one_that_does_not_is_over() {
    let mut room = Room::default();
    let voices = Group::Effects.rules().voices;
    let again = room.sounds.play(repeating(effect(50.0)));
    let once = room.sounds.play(effect(50.0));
    assert_eq!(room.begun().len(), 2);
    // A little louder is not enough to take a voice, much louder is.
    let near: Vec<_> = (0..voices)
        .map(|_| room.sounds.play(effect(40.0)))
        .collect();
    assert_eq!(room.begun().len(), voices - 2);
    let louder: Vec<_> = (0..voices).map(|_| room.sounds.play(effect(0.0))).collect();
    let told = room.frame();
    assert!(told.contains(&Told::Stop(again)) && told.contains(&Told::Stop(once)));
    assert!(room.sounds.is_on(again) && !room.sounds.is_on(once));

    room.backend.end(&near);
    room.backend.end(&louder);
    assert_eq!(room.begun(), [(again, 0.5)]);
    // Out of earshot it has no voice either, and comes back with the ear.
    room.ear.place = Vec3::X * 500.0;
    assert_eq!(room.frame(), [Told::Stop(again)]);
    room.ear.place = Vec3::X * 50.0;
    assert_eq!(room.begun(), [(again, 1.0)]);
}

#[test]
fn the_volume_of_a_group_changes_how_loud_it_is_and_not_what_has_a_voice() {
    let mut room = Room::default();
    let music = room
        .sounds
        .play(SoundRequest::new("music/made/up.mp3", Group::Music));
    let door = room.sounds.play(effect(50.0));
    room.volumes.groups[Group::Music.index()] = 0.0;
    room.volumes.all = 0.5;
    assert_eq!(room.begun(), [(music, 0.0), (door, 0.25)]);
    room.volumes.groups[Group::Music.index()] = 0.5;
    assert_eq!(room.frame(), [Told::Change(music, state(0.25, None))]);
}

#[test]
fn a_pause_holds_the_world_and_not_the_music_or_the_menus() {
    let mut room = Room::default();
    let door = room.sounds.play(effect(0.0));
    let music = room
        .sounds
        .play(SoundRequest::new("music/made/up.mp3", Group::Music));
    room.frame();
    room.sounds.pause(true);
    let click = room
        .sounds
        .play(SoundRequest::new("sound/click.wav", Group::Interface));
    let late = room.sounds.play(effect(0.0));
    let held = VoiceState {
        paused: true,
        ..state(1.0, Some(Vec3::ZERO))
    };
    let told = [
        Told::Change(door, held),
        Told::Start(click, state(1.0, None), false),
    ];
    assert_eq!(room.frame(), told);

    room.sounds.pause(false);
    let on = state(1.0, Some(Vec3::ZERO));
    let told = [Told::Change(door, on), Told::Start(late, on, false)];
    assert_eq!(room.frame(), told);
    assert!(room.sounds.is_on(music));
}

#[test]
fn the_end_of_a_game_stops_everything_but_the_menus_and_films() {
    let mut room = Room::default();
    let mut play = |group| {
        let request = SoundRequest::new("sound/made/up.wav", group);
        room.sounds.play(request)
    };
    let ids = Group::ALL.map(&mut play);
    room.frame();
    let asked = room.sounds.play(effect(0.0));
    room.sounds.end_game();
    let new = room.sounds.play(effect(0.0));
    let told = room.frame();
    let stopped = [2, 3, 4].map(|at| Told::Stop(ids[at]));
    assert_eq!(told[..3], stopped);
    assert!(matches!(told[3..], [Told::Start(id, ..)] if id == new));
    assert!(ids[..2].iter().all(|id| room.sounds.is_on(*id)));
    assert!(!room.sounds.is_on(asked));
}

#[test]
fn whoever_asked_can_stop_a_sound() {
    let mut room = Room::default();
    let heard = room.sounds.play(repeating(effect(0.0)));
    room.frame();
    let asked = room.sounds.play(effect(0.0));
    for id in [heard, asked, heard, VoiceId(99)] {
        room.sounds.stop(id);
    }
    assert_eq!(room.frame(), [Told::Stop(heard)]);
}

#[test]
fn a_placed_sound_whose_file_comes_too_late_is_not_heard() {
    let mut room = Room::default();
    let slow = "sound/slow.wav";
    room.files.loading.insert(slow);
    let slow = |request| SoundRequest {
        file: slow.into(),
        ..request
    };
    let door = room.sounds.play(slow(effect(0.0)));
    let hum = room.sounds.play(slow(repeating(effect(0.0))));
    let song = room.sounds.play(slow(SoundRequest::new("", Group::Music)));
    for _ in 0..15 {
        assert_eq!(room.frame(), []);
    }
    room.files.loading.clear();
    assert_eq!(room.begun(), [(hum, 1.0), (song, 1.0)]);
    assert!(!room.sounds.is_on(door));
}

#[test]
fn another_backend_gets_what_repeats_and_nothing_that_had_begun() {
    let mut room = Room::default();
    let hum = room.sounds.play(repeating(effect(0.0)));
    let door = room.sounds.play(effect(0.0));
    room.frame();
    let bell = room.sounds.play(effect(0.0));
    let other = RecordingBackend::default();
    room.speaker.switch_to(other.clone());
    assert_eq!(room.frame(), []);
    let begun: Vec<_> = other.begun().into_iter().map(|(id, _)| id).collect();
    assert_eq!(begun, [hum, bell]);
    assert!(!room.sounds.is_on(door));
}

#[test]
fn without_a_backend_nothing_piles_up_and_what_repeats_is_there_for_the_first_one() {
    let mut room = Room {
        speaker: Speaker::default(),
        ..Room::default()
    };
    let hum = room.sounds.play(repeating(effect(0.0)));
    for _ in 0..10 {
        room.sounds.play(effect(0.0));
        room.frame();
    }
    assert_eq!(room.sounds.len(), 1);
    room.speaker.switch_to(room.backend.clone());
    assert_eq!(room.begun(), [(hum, 1.0)]);
}

#[test]
fn a_backend_that_refuses_a_sound_costs_that_sound_unless_it_repeats() {
    let mut room = Room::default();
    room.backend.refuse(true);
    let [once, hum] = [effect(0.0), repeating(effect(0.0))].map(|one| room.sounds.play(one));
    assert_eq!(room.frame(), []);
    assert_eq!([once, hum].map(|id| room.sounds.is_on(id)), [false, true]);
    // It begins as soon as the backend takes it.
    room.backend.refuse(false);
    assert_eq!(room.begun(), [(hum, 1.0)]);
}
