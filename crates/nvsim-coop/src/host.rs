// SPDX-License-Identifier: GPL-3.0-only

//! The machine that orders the commands.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::time::Duration;

use nvdata_resolve::FormId;
use nvsim_core::{Answer, Answered, CommandSource, PeerId, ShardId, ShardMap, Tick};
use nvsim_game::{Command, Simulation};
use nvsim_net::{
    Batch, Channel, Commands, Copied, Incoming, LinkId, Message, ModPin, Ordered, RepairRequest,
    Rules, Transport, Wanted, WhyOver, limits,
};

use crate::compare::{is_compared, messages, shard_of};
use crate::copy::Sending;

use crate::event::{Characters, HOST, NotSent, Outcome, SessionEvent};
use crate::journal::{BatchJournal, Closed, read, written};
use crate::numbers::Numbers;
use crate::pace::Pace;
use crate::shards::shards;

/// How a host starts a session.
pub struct HostSetup {
    /// The mods that change the game, in their order. Every player needs the same.
    pub gameplay_mods: Vec<ModPin>,
    /// Whether a player may have mods of their own that only show something.
    pub display_mods_allowed: bool,
    /// How the players get a character. `Box::new(())` gives them none.
    pub characters: Box<dyn Characters>,
    /// The numbers of the session.
    pub numbers: Numbers,
}

impl Default for HostSetup {
    fn default() -> Self {
        Self {
            gameplay_mods: Vec::new(),
            display_mods_allowed: true,
            characters: Box::new(()),
            numbers: Numbers::default(),
        }
    }
}

/// The host of a session.
///
/// It puts every command into the batch of a tick, and all machines make that tick from the same batch. It closes a
/// batch a few ticks before its tick, so that the batch is there when the other machines need it.
pub struct Host {
    simulation: Simulation,
    numbers: Numbers,
    rules: Rules,
    characters: Box<dyn Characters>,
    pace: Pace,
    /// The batches that are closed and whose tick is not made.
    journal: BatchJournal,
    /// The commands that wait for a batch, in the order in which they came.
    open: VecDeque<Open>,
    /// The commands that the next batches name as dropped.
    dropped: VecDeque<(PeerId, u64)>,
    /// The number of the last command of this machine.
    seq: u64,
    /// What the commands of this machine are for that have no answer yet.
    mine: BTreeMap<u64, Mine>,
    guests: BTreeMap<LinkId, Guest>,
    shards: ShardMap,
    /// The highest number that a player got.
    last_peer: PeerId,
    over: bool,
    events: Vec<SessionEvent>,
}

/// A command that waits for a batch.
struct Open {
    peer: PeerId,
    seq: u64,
    command: Command,
    bytes: Vec<u8>,
}

/// What a command of the host is for.
enum Mine {
    /// The player at the host sent it.
    Player,
    /// It brings in the character of this player.
    Enter(PeerId),
    /// It takes a character out.
    Leave,
}

/// A player at another machine.
struct Guest {
    peer: PeerId,
    /// The number of their last command.
    seq: u64,
    /// The last tick that their machine said it has made.
    made: Tick,
    /// Since when the machine is behind.
    behind: Option<Duration>,
    character: Character,
    asked: Option<Asked>,
    sending: Option<Sending>,
    /// How many copies were made for this machine, and of which tick the last one is.
    copies: u32,
    copied: Tick,
}

/// What a machine asked for that is not copied yet.
struct Asked {
    after: Tick,
    /// The shards, or nothing for the whole state.
    shards: Option<BTreeSet<ShardId>>,
}

enum Character {
    /// Nobody brought one in.
    None,
    /// The command waits for its tick.
    Entering,
    /// It is in the world, as this form when it is one.
    Here(Option<FormId>),
}

/// How many bytes a command takes in a batch beside its own: the player, the number and the length.
const AROUND_A_COMMAND: usize = 2 + 8 + 4;

/// How many bytes the commands of a batch can have, so that the rest of it fits as well: its head and every dropped
/// command.
const BATCH_BYTES: usize = limits::MESSAGE_BYTES - 64 - limits::DROPPED_PER_BATCH * (2 + 8);

impl fmt::Debug for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let players = self.guests.values().map(|guest| guest.peer);
        f.debug_struct("Host")
            .field("tick", &self.tick())
            .field("rules", &self.rules)
            .field("players", &players.collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl Host {
    /// A session that goes on from where `simulation` is. Its grants decide what every player may do.
    ///
    /// The simulation can come from the save of another session. A player keeps no number from there: the one at this
    /// machine is [`HOST`], and the others get new ones.
    #[must_use]
    pub fn new(simulation: Simulation, setup: HostSetup) -> Self {
        let HostSetup {
            gameplay_mods,
            display_mods_allowed,
            characters,
            numbers,
        } = setup;
        let sim = simulation.sim();
        let (mut seq, mut last_peer) = (0, HOST);
        for (source, highest) in sim.inbox().highest() {
            if let CommandSource::Peer(peer) = source {
                last_peer = last_peer.max(*peer);
                if *peer == HOST {
                    seq = highest;
                }
            }
        }
        let clock = sim.clock();
        let rules = Rules {
            plan_digest: *simulation.plan_digest(),
            gameplay_mods,
            display_mods_allowed,
            tick_rate: clock.per_second(),
            max_delay: numbers.max_delay.clamp(1, limits::DELAY),
            drop_after: numbers.drop_after,
            max_peers: numbers.max_peers,
            hash_every: numbers.hash_every,
        };
        Self {
            pace: Pace::new(clock.per_second(), clock.most_at_once()),
            simulation,
            numbers,
            rules,
            characters,
            journal: BatchJournal::default(),
            open: VecDeque::new(),
            dropped: VecDeque::new(),
            seq,
            mine: BTreeMap::new(),
            guests: BTreeMap::new(),
            shards: shards(),
            last_peer,
            over: false,
            events: Vec::new(),
        }
    }

    /// The simulation, to read it.
    #[must_use]
    pub const fn simulation(&self) -> &Simulation {
        &self.simulation
    }

    /// The simulation, to go on without the session.
    #[must_use]
    pub fn into_simulation(self) -> Simulation {
        self.simulation
    }

    /// Lets a player in on this link who starts from the same state, before the first tick of the session. Returns the
    /// number of the player.
    ///
    /// It stands in for joining, which takes it out (#405): it asks nothing, so only a test may use it.
    pub fn seat(&mut self, from: LinkId) -> PeerId {
        self.last_peer = PeerId(self.last_peer.0 + 1);
        let peer = self.last_peer;
        let guest = Guest {
            peer,
            seq: 0,
            made: self.tick(),
            behind: None,
            character: Character::Entering,
            asked: None,
            sending: None,
            copies: 0,
            copied: self.tick(),
        };
        self.guests.insert(from, guest);
        self.admitted(peer);
        peer
    }

    /// The player plays from now on.
    fn admitted(&mut self, peer: PeerId) {
        self.events.push(SessionEvent::Joined(peer));
        if let Some(command) = self.characters.enter(peer) {
            self.order(command, Mine::Enter(peer));
        } else if let Some(guest) = self.guests.values_mut().find(|guest| guest.peer == peer) {
            guest.character = Character::None;
        }
    }

    /// The numbers with which the session runs.
    #[must_use]
    pub const fn numbers(&self) -> &Numbers {
        &self.numbers
    }

    /// The rules of the session.
    #[must_use]
    pub const fn rules(&self) -> &Rules {
        &self.rules
    }

    /// The last tick that was made.
    fn tick(&self) -> Tick {
        self.simulation.sim().world().tick()
    }

    /// The last tick whose batch is closed.
    fn closed(&self) -> Tick {
        self.journal.last().unwrap_or(self.tick())
    }

    /// See [`Session::poll`](crate::Session::poll).
    pub fn poll(&mut self, now: Duration, link: &mut dyn Transport) -> Vec<SessionEvent> {
        for incoming in link.poll() {
            match incoming {
                _ if self.over => {}
                Incoming::Message { from, bytes, .. } => self.hear(from, &bytes, link),
                Incoming::Gone(from) => self.lose(from, WhyOver::LinkGone, link),
            }
        }
        if !self.over {
            for _ in 0..self.pace.due(now) {
                self.make_tick(now, link);
            }
            self.copy(link);
        }
        std::mem::take(&mut self.events)
    }

    /// See [`Session::send`](crate::Session::send).
    ///
    /// # Errors
    ///
    /// Returns [`NotSent`].
    pub fn send(&mut self, command: &Command) -> Result<u64, NotSent> {
        if self.over {
            return Err(NotSent::NotPlaying);
        }
        let bytes = written(command, self.simulation.keys());
        let bytes = bytes
            .ok()
            .filter(|bytes| bytes.len() <= limits::COMMAND_BYTES);
        let bytes = bytes.ok_or(NotSent::TooLarge)?;
        self.seq += 1;
        let seq = self.seq;
        self.mine.insert(seq, Mine::Player);
        self.take_in(Open {
            peer: HOST,
            seq,
            command: command.clone(),
            bytes,
        });
        Ok(seq)
    }

    /// See [`Session::leave`](crate::Session::leave). The simulation is as it was at the end of the last tick.
    pub fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        if !self.over {
            self.over = true;
            for from in std::mem::take(&mut self.guests).into_keys() {
                send(link, from, Channel::Ordered, &Message::Leave(WhyOver::Left));
                link.close(from);
            }
            let lost = std::mem::take(&mut self.mine).into_iter();
            let lost = lost.filter(|(_, what)| matches!(what, Mine::Player));
            self.events
                .extend(lost.map(|(seq, _)| SessionEvent::Answered {
                    seq,
                    outcome: Outcome::Lost,
                }));
            self.events.push(SessionEvent::Over(WhyOver::Left));
        }
        std::mem::take(&mut self.events)
    }

    /// Puts a command among those that wait, unless its player has too many there.
    fn take_in(&mut self, command: Open) {
        let of_player = self.open.iter().filter(|open| open.peer == command.peer);
        if of_player.count() < self.numbers.commands_waiting {
            self.open.push_back(command);
        } else if command.peer == HOST {
            self.mine.remove(&command.seq);
            self.events.push(SessionEvent::Answered {
                seq: command.seq,
                outcome: Outcome::Answer(Answer::Dropped),
            });
        } else {
            self.dropped.push_back((command.peer, command.seq));
        }
    }

    /// Puts a command of the host into the next batch that is not a wish of the player there.
    fn order(&mut self, command: Command, what: Mine) {
        // It comes from the program at this machine and not from a stranger, so it is not one too many.
        let bytes = written(&command, self.simulation.keys()).ok();
        let Some(bytes) = bytes.filter(|bytes| bytes.len() <= limits::COMMAND_BYTES) else {
            debug_assert!(false, "a command for a character cannot be sent");
            return;
        };
        self.seq += 1;
        let seq = self.seq;
        self.mine.insert(seq, what);
        self.open.push_back(Open {
            peer: HOST,
            seq,
            command,
            bytes,
        });
    }

    /// Reads a message. Whoever sends one that makes no sense is out.
    fn hear(&mut self, from: LinkId, bytes: &[u8], link: &mut dyn Transport) {
        let understood = match Message::read(bytes) {
            Ok(Message::Commands(commands)) => self.take_commands(from, commands),
            Ok(Message::Repair(request)) => self.take_request(from, request),
            Ok(Message::Leave(_)) => {
                self.lose(from, WhyOver::Left, link);
                Some(())
            }
            _ => None,
        };
        if understood.is_none() {
            self.lose(from, WhyOver::Broken, link);
        }
    }

    fn take_commands(&mut self, from: LinkId, commands: Commands) -> Option<()> {
        let closed = self.closed();
        let guest = self.guests.get_mut(&from)?;
        if commands.made < guest.made || commands.made > closed {
            return None;
        }
        guest.made = commands.made;
        let peer = guest.peer;
        for numbered in commands.commands {
            let guest = self.guests.get_mut(&from)?;
            let dropped = self.dropped.iter().filter(|(of, _)| *of == peer).count();
            if numbered.seq <= guest.seq || dropped >= self.numbers.dropped_waiting {
                return None;
            }
            guest.seq = numbered.seq;
            let command = read(numbered.command.clone(), self.simulation.keys()).ok()?;
            self.take_in(Open {
                peer,
                seq: numbered.seq,
                command,
                bytes: numbered.command,
            });
        }
        Some(())
    }

    /// A machine needs a part of the state. It waits for that, so it does not ask for more meanwhile, and after it, it
    /// has to compare twice before it asks again. That also limits how much work a stranger can make.
    fn take_request(&mut self, from: LinkId, request: RepairRequest) -> Option<()> {
        let stores = self.simulation.sim().world().stores();
        let shards = match request.wanted {
            Wanted::Whole => None,
            Wanted::Shards(names) => {
                let shards = names.iter().map(|name| {
                    let shard = shard_of(name, stores)?;
                    self.shards.can_take(shard).then_some(shard)
                });
                Some(shards.collect::<Option<_>>()?)
            }
        };
        let every = u64::from(self.rules.hash_every.get());
        let guest = self.guests.get_mut(&from)?;
        let waits = guest.asked.is_some() || guest.sending.is_some();
        if waits || request.after.0 < guest.copied.0.saturating_add(every) {
            return None;
        }
        guest.asked = Some(Asked {
            after: request.after,
            shards,
        });
        Some(())
    }

    /// Makes the copies that were asked for and goes on with sending them.
    fn copy(&mut self, link: &mut dyn Transport) {
        let tick = self.tick();
        let mut failed = Vec::new();
        for (from, guest) in &mut self.guests {
            if let Some(asked) = guest.asked.take_if(|asked| asked.after <= tick) {
                let keys = self.simulation.keys();
                let stores = self.simulation.sim().world().stores();
                let (of, bytes) = match asked.shards {
                    None => (
                        Copied::Whole,
                        self.simulation.save().and_then(|save| save.to_bytes()),
                    ),
                    Some(shards) => {
                        let snapshot = self.shards.take(stores, tick, &shards, &keys);
                        (
                            Copied::Shards,
                            snapshot.and_then(|snapshot| snapshot.to_bytes()),
                        )
                    }
                };
                guest.copies += 1;
                guest.copied = tick;
                let bytes = bytes.ok();
                guest.sending = bytes.and_then(|bytes| Sending::new(guest.copies, of, tick, bytes));
                if guest.sending.is_none() {
                    failed.push(*from);
                }
            }
            let ahead = self.numbers.copy_ahead.max(1);
            guest
                .sending
                .take_if(|sending| sending.go_on(*from, link, ahead));
        }
        // A state that no save can hold. The machine cannot be put right, and whoever plays at the host goes on.
        for from in failed {
            self.lose(from, WhyOver::Unconfirmed, link);
        }
    }

    /// The session goes on without a machine. When it played, its character leaves with the next batch, and what the
    /// player wanted after that is not done any more.
    fn lose(&mut self, from: LinkId, why: WhyOver, link: &mut dyn Transport) {
        send(link, from, Channel::Ordered, &Message::Leave(why));
        link.close(from);
        let Some(guest) = self.guests.remove(&from) else {
            return;
        };
        self.open.retain(|open| open.peer != guest.peer);
        self.dropped.retain(|(peer, _)| *peer != guest.peer);
        if let Character::Here(form) = guest.character
            && let Some(command) = self.characters.leave(guest.peer, form)
        {
            self.order(command, Mine::Leave);
        }
        self.events.push(SessionEvent::Left(guest.peer, why));
    }

    fn make_tick(&mut self, now: Duration, link: &mut dyn Transport) {
        self.lose_those_behind(now, link);
        let next = self.simulation.sim().next_tick();
        let delay = self.delay(link);
        while self.closed().0 < next.0 + u64::from(delay) {
            self.close_batch(delay, link);
        }
        let batch = self.journal.after(self.tick()).next();
        let batch = batch.expect("the batch of the next tick was closed above");
        let answers = batch.make(&mut self.simulation);
        let answers = answers.expect("every number is higher than the one before");
        self.journal.drop_through(next);
        self.answered(answers);
        if is_compared(next, self.rules.hash_every) && !self.guests.is_empty() {
            let hashes = self.shards.hashes(self.simulation.sim().world().stores());
            let messages = messages(next, &hashes);
            // Of several parts one would be missing too often on a channel that loses some.
            let one = messages.len() == 1;
            let channel = if one { Channel::Latest } else { Channel::Bulk };
            for from in self.guests.keys() {
                // A link that is full gets those of a later tick.
                if one || link.stats(*from).bulk_waiting < self.numbers.copy_ahead {
                    for message in &messages {
                        send(link, *from, channel, message);
                    }
                }
            }
        }
    }

    /// How many ticks before its tick a batch is closed: as long as a message to the slowest machine takes, and one for
    /// the unevenness of the link.
    fn delay(&self, link: &dyn Transport) -> u16 {
        let slowest = self.guests.keys().map(|link_id| link.stats(*link_id));
        let slowest = slowest.map(|stats| stats.round_trip).max();
        let ticks = self.pace.ticks(slowest.unwrap_or_default() / 2) + 1;
        let most = self.rules.max_delay;
        u16::try_from(ticks).unwrap_or(most).clamp(1, most)
    }

    /// Closes the batch of the next tick that has none and sends it to everybody. What does not fit waits for the one
    /// after it.
    fn close_batch(&mut self, delay: u16, link: &mut dyn Transport) {
        let tick = self.closed().next();
        let (mut bytes, mut fits) = (0, 0);
        for open in &self.open {
            bytes += open.bytes.len() + AROUND_A_COMMAND;
            if bytes > BATCH_BYTES || fits == limits::COMMANDS_PER_BATCH {
                break;
            }
            fits += 1;
        }
        let named = self.dropped.len().min(limits::DROPPED_PER_BATCH);
        let mut closed = Closed {
            tick,
            delay,
            commands: Vec::with_capacity(fits),
            dropped: self.dropped.drain(..named).collect(),
        };
        let mut ordered = Vec::with_capacity(fits);
        for open in self.open.drain(..fits) {
            let Open {
                peer,
                seq,
                command,
                bytes,
            } = open;
            closed.commands.push((peer, seq, command));
            ordered.push(Ordered {
                peer,
                seq,
                command: bytes,
            });
        }
        let message = Message::Batch(Batch {
            tick,
            delay,
            commands: ordered,
            dropped: closed.dropped.clone(),
        });
        for from in self.guests.keys() {
            send(link, *from, Channel::Ordered, &message);
        }
        let pushed = self.journal.push(closed);
        debug_assert_eq!(pushed, Ok(()), "it is the tick after the last one");
    }

    /// Hands out the answers to the commands of this machine.
    fn answered(&mut self, answers: Vec<Answered>) {
        for Answered {
            source,
            seq,
            answer,
        } in answers
        {
            if source != CommandSource::Peer(HOST) {
                continue;
            }
            match self.mine.remove(&seq) {
                Some(Mine::Player) => self.events.push(SessionEvent::Answered {
                    seq,
                    outcome: Outcome::Answer(answer),
                }),
                Some(Mine::Enter(peer)) => self.entered(peer, &answer),
                Some(Mine::Leave) | None => {}
            }
        }
    }

    /// The character of a player is in the world. When the player has left since, it goes again.
    fn entered(&mut self, peer: PeerId, answer: &Answer) {
        let guest = self.guests.values_mut().find(|guest| guest.peer == peer);
        let Answer::Applied { created, .. } = answer else {
            if let Some(guest) = guest {
                guest.character = Character::None;
            }
            return;
        };
        if let Some(guest) = guest {
            guest.character = Character::Here(*created);
        } else if let Some(command) = self.characters.leave(peer, *created) {
            self.order(command, Mine::Leave);
        }
    }

    /// Goes on without the machines that are behind for too long.
    fn lose_those_behind(&mut self, now: Duration, link: &mut dyn Transport) {
        let tick = self.tick();
        let mut late = Vec::new();
        for (from, guest) in &mut self.guests {
            if tick.0.saturating_sub(guest.made.0) <= self.numbers.behind {
                guest.behind = None;
                continue;
            }
            let since = *guest.behind.get_or_insert(now);
            if now.saturating_sub(since) > self.rules.drop_after {
                late.push(*from);
            }
        }
        for from in late {
            self.lose(from, WhyOver::Behind, link);
        }
    }
}

/// Sends a message whose lists were kept within the limits by whoever made it.
pub fn send(link: &mut dyn Transport, to: LinkId, channel: Channel, message: &Message) {
    match message.to_bytes() {
        Ok(bytes) => {
            debug_assert_eq!(Message::read(&bytes).as_ref(), Ok(message));
            link.send(to, channel, bytes);
        }
        Err(error) => debug_assert!(false, "a message that nobody would read: {error}"),
    }
}
