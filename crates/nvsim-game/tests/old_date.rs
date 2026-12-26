// SPDX-License-Identifier: GPL-3.0-only

//! A save from before a game had a day of its own keeps its date.
//!
//! `tests/golden/save-before-the-first-day.hex` was written by the program of 26 December 2026, whose clock counted from
//! 13 October 2281 in every game. It is of the plugin below, which begins at 8:00: 80 days and 12 hours passed in the
//! first of its 10 ticks. The file is kept as it is and is never written again.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_save::{SaveFile, SectionId};
use nvsim_testkit::script::a_global;
use nvsim_testkit::{Plugins, id, schema};
use nvsim_time::stores::clock::clock_in;
use nvsim_time::{Date, FirstDay, TimeGlobal};

const SAVED: &str = include_str!("golden/save-before-the-first-day.hex");
/// The globals of the time, from this id on in the order of [`TimeGlobal::ALL`].
const FIRST: u32 = 0x30;

fn saved() -> SaveFile {
    let digits: Vec<_> = SAVED.bytes().filter(u8::is_ascii_hexdigit).collect();
    let pairs = digits.chunks(2).map(|pair| str::from_utf8(pair).unwrap());
    let bytes: Vec<_> = pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect();
    SaveFile::read(&bytes).unwrap()
}

/// A game of this one plugin that begins on this day.
fn beginning(year: u16, month: u8, day: u8) -> Simulation {
    let records: Vec<RecordSpec> = (FIRST..)
        .zip(TimeGlobal::ALL)
        .map(|(local, shows)| {
            let number = match shows {
                TimeGlobal::Hour => 8.0,
                TimeGlobal::Scale => 30.0,
                _ => 0.0,
            };
            let name = format!("{}\0", shows.name());
            a_global(local, b'f', number).sub(b"EDID", name.as_bytes())
        })
        .collect();
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let first_day = FirstDay::new(year, month, day).unwrap();
    let open = |plugin: &_| plugins.open(plugin);
    let (game, problems) = Simulation::start_on(first_day, setup, open).unwrap();
    assert_eq!(problems, []);
    game
}

/// The day, the month and the year, as a script reads them.
fn shown(game: &Simulation) -> [f32; 3] {
    let globals = game.sim().world().stores();
    let globals = globals.get(nvsim_script::stores::globals::GLOBALS);
    [1, 2, 3].map(|at| *globals.get(id(0, FIRST + at)).unwrap())
}

#[test]
fn a_save_of_new_vegas_from_before_goes_on_with_the_same_date() {
    let mut game = beginning(2281, 10, 13);
    let report = game.load(saved()).unwrap();
    let time = SectionId::new("time");
    assert_eq!(report.brought_up.get(&time), Some(&2));
    let new_year = Date {
        year: 2282,
        month: 0,
        day: 1,
    };
    let clock = clock_in(game.sim().world().stores());
    assert_eq!(clock.date(), new_year);
    // The old program had set the globals to its own date, and nothing changes when this one does.
    assert_eq!(shown(&game), [1.0, 0.0, 2282.0]);
    game.sim_mut().run(1, |_| ());
    assert_eq!(shown(&game), [1.0, 0.0, 2282.0]);
    let hour = clock.now().hour();
    // 20:00 and 10 ticks, at half a minute of the game for a second.
    assert!((hour - (20.0 + 10.0 / 7200.0)).abs() < 1e-5, "{hour}");
}

#[test]
fn a_save_from_before_goes_on_from_the_day_of_the_game_that_loads_it() {
    let mut game = beginning(2277, 8, 17);
    game.load(saved()).unwrap();
    let date = Date {
        year: 2277,
        month: 10,
        day: 5,
    };
    assert_eq!(clock_in(game.sim().world().stores()).date(), date);
    // From now on its own saves say it, whatever another program was told.
    let mut other = beginning(2281, 10, 13);
    other.load(game.save().unwrap()).unwrap();
    assert_eq!(clock_in(other.sim().world().stores()).date(), date);
    other.sim_mut().run(1, |_| ());
    assert_eq!(shown(&other), [5.0, 10.0, 2277.0]);
}
