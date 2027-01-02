// SPDX-License-Identifier: GPL-3.0-only

//! What makes a frame late is planted into the running engine, and the watch has to name it.
//!
//! Joins [`nvengine_app::play`] with [`FramesPlugin`]: whether each part of a real frame is timed as what it is shows only when
//! the engine runs. Nothing is drawn, so it needs no graphics driver. What is planted sleeps, so no test depends on how fast the
//! machine is.

#[path = "../examples/first_walk/saltwell.rs"]
mod saltwell;

use std::io::Read as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, NonSendMarker};
use nvdata_testkit::TempDir;
use nvengine_app::frames::{Cause, Frames, FramesPlugin, Hang, Happens, Stutter, Watch};
use nvengine_app::play;
use nvengine_loop::Stage;
use nvengine_testkit::places::{Size, Village};

use saltwell::{Saltwell, saltwell};

/// The frame in which something is planted. What is usual is known by then.
const PLANTED: u32 = 100;
/// How long it takes: far more than anything else in a frame.
const LONG: Duration = Duration::from_millis(250);

/// The engine with a village, in which this happens once, at this stage. Its files go with the village.
fn app(home: &TempDir, stage: Stage, plants: impl Fn() + Send + Sync + 'static) -> (App, Saltwell) {
    let size = Size {
        cells_around: 0,
        pixels: 16,
    };
    let village = saltwell(size, Village::MORNING, home.path());
    let mut app = play(village.play.clone(), None);
    // The marker keeps it on the main thread, as the game itself is: a system without it can run on any.
    let once = move |_: NonSendMarker, mut frame: Local<'_, u32>| {
        *frame += 1;
        if *frame == PLANTED {
            plants();
        }
    };
    app.add_plugins(FramesPlugin)
        .add_systems(Update, once.in_set(stage));
    app.finish();
    app.cleanup();
    (app, village)
}

/// The stutter of the frame in which this was planted. Another frame may stand still for longer when the machine is busy, so
/// only the frame with the pause in it is judged, and no other.
fn worst(name: &str, stage: Stage, plants: impl Fn() + Send + Sync + 'static) -> Stutter {
    let home = TempDir::new(name);
    let (mut app, _village) = app(&home, stage, plants);
    let clock = Arc::clone(&app.world().resource::<Frames>().0);
    let watch = Watch::new(Arc::clone(&clock), |_| (), |_| ());
    for _ in 0..PLANTED + 20 {
        app.update();
    }
    // It looks each millisecond, when the machine lets it. Another stutter may be told first, so only the planted frame ends
    // the wait.
    let mut stutters = Vec::new();
    for _ in 0..500 {
        stutters.extend(watch.stutters());
        if let Some(found) = stutters
            .iter()
            .find(|one: &&Stutter| one.frame.number == u64::from(PLANTED))
        {
            return found.clone();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the frame {PLANTED} is not told as a stutter: {stutters:?}");
}

#[test]
fn a_long_tick_is_named_as_one() {
    let stutter = worst("tick", Stage::Step, || std::thread::sleep(LONG));
    assert_eq!(stutter.cause, Cause::Ticks, "{stutter}");
    assert!(stutter.above >= 200.0, "{stutter}");
}

/// A tick made slow on purpose (#765). The time it is slow by is derived from what the frames before it took: twice the
/// one in the middle and 20 ms more, so that its frame is late on any machine, however fast or slow it is. The ticks run
/// in the frame today, so the frame that holds the tick is late by the time it takes, and the picture stands still for as
/// long; no thread takes the ticks out of the frame yet. The watch names the cause, and the frames around it are not
/// judged: another one may stand still for longer when the machine is busy.
#[test]
fn a_slow_tick_makes_its_own_frame_late() {
    let home = TempDir::new("slow-tick");
    // Set once what a frame took before is known; the plant sleeps it in the frame with the number PLANTED.
    let slow = Arc::new(std::sync::Mutex::new(Duration::ZERO));
    let planted = Arc::clone(&slow);
    let (mut app, _village) = app(&home, Stage::Step, move || {
        std::thread::sleep(*planted.lock().unwrap());
    });
    let clock = Arc::clone(&app.world().resource::<Frames>().0);
    let watch = Watch::new(Arc::clone(&clock), |_| (), |_| ());
    for _ in 0..PLANTED - 1 {
        app.update();
    }
    // What a frame took before, as the watch has judged the frames: the one in the middle of them, as the judge takes it.
    let mut took: Vec<_> = watch.takes().iter().map(|frame| frame.took).collect();
    took.sort_by(f64::total_cmp);
    let usual = took.get(took.len() / 2).copied().unwrap_or(0.0);
    // Twice the usual and 20 ms more: the frame is late whatever the machine did meanwhile.
    let milliseconds = usual * 2.0 + 20.0;
    *slow.lock().unwrap() = Duration::from_secs_f64(milliseconds / 1000.0);
    for _ in 0..=20 {
        app.update();
    }
    // It looks each millisecond, when the machine lets it. Another stutter may be told first, so only the planted frame
    // ends the wait.
    let mut stutters = Vec::new();
    for _ in 0..500 {
        stutters.extend(watch.stutters());
        if let Some(found) = stutters
            .iter()
            .find(|one: &&Stutter| one.frame.number == u64::from(PLANTED))
        {
            assert_eq!(found.cause, Cause::Ticks, "{found}");
            // The frame took at least half of the planted time above the usual, whatever the machine did meanwhile.
            assert!(found.above >= milliseconds / 2.0, "{found}");
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the frame {PLANTED} is not told as a stutter: {stutters:?}");
}

#[test]
fn a_wait_outside_of_the_ticks_is_one_of_the_main_world() {
    let stutter = worst("wait", Stage::Present, || std::thread::sleep(LONG));
    assert_eq!(stutter.cause, Cause::Game, "{stutter}");
}

#[test]
fn a_slow_load_is_named_as_reading_files() {
    let folder = TempDir::new("disk");
    let file: PathBuf = folder.path().join("much");
    std::fs::write(&file, vec![7; 1 << 20]).unwrap();
    let reads = move || {
        let mut bytes = Vec::new();
        let mut file = std::fs::File::open(&file).unwrap();
        file.read_to_end(&mut bytes).unwrap();
        // The disk is as slow as this.
        std::thread::sleep(LONG);
    };
    let stutter = worst("load", Stage::Step, reads);
    if cfg!(target_os = "linux") {
        assert_eq!(stutter.cause, Cause::Files, "{stutter}");
        assert!(stutter.read >= 1 << 20, "{stutter}");
    } else {
        assert_eq!(stutter.cause, Cause::Ticks, "{stutter}");
    }
}

#[test]
fn a_frame_that_hangs_is_told_while_it_does() {
    let home = TempDir::new("hang");
    let (sends, hears) = channel::<Hang>();
    let hears = std::sync::Mutex::new(hears);
    let (tells, told) = channel();
    // The frame waits for the report about itself, and would never end without it.
    let waits = move || {
        let hang = hears.lock().unwrap().recv_timeout(Duration::from_secs(4));
        tells.send(hang.ok()).unwrap();
    };
    let (mut app, _village) = app(&home, Stage::Step, waits);
    let clock = Arc::clone(&app.world().resource::<Frames>().0);
    let tells = move |hang: &Hang| sends.send(hang.clone()).unwrap();
    let watch = Watch::new(clock, |_| (), tells);
    watch.is_at("the well", Duration::from_millis(300));
    for _ in 0..PLANTED {
        app.update();
    }
    let hang = told.try_recv().unwrap().expect("the hang is told in time");
    assert_eq!(hang.place, "the well");
    assert!(hang.to_string().contains("ticks of the game"), "{hang}");
}

#[test]
fn what_happens_in_a_frame_is_counted() {
    let home = TempDir::new("notes");
    let (mut app, _village) = app(&home, Stage::Step, || ());
    let clock = Arc::clone(&app.world().resource::<Frames>().0);
    for _ in 0..40 {
        app.update();
    }
    let frames = clock.takes();
    let count = |what| frames.iter().map(|frame| frame.happened(what)).sum::<u32>();
    // The first screen is a menu, and no game runs behind it.
    assert!(count(Happens::Menu) >= 1);
    assert_eq!(count(Happens::Tick), 0);
}
