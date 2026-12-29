// SPDX-License-Identifier: GPL-3.0-only

//! The rules in which the games differ come from the plugins, and from the table of the game for what they do not hold.
//!
//! The world, the games and all numbers here are made up.

use nvdata_records::{Game as Layouts, Schema};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::{change_value, join, leave};
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::values::ValueChange;
use nvsim_actors::{ActorCommand, ActorValue, CharacterId, People, ValueNames};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, Grants, PeerId, Precision};
use nvsim_game::{Command, GameTable, NewGame, Setup, Simulation, used_settings};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells};
use nvsim_time::commands::{pass, set_scale};
use nvsim_time::stores::cells::CELLS;
use nvsim_time::stores::clock::clock_in;
use nvsim_time::{FirstDay, TimeCommand};
use nvsim_world::Space;

const ROOM: u32 = 0x10;
const PERSON: u32 = 0x11;

const HOURS: &str = "iHoursToRespawnCell";
const POINTS: [&str; 2] = ["fAVDActionPointsBase", "fAVDActionPointsMult"];
const LOAD: [&str; 2] = ["fAVDCarryWeightsBase", "fAVDCarryWeightMult"];

/// A plugin with a room and a person with 5 of every attribute.
fn place() -> PluginFile {
    let attributes = [&50_i32.to_le_bytes()[..], &[5; 7]].concat();
    let person = RecordSpec::new(b"NPC_", PERSON).sub(b"DATA", &attributes);
    PluginFile::new()
        .group(GroupSpec::top(b"NPC_").record(person))
        .group(inner_cells(vec![CellSpec::new(
            cell(ROOM, None),
            Vec::new(),
        )]))
}

/// The same with these settings, whose ids count from the first one.
fn with(file: PluginFile, first: u32, settings: &[(&str, f32)]) -> PluginFile {
    let records = (first..).zip(settings).map(|(local, (name, number))| {
        let value = if name.starts_with('i') {
            // The numbers here are small.
            #[allow(clippy::cast_possible_truncation)]
            (*number as i32).to_le_bytes()
        } else {
            number.to_le_bytes()
        };
        RecordSpec::new(b"GMST", local)
            .sub(b"EDID", format!("{name}\0").as_bytes())
            .sub(b"DATA", &value)
    });
    file.group(records.fold(GroupSpec::top(b"GMST"), GroupSpec::record))
}

struct Game {
    simulation: Simulation,
    seq: u64,
}

impl Game {
    fn new(files: &[(&str, PluginFile)], layouts: Layouts, table: &GameTable) -> Self {
        let plugins = Plugins::from_files(files);
        let schema = Schema::builtin(layouts).unwrap();
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: &schema,
            plan_digest: [0; 32].into(),
            mods: Vec::new(),
            grants: Grants::new().with_everything(CommandSource::Lab),
            systems: Vec::new(),
        };
        let open = |plugin: &_| plugins.open(plugin);
        let (simulation, problems) = Simulation::start_as(table, setup, open).unwrap();
        assert_eq!(problems, []);
        let mut game = Self { simulation, seq: 0 };
        game.does(TimeCommand::from(set_scale::Command { scale: 0.0 }));
        game
    }

    /// The place with these settings in its plugin, in the layouts of New Vegas and with nothing known of the game.
    fn of(settings: &[(&str, f32)]) -> Self {
        let file = with(place(), 0x800, settings);
        let game = GameTable::default();
        Self::new(&[("Base.esm", file)], Layouts::FalloutNewVegas, &game)
    }

    fn does(&mut self, command: impl Into<Command>) {
        assert_eq!(self.refusal(command), None);
    }

    /// Sends a command, makes one tick, and returns why it was refused, if it was.
    fn refusal(&mut self, command: impl Into<Command>) -> Option<String> {
        self.seq += 1;
        let sim = self.simulation.sim_mut();
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.seq,
            tick: sim.next_tick(),
            command: command.into(),
        };
        sim.queue(envelope).unwrap();
        let mut refusal = None;
        sim.run(1, |step| {
            for said in &step.report.answers {
                if let Answer::Refused(reason) = &said.answer {
                    refusal = Some(reason.to_string());
                }
            }
        });
        refusal
    }

    fn comes(&mut self) {
        let command = join::Command {
            player: PeerId(0),
            character: CharacterId(1),
            base: id(0, PERSON),
            space: Space::Inside(id(0, ROOM)),
            at: [0.0; 3],
            around: 0,
        };
        self.does(ActorCommand::from(command));
    }

    fn goes(&mut self) {
        self.does(ActorCommand::from(leave::Command { player: PeerId(0) }));
        // The tick after it finds nobody near the room any more.
        self.waits(0.0);
    }

    fn waits(&mut self, hours: f32) {
        self.does(TimeCommand::from(pass::Command { hours }));
    }

    /// Whether the room is reset when the player comes back now.
    fn is_reset_when_he_comes(&mut self) -> bool {
        self.comes();
        self.waits(0.0);
        let stores = self.simulation.sim().world().stores();
        let visit = stores.get(CELLS).get(id(0, ROOM)).unwrap();
        visit.reset_in.is_some()
    }

    /// What the player has of a value.
    fn has(&self, value: ActorValue) -> Option<f32> {
        let stores = self.simulation.sim().world().stores();
        let (body, _) = stores.get(PLAYERS).iter().next().unwrap();
        People::of(stores).now(body, value).ok()
    }

    /// Goes on in this game from what another one saved.
    fn goes_on_from(&mut self, other: &Self) {
        self.simulation
            .load(other.simulation.save().unwrap())
            .unwrap();
        self.seq = other.seq;
    }
}

/// Three points and hours that both games have, with other numbers.
fn numbers(base: f32, factor: f32, hours: f32) -> [(&'static str, f32); 3] {
    [(POINTS[0], base), (POINTS[1], factor), (HOURS, hours)]
}

#[test]
fn the_same_place_with_the_plugins_of_each_game_gives_the_numbers_of_each() {
    for (layouts, settings, points, hours) in [
        (Layouts::FalloutNewVegas, numbers(40.0, 3.0, 7.0), 55.0, 7.0),
        (Layouts::Fallout3, numbers(30.0, 2.0, 11.0), 40.0, 11.0),
    ] {
        let file = || with(place(), 0x800, &settings);
        for (waits, resets) in [(hours - 1.0, false), (hours, true)] {
            let table = GameTable::default();
            let mut game = Game::new(&[("Base.esm", file())], layouts, &table);
            game.comes();
            assert_eq!(game.has(ActorValue::ACTION_POINTS), Some(points));
            // The plugin says nothing of the load, and neither does a table.
            assert_eq!(game.has(ActorValue::CARRY_WEIGHT), None);
            game.goes();
            game.waits(waits);
            assert_eq!(game.is_reset_when_he_comes(), resets, "{waits} of {hours}");
        }
    }
}

#[test]
fn a_plugin_wins_over_the_table_and_a_later_plugin_over_an_earlier_one() {
    let table = GameTable {
        settings: vec![
            (POINTS[0], 1.0),
            (LOAD[0], 100.0),
            (LOAD[1], 4.0),
            (HOURS, 9.0),
        ],
        ..GameTable::default()
    };
    let base = with(place(), 0x800, &numbers(40.0, 3.0, 7.0));
    let own = |settings: &[(&str, f32)]| {
        with(PluginFile::new().master("Base.esm"), 0x0100_0800, settings)
    };
    let first = own(&[(POINTS[0], 41.0), (HOURS, 3.0)]);
    let last = own(&[(POINTS[0], 42.0)]);
    let files = [("Base.esm", base), ("First.esp", first), ("Last.esp", last)];
    let mut game = Game::new(&files, Layouts::FalloutNewVegas, &table);
    game.comes();
    assert_eq!(game.has(ActorValue::ACTION_POINTS), Some(57.0));
    assert_eq!(game.has(ActorValue::CARRY_WEIGHT), Some(120.0));
    assert_eq!(game.simulation.rules().time.hours_to_respawn, Some(3));
}

#[test]
fn a_value_has_the_name_that_the_game_gives_it_and_one_that_it_has_not_is_refused() {
    let older = GameTable {
        value_names: ValueNames::new(73, &[(41, "Slings")]),
        ..GameTable::default()
    };
    for (table, name, hunger) in [
        (GameTable::default(), "Guns", None),
        (
            older,
            "Slings",
            Some("there is no actor value 74: they go from 0 to 72"),
        ),
    ] {
        let files = [("Base.esm", place())];
        let mut game = Game::new(&files, Layouts::FalloutNewVegas, &table);
        game.comes();
        let stores = game.simulation.sim().world().stores();
        let (person, _) = stores.get(PLAYERS).iter().next().unwrap();
        let mut changes = |value: u8, number| {
            let what = ValueChange::Damage(number);
            let by = None;
            let command = change_value::Command {
                person,
                value,
                what,
                by,
            };
            game.refusal(ActorCommand::from(command))
        };
        let refused = format!("nobody takes or restores -1 of {name}: it has to be 0 or more");
        assert_eq!(changes(41, -1.0), Some(refused));
        assert_eq!(changes(41, 1.0), None);
        assert_eq!(changes(74, 1.0).as_deref(), hunger);
    }
}

/// A save has no copy of a rule, so nothing in it can disagree with the plugins.
#[test]
fn a_save_goes_on_with_the_rules_of_the_plugins_that_are_there_now() {
    let mut before = Game::of(&numbers(40.0, 3.0, 72.0));
    before.comes();
    before.goes();
    before.waits(30.0);
    for (settings, points, resets) in [
        (&numbers(40.0, 3.0, 72.0)[..], Some(55.0), false),
        // The mod says fewer hours now. They count for the hours that are gone too.
        (&numbers(50.0, 1.0, 24.0), Some(55.0), true),
        (&numbers(10.0, 1.0, 100.0), Some(15.0), false),
        // The mod with the settings is gone.
        (&[], None, false),
    ] {
        let mut after = Game::of(settings);
        after.goes_on_from(&before);
        assert_eq!(after.is_reset_when_he_comes(), resets, "{settings:?}");
        assert_eq!(after.has(ActorValue::ACTION_POINTS), points);
        // Saving again takes nothing of the rules along.
        let mut back = Game::of(&numbers(40.0, 3.0, 72.0));
        back.goes_on_from(&after);
        assert_eq!(back.has(ActorValue::ACTION_POINTS), Some(55.0));
    }
}

#[test]
fn whoever_joins_a_session_has_the_same_rules_from_the_same_plugins() {
    let settings = numbers(40.0, 3.0, 7.0);
    let (mut host, mut guest) = (Game::of(&settings), Game::of(&settings));
    host.comes();
    host.goes();
    guest
        .simulation
        .join(host.simulation.save().unwrap())
        .unwrap();
    guest.seq = host.seq;
    for game in [&mut host, &mut guest] {
        game.waits(7.0);
        assert!(game.is_reset_when_he_comes());
    }
    let digest = |game: &Game| {
        let stores = game.simulation.sim().world().stores();
        stores.digest(Precision::Exact)
    };
    assert_eq!(digest(&host), digest(&guest));
    // Other settings are another state from the first tick on, so two machines that differ find out at once.
    let other = Game::of(&numbers(40.0, 3.0, 8.0));
    assert_ne!(digest(&other), digest(&Game::of(&settings)));
}

#[test]
fn a_new_game_from_what_another_one_read_has_the_rules_of_its_plugins_and_of_its_table() {
    let first_day = FirstDay::new(2100, 2, 3).unwrap();
    let table = GameTable {
        first_day,
        settings: vec![(LOAD[0], 100.0), (LOAD[1], 4.0)],
        ..GameTable::default()
    };
    let file = with(place(), 0x800, &numbers(40.0, 3.0, 7.0));
    let mut first = Game::new(&[("Base.esm", file)], Layouts::FalloutNewVegas, &table);
    first.comes();
    first.waits(30.0);
    let new = NewGame {
        plan_digest: [0; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let simulation = Simulation::start_again(first.simulation.plugins(), new).unwrap();
    assert_eq!(simulation.rules(), first.simulation.rules());
    let mut again = Game { simulation, seq: 0 };
    let date = |game: &Game| clock_in(game.simulation.sim().world().stores()).date();
    assert_eq!(date(&again), first_day.after(0));
    assert_ne!(date(&first), date(&again));
    again.comes();
    assert_eq!(again.has(ActorValue::ACTION_POINTS), Some(55.0));
    assert_eq!(again.has(ActorValue::CARRY_WEIGHT), Some(120.0));
}

#[test]
fn every_setting_that_is_used_is_named_once() {
    let mut names: Vec<_> = used_settings().map(str::to_lowercase).collect();
    let all = names.len();
    names.sort();
    names.dedup();
    assert_eq!((names.len(), all), (9, 9));
}
