// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game with quests and conversations, and scripts written by hand.
//!
//! The number of a line says its topic: line 0x203 is the third one of topic 0x200.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_conditions::{Question, Reach, Unanswered};
use nvsim_core::{
    Answer as Reply, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection as _,
    EventSeq, FormKinds, FormTable, Forms, Grants, Guarded, PeerId, Permission, Precision,
    SaveCommand, Schedule, SimLoop, SimSystem, SimWorld, Start, StoreKey, Stores, Tick, TickClock,
};
use nvsim_quests::commands::player;
use nvsim_quests::stores::progress::{QUESTS, set_stage};
use nvsim_quests::{Around, QuestCommand, QuestEvent, Quests, QuestsSection, Script, Seat};
use nvsim_save::{SaveError, SaveFile, SaveHeader, SaveSection as _, Section, SessionKeys};
use nvsim_save::{SectionReader, SectionWriter};
use nvsim_testkit::{Plugin, Plugins, id, schema};

use crate::commands::{choose, over, start, stop};
use crate::rows::talk::TalkRow;
use crate::stores::talks;
use crate::{DialogueCommand, DialogueEvent, DialogueSection, LINES, Talking, Talks};

/// The characters of three players, and three others.
pub const ANN: u32 = 0xA001;
pub const BOB: u32 = 0xA002;
pub const CAT: u32 = 0xA003;
pub const SMITH: u32 = 0xB001;
pub const COOK: u32 = 0xB002;
pub const GUARD: u32 = 0xB003;

/// The quest of all lines that name no other.
pub const QUEST: u32 = 0x10;

/// The topics that the rules name.
pub const GREETING: u32 = 0x100;
pub const GOODBYE: u32 = 0xF00;
pub const FAILURE: u32 = 0xE00;

/// What each player has.
pub const PURSE: StoreKey<i32> = StoreKey::new("test.purse");

/// The form of the first plugin with this number.
pub fn of(local: u32) -> FormId {
    id(0, local)
}

/// To which topic a line belongs.
pub fn topic_of(_: Forms<'_>, line: FormId) -> Option<FormId> {
    let id = line.as_u64();
    FormId::from_u64(id - (id & 0xFF)).ok()
}

pub fn topic(local: u32, is_top_level: bool, priority: f32) -> RecordSpec {
    let name: &[u8] = match local {
        GREETING => b"greeting\0",
        GOODBYE => b"GOODBYE\0",
        FAILURE => b"SpeechChallengeFailure\0",
        _ => b"madeUpTopic\0",
    };
    let topic = RecordSpec::new(b"DIAL", local).sub(b"EDID", name);
    let topic = topic.sub(b"FULL", format!("topic {local:x}\0").as_bytes());
    let topic = topic.sub(b"PNAM", &priority.to_le_bytes());
    topic.sub(b"DATA", &[0, u8::from(is_top_level) * 2])
}

/// A line with its marks.
pub fn line(local: u32, marks: u16) -> RecordSpec {
    line_of(local, marks, QUEST)
}

pub fn line_of(local: u32, marks: u16, quest: u32) -> RecordSpec {
    let [low, high] = marks.to_le_bytes();
    let line = RecordSpec::new(b"INFO", local).sub(b"DATA", &[0, 0, low, high]);
    line.sub(b"QSTI", &quest.to_le_bytes())
}

/// The two scripts of a line.
pub fn scripts(line: RecordSpec) -> RecordSpec {
    let line = line.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1]);
    let line = line.sub(b"NEXT", &[]);
    line.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1])
}

pub fn choices(line: RecordSpec, topics: &[u32]) -> RecordSpec {
    let add = |line: RecordSpec, topic: &u32| line.sub(b"TCLT", &topic.to_le_bytes());
    topics.iter().fold(line, add)
}

/// A condition: function `function` of its subject, or of its target, has to give `value` or more.
pub fn asks(function: u32, of_target: bool, value: f32) -> Vec<u8> {
    let marks = 0x60 | (u32::from(of_target) * 2);
    let parts = [marks, value.to_bits(), function, 0, 0, 0, 0];
    parts.iter().flat_map(|part| part.to_le_bytes()).collect()
}

/// A condition that nobody can answer.
pub fn unknown() -> Vec<u8> {
    asks(77, false, 0.0)
}

/// A condition that does not hold.
pub fn never() -> Vec<u8> {
    asks(0, false, 1.0)
}

/// A condition: the player has this much.
pub fn has(much: f32) -> Vec<u8> {
    asks(2, true, much)
}

/// A quest that runs from the start.
pub fn quest(local: u32) -> RecordSpec {
    RecordSpec::new(b"QUST", local).sub(b"DATA", &[1, 0])
}

/// What a script does.
#[derive(Debug, Clone, Copy)]
pub enum Act {
    /// Sets a stage of a quest.
    Stage(u32, i16),
    /// Gives this to the player, and takes it from him when it is less than nothing.
    Give(i32),
    /// Ends the conversation with the one who speaks.
    End,
    /// Lets somebody begin a conversation with the acting player.
    Start(u32),
    /// Stops there.
    Stop,
}

/// What the scripts of lines do, by the line and whether it is the end script. A stage of a quest gives its own number.
pub type Acts = BTreeMap<(u32, bool), Vec<Act>>;

/// The game around the conversations. Function 0 gives 0, function 1 gives 1, function 2 gives what somebody has, and
/// nobody knows the others. A player succeeds in a challenge when he has as much as it is hard, and nobody knows the
/// difficulty 5.
#[derive(Debug, Clone, Default)]
pub struct ByHand(pub Acts);

impl Around for ByHand {
    type Event = Event;

    fn ask(&self, change: &Change<'_, Event>, question: &Question) -> Result<f32, Unanswered> {
        let number = match question.function {
            0 => 0,
            1 => 1,
            2 => {
                let on = question.on.ok_or(Unanswered::Nobody)?;
                change.read(PURSE).get(on).copied().unwrap_or(0)
            }
            _ => return Err(Unanswered::UnknownFunction),
        };
        Ok(f32::from(i16::try_from(number).unwrap()))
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
        Err(Unanswered::UnknownFunction)
    }

    fn run(&self, change: &mut Change<'_, Event>, script: &Script) -> Result<(), String> {
        let acts = match script.owner {
            UnitOwner::QuestStage { stage, .. } => {
                vec![Act::Give(i32::try_from(stage).unwrap())]
            }
            UnitOwner::Info { form, end } => {
                let acts = self.0.get(&(form.local().get(), end));
                acts.cloned().unwrap_or_default()
            }
            _ => panic!("a script of a line or of a stage"),
        };
        let speaker = script.on;
        for act in acts {
            let refused = match act {
                Act::Give(much) => {
                    let to = if much < 0 {
                        script.pays()
                    } else {
                        script.receives()
                    };
                    for player in to {
                        let has = change.read(PURSE).get(*player).copied().unwrap_or(0);
                        change.write(PURSE).insert(*player, has + much);
                    }
                    None
                }
                Act::Stage(quest, stage) => {
                    set_stage(change, of(quest), stage, script.acting).err()
                }
                Act::End => talks::stop(change, speaker.unwrap(), script.acting).err(),
                Act::Start(other) => talks::start(change, of(other), script.acting, None).err(),
                Act::Stop => return Err("it was told to".to_owned()),
            };
            if let Some(refusal) = refused {
                return Err(refusal.to_string());
            }
        }
        Ok(())
    }
}

impl Talking for ByHand {
    fn challenge(
        &self,
        change: &Change<'_, Event>,
        _: FormId,
        player: Option<FormId>,
        difficulty: u8,
    ) -> Result<bool, Unanswered> {
        if difficulty == 5 {
            return Err(Unanswered::UnknownFunction);
        }
        let has = player.and_then(|player| change.read(PURSE).get(player));
        Ok(has.copied().unwrap_or(0) >= i32::from(difficulty))
    }
}

/// What can happen in this game.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Quest(QuestEvent),
    Dialogue(DialogueEvent),
}

impl From<QuestEvent> for Event {
    fn from(event: QuestEvent) -> Self {
        Self::Quest(event)
    }
}

impl From<DialogueEvent> for Event {
    fn from(event: DialogueEvent) -> Self {
        Self::Dialogue(event)
    }
}

/// What can be asked of this game.
#[derive(Debug, Clone)]
pub enum Command {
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

impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.bool(matches!(self, Self::Quest(_)));
        match self {
            Self::Quest(command) => command.write(keys, out),
            Self::Dialogue(command) => command.write(keys, out),
        }
    }

    fn read(
        version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        Ok(if input.bool()? {
            Self::Quest(QuestCommand::read(version, input, keys)?)
        } else {
            Self::Dialogue(DialogueCommand::read(version, input, keys)?)
        })
    }
}

/// A game that starts from generated plugins.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    pub sim: SimLoop<Command, Event>,
    /// What sleeps, as sections of a save.
    asleep: SaveFile,
    /// Why records are left out.
    pub problems: usize,
    sent: u64,
}

impl Game {
    /// A game with these records, beside the characters and the topics that the rules name. Ann and Bob play.
    pub fn of(records: &[RecordSpec], acts: Acts) -> Self {
        let mut game = Self::from(&[("Base.esm", &[], &Self::records(records))], acts);
        game.seat(ANN, Some(1));
        game.seat(BOB, Some(2));
        game
    }

    pub fn records(records: &[RecordSpec]) -> Vec<RecordSpec> {
        let mut records = records.to_vec();
        let characters = [ANN, BOB, CAT, SMITH, COOK, GUARD];
        records.extend(characters.map(|local| RecordSpec::new(b"ACHR", local)));
        records.extend([GREETING, GOODBYE, FAILURE].map(|local| topic(local, false, 0.0)));
        let stages = quest(QUEST).sub(b"INDX", &5_i16.to_le_bytes());
        let stages = stages.sub(b"QSDT", &[0]).sub(b"SCHR", &[0; 20]);
        records.push(stages.sub(b"SCDA", &[1]));
        records
    }

    pub fn from(plugins: &[Plugin<'_>], acts: Acts) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        nvsim_quests::forms::register(&mut kinds);
        // The stores of nvsim-quests read the script that a quest names, so their forms are here too.
        nvsim_quests::stores::scripts::register_script_forms(&mut kinds);
        crate::forms::register(&mut kinds);
        let (order, records) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) = FormTable::build(&kinds, order, records, schema(), open).unwrap();
        let table = Arc::new(table);
        let apply = |command: &Command, change: &mut Change<'_, _>| match command {
            Command::Quest(command) => command.apply(change),
            Command::Dialogue(command) => command.apply(change),
        };
        let peers = [1, 2, 3].map(|peer| CommandSource::Peer(PeerId(peer)));
        let gate = peers.into_iter().fold(Grants::new(), |gate, peer| {
            gate.with(peer.clone(), crate::WRITE).with(peer, crate::RUN)
        });
        let gate = gate.with_everything(CommandSource::Lab);
        let around = ByHand(acts);
        let systems: [Box<dyn SimSystem<Event>>; 2] =
            [Box::new(Quests(around.clone())), Box::new(Talks(around))];
        let schedule = Schedule::new(systems).unwrap();
        let world = SimWorld::new(stores(&table), schedule, apply, gate, 4).unwrap();
        let header = SaveHeader::new(plugins.order().iter().cloned().collect(), 0);
        Self {
            plugins,
            table,
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            asleep: SaveFile::new(header),
            problems: problems.len(),
            sent: 0,
        }
    }

    /// Says from where the player of a character plays, or that he has left.
    pub fn seat(&mut self, character: u32, seat: Option<u16>) {
        let character = of(character);
        let seat = seat.map(|seat| Seat::Peer(PeerId(seat)));
        let command = player::Command { character, seat };
        self.send(CommandSource::Lab, Command::Quest(command.into()));
        self.tick();
    }

    pub fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    /// Queues a command for the next tick.
    pub fn send(&mut self, source: CommandSource, command: Command) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command,
        };
        self.sim.queue(envelope).unwrap();
    }

    /// Makes one tick and returns why its commands were refused.
    pub fn tick(&mut self) -> Vec<String> {
        let mut refused = Vec::new();
        self.sim.run(1, |step| {
            for said in &step.report.answers {
                match &said.answer {
                    Reply::Refused(refusal) => refused.push(refusal.to_string()),
                    Reply::Applied { .. } => {}
                    Reply::Dropped => panic!("nothing is dropped here"),
                }
            }
        });
        refused
    }

    /// The player at a seat sends a command, the lab does without one. Makes one tick and says why it was refused.
    pub fn does(
        &mut self,
        seat: Option<u16>,
        command: impl Into<DialogueCommand>,
    ) -> Result<(), String> {
        let source = seat.map_or(CommandSource::Lab, |seat| CommandSource::Peer(PeerId(seat)));
        self.send(source, Command::Dialogue(command.into()));
        self.tick().pop().map_or(Ok(()), Err)
    }

    pub fn starts(&mut self, seat: Option<u16>, speaker: u32) -> Result<(), String> {
        let (speaker, player, topic) = (of(speaker), None, None);
        let command = start::Command {
            speaker,
            player,
            topic,
        };
        self.does(seat, command)
    }

    /// The line that is said now is over.
    pub fn over(&mut self, seat: Option<u16>, speaker: u32) -> Result<(), String> {
        let turn = self.row(speaker).map_or(0, |row| row.turn);
        let (speaker, player) = (of(speaker), None);
        let command = over::Command {
            speaker,
            player,
            turn,
        };
        self.does(seat, command)
    }

    /// Chooses an answer that is open now.
    pub fn chooses(&mut self, seat: Option<u16>, speaker: u32, topic: u32) -> Result<(), String> {
        let turn = self.row(speaker).map_or(0, |row| row.turn);
        let (speaker, player, topic) = (of(speaker), None, of(topic));
        let command = choose::Command {
            speaker,
            player,
            turn,
            topic,
        };
        self.does(seat, command)
    }

    pub fn stops(&mut self, seat: Option<u16>, speaker: u32) -> Result<(), String> {
        let (speaker, player) = (of(speaker), None);
        self.does(seat, stop::Command { speaker, player })
    }

    /// A conversation as a menu gets it.
    pub fn row(&self, speaker: u32) -> Option<TalkRow> {
        let (_, rows) = self.sim.world().subscribe::<TalkRow>();
        let mut rows = rows.added.into_iter();
        rows.find(|(id, _)| *id == of(speaker)).map(|(_, row)| row)
    }

    /// The number of the line that is being said.
    pub fn line(&self, speaker: u32) -> Option<u32> {
        let line = self.row(speaker)?.line;
        line.map(|line| line.local().get())
    }

    /// The numbers of the topics that are open.
    pub fn open(&self, speaker: u32) -> Vec<u32> {
        let row = self.row(speaker).expect("a conversation");
        let topics = row.answers.iter().map(|answer| answer.topic);
        topics.map(|topic| topic.local().get()).collect()
    }

    /// What Ann and Bob have.
    pub fn purses(&self) -> [i32; 2] {
        let purses = self.stores().get(PURSE);
        [ANN, BOB].map(|player| purses.get(of(player)).copied().unwrap_or(0))
    }

    /// The highest stage of a quest.
    pub fn stage(&self, quest: u32) -> Option<i16> {
        self.stores().get(QUESTS).get(of(quest))?.stage()
    }

    /// The events of conversations that are still kept.
    pub fn said(&self) -> Vec<DialogueEvent> {
        let events = self.sim.world().events();
        let from = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        let events = from.unwrap().map(|record| record.event.clone());
        let own = events.filter_map(|event| match event {
            Event::Dialogue(event) => Some(event),
            Event::Quest(_) => None,
        });
        own.collect()
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn save(&self) -> SaveFile {
        self.save_of(self.stores())
    }

    /// A save of the same game with other stores.
    pub fn save_of(&self, stores: &Stores) -> SaveFile {
        let mut save = self.asleep.clone();
        let keys = SessionKeys::new(self.plugins.order());
        save.header.tick = self.sim.world().tick().0;
        save.put::<CoreSection<Command>>(&self.sim.core(), &keys)
            .unwrap();
        let asleep = save
            .get::<QuestsSection>(&keys)
            .unwrap()
            .unwrap_or_default();
        let quests = QuestsSection::of(stores, &keys, asleep).unwrap();
        save.put::<QuestsSection>(&quests, &keys).unwrap();
        let asleep = save
            .get::<DialogueSection>(&keys)
            .unwrap()
            .unwrap_or_default();
        let dialogue = DialogueSection::of(stores, &keys, asleep).unwrap();
        save.put::<DialogueSection>(&dialogue, &keys).unwrap();
        save
    }

    /// Goes on from a save, from its bytes. What the players have is not of this domain, so the caller hands it on.
    pub fn load(&mut self, save: &SaveFile, purses: [i32; 2]) {
        let mut save = SaveFile::read(&save.to_bytes().unwrap()).unwrap();
        let keys = SessionKeys::new(self.plugins.order());
        let core = save.get::<CoreSection<Command>>(&keys).unwrap().unwrap();
        let mut stores = self.restore(&mut save);
        let mut held = stores.get_mut(PURSE).at(Tick(0), &Start::ORIGIN);
        for (player, has) in [ANN, BOB].into_iter().zip(purses) {
            if has != 0 {
                held.insert(of(player), has);
            }
        }
        // No number of a command is used twice, also not after many loads.
        self.sent = 1000 * (save.header.tick + 1);
        save.header = self.asleep.header.clone();
        self.asleep = save;
        self.sim.load(core, stores);
    }

    /// The stores of a save. What sleeps stays in it.
    pub fn restore(&self, save: &mut SaveFile) -> Stores {
        let keys = SessionKeys::new(self.plugins.order());
        let mut stores = stores(&self.table);
        let quests = save.get::<QuestsSection>(&keys).unwrap().unwrap();
        let asleep = quests.restore(&mut stores, &keys);
        save.put::<QuestsSection>(&asleep, &keys).unwrap();
        let dialogue = save.get::<DialogueSection>(&keys).unwrap().unwrap();
        let asleep = dialogue.restore(&mut stores, &keys);
        save.put::<DialogueSection>(&asleep, &keys).unwrap();
        stores
    }

    /// Puts a section of this domain into a save.
    pub fn put(&self, save: &mut SaveFile, section: &DialogueSection) {
        let keys = SessionKeys::new(self.plugins.order());
        save.put::<DialogueSection>(section, &keys).unwrap();
    }

    /// What sleeps of this domain.
    pub fn asleep(&self) -> DialogueSection {
        let keys = SessionKeys::new(self.plugins.order());
        let asleep = self.asleep.get::<DialogueSection>(&keys).unwrap();
        asleep.unwrap_or_default()
    }

    /// Reads the section of this domain from its bytes.
    pub fn read(&self, body: Vec<u8>) -> Result<DialogueSection, SaveError> {
        let mut save = self.save();
        let (id, version) = (DialogueSection::ID, DialogueSection::VERSION);
        save.insert(Section::new(id, version, body));
        let keys = SessionKeys::new(self.plugins.order());
        save.get::<DialogueSection>(&keys).map(Option::unwrap)
    }

    /// The lines of a topic in the order in which they are tried.
    pub fn lines(&self, topic: u32) -> Vec<u32> {
        let lines = self.stores().get(LINES).get(crate::lines::HOME).unwrap();
        let lines = lines.of_topic(of(topic)).iter();
        lines.map(|line| line.local().get()).collect()
    }
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    nvsim_quests::stores::register(&mut start);
    crate::register(&mut start, topic_of);
    start.store(PURSE, []);
    start.finish().unwrap()
}
