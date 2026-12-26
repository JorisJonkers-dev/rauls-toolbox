// SPDX-License-Identifier: GPL-3.0-only

//! A made-up village that players can play from the start to the end: they walk over its land, talk to a smith, find the
//! ring that he has lost, bring it back and get their coins.
//!
//! [`village`] is its plugin, and [`errand`] is what the players do in it. A [`Visitor`] does that by looking at the game,
//! so it is played in one program tick by tick and in a session over a bad link alike.

use std::collections::VecDeque;

use nvdata_script::{Catalogue, SYNTHETIC_OPCODES_FROM};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::commands::{steer, use_};
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_actors::{ActorCommand, Walk};
use nvsim_core::{PeerId, Stores};
use nvsim_dialogue::commands::{choose, over};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_dialogue::{DialogueCommand, Now};
use nvsim_game::Command;
use nvsim_script::FunctionTable;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_world::Space;
use nvsim_world::stores::positions::POSITIONS;

use crate::records::{
    GOODBYE, Topic, WORLD, Whom, asks, choices, ground, healthy, holder, line, objective, quest,
    stage, topics, world,
};
use crate::script::{Arg, Line, On, Script, a_global, global, num, op, set_global};
use crate::{Plugins, id, placed};

/// The functions that the scripts of the tests call. The place in this list is the made-up number of each, because no page
/// gives the numbers.
const CALLED: [&str; 15] = [
    "GetStage",
    "SetStage",
    "StartQuest",
    "StopQuest",
    "GetObjectiveDisplayed",
    "GetObjectiveCompleted",
    "SetObjectiveDisplayed",
    "SetObjectiveCompleted",
    "GetItemCount",
    "AddItem",
    "RemoveItem",
    "GetDistance",
    "ShowMessage",
    "Enable",
    "Disable",
];
const FIRST: u32 = SYNTHETIC_OPCODES_FROM + 0x50;

/// The player as a script names him. No plugin here has him.
pub const PLAYER: On = On::Form(0x14);

/// The script functions about quests and things with their bodies, and with numbers that are made up.
///
/// # Panics
///
/// Panics when one of them has no body.
#[must_use]
pub fn functions() -> FunctionTable {
    let catalogue = Catalogue::builtin().expect("the catalogue is part of the program");
    let mut groups = catalogue.groups().to_vec();
    for row in groups.iter_mut().flat_map(|group| &mut group.functions) {
        let is_called = CALLED.contains(&row.name.as_str());
        row.opcode = is_called.then(|| u32::from(number(&row.name)));
    }
    let mut table = FunctionTable::new(Catalogue::from_groups(groups), &WITH_A_TRAIT);
    nvsim_script::functions::register(&mut table);
    nvsim_items::functions::register(&mut table);
    nvsim_quests::functions::register(&mut table);
    assert!(CALLED.iter().all(|name| table.is_built(name)));
    table
}

/// The made-up number of a function.
///
/// # Panics
///
/// Panics when the function is not in the list of this file.
#[must_use]
pub fn number(name: &str) -> u16 {
    let place = CALLED.iter().position(|one| *one == name);
    let place = place.and_then(|place| u32::try_from(place).ok());
    let number = place.and_then(|place| u16::try_from(FIRST + place).ok());
    number.expect("a function of the list")
}

/// A line of a script that calls one of these functions.
#[must_use]
pub fn call(on: On, name: &str, args: &[Arg]) -> Line {
    Line::Call(on, number(name), args.to_vec())
}

/// The object of everybody who comes to the village: a person with nothing.
pub const VISITOR: u32 = 0x50;
/// The quest.
pub const ERRAND: u32 = 0x40;
/// The ring that the smith has lost.
pub const RING: u32 = 0x41;
/// The coins that he gives for it.
pub const COIN: u32 = 0x42;
/// The smith as he stands there. He is a reference whose object is a person, because the simulation does not read placed
/// people yet.
pub const SMITH: u32 = 0x60;
/// The ring as it lies there.
pub const LOST: u32 = 0x61;
/// The mill. A player has nothing to do with it.
pub const MILL: u32 = 0x62;
/// A global that the mill turns on by one in every tick in which the world does not rest.
pub const TURNS: u32 = 0x31;
/// The stage of the quest in which the smith has told what he needs.
pub const TOLD: i16 = 10;
/// The stage in which he has it.
pub const DONE: i16 = 20;
/// How many coins everybody gets who is there.
pub const REWARD: u32 = 5;

/// The space of the village.
#[must_use]
pub fn space() -> Space {
    Space::World(id(0, WORLD))
}

/// Where a player comes into the village: everybody a little further to the east.
#[must_use]
pub fn gate(player: PeerId) -> [f32; 3] {
    let (x, y) = (1000.0 + 50.0 * f32::from(player.0), 1000.0);
    [x, y, ground([x, y, 0.0])]
}

/// The plugin of the village.
#[must_use]
pub fn village() -> Plugins {
    const GREETING: u32 = 0x100;
    const WHAT: u32 = 0x200;
    let errand = || Arg::Ref(On::Form(ERRAND));
    let ring = || Arg::Ref(On::Form(RING));
    let sets = |stage: i16| call(On::Own, "SetStage", &[errand(), Arg::Int(stage.into())]);

    // Who brings the ring is thanked, and everybody else is asked for it.
    let told = asks(Whom::Speaker, 58, [ERRAND, 0], f32::from(TOLD));
    let has_it = asks(Whom::Player, 47, [RING, 0], 1.0);
    let thanks = Script::new().result([
        call(PLAYER, "RemoveItem", &[ring(), Arg::Int(1)]),
        call(
            On::Own,
            "SetObjectiveCompleted",
            &[errand(), Arg::Int(1), Arg::Int(1)],
        ),
        sets(DONE),
    ]);
    let thanks = thanks.add_to(line(GREETING + 1, ERRAND, GOODBYE, &[told, has_it]));
    let greets = choices(line(GREETING + 2, ERRAND, 0, &[]), &[WHAT]);
    let needs = Script::new().result([
        sets(TOLD),
        call(
            On::Own,
            "SetObjectiveDisplayed",
            &[errand(), Arg::Int(1), Arg::Int(1)],
        ),
    ]);
    let needs = needs.add_to(line(WHAT + 1, ERRAND, GOODBYE, &[]));
    let topics = topics([
        Topic::new(GREETING, "GREETING", [thanks, greets]),
        Topic::new(WHAT, "madeUpErrand", [needs]),
    ]);

    let coins = [Arg::Ref(On::Form(COIN)), Arg::Int(5)];
    let pays = Script::new().result([call(PLAYER, "AddItem", &coins)]);
    let quest = stage(stage(quest(ERRAND, true), TOLD), DONE);
    let mill = Script::new().block(
        GAME_MODE,
        [set_global(TURNS, [global(TURNS), num("1"), op("+")])],
    );
    let records = [
        objective(pays.add_to(quest), 1),
        a_global(0x30, b'f', 8.0).sub(b"EDID", b"GameHour\0"),
        a_global(TURNS, b'f', 0.0),
        mill.record(0x20),
        RecordSpec::new(b"ACTI", 7).sub(b"SCRI", &0x20_u32.to_le_bytes()),
        RecordSpec::new(b"MISC", RING),
        RecordSpec::new(b"MISC", COIN),
        healthy(RecordSpec::new(b"NPC_", VISITOR), 100),
        healthy(holder(*b"NPC_", 9, COIN, 20), 50),
    ];
    let stands = |local, base, x: f32, y: f32| placed(local, base, [x, y, ground([x, y, 0.0])]);
    let field = vec![
        stands(SMITH, 9, 1000.0, 1500.0),
        stands(LOST, RING, 1600.0, 1400.0),
        stands(MILL, 7, 700.0, 700.0),
    ];
    let others = records.into_iter();
    let others = others.fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let world = world([field, Vec::new(), Vec::new()]);
    let file = PluginFile::new().group(others).group(topics).group(world);
    Plugins::from_files(&[("Base.esm", file)])
}

/// A thing that a player does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Walks to the north until it is this far there.
    North(f32),
    /// Walks to the east until it is this far there.
    East(f32),
    /// Walks to the west until it is this far there.
    West(f32),
    /// Jumps on the spot.
    Jump,
    /// Talks to the smith until he has said everything, and chooses the first answer each time.
    Talk,
    /// Takes the ring.
    Take,
}

/// What a player does in the village. The first one does the errand, and the others walk about.
#[must_use]
pub fn errand(player: PeerId) -> Vec<Step> {
    if player.0 == 0 {
        let asks = [Step::North(1350.0), Step::Talk];
        let finds = [Step::East(1480.0), Step::Take];
        let brings = [Step::West(1120.0), Step::Talk, Step::North(1700.0)];
        return [&asks[..], &finds, &brings].concat();
    }
    let along = 300.0 * f32::from(player.0);
    let there = [
        Step::East(1000.0 + along),
        Step::Jump,
        Step::North(1000.0 + along),
    ];
    let back = [Step::West(900.0), Step::Jump, Step::East(2000.0 + along)];
    [there, back].concat()
}

/// A player who does one [`Step`] after the other.
#[derive(Debug)]
pub struct Visitor {
    player: PeerId,
    steps: VecDeque<Step>,
    /// How often this step was looked at.
    looks: u32,
    /// Whether what it waits for has begun.
    has_begun: bool,
}

/// After how many looks a visitor says again what it wants. A wish holds for 30 ticks.
const AGAIN: u32 = 12;

impl Visitor {
    /// The player who does the [`errand`] of this number.
    #[must_use]
    pub fn new(player: PeerId) -> Self {
        Self {
            player,
            steps: errand(player).into(),
            looks: 0,
            has_begun: false,
        }
    }

    /// Whether everything is done.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.steps.is_empty()
    }

    /// Looks at the game after a tick, and gives what the player sends now, if anything.
    pub fn looks(&mut self, stores: &Stores) -> Option<Command> {
        let step = *self.steps.front()?;
        let body = body_of(stores.get(PLAYERS), self.player)?;
        let [x, y, z] = stores.get(POSITIONS).get(body)?.xyz();
        let says = self.looks.is_multiple_of(AGAIN);
        self.looks += 1;
        let smith = id(0, SMITH);
        let talk = stores.get(TALKS).get(smith);
        let (around, is_there) = match step {
            Step::North(to) => (0, y >= to),
            Step::East(to) => (1 << 14, x >= to),
            Step::West(to) => (3 << 14, x <= to),
            Step::Jump => {
                // It says so until it is in the air. Then the step is over.
                if z > ground([x, y, z]) + 5.0 {
                    return self.next(None);
                }
                return says.then(|| walks(0, 0, true));
            }
            Step::Take if stores.get(POSITIONS).get(id(0, LOST)).is_none() => {
                return self.next(None);
            }
            Step::Take => return says.then(|| uses(LOST)),
            Step::Talk if self.has_begun && talk.is_none() => return self.next(None),
            Step::Talk => {
                let Some(talk) = talk else {
                    return says.then(|| uses(SMITH));
                };
                self.has_begun = true;
                let (speaker, player, turn) = (smith, None, talk.turn);
                let command = match &talk.now {
                    Now::Saying { .. } => DialogueCommand::from(over::Command {
                        speaker,
                        player,
                        turn,
                    }),
                    Now::Open(answers) => DialogueCommand::from(choose::Command {
                        speaker,
                        player,
                        turn,
                        topic: answers.first()?.topic,
                    }),
                    Now::Waiting { .. } | Now::Looking { .. } => return None,
                };
                return says.then(|| command.into());
            }
        };
        if is_there {
            return self.next(Some(walks(around, 0, false)));
        }
        says.then(|| walks(around, 255, false))
    }

    /// The next step begins with the next look.
    fn next(&mut self, last: Option<Command>) -> Option<Command> {
        self.steps.pop_front();
        self.looks = 0;
        self.has_begun = false;
        last
    }
}

fn uses(thing: u32) -> Command {
    let thing = id(0, thing);
    ActorCommand::from(use_::Command { thing }).into()
}

fn walks(around: u16, share: u8, jump: bool) -> Command {
    let command = steer::Command {
        walk: Walk {
            direction: 0,
            share,
        },
        around,
        up: 0,
        jump,
    };
    ActorCommand::from(command).into()
}
