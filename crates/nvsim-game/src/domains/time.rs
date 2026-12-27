// SPDX-License-Identifier: GPL-3.0-only

//! The clock of the game, the globals that show it, and which cells are reset.

pub use nvsim_time::{TimeCommand as Command, TimeEvent as Event};

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, SimSystem, SystemId};
use nvsim_script::stores::globals::{GLOBALS, set_global};
use nvsim_time::forms::global::shown;
use nvsim_time::stores::cells::{CELLS, only_in};
use nvsim_time::stores::clock::{CLOCK, clock};
use nvsim_time::stores::pause::close;
use nvsim_time::stores::rules::RULES;
use nvsim_time::{Advance, TimeGlobal, TimeSection};
use nvsim_world::stores::attended::ATTENDED;

use crate::Parts;
use crate::parts::{Given, Kept, Phase};

/// Keeps the clock and the globals that show it the same, at the end of every tick.
///
/// The clock is the state. What a script or a command wrote into such a global in this tick goes to the clock first.
/// Then each of them shows the clock, also one whose new number the clock did not take, such as another day.
struct TimeGlobals(Vec<(FormId, TimeGlobal)>);

impl TimeGlobals {
    const ID: SystemId = SystemId("time.globals");

    /// The system for the globals of these plugins, unless none of them shows the time.
    fn of(given: Given<'_>) -> Option<Box<dyn SimSystem<crate::Event>>> {
        let all: Vec<_> = shown(given.forms).collect();
        (!all.is_empty()).then(|| Box::new(Self(all)) as Box<_>)
    }
}

impl SimSystem<crate::Event> for TimeGlobals {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().writes(CLOCK).writes(GLOBALS);
        access.after(Advance::ID)
    }

    fn run(&self, change: &mut Change<'_, crate::Event>) {
        for (global, shows) in &self.0 {
            let globals = change.read(GLOBALS);
            // This system wrote it in the tick before, so a mark of this tick is that of somebody else.
            let mark = globals
                .mark(*global)
                .filter(|mark| mark.tick == change.tick());
            if let Some(number) = mark.and_then(|_| globals.get(*global)).copied() {
                // Nobody waits for an answer: a global takes every number, and the next lines put this one right.
                let _ = shows.set(change, number);
            }
        }
        let now = clock(change);
        for (global, shows) in &self.0 {
            // One whose number could not be read is no global for a script, and there is nothing to set.
            let _ = set_global(change, *global, shows.of(&now).into());
        }
    }
}

/// Says in which cells the players are: in every one that is near one of them. So a cell can only expire while nobody is
/// near it, and it is reset in the tick in which somebody comes near it again.
struct Visits;

impl Visits {
    const ID: SystemId = SystemId("time.cells");
}

impl SimSystem<crate::Event> for Visits {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(ATTENDED).reads(CLOCK);
        access.reads(RULES).writes(CELLS)
    }

    fn run(&self, change: &mut Change<'_, crate::Event>) {
        let near = change.read(ATTENDED).iter().map(|(cell, _)| cell);
        only_in(change, &near.collect());
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_time::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_time::stores::register);
    for system in nvsim_time::systems() {
        parts.systems.push((Phase::Time, system));
    }
    parts.systems.push((Phase::Near, Box::new(Visits)));
    // A script of a line can set the hour, so it runs at the end, and while the world rests too.
    parts.systems_from.push((Phase::End, TimeGlobals::of));
    parts.answer([("GetCurrentTime", 18, |change, _| {
        Ok(clock(change).now().hour())
    })]);
    parts.sections.push(Kept {
        on_load: Some(close),
        ..Kept::of::<TimeSection>()
    });
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::Precision;
    use nvsim_script::ScriptCommand;
    use nvsim_script::commands::set_global;
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_testkit::records::{healthy, joins_in};
    use nvsim_testkit::script::{Line, Script, a_global, global, num, op, scripted, set_global};
    use nvsim_testkit::{Plugins, id, one_room, placed};
    use nvsim_time::commands::{pass, set_scale};
    use nvsim_time::stores::clock::clock_in;
    use nvsim_time::{Date, FirstDay};

    use super::*;
    use crate::Simulation;
    use crate::testing::{lab, setup};

    /// The globals of the time, from this id on in the order of [`TimeGlobal::ALL`].
    const FIRST: u32 = 0x30;
    const HOUR: u32 = FIRST;
    const DAY: u32 = FIRST + 1;
    const SCALE: u32 = FIRST + 5;
    /// Where the one with the script is, and whom a player plays who comes there so that it runs.
    const ROOM: u32 = 0x80;
    const PERSON: u32 = 8;
    /// A global that shows nothing.
    const OWN: u32 = 0x40;

    /// A game that starts at 8:00 of 13 October 2150 with the clock standing still, and with one reference that runs
    /// `lines`.
    fn game(lines: impl IntoIterator<Item = Line>) -> Simulation {
        beginning((2150, 10, 13), lines)
    }

    /// The same for a game that begins on another day.
    fn beginning(
        (year, month, day): (u16, u8, u8),
        lines: impl IntoIterator<Item = Line>,
    ) -> Simulation {
        let mut records: Vec<RecordSpec> = (FIRST..)
            .zip(TimeGlobal::ALL)
            .map(|(local, shows)| {
                let number = if shows == TimeGlobal::Hour { 8.0 } else { 0.0 };
                let kind = if shows == TimeGlobal::Scale {
                    b's'
                } else {
                    b'f'
                };
                a_global(local, kind, number).sub(b"EDID", format!("{}\0", shows.name()).as_bytes())
            })
            .collect();
        let script = Script::new().block(GAME_MODE, lines);
        records.extend([
            a_global(OWN, b'f', 0.0),
            script.record(0x20),
            scripted(7, 0x20),
            healthy(RecordSpec::new(b"NPC_", PERSON), 100),
        ]);
        let here = placed(0x10, 7, [0.0; 3]);
        let file = one_room(records, ROOM, vec![here]);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let first_day = FirstDay::new(year, month, day).unwrap();
        let open = |plugin: &_| plugins.open(plugin);
        let started = Simulation::start_on(first_day, setup(&plugins), open);
        let (simulation, problems) = started.unwrap();
        assert_eq!(problems, []);
        simulation
    }

    fn holds(game: &Simulation, global: u32) -> f32 {
        *game
            .sim()
            .world()
            .stores()
            .get(GLOBALS)
            .get(id(0, global))
            .unwrap()
    }

    /// The day and the hour.
    fn time(game: &Simulation) -> (u8, f32) {
        let clock = clock_in(game.sim().world().stores());
        (clock.date().day, clock.now().hour())
    }

    /// Somebody plays from the next tick on, so the script runs.
    fn plays(game: &mut Simulation, seq: u64) {
        lab::send(game, seq, joins_in(ROOM, 0, PERSON, [0.0; 3]).into());
    }

    fn write(game: &mut Simulation, seq: u64, global: u32, number: f64) {
        let global = id(0, global);
        let command = ScriptCommand::from(set_global::Command { global, number });
        lab::send(game, seq, command.into());
    }

    #[test]
    fn a_script_reads_the_clock_and_sets_it() {
        // At 8:00 it is 20:00 of the same day in the same tick, and the script has seen the 8.
        let evening = [global(HOUR), num("12"), op("+")];
        let mut game = game([set_global(OWN, [global(HOUR)]), set_global(HOUR, evening)]);
        plays(&mut game, 1);
        game.sim_mut().run(1, |_| ());
        assert_eq!((holds(&game, OWN), holds(&game, HOUR)), (8.0, 20.0));
        assert_eq!(time(&game), (13, 20.0));
        // 32 o'clock is 8 o'clock of the next day.
        game.sim_mut().run(1, |_| ());
        assert_eq!((holds(&game, HOUR), holds(&game, DAY)), (8.0, 14.0));
        assert_eq!(time(&game), (14, 8.0));
    }

    #[test]
    fn the_globals_follow_the_clock_and_a_number_that_it_does_not_take_is_gone() {
        let mut game = game([]);
        // A jump and a write in one tick: the hour that somebody sets is one of the new day.
        lab::send(
            &mut game,
            1,
            Command::from(pass::Command { hours: 24.0 }).into(),
        );
        write(&mut game, 2, HOUR, 13.0);
        write(&mut game, 3, DAY, 3.0);
        game.sim_mut().run(1, |_| ());
        assert_eq!((holds(&game, HOUR), holds(&game, DAY)), (13.0, 14.0));
        assert_eq!(time(&game), (14, 13.0));
        // The global of the scale is a whole number, and the clock keeps the fraction that another command gave it.
        let scale = 7.5;
        lab::send(
            &mut game,
            4,
            Command::from(set_scale::Command { scale }).into(),
        );
        game.sim_mut().run(3, |_| ());
        assert_eq!(holds(&game, SCALE), 7.0);
        let clock = clock_in(game.sim().world().stores());
        assert_eq!(clock.scale().get(), scale);
        assert_eq!(holds(&game, HOUR), clock.now().hour());
        write(&mut game, 5, SCALE, 0.0);
        game.sim_mut().run(1, |_| ());
        assert_eq!(clock_in(game.sim().world().stores()).scale().get(), 0.0);
    }

    #[test]
    fn a_game_begins_on_its_own_day_and_whoever_goes_on_with_it_has_the_same_date() {
        let date = |game: &Simulation| clock_in(game.sim().world().stores()).date();
        let shown = |game: &Simulation| [DAY, FIRST + 2, FIRST + 3].map(|part| holds(game, part));
        let mut host = beginning((2140, 8, 17), []);
        // The globals of the plugins say 0 for all three.
        host.sim_mut().run(1, |_| ());
        assert_eq!(shown(&host), [17.0, 7.0, 2140.0]);
        let hours = 24.0 * 15.0;
        lab::send(&mut host, 1, Command::from(pass::Command { hours }).into());
        host.sim_mut().run(1, |_| ());
        let first_of_september = Date {
            year: 2140,
            month: 8,
            day: 1,
        };
        assert_eq!(date(&host), first_of_september);

        // Even a machine that was told another day has that of the save, whether it joins or loads.
        let save = host.save().unwrap();
        let (mut joined, mut loaded) = (game([]), game([]));
        joined.join(save.clone()).unwrap();
        loaded.load(save).unwrap();
        write(&mut host, 2, HOUR, 32.0);
        for guest in [&mut joined, &mut loaded] {
            assert_eq!(date(guest), first_of_september);
            write(guest, 2, HOUR, 32.0);
            guest.sim_mut().run(1, |_| ());
        }
        host.sim_mut().run(1, |_| ());
        for guest in [&joined, &loaded] {
            assert_eq!(shown(guest), [2.0, 8.0, 2140.0]);
            let stores = guest.sim().world().stores();
            let of_host = host.sim().world().stores();
            assert_eq!(
                stores.digest(Precision::Exact),
                of_host.digest(Precision::Exact)
            );
        }
    }

    #[test]
    fn a_game_goes_on_from_a_save_at_the_same_time() {
        let start = || game([set_global(HOUR, [global(HOUR), num("0.3"), op("+")])]);
        let digest = |game: &Simulation| game.sim().world().stores().digest(Precision::Exact);
        let mut never_saved = start();
        write(&mut never_saved, 1, SCALE, 30.0);
        plays(&mut never_saved, 2);
        for hour in (1..=4_u8).map(|times| 8.0 + 0.3 * f32::from(times)) {
            let save = never_saved.save().unwrap();
            let (mut loaded, mut joined) = (start(), start());
            loaded.load(save.clone()).unwrap();
            joined.join(save).unwrap();
            for game in [&mut never_saved, &mut loaded, &mut joined] {
                game.sim_mut().run(1, |_| ());
            }
            assert_eq!(digest(&loaded), digest(&never_saved));
            assert_eq!(digest(&joined), digest(&never_saved));
            assert!((holds(&loaded, HOUR) - hour).abs() < 0.01, "the script ran");
        }
    }
}
