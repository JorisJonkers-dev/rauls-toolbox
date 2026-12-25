// SPDX-License-Identifier: GPL-3.0-only

//! From a script in a running simulation to the ear.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::time::Duration;

use bevy::app::Update;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::ResMut;
use bevy::math::Quat;
use bevy::time::TimeUpdateStrategy;
use nvengine_assets::AssetReport;
use nvengine_loop::{Deltas, RunningGame, Stage};
use nvengine_render::CameraState;
use nvsim_core::{Access, Change, CommandSource, Grants, SimSystem, SystemId, Tick};
use nvsim_game::{Event, Setup, Simulation};
use nvsim_script::capabilities::{EventSound, Sound as _};
use nvsim_testkit::{Plugins, placed, schema};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;
use nvsim_world::rows::reference::ReferenceRow;

use super::forms::{Data, LOOP, MENU, sound};
use super::made::wav;
use super::*;
use crate::recording::Told;
use crate::{SoundForms, VoiceState};

/// The time of three ticks.
const THREE: Duration = Duration::from_millis(50);

/// The reference that sounds come from, and how far to the right of the middle it stands: half of
/// the way from a metre, where a sound is as loud as it can be, to ten, where it is silent.
const BELL: u32 = 0x10;
const HALFWAY: f32 = 5.5;

const ONCE: u32 = 1;
const AGAIN: u32 = 2;
const CLICK: u32 = 3;
const NOISE: u32 = 4;
const GONE: u32 = 5;

/// SYNTHETIC. Plays sounds in the ticks that have some, as a script would.
struct Script(BTreeMap<Tick, Vec<(u32, Option<u32>)>>);

impl SimSystem<Event> for Script {
    fn id(&self) -> SystemId {
        SystemId("test.script")
    }

    fn access(&self) -> Access {
        Access::new().runs_scripts()
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let played = self.0.get(&change.tick());
        let script = RefCell::new(change.for_script(form(7)));
        for (sound, at) in played.into_iter().flatten() {
            EventSound::new(&script).play(form(*sound), at.map(form));
        }
    }
}

/// A game with one reference, in which a script plays these sounds.
fn start(plays: &[(u64, u32, Option<u32>)]) -> (RunningGame, SoundForms) {
    let flags = |flags| Data {
        near: 14,
        far: 7,
        flags,
        ..Data::default()
    };
    let plugins = Plugins::new(&[(
        "Base.esm",
        &[],
        &[
            sound(ONCE, "bell.wav", flags(0)),
            sound(AGAIN, "bell.wav", flags(LOOP)),
            sound(CLICK, "bell.wav", flags(LOOP | MENU)),
            sound(NOISE, "noise.wav", flags(0)),
            sound(GONE, "gone.wav", flags(0)),
            placed(BELL, 7, [HALFWAY * 70.0, 0.0, 0.0]),
        ],
    )]);
    let mut script = Script(BTreeMap::new());
    for (tick, sound, at) in plays {
        let played = script.0.entry(Tick(*tick)).or_default();
        played.push((*sound, *at));
    }
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: vec![Box::new(script)],
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let open = |plugin: &_| plugins.open(plugin);
    let forms = SoundForms::read(plugins.order(), plugins.records(), schema(), open, []);
    assert_eq!(forms.1, []);
    (RunningGame::new(started.unwrap().0), forms.0)
}

/// Shows a frame after this much time.
fn frame(app: &mut App, wall: Duration) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(wall));
    app.update();
}

/// An app that has read the file of the bell and shown one frame of the game, in which no time went
/// by. Without that first part a test would depend on how fast a file is read.
fn ready(dir: &TempDir, plays: &[(u64, u32, Option<u32>)]) -> (App, RecordingBackend) {
    let bell = wav(8000, &[vec![0.5; 100]]);
    let (mut app, backend) = app(dir, &[("sound/bell.wav", &bell), ("sound/noise.wav", b"?")]);
    let request = SoundRequest::new("sound/bell.wav", Group::Interface);
    let first = sounds(&mut app).play(request);
    while backend.begun().is_empty() {
        frame(&mut app, Duration::ZERO);
        std::thread::yield_now();
    }
    backend.end(&[first]);
    let (game, forms) = start(plays);
    app.insert_resource(game).insert_resource(forms);
    frame(&mut app, Duration::ZERO);
    assert_eq!(backend.told(), []);
    (app, backend)
}

fn close(state: VoiceState, loudness: f32, x: f32) {
    let off = (state.loudness - loudness).abs();
    assert!(off < 0.001, "{state:?} and not {loudness}");
    let off = state.place.unwrap().distance(Vec3::X * x);
    assert!(off < 0.001, "{state:?} and not {x}");
}

#[test]
fn a_sound_of_a_script_is_heard_once_at_its_place_however_the_frames_fall() {
    let dir = TempDir::new("audio-once");
    for millis in [3, 7, 16, 17, 40, 83] {
        let (mut app, backend) = ready(&dir, &[(4, ONCE, Some(BELL))]);
        let mut begun = Vec::new();
        for _ in 0..300 / millis {
            frame(&mut app, Duration::from_millis(millis));
            begun.extend(backend.begun());
        }
        assert_eq!(begun.len(), 1, "with {millis} ms for a frame");
        close(begun[0].1, 0.5, HALFWAY);
    }
}

#[test]
fn a_frame_has_the_sounds_of_all_its_ticks() {
    let dir = TempDir::new("audio-ticks");
    let plays = [
        (1, ONCE, Some(BELL)),
        (2, ONCE, None),
        (2, ONCE, Some(BELL)),
        (3, 99, None),
        (5, ONCE, None),
    ];
    let (mut app, backend) = ready(&dir, &plays);
    let mut heard = |wall| {
        frame(&mut app, wall);
        let begun = backend.begun().into_iter();
        let places = begun.map(|(_, state)| state.place.is_some());
        places.collect::<Vec<_>>()
    };
    // No plugin has the sound 99.
    assert_eq!(heard(THREE), [true, false, true]);
    assert_eq!(heard(Duration::ZERO), [false; 0]);
    assert_eq!(heard(THREE), [false]);
}

#[test]
fn a_sound_that_repeats_is_begun_once_for_each_reference_until_a_load() {
    let dir = TempDir::new("audio-again");
    let plays: Vec<_> = (1..60)
        .flat_map(|tick| [(tick, AGAIN, Some(BELL)), (tick, AGAIN, None)])
        .collect();
    let (mut app, backend) = ready(&dir, &plays);
    let mut begun = 0;
    for _ in 0..5 {
        frame(&mut app, THREE);
        begun += backend.begun().len();
    }
    assert_eq!(begun, 2);
    let mut game = app.world_mut().resource_mut::<RunningGame>();
    let saved = game.save().unwrap();
    game.load(saved).unwrap();
    // The first tick after the load is in the frame that ends the sounds of before.
    frame(&mut app, THREE);
    assert_eq!(backend.begun().len(), 2);
}

#[test]
fn a_sound_moves_with_its_reference_and_is_heard_from_the_camera() {
    let dir = TempDir::new("audio-moves");
    let (mut app, backend) = ready(&dir, &[(1, AGAIN, Some(BELL))]);
    frame(&mut app, THREE);
    close(backend.begun()[0].1, 0.5, HALFWAY);

    let camera = CameraState {
        place: Vec3::X * 2.0,
        rotation: Quat::from_rotation_y(1.0),
        ..CameraState::default()
    };
    app.insert_resource(camera);
    let to = move_::Command {
        reference: form(BELL),
        to: [700.0, 0.0, 0.0],
    };
    let mut game = app.world_mut().resource_mut::<RunningGame>();
    game.send(CommandSource::Lab, WorldCommand::from(to))
        .unwrap();
    frame(&mut app, THREE);
    let ear = backend.ear();
    assert_eq!((ear.place, ear.rotation), (camera.place, camera.rotation));
    let told = backend.told();
    let [Told::Change(_, state)] = &told[..] else {
        panic!("{told:?}");
    };
    // It is ten metres to the right now, eight from the camera.
    close(*state, 2.0 / 9.0, 10.0);
}

#[test]
fn a_load_and_the_end_of_a_game_stop_its_sounds_and_play_none_again() {
    let dir = TempDir::new("audio-load");
    let plays = [(1, AGAIN, Some(BELL)), (1, ONCE, None), (1, CLICK, None)];
    let (mut app, backend) = ready(&dir, &plays);
    let started = app.world().resource::<RunningGame>().save().unwrap();
    frame(&mut app, THREE);
    let ids: Vec<_> = backend.begun().into_iter().map(|(id, _)| id).collect();
    assert_eq!(ids.len(), 3);

    let saved = app.world().resource::<RunningGame>().save().unwrap();
    let load = |app: &mut App, save| {
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        game.load(save).unwrap();
        frame(app, Duration::ZERO);
    };
    load(&mut app, saved);
    let stopped = [Told::Stop(ids[0]), Told::Stop(ids[1])];
    assert_eq!(backend.told(), stopped, "a menu goes on");
    for _ in 0..3 {
        frame(&mut app, THREE);
    }
    assert_eq!(backend.told(), []);

    // From before the first tick the script plays them again, and the menu is still on.
    load(&mut app, started);
    frame(&mut app, THREE);
    assert_eq!(backend.begun().len(), 2);
    app.world_mut().remove_resource::<RunningGame>();
    frame(&mut app, THREE);
    let told = backend.told();
    assert!(
        matches!(told[..], [Told::Stop(_), Told::Stop(_)]),
        "{told:?}"
    );
}

/// The simulation takes the reference away in a second tick of the frame.
fn take_away(mut references: ResMut<'_, Deltas<ReferenceRow>>) {
    if let Some(last) = references.ticks.last().cloned() {
        references.ticks.push(nvsim_core::ProjectionDelta {
            added: Vec::new(),
            changed: Vec::new(),
            removed: vec![form(BELL)],
            ..last
        });
    }
}

#[test]
fn a_sound_of_a_reference_that_is_gone_in_the_same_frame_is_heard_where_it_was() {
    let dir = TempDir::new("audio-gone");
    let plays = [
        (1, ONCE, Some(BELL)),
        (1, AGAIN, Some(BELL)),
        (4, ONCE, Some(BELL)),
    ];
    let (mut app, backend) = ready(&dir, &plays);
    app.add_systems(Update, take_away.after(Stage::Step).before(Stage::Mirror));
    frame(&mut app, THREE);
    let begun = backend.begun();
    assert_eq!(begun.len(), 2);
    close(begun[0].1, 0.5, HALFWAY);
    // What repeats has no place any more, and nobody knows where a later sound would be.
    frame(&mut app, THREE);
    assert_eq!(backend.told(), [Told::Stop(begun[1].0)]);
}

#[test]
fn ten_thousand_sounds_of_one_tick_and_two_bad_files_leave_the_engine_running() {
    let dir = TempDir::new("audio-many");
    let each = [ONCE, NOISE, GONE];
    let plays: Vec<_> = (0..10_000).map(|at| (1, each[at % 3], None)).collect();
    let (mut app, backend) = ready(&dir, &plays);
    frame(&mut app, THREE);
    // Two of three voices wait for a file, and nobody knows yet that it is bad.
    let voices = Group::Effects.rules().voices;
    assert_eq!(backend.begun().len(), voices / 3);
    let named = |app: &App| {
        let problems = app.world().resource::<AssetReport>().problems();
        problems.map(|one| one.path.clone()).collect::<Vec<_>>()
    };
    while named(&app).len() < 2 {
        frame(&mut app, Duration::ZERO);
        std::thread::yield_now();
    }
    frame(&mut app, THREE);
    assert_eq!(named(&app), ["sound/gone.wav", "sound/noise.wav"]);
}
