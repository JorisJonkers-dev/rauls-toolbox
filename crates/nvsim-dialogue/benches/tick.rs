// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a tick with many quests and conversations: `cargo bench -p nvsim-dialogue --bench tick`.
//!
//! 500 quests run, each with an objective that is shown and has two targets with a condition. 20 people want to talk to
//! the players, so one conversation goes on and 19 wait, and 200 topics are on the top level, each with three lines of which the last can be said. Every condition
//! asks a function that gives a number at once, so the time of the functions of the game is not in it. Each line gives
//! the middle and the best of the runs. Not run in CI (docs/testing.md); the numbers in the README come from here.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nvdata_resolve::FormId;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_conditions::{Question, Reach, Unanswered};
use nvsim_core::{
    Answer, Change, CommandEnvelope, CommandSource, FormKinds, FormTable, Forms, Grants, Guarded,
    Permission, Schedule, SimLoop, SimSystem, SimWorld, Start, TickClock,
};
use nvsim_dialogue::commands::{choose, over, start};
use nvsim_dialogue::stores::talks::TALKS;
use nvsim_dialogue::{DialogueCommand, DialogueEvent, Now, Talk, Talking, Talks};
use nvsim_quests::commands::{mark_objective, player, set_stage};
use nvsim_quests::stores::progress::QUESTS;
use nvsim_quests::{Around, ObjectiveMark, QuestCommand, QuestEvent, Quests, Script, Seat};
use nvsim_testkit::{Plugins, id, schema};

const RUNS: usize = 300;
const QUESTS_RUNNING: u32 = 500;
const PEOPLE: u32 = 20;
const TOPICS: u32 = 200;

const PLACE: u32 = 0x10;
const FIRST_PERSON: u32 = 0x100;
const FIRST_QUEST: u32 = 0x1000;
/// The first of the topics. Topic `n` has the lines after it, up to the next hundred (in hexadecimal).
const FIRST_TOPIC: u32 = 0x1_0000;

enum Command {
    Quest(QuestCommand),
    Dialogue(DialogueCommand),
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        match self {
            Self::Quest(command) => command.permission(),
            Self::Dialogue(command) => command.permission(),
        }
    }
}

/// Nobody reads the events here.
struct Event;

impl From<QuestEvent> for Event {
    fn from(_: QuestEvent) -> Self {
        Self
    }
}

impl From<DialogueEvent> for Event {
    fn from(_: DialogueEvent) -> Self {
        Self
    }
}

/// Every function gives its own number.
struct Numbers;

impl Around for Numbers {
    type Event = Event;

    fn ask(&self, _: &Change<'_, Event>, question: &Question) -> Result<f32, Unanswered> {
        Ok(f32::from(question.function))
    }

    fn global(&self, _: &Change<'_, Event>, _: FormId) -> Option<f32> {
        None
    }

    fn reach(
        &self,
        _: &Change<'_, Event>,
        _: FormId,
        _: Reach,
    ) -> Result<Option<FormId>, Unanswered> {
        Ok(None)
    }

    fn run(&self, _: &mut Change<'_, Event>, _: &Script) -> Result<(), String> {
        Ok(())
    }
}

impl Talking for Numbers {
    fn challenge(
        &self,
        _: &Change<'_, Event>,
        _: FormId,
        _: Option<FormId>,
        _: u8,
    ) -> Result<bool, Unanswered> {
        Ok(true)
    }
}

/// A condition that the function gives 1, which only function 1 does.
fn is_one(function: u32) -> Vec<u8> {
    let parts = [0, 1.0_f32.to_bits(), function, 0, 0, 0, 0];
    parts.iter().flat_map(|part| part.to_le_bytes()).collect()
}

fn topic_of(_: Forms<'_>, line: FormId) -> Option<FormId> {
    let line = line.as_u64();
    FormId::from_u64(line - line % 0x100).ok()
}

fn records() -> Vec<RecordSpec> {
    let mut records = vec![RecordSpec::new(b"REFR", PLACE)];
    // The one after the last person is the character of the player.
    records.extend((0..=PEOPLE).map(|place| RecordSpec::new(b"ACHR", FIRST_PERSON + place)));
    let target = [PLACE.to_le_bytes(), [0; 4]].concat();
    records.extend((0..QUESTS_RUNNING).map(|place| {
        let quest = RecordSpec::new(b"QUST", FIRST_QUEST + place).sub(b"DATA", &[1, 50]);
        let quest = quest.sub(b"INDX", &10_i16.to_le_bytes()).sub(b"QSDT", &[0]);
        let quest = quest.sub(b"QOBJ", &1_i32.to_le_bytes());
        let quest = quest.sub(b"QSTA", &target).sub(b"CTDA", &is_one(1));
        quest.sub(b"QSTA", &target).sub(b"CTDA", &is_one(2))
    }));
    for place in 0..=TOPICS {
        let topic = FIRST_TOPIC + place * 0x100;
        // The first one is the greeting, and the others are what the player can choose.
        let (name, flags) = if place == 0 {
            (&b"GREETING\0"[..], 0)
        } else {
            (&b"madeUp\0"[..], 2)
        };
        records.push(
            RecordSpec::new(b"DIAL", topic)
                .sub(b"EDID", name)
                .sub(b"DATA", &[0, flags]),
        );
        records.extend((1..=3).map(|number| {
            let line = RecordSpec::new(b"INFO", topic + number).sub(b"DATA", &[0; 4]);
            let line = line.sub(b"QSTI", &(FIRST_QUEST + place).to_le_bytes());
            line.sub(b"CTDA", &is_one(1))
                .sub(b"CTDA", &is_one(u32::from(number == 3)))
        }));
    }
    records
}

struct Game {
    sim: SimLoop<Command, Event>,
    sent: u64,
}

impl Game {
    fn new(records: &[RecordSpec]) -> Self {
        let plugins = Plugins::new(&[("Base.esm", &[], records)]);
        let mut kinds = FormKinds::new();
        nvsim_quests::forms::register(&mut kinds);
        // The stores of nvsim-quests read the script that a quest names, so their forms are here too.
        nvsim_quests::stores::scripts::register_script_forms(&mut kinds);
        nvsim_dialogue::forms::register(&mut kinds);
        let open = |plugin: &_| -> io::Result<_> { plugins.open(plugin) };
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open)
                .expect("the plugins are generated");
        assert_eq!(problems.len(), 0);
        let table = Arc::new(table);
        let mut start = Start::new(&table);
        nvsim_quests::stores::register(&mut start);
        nvsim_dialogue::register(&mut start, topic_of);
        let stores = start.finish().expect("no store is there twice");
        let systems: [Box<dyn SimSystem<Event>>; 2] =
            [Box::new(Quests(Numbers)), Box::new(Talks(Numbers))];
        let schedule = Schedule::new(systems).expect("the systems have an order");
        let apply = |command: &Command, change: &mut Change<'_, Event>| match command {
            Command::Quest(command) => command.apply(change),
            Command::Dialogue(command) => command.apply(change),
        };
        let gate = Grants::new().with_everything(CommandSource::Lab);
        let world = SimWorld::new(stores, schedule, apply, gate, 4).expect("the parts fit");
        let sim = SimLoop::new(world, TickClock::default(), Vec::new());
        Self { sim, sent: 0 }
    }

    fn send(&mut self, command: Command) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command,
        };
        self.sim.queue(envelope).expect("the number is a new one");
    }

    /// Makes one tick and returns how long it took.
    fn tick(&mut self) -> Duration {
        let start = Instant::now();
        self.sim.run(1, |step| {
            for said in &step.report.answers {
                assert!(matches!(said.answer, Answer::Applied { .. }));
            }
        });
        start.elapsed()
    }

    /// The one who speaks gets an answer: the line is over, or the first topic is chosen. Returns whether a line was.
    fn answer(&mut self) -> bool {
        let player = None;
        let talks = self.sim.world().stores().get(TALKS);
        assert_eq!(talks.len(), PEOPLE as usize);
        let goes_on = |(_, talk): &(FormId, &Talk)| !matches!(talk.now, Now::Waiting { .. });
        let goes_on = talks.iter().find(goes_on);
        let (speaker, talk) = goes_on.expect("one goes on");
        let turn = talk.turn;
        let command: DialogueCommand = if let Now::Open(answers) = &talk.now {
            assert_eq!(answers.len(), TOPICS as usize);
            let topic = answers[0].topic;
            choose::Command {
                speaker,
                player,
                turn,
                topic,
            }
            .into()
        } else {
            let line_is_over = over::Command {
                speaker,
                player,
                turn,
            };
            line_is_over.into()
        };
        let is_over = matches!(command, DialogueCommand::Over(_));
        self.send(Command::Dialogue(command));
        is_over
    }
}

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    println!(
        "{what:<62} {:>8.1} µs middle {:>8.1} µs best ({} runs)",
        micros(times[times.len() / 2]),
        micros(times[0]),
        times.len()
    );
}

fn main() {
    let mut empty = Game::new(&[]);
    report(
        "a tick without a quest",
        (0..RUNS).map(|_| empty.tick()).collect(),
    );

    let mut game = Game::new(&records());
    for place in 0..QUESTS_RUNNING {
        let quest = id(0, FIRST_QUEST + place);
        let (objective, mark, on) = (1, ObjectiveMark::Shown, true);
        let shows = mark_objective::Command {
            quest,
            objective,
            mark,
            on,
        };
        game.send(Command::Quest(shows.into()));
    }
    game.tick();
    assert_eq!(
        game.sim.world().stores().get(QUESTS).len(),
        QUESTS_RUNNING as usize
    );
    report(
        "a tick with 500 running quests",
        (0..RUNS).map(|_| game.tick()).collect(),
    );

    let character = id(0, FIRST_PERSON + PEOPLE);
    let seat = Some(Seat::Here);
    let plays = player::Command { character, seat };
    game.send(Command::Quest(plays.into()));
    for place in 0..PEOPLE {
        let speaker = id(0, FIRST_PERSON + place);
        let (player, topic) = (None, None);
        let starts = start::Command {
            speaker,
            player,
            topic,
        };
        game.send(Command::Dialogue(starts.into()));
    }
    game.tick();
    report(
        "the same with a conversation, and 19 that wait",
        (0..RUNS).map(|_| game.tick()).collect(),
    );

    let mut offers = Vec::new();
    let mut lines = Vec::new();
    for _ in 0..2 * RUNS {
        let is_over = game.answer();
        let times = if is_over { &mut offers } else { &mut lines };
        times.push(game.tick());
    }
    report("a tick that looks for what can be answered", offers);
    report("a tick that looks for a line", lines);

    let stage = 10;
    for place in 0..QUESTS_RUNNING {
        let quest = id(0, FIRST_QUEST + place);
        let acting = None;
        let sets = set_stage::Command {
            quest,
            stage,
            acting,
        };
        game.send(Command::Quest(sets.into()));
    }
    let all = game.tick();
    report("the tick in which all 500 reach a stage", vec![all]);
}
