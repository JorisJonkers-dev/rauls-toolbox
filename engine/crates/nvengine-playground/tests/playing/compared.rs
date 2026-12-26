// SPDX-License-Identifier: GPL-3.0-only

//! Two runs side by side: one mod twice, and the scripts of a plugin beside a mod that does their work.

use std::sync::atomic::{AtomicU32, Ordering};

use nvdata_script::SYNTHETIC_OPCODES_FROM;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_modsdk::guest::{Engine, Mod, News};
use nvengine_modsdk::rows::{set_radius, show_message};
use nvengine_playground::{Comparison, Late, Playground, Scene, compare, compare_twins};
use nvsim_testkit::script::{Arg, Line, On, Script, num, op, set, var};

use crate::lamp::{Lamp, MANIFEST};

/// Uses a lamp in every tick.
fn five_times(w: &mut Playground) {
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    for _ in 0..5 {
        w.activate(lamp);
        w.tick();
    }
}

#[test]
fn a_mod_does_the_same_twice() {
    let world = || Playground::with_mod::<Lamp>(MANIFEST);
    let comparison = compare(world(), world(), five_times);
    comparison.must_be_same();
    let words = "the two runs are the same for 5 ticks";
    assert_eq!(comparison.to_string(), words);
}

/// A mod that remembers something outside of the game. In the sandbox it would forget it before every tick.
struct Remembers;

static TIMES: AtomicU32 = AtomicU32::new(0);

impl Mod for Remembers {
    fn on_events(engine: &mut dyn Engine, news: News) {
        for lamp in news.events.iter().filter_map(|event| event.about) {
            let times = TIMES.fetch_add(1, Ordering::Relaxed);
            set_radius(engine, f64::from(times), Some(lamp)).unwrap();
        }
    }
}

#[test]
fn a_mod_that_remembers_something_outside_of_the_game_differs_in_the_tick_after() {
    let world = || Playground::with_mod::<Remembers>(MANIFEST);
    let comparison = compare(world(), world(), five_times);
    let first = comparison.first.as_ref().unwrap();
    assert_eq!(first.tick, 2);
    let words = [
        "tick 2 is the first in which the two runs differ:",
        "  the radius of lamp 1: 0.0 in the first run, 5.0 in the second",
    ];
    let said = comparison.to_string();
    assert_eq!(said.lines().collect::<Vec<_>>(), words);
    let failed = std::panic::catch_unwind(|| comparison.must_be_same());
    assert!(failed.is_err());
}

#[test]
fn two_runs_that_do_not_have_the_same_ticks_differ_behind_the_shorter_one() {
    let mut world = Playground::without_mod();
    world.tick();
    // It goes on at tick 1, so both do what they do as long as the clock says.
    let comparison = compare(world, Playground::without_mod(), |w| {
        while w.now() < 3 {
            w.tick();
        }
    });
    assert_eq!(comparison.ticks, 2);
    assert!(!comparison.is_same());
}

const SET_RADIUS: u32 = SYNTHETIC_OPCODES_FROM + 0x50;
const SHOW_MESSAGE: u32 = SYNTHETIC_OPCODES_FROM + 0x51;
const MESSAGE: u32 = 0x802;

/// A plugin with a lamp whose script makes it shine wider and says so, in as many ticks.
fn plugin(times: &'static str) -> PluginFile {
    let number = |number: u32| u16::try_from(number).unwrap();
    let message = vec![Arg::Ref(On::Form(MESSAGE))];
    let script = Script::new().int("done").block(
        nvsim_script::vm::rules::GAME_MODE,
        [
            Line::If(vec![var("done"), num(times), op("<")]),
            set("done", [var("done"), num("1"), op("+")]),
            Line::Call(On::Own, number(SET_RADIUS), vec![Arg::Float(200.0)]),
            Line::Call(On::Own, number(SHOW_MESSAGE), message),
            Line::EndIf,
        ],
    );
    let lamp = RecordSpec::new(b"LIGH", 0x801)
        .sub(b"SCRI", &0x800_u32.to_le_bytes())
        .sub(b"DATA", &[0; 32]);
    PluginFile::new()
        .group(GroupSpec::top(b"SCPT").record(script.record(0x800)))
        .group(GroupSpec::top(b"LIGH").record(lamp))
        .group(GroupSpec::top(b"MESG").record(RecordSpec::new(b"MESG", MESSAGE)))
}

/// The world of the plugin.
fn scene(times: &'static str) -> Scene {
    let numbers = [("SetRadius", SET_RADIUS), ("ShowMessage", SHOW_MESSAGE)];
    Scene::new()
        .with_plugin("Twin.esp", plugin(times))
        .with_numbers(&numbers)
}

/// Makes a lamp shine as wide as this whenever it is told of it, and says so.
struct Shines<const TO: u32>;

impl<const TO: u32> Mod for Shines<TO> {
    fn on_events(engine: &mut dyn Engine, news: News) {
        for lamp in news.events.iter().filter_map(|event| event.about) {
            set_radius(engine, f64::from(TO), Some(lamp)).unwrap();
            let message = engine.form_named("Twin.esp:000802").unwrap();
            show_message(engine, message, None).unwrap();
        }
    }
}

/// The script does it in the first ticks, as many as `script` says, and the mod after every use of the lamp.
fn twins<const TO: u32>(script: &'static str, uses: usize) -> Comparison {
    let manifest = MANIFEST.replace("\"log.write\"", "\"ui.show\"");
    let scene = || scene(script);
    let scripts = scene().play_without_mod();
    let a_mod = scene().without_scripts();
    let a_mod = a_mod.play::<Shines<TO>>(&manifest).unwrap();
    compare_twins(scripts, a_mod, |w| {
        let lamp = w.place("Twin.esp:000801", &[("radius", 100.0)]);
        for tick in 0..5 {
            if tick < uses {
                w.activate(lamp);
            }
            w.tick();
        }
    })
}

/// The script writes at once and the mod for the next tick. Whoever ports a plugin has to know, and it is no fault.
#[test]
fn a_mod_that_does_the_work_of_a_script_is_one_tick_late_and_not_wrong() {
    let comparison = twins::<200>("1", 1);
    comparison.must_be_same();
    let late = [
        "the event `message` of Twin.esp:000802 ()",
        "the radius of Twin.esp:000801 1",
    ];
    let late = late.map(|what| Late {
        tick: 1,
        what: what.to_owned(),
    });
    assert_eq!(comparison.late, late);
}

/// The message of the second tick hides that the first one is still on its way.
#[test]
fn a_mod_that_is_late_in_two_ticks_after_the_other_is_not_wrong() {
    twins::<200>("2", 2).must_be_same();
    twins::<200>("3", 3).must_be_same();
}

/// Each tick for itself looks the same in both runs.
#[test]
fn a_mod_that_does_it_once_less_or_once_more_is_found() {
    let less = "tick 2 is the first in which the two runs differ:\n  the event `message` of Twin.esp:000802 (): 2 times \
                so far in the first run, once so far in the second";
    let said = twins::<200>("2", 1).to_string();
    assert!(said.starts_with(less), "{said}");
    let more = "tick 3 is the first in which the two runs differ:\n  the event `message` of Twin.esp:000802 (): once so \
                far in the first run, 2 times so far in the second";
    let said = twins::<200>("1", 2).to_string();
    assert!(said.starts_with(more), "{said}");
}

#[test]
fn a_mod_that_does_it_otherwise_is_found_in_the_tick_in_which_the_script_did_it() {
    let comparison = twins::<201>("1", 1);
    let words = [
        "tick 1 is the first in which the two runs differ:",
        "  the radius of Twin.esp:000801 1: 200.0 in the first run, 100.0 in the second",
        "  one tick late from tick 1: the event `message` of Twin.esp:000802 ()",
    ];
    let said = comparison.to_string();
    assert_eq!(said.lines().collect::<Vec<_>>(), words);
}
