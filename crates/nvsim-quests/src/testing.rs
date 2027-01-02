// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a small game that has only this domain, and scripts written by hand.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_conditions::{Question, Reach, Unanswered};
use nvsim_core::{
    Answer, Change, CommandEnvelope, CommandSource, CoreSection, DomainSection as _, EventLog,
    EventSeq, FormKinds, FormProblem, FormTable, Grants, Origin, PeerId, Precision, Schedule,
    SimLoop, SimSystem, SimWorld, Start, StoreKey, Stores, Tick, TickClock,
};
use nvsim_save::{SaveError, SaveFile, SaveHeader, SaveSection as _, Section, SessionKeys};
use nvsim_testkit::{Plugin, Plugins, id, schema};

use crate::commands::{player, set_stage};
use crate::stores::players::PLAYERS;
use crate::stores::progress::{QUESTS, mark_objective, set_stage as reach};
use crate::{
    Around, Mark, ObjectiveMark, Progress, QuestCommand, QuestEvent, Quests, QuestsSection, Script,
    Seat,
};

/// The characters of two players, and somebody else.
pub const ANN: u32 = 0x800;
pub const BOB: u32 = 0x801;

/// What each player has. The scripts of the tests give it and take it.
pub const PURSE: StoreKey<i32> = StoreKey::new("test.purse");

/// A record without a subrecord.
pub fn bare(kind: [u8; 4], local: u32) -> RecordSpec {
    RecordSpec::new(&kind, local)
}

/// The form of the first plugin with this number.
pub fn of(local: u32) -> FormId {
    id(0, local)
}

/// A condition: function `function` of the one it asks has to give `value` or more.
pub fn asks(function: u32, value: f32) -> Vec<u8> {
    let number = value.to_bits();
    let parts = [0x60, number, function, 0, 0, 0, 0];
    parts
        .iter()
        .flat_map(|part: &u32| part.to_le_bytes())
        .collect()
}

/// A condition that holds or does not.
pub fn says(holds: bool) -> Vec<u8> {
    asks(u32::from(holds), 1.0)
}

/// A target with its flags.
pub fn target(reference: u32, flags: u32) -> Vec<u8> {
    [reference.to_le_bytes(), flags.to_le_bytes()].concat()
}

/// A stage. Entries follow it.
pub fn stage(quest: RecordSpec, number: i16) -> RecordSpec {
    quest.sub(b"INDX", &number.to_le_bytes())
}

/// An entry with its marks, and with a script.
pub fn entry(quest: RecordSpec, marks: u8) -> RecordSpec {
    let quest = quest.sub(b"QSDT", &[marks]);
    quest.sub(b"SCHR", &[0; 20]).sub(b"SCDA", &[1])
}

/// What a script does.
#[derive(Debug, Clone, Copy)]
pub enum Act {
    /// Sets a stage of a quest.
    Stage(u32, i16),
    /// Gives this to the player.
    Give(i32),
    /// Takes this from the player.
    Take(i32),
    /// Changes an objective of its quest.
    Objective(i32, ObjectiveMark, bool),
    /// Stops there.
    Stop,
}

/// What the scripts of entries do, by the quest, the stage and the place of the script.
pub type Acts = BTreeMap<(u32, i64, u32), Vec<Act>>;

/// The game around the quests. Function 0 gives 0, function 1 gives 1, function 2 gives what somebody has, function 3
/// the tick, and nobody knows the others.
#[derive(Debug, Clone, Default)]
pub struct ByHand(pub Acts);

impl Around for ByHand {
    type Event = QuestEvent;

    fn ask(&self, change: &Change<'_, QuestEvent>, question: &Question) -> Result<f32, Unanswered> {
        let number = match question.function {
            0 => 0,
            1 => 1,
            2 => {
                let on = question.on.ok_or(Unanswered::Nobody)?;
                change.read(PURSE).get(on).copied().unwrap_or(0)
            }
            3 => i32::try_from(change.tick().0).unwrap(),
            _ => return Err(Unanswered::UnknownFunction),
        };
        Ok(f32::from(i16::try_from(number).unwrap()))
    }

    fn global(&self, _: &Change<'_, QuestEvent>, _: FormId) -> Option<f32> {
        None
    }

    fn reach(
        &self,
        _: &Change<'_, QuestEvent>,
        _: FormId,
        _: Reach,
    ) -> Result<Option<FormId>, Unanswered> {
        Err(Unanswered::UnknownFunction)
    }

    fn run(&self, change: &mut Change<'_, QuestEvent>, script: &Script) -> Result<(), String> {
        let UnitOwner::QuestStage {
            form: quest,
            stage,
            entry,
        } = script.owner
        else {
            panic!("a script of a quest");
        };
        let acts = self.0.get(&(quest.local().get(), stage, entry));
        for act in acts.into_iter().flatten() {
            let mut pay = |to: &[FormId], much: i32| {
                for player in to {
                    let has = change.read(PURSE).get(*player).copied().unwrap_or(0);
                    change.write(PURSE).insert(*player, has + much);
                }
            };
            let refused = match *act {
                Act::Give(much) => {
                    pay(script.receives(), much);
                    None
                }
                Act::Take(much) => {
                    pay(script.pays(), -much);
                    None
                }
                Act::Stage(quest, stage) => reach(change, of(quest), stage, script.acting).err(),
                Act::Objective(number, mark, on) => {
                    mark_objective(change, quest, number, mark, on).err()
                }
                Act::Stop => return Err("it was told to".to_owned()),
            };
            if let Some(refusal) = refused {
                return Err(refusal.to_string());
            }
        }
        Ok(())
    }
}

/// A game that starts from generated plugins.
pub struct Game {
    plugins: Plugins,
    table: Arc<FormTable>,
    pub problems: Vec<FormProblem>,
    pub sim: SimLoop<QuestCommand, QuestEvent>,
    /// What sleeps, as sections of a save.
    asleep: SaveFile,
    sent: u64,
}

impl Game {
    /// A game with these records, beside the characters of two players, whose scripts do nothing.
    pub fn of(records: &[RecordSpec]) -> Self {
        Self::with(records, Acts::new())
    }

    pub fn with(records: &[RecordSpec], acts: Acts) -> Self {
        let mut records = records.to_vec();
        records.extend([ANN, BOB].map(|local| bare(*b"ACHR", local)));
        Self::from(&[("Base.esm", &[], &records)], ByHand(acts))
    }

    pub fn from(plugins: &[Plugin<'_>], around: ByHand) -> Self {
        let plugins = Plugins::new(plugins);
        let mut kinds = FormKinds::new();
        crate::forms::register(&mut kinds);
        // The scripts of the quests are read here too, so a test can give a quest one.
        nvsim_script::forms::register(&mut kinds);
        let (order, records) = (plugins.order(), plugins.records());
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) = FormTable::build(&kinds, order, records, schema(), open).unwrap();
        let table = Arc::new(table);
        let apply = |command: &QuestCommand, change: &mut Change<'_, _>| command.apply(change);
        let peers = [1, 2].map(|peer| CommandSource::Peer(PeerId(peer)));
        let gate = peers.into_iter().fold(Grants::new(), |gate, peer| {
            gate.with(peer.clone(), crate::WRITE)
                .with(peer, crate::FOLLOW)
        });
        let gate = gate.with_everything(CommandSource::Lab);
        let systems: [Box<dyn SimSystem<QuestEvent>>; 1] = [Box::new(Quests(around))];
        let schedule = Schedule::new(systems).unwrap();
        let world = SimWorld::new(stores(&table), schedule, apply, gate, 4).unwrap();
        let header = SaveHeader::new(plugins.order().iter().cloned().collect(), 0);
        Self {
            plugins,
            table,
            problems,
            sim: SimLoop::new(world, TickClock::default(), Vec::new()),
            asleep: SaveFile::new(header),
            sent: 0,
        }
    }

    /// The same with Ann and Bob in it, at two machines of a session.
    pub fn with_players(mut self) -> Self {
        for (seat, character) in [(1, ANN), (2, BOB)] {
            self.seat(character, Some(seat)).unwrap();
        }
        self
    }

    /// Says from where the player of a character plays, or that he has left.
    pub fn seat(&mut self, character: u32, seat: Option<u16>) -> Result<(), String> {
        let character = of(character);
        let seat = seat.map(|seat| Seat::Peer(PeerId(seat)));
        self.does(player::Command { character, seat })
    }

    /// The stores with which this game started.
    pub fn first_stores(&self) -> Stores {
        stores(&self.table)
    }

    /// The keys of the plugins of this game, for the sections of a save.
    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    pub fn stores(&self) -> &Stores {
        self.sim.world().stores()
    }

    /// Queues a command of this source for the next tick.
    pub fn send_as(&mut self, source: CommandSource, command: impl Into<QuestCommand>) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command: command.into(),
        };
        self.sim.queue(envelope).unwrap();
    }

    /// Queues that the player at this seat sets a stage.
    pub fn sets(&mut self, seat: u16, quest: u32, stage: i16) {
        let quest = of(quest);
        let acting = None;
        let command = set_stage::Command {
            quest,
            stage,
            acting,
        };
        self.send_as(CommandSource::Peer(PeerId(seat)), command);
    }

    /// Makes one tick and returns the answers.
    pub fn tick(&mut self) -> Vec<Answer> {
        let mut answers = Vec::new();
        self.sim.run(1, |step| {
            answers.extend(step.report.answers.iter().map(|said| said.answer.clone()));
        });
        answers
    }

    /// Sends a command, makes one tick, and says why it was refused.
    pub fn does(&mut self, command: impl Into<QuestCommand>) -> Result<(), String> {
        self.send_as(CommandSource::Lab, command.into());
        match self.tick().remove(0) {
            Answer::Applied { .. } => Ok(()),
            Answer::Refused(refusal) => Err(refusal.to_string()),
            Answer::Dropped => panic!("nothing is dropped here"),
        }
    }

    /// Does something in the first tick of a new game of its own, in which Ann plays, as a script of somebody would.
    /// Gives how the quest is after it, and what was said.
    pub fn first_tick<T>(
        &self,
        quest: u32,
        does: impl FnOnce(&RefCell<Change<'_, QuestEvent>>) -> T,
    ) -> (T, Option<Progress>, Vec<QuestEvent>) {
        let mut stores = stores(&self.table);
        let mut events = EventLog::new(4, EventSeq(0));
        let origin = Origin::Script(of(0x12));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), origin);
        change.write(PLAYERS).insert(of(ANN), Seat::Peer(PeerId(1)));
        let done = does(&RefCell::new(change));
        let said = events.since(EventSeq(0)).unwrap();
        let said = said.map(|record| record.event.clone()).collect();
        (done, stores.get(QUESTS).get(of(quest)).cloned(), said)
    }

    pub fn progress(&self, quest: u32) -> &Progress {
        self.stores().get(QUESTS).get(of(quest)).unwrap()
    }

    /// Whether a mark of a quest is set that the game has met.
    pub fn has(&self, quest: u32, mark: Mark) -> bool {
        self.progress(quest).marks.has(mark)
    }

    /// What Ann and Bob have.
    pub fn purses(&self) -> [i32; 2] {
        let purses = self.stores().get(PURSE);
        [ANN, BOB].map(|player| purses.get(of(player)).copied().unwrap_or(0))
    }

    /// The events that are still kept.
    pub fn said(&self) -> Vec<QuestEvent> {
        let events = self.sim.world().events();
        let from = (0..).find_map(|seq| events.since(EventSeq(seq)).ok());
        from.unwrap().map(|record| record.event.clone()).collect()
    }

    pub fn hash(&self) -> Sha256 {
        self.sim.world().hash(Precision::Exact)
    }

    pub fn save(&self) -> SaveFile {
        let mut save = self.asleep.clone();
        let keys = SessionKeys::new(self.plugins.order());
        save.header.tick = self.sim.world().tick().0;
        save.put::<CoreSection<QuestCommand>>(&self.sim.core(), &keys)
            .unwrap();
        let asleep = save
            .get::<QuestsSection>(&keys)
            .unwrap()
            .unwrap_or_default();
        let section = QuestsSection::of(self.stores(), &keys, asleep).unwrap();
        save.put::<QuestsSection>(&section, &keys).unwrap();
        save
    }

    /// Goes on from a save, from its bytes. What the players have is not of this domain, so the caller hands it on.
    pub fn load(&mut self, save: &SaveFile, purses: [i32; 2]) {
        let mut save = SaveFile::read(&save.to_bytes().unwrap()).unwrap();
        let keys = SessionKeys::new(self.plugins.order());
        let core = save
            .get::<CoreSection<QuestCommand>>(&keys)
            .unwrap()
            .unwrap();
        let mut stores = stores(&self.table);
        let section = save.get::<QuestsSection>(&keys).unwrap().unwrap();
        let asleep = section.restore(&mut stores, &keys);
        save.put::<QuestsSection>(&asleep, &keys).unwrap();
        let mut held = stores
            .get_mut(PURSE)
            .at(nvsim_core::Tick(0), &Start::ORIGIN);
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

    /// What sleeps of this domain.
    pub fn asleep(&self) -> QuestsSection {
        let keys = SessionKeys::new(self.plugins.order());
        self.asleep
            .get::<QuestsSection>(&keys)
            .unwrap()
            .unwrap_or_default()
    }

    /// Reads the section of this domain from its bytes.
    pub fn read(&self, body: Vec<u8>) -> Result<QuestsSection, SaveError> {
        let mut save = self.save();
        save.insert(Section::new(
            QuestsSection::ID,
            QuestsSection::VERSION,
            body,
        ));
        let keys = SessionKeys::new(self.plugins.order());
        save.get::<QuestsSection>(&keys).map(Option::unwrap)
    }
}

fn stores(table: &Arc<FormTable>) -> Stores {
    let mut start = Start::new(table);
    crate::stores::register(&mut start);
    start.store(PURSE, []);
    start.finish().unwrap()
}
