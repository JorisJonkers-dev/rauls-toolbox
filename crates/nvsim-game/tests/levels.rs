// SPDX-License-Identifier: GPL-3.0-only

//! The level and the experience of a character, from the settings of the plugins to the save.
//!
//! The world, the game and all numbers here are made up: a table of levels with 100 experience for the first step, 50
//! more for each following one, and 4 as the highest level, as settings of the plugin.

use nvdata_records::{Game as Layouts, Schema};
use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::{give_experience, join, take_level};
use nvsim_actors::stores::levels::LEVELS;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::{ActorCommand, ActorEvent, CharacterId, Progress};
use nvsim_core::{Answer, CommandEnvelope, CommandSource, EventSeq, Grants, PeerId, Precision};
use nvsim_game::{Command, Event, GameTable, Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells};
use nvsim_time::TimeCommand;
use nvsim_time::commands::set_scale;
use nvsim_world::Space;

const ROOM: u32 = 0x10;
const PERSON: u32 = 0x11;

/// The made-up table of levels, as settings of the plugin.
const TABLE: [(&str, f32); 3] = [
    ("iXPBase", 100.0),
    ("iXPBumpBase", 50.0),
    ("iMaxCharacterLevel", 4.0),
];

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
    /// The place with these settings in its plugin, in the layouts of New Vegas and with nothing known of the game.
    fn new(settings: &[(&str, f32)]) -> Self {
        let file = with(place(), 0x800, settings);
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let schema = Schema::builtin(Layouts::FalloutNewVegas).unwrap();
        let setup = Setup {
            order: plugins.order().clone(),
            records: plugins.records(),
            schema: &schema,
            mods: Vec::new(),
            grants: Grants::new().with_everything(CommandSource::Lab),
            systems: Vec::new(),
        };
        let open = |plugin: &_| plugins.open(plugin);
        let table = GameTable::default();
        let (simulation, problems) = Simulation::start_as(&table, setup, open).unwrap();
        assert_eq!(problems, []);
        let mut game = Self { simulation, seq: 0 };
        game.does(TimeCommand::from(set_scale::Command { scale: 0.0 }));
        game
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

    /// The player plays this character.
    fn comes(&mut self, player: PeerId, character: u64) {
        let command = join::Command {
            player,
            character: CharacterId(character),
            base: id(0, PERSON),
            space: Space::Inside(id(0, ROOM)),
            at: [0.0; 3],
            around: 0,
        };
        self.does(ActorCommand::from(command));
    }

    /// Gives the body this much experience.
    fn give(&mut self, body: FormId, amount: i64) {
        let command = give_experience::Command {
            person: body,
            amount,
        };
        self.does(ActorCommand::from(command));
    }

    /// Takes the level of the body.
    fn take(&mut self, body: FormId) {
        self.does(ActorCommand::from(take_level::Command { person: body }));
    }

    /// The body of a player who is in the world.
    fn body(&self, player: PeerId) -> FormId {
        let stores = self.simulation.sim().world().stores();
        let mut players = stores.get(PLAYERS).iter();
        players
            .find_map(|(body, character)| (character.player() == Some(player)).then_some(body))
            .unwrap()
    }

    /// The level and the experience of a body, as new when nobody changed them.
    fn progress(&self, body: FormId) -> Progress {
        let stores = self.simulation.sim().world().stores();
        stores.get(LEVELS).get(body).copied().unwrap_or_default()
    }

    /// Every event that a level was reached, with how many levels, as far as they are still kept.
    fn reached(&self) -> Vec<(FormId, u32)> {
        let events = self.simulation.sim().world().events();
        let from = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        from.unwrap()
            .filter_map(|record| match &record.event {
                Event::Actors(ActorEvent::LevelReached(reached)) => {
                    Some((reached.person, reached.levels))
                }
                _ => None,
            })
            .collect()
    }

    /// The hash of the stores, without the tick.
    fn digest(&self) -> nvbase_digest::Sha256 {
        self.simulation
            .sim()
            .world()
            .stores()
            .digest(Precision::Exact)
    }
}

/// A gift that is enough for two levels raises two, and one event says how many.
#[test]
fn a_gift_enough_for_two_levels_raises_two() {
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    game.give(body, 250);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 1,
            experience: 250
        }
    );
    assert_eq!(game.reached(), []);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 3,
            experience: 0
        }
    );
    assert_eq!(game.reached(), [(body, 2)]);
    // What is left counts towards the next level.
    game.give(body, 200);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 4,
            experience: 0
        }
    );
    assert_eq!(game.reached(), [(body, 2), (body, 1)]);
}

/// A gift exactly at the border raises the level, and one less does not.
#[test]
fn a_gift_exactly_at_the_border() {
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    game.give(body, 99);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 1,
            experience: 99
        }
    );
    assert_eq!(game.reached(), []);
    game.give(body, 1);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 2,
            experience: 0
        }
    );
    assert_eq!(game.reached(), [(body, 1)]);
}

/// At the highest level no level is taken, but experience is still counted.
#[test]
fn at_the_highest_level_experience_is_counted_and_no_level_is_taken() {
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    // The three steps of the made-up table are 100, 150 and 200.
    game.give(body, 450);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 4,
            experience: 0
        }
    );
    assert_eq!(game.reached(), [(body, 3)]);
    // A gift at the highest level is counted, and no level is taken from it.
    game.give(body, 1000);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 4,
            experience: 1000
        }
    );
    assert_eq!(game.reached(), [(body, 3)]);
    // Experience counted before the highest level was reached stays counted.
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    game.give(body, 1000);
    game.take(body);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 4,
            experience: 550
        }
    );
    assert_eq!(game.reached(), [(body, 3)]);
}

/// Two players have their own level and experience.
#[test]
fn two_players_have_their_own() {
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    game.comes(PeerId(1), 2);
    let (ann, bob) = (game.body(PeerId(0)), game.body(PeerId(1)));
    game.give(ann, 250);
    game.take(ann);
    assert_eq!(
        game.progress(ann),
        Progress {
            level: 3,
            experience: 0
        }
    );
    assert_eq!(game.progress(bob), Progress::default());
    assert_eq!(game.reached(), [(ann, 2)]);
    game.give(bob, 100);
    game.take(bob);
    assert_eq!(
        game.progress(bob),
        Progress {
            level: 2,
            experience: 0
        }
    );
    assert_eq!(
        game.progress(ann),
        Progress {
            level: 3,
            experience: 0
        }
    );
    assert_eq!(game.reached(), [(ann, 2), (bob, 1)]);
}

/// A game that is saved and loaded in the middle has the level and the experience it had, and goes on the same way.
#[test]
fn a_save_in_the_middle_keeps_the_level() {
    let mut game = Game::new(&TABLE);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    game.give(body, 250);
    game.take(body);
    game.give(body, 75);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 3,
            experience: 75
        }
    );
    let saved = game.simulation.save().unwrap();
    let mut again = Game::new(&TABLE);
    again.simulation.load(saved).unwrap();
    again.seq = game.seq;
    assert_eq!(again.body(PeerId(0)), body);
    assert_eq!(again.digest(), game.digest());
    assert_eq!(
        again.progress(body),
        Progress {
            level: 3,
            experience: 75
        }
    );
    // Both go on in the same way: 125 more make the 200 that level 4 needs.
    for one in [&mut game, &mut again] {
        one.give(body, 125);
        one.take(body);
    }
    assert_eq!(
        game.progress(body),
        Progress {
            level: 4,
            experience: 0
        }
    );
    assert_eq!(again.progress(body), game.progress(body));
    assert_eq!(again.digest(), game.digest());
    assert_eq!(again.reached().last(), game.reached().last());
    assert_eq!(again.reached().last(), Some(&(body, 1)));
}

/// Without the settings no level can be taken, and the refusal says so; a gift counts all the same.
#[test]
fn without_the_settings_no_level_is_taken() {
    let mut game = Game::new(&[]);
    game.comes(PeerId(0), 1);
    let body = game.body(PeerId(0));
    game.give(body, 250);
    assert_eq!(
        game.progress(body),
        Progress {
            level: 1,
            experience: 250
        }
    );
    assert_eq!(
        game.refusal(ActorCommand::from(take_level::Command { person: body })),
        Some("it is not known how much experience a level needs".to_owned())
    );
    assert_eq!(game.reached(), []);
}
