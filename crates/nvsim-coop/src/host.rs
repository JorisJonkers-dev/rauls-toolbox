// SPDX-License-Identifier: GPL-3.0-only

//! The machine that orders the commands.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_actors::CharacterId;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_core::{Answer, Answered, CommandSource, PeerId, ShardHashes, ShardId, ShardMap, Tick};
use nvsim_dialogue::stores::talks::{TALKS, rests};
use nvsim_game::{Command, Simulation};
use nvsim_net::{
    Arrived, Batch, Channel, Commands, Copied, Hello, Incoming, LinkId, Message, ModPin, Ordered,
    PlayedGame, Refusal, RepairRequest, Rules, Transport, Unreadable, Wanted, WhyOver, limits,
};

use crate::compare::{is_compared, messages, shard_of};
use crate::copy::Sending;
use crate::door::{Door, differences, is_played_by};
use crate::event::{Characters, HOST, NotSent, Outcome, SessionEvent};
use crate::journal::{BatchJournal, Closed, read, written};
use crate::numbers::Numbers;
use crate::pace::{Awake, Pace};
use crate::shards::shards;
use crate::waiting::{Dropped, Most, Open, Waiting};

/// How a host starts a session.
pub struct HostSetup {
    /// What is played, with the plugins of the simulation in its order. Every player needs the same.
    pub played: PlayedGame,
    /// The mods that change the game, in their order. Every player needs the same.
    pub gameplay_mods: Vec<ModPin>,
    /// Whether a player may have mods of their own that only show something.
    pub display_mods_allowed: bool,
    /// How the players get a character. `Box::new(())` gives them none.
    pub characters: Box<dyn Characters>,
    /// The numbers of the session.
    pub numbers: Numbers,
}

impl HostSetup {
    /// A session of this game, without mods that change it and without characters.
    #[must_use]
    pub fn new(played: PlayedGame) -> Self {
        Self {
            played,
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
    /// What is played, to say in what a newcomer differs.
    played: PlayedGame,
    rules: Rules,
    characters: Box<dyn Characters>,
    pace: Pace,
    awake: Awake,
    /// The batches that are closed and whose tick is not made.
    journal: BatchJournal,
    /// The commands that wait for a batch.
    waiting: Waiting,
    /// The commands that the next batches name as dropped.
    dropped: VecDeque<Dropped>,
    /// The number of the last command of this machine.
    seq: u64,
    /// What the commands of this machine are for that have no answer yet.
    mine: BTreeMap<u64, Mine>,
    door: Door,
    guests: BTreeMap<LinkId, Guest>,
    /// The links that were closed in this call. What they sent before that can still be in it.
    closed_now: BTreeSet<LinkId>,
    /// The digests of the last states that newcomers can have compared.
    digests: BTreeMap<Tick, Sha256>,
    shards: ShardMap,
    /// The highest number that a player got.
    last_peer: PeerId,
    over: bool,
    events: Vec<SessionEvent>,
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
    /// The character that their machine named.
    plays: CharacterId,
    /// Since when the machine has been getting the state. One that plays is not doing that.
    arriving: Option<Duration>,
    /// The number of their last command.
    seq: u64,
    /// The last tick that their machine said it has made.
    made: Tick,
    /// When the last message came.
    heard: Duration,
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

impl Asked {
    /// The whole state after this tick.
    const fn everything(after: Tick) -> Self {
        let shards = None;
        Self { after, shards }
    }
}

enum Character {
    /// Nobody brought one in.
    None,
    /// The command waits for its tick.
    Entering,
    /// It is in the world, as this form when it is one.
    Here(Option<FormId>),
}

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
    ///
    /// # Panics
    ///
    /// Panics when [`HostSetup::played`] has other plugins than the simulation, which is a fault in the program: it would
    /// let in who plays something else.
    #[must_use]
    pub fn new(simulation: Simulation, setup: HostSetup) -> Self {
        assert!(
            is_played_by(&setup.played, &simulation),
            "the session has other plugins than the simulation"
        );
        let HostSetup {
            played,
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
        let mut waiting = Waiting::default();
        waiting.made(sim.world().tick(), is_at_rest(&simulation));
        let rules = Rules {
            played: played.digest(),
            gameplay_mods,
            display_mods_allowed,
            tick_rate: clock.per_second(),
            max_delay: numbers.max_delay.clamp(1, limits::DELAY),
            drop_after: {
                let (shortest, longest) = (limits::DROP_AFTER.start(), limits::DROP_AFTER.end());
                numbers.drop_after.clamp(*shortest, *longest)
            },
            max_peers: numbers.max_peers,
            hash_every: numbers.hash_every,
        };
        Self {
            pace: Pace::new(clock.per_second(), clock.most_at_once()),
            awake: Awake::default(),
            simulation,
            numbers,
            played,
            rules,
            characters,
            journal: BatchJournal::default(),
            waiting,
            dropped: VecDeque::new(),
            seq,
            mine: BTreeMap::new(),
            door: Door::default(),
            guests: BTreeMap::new(),
            closed_now: BTreeSet::new(),
            digests: BTreeMap::new(),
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

    /// How many ticks lie between the oldest and the newest state that a newcomer can still be compared with.
    #[cfg(test)]
    pub(crate) fn digest_span(&self) -> Option<u64> {
        let (oldest, _) = self.digests.first_key_value()?;
        let (newest, _) = self.digests.last_key_value()?;
        Some(newest.0 - oldest.0)
    }

    /// How many copies of the state each machine got.
    #[cfg(test)]
    pub(crate) fn copies(&self) -> BTreeMap<PeerId, u32> {
        let guests = self.guests.values();
        guests.map(|guest| (guest.peer, guest.copies)).collect()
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
        let awake = self.awake.until(now, self.numbers.longest_pause);
        self.closed_now.clear();
        for incoming in link.poll() {
            let (Incoming::Message { from, .. } | Incoming::Gone(from)) = incoming;
            if self.over || self.closed_now.contains(&from) {
                continue;
            }
            match incoming {
                Incoming::Message { bytes, .. } => self.hear(from, &bytes, awake, link),
                Incoming::Gone(_) => self.lose(from, WhyOver::LinkGone, link),
            }
        }
        if !self.over {
            self.lose_the_slow(awake, link);
            for _ in 0..self.pace.due(now) {
                self.make_tick(awake, link);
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
        let command = Open {
            peer: HOST,
            seq,
            made: self.tick(),
            command: command.clone(),
            bytes,
        };
        self.take_in(command);
        Ok(seq)
    }

    /// See [`Session::leave`](crate::Session::leave). The simulation is as it was at the end of the last tick.
    pub fn leave(&mut self, link: &mut dyn Transport) -> Vec<SessionEvent> {
        if !self.over {
            self.over = true;
            let guests = std::mem::take(&mut self.guests).into_keys();
            for from in guests.chain(self.door.close()) {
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

    /// Goes on without this player, who is told that they were sent away and can ask to join again. Says whether the
    /// player was in the session. The next [`Session::poll`](crate::Session::poll) says that they [left](SessionEvent::Left).
    ///
    /// It keeps nobody out: who may knock at all is up to whoever hands the links to the session.
    pub fn send_away(&mut self, peer: PeerId, link: &mut dyn Transport) -> bool {
        let guest = self.guests.iter().find(|(_, guest)| guest.peer == peer);
        let Some(from) = guest.map(|(from, _)| *from) else {
            return false;
        };
        self.lose(from, WhyOver::SentAway, link);
        true
    }

    /// Puts a command among those that wait, unless its player has too many there.
    fn take_in(&mut self, command: Open) {
        let dropped = self.waiting.add(command, self.most());
        self.not_done(dropped);
    }

    /// How many commands of a player can wait. No wish waits longer than a batch can.
    fn most(&self) -> Most {
        Most {
            commands: self.numbers.commands_waiting,
            wishes: self
                .numbers
                .wishes_waiting
                .clamp(1, self.rules.max_delay.into()),
            unneeded: self.numbers.unneeded_after,
        }
    }

    /// Answers the commands that are in no batch: at once for the player at this machine, and with the next batch for the
    /// others.
    fn not_done(&mut self, dropped: impl IntoIterator<Item = Dropped>) {
        for (peer, seq) in dropped {
            if peer != HOST {
                self.dropped.push_back((peer, seq));
            } else if self.mine.remove(&seq).is_some() {
                self.events.push(SessionEvent::Answered {
                    seq,
                    outcome: Outcome::Answer(Answer::Dropped),
                });
            }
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
        self.waiting.push(Open {
            peer: HOST,
            seq,
            made: self.tick(),
            command,
            bytes,
        });
    }

    /// Reads a message. Whoever sends one that makes no sense is out.
    fn hear(&mut self, from: LinkId, bytes: &[u8], now: Duration, link: &mut dyn Transport) {
        let message = Message::read(bytes);
        let Some(guest) = self.guests.get_mut(&from) else {
            return self.hear_newcomer(from, message, now, link);
        };
        guest.heard = now;
        let understood = match message {
            Ok(Message::Arrived(arrived)) => self.take_arrived(from, arrived, link),
            Ok(Message::Commands(commands)) if guest.arriving.is_none() => {
                self.take_commands(from, commands)
            }
            Ok(Message::Repair(request)) if guest.arriving.is_none() => {
                self.take_request(from, request)
            }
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

    /// A machine without a player. It costs the host a look at its message, and a line in a list of a set length.
    fn hear_newcomer(
        &mut self,
        from: LinkId,
        message: Result<Message, Unreadable>,
        now: Duration,
        link: &mut dyn Transport,
    ) {
        match message {
            Ok(Message::Hello(hello)) if !self.door.has(from) => {
                self.answer_hello(from, &hello, now, link);
            }
            Ok(Message::Accept(character)) if self.door.remove(from) => {
                self.let_in(from, CharacterId(character), now, link);
            }
            Ok(Message::Leave(_)) => self.lose(from, WhyOver::Left, link),
            Err(Unreadable::Version(refused)) => {
                self.refuse(from, vec![Refusal::Version(refused.current)], link);
            }
            _ => self.lose(from, WhyOver::Broken, link),
        }
    }

    fn answer_hello(
        &mut self,
        from: LinkId,
        hello: &Hello,
        now: Duration,
        link: &mut dyn Transport,
    ) {
        let mut reasons = differences(hello, &self.played, &self.rules);
        if self.next_peer().is_none() || self.door.len() >= self.numbers.links_without_a_player {
            reasons.push(Refusal::Full);
        }
        reasons.truncate(limits::DIFFERENCES);
        if reasons.is_empty() {
            self.door.offered(from, now);
            let offer = Message::Offer(self.rules.clone());
            send(link, from, Channel::Ordered, &offer);
        } else {
            self.refuse(from, reasons, link);
        }
    }

    /// The number of the next player. There is none when the session is full, when every number was given, and when the
    /// game has more ticks in a second than another machine takes.
    fn next_peer(&self) -> Option<PeerId> {
        // The player at the host counts, and so does everybody who is getting the state.
        let players = self.guests.len() + 1;
        let place = players < usize::from(self.rules.max_peers);
        let known = self.rules.tick_rate.get() <= limits::TICK_RATE;
        let next = self.last_peer.0.checked_add(1)?;
        (place && known).then_some(PeerId(next))
    }

    /// Whether somebody who is in the session has this character: a player who came with it, or the one at the host.
    fn is_played(&self, character: CharacterId) -> bool {
        let stores = self.simulation.sim().world().stores();
        let mut known = stores.get(PLAYERS).iter();
        let here = |player| player == Some(HOST);
        self.guests.values().any(|guest| guest.plays == character)
            || known.any(|(_, known)| known.id == character && here(known.player()))
    }

    /// The player of a newcomer agreed. The machine gets a copy of the state at the end of the last tick that is made in
    /// this call, the batches after it that are closed already, and with everybody else all that follow.
    fn let_in(
        &mut self,
        from: LinkId,
        plays: CharacterId,
        now: Duration,
        link: &mut dyn Transport,
    ) {
        // Somebody else can have been faster.
        let Some(peer) = self.next_peer() else {
            return self.refuse(from, vec![Refusal::Full], link);
        };
        if self.is_played(plays) {
            return self.refuse(from, vec![Refusal::Taken], link);
        }
        self.last_peer = peer;
        send(link, from, Channel::Ordered, &Message::Admit(peer));
        let tick = self.tick();
        for batch in self.journal.after(tick) {
            let batch = batch.to_message(self.simulation.keys());
            let batch = batch.expect("the commands were written before");
            send(link, from, Channel::Ordered, &batch);
        }
        let guest = Guest {
            peer,
            plays,
            arriving: Some(now),
            seq: 0,
            made: tick,
            heard: now,
            behind: None,
            character: Character::None,
            asked: Some(Asked::everything(tick)),
            sending: None,
            copies: 0,
            copied: tick,
        };
        self.guests.insert(from, guest);
    }

    /// A newcomer says that it has the state of this machine. It says that once for each copy, so there is one answer to
    /// it: it plays, or a newer copy follows.
    fn take_arrived(
        &mut self,
        from: LinkId,
        arrived: Arrived,
        link: &mut dyn Transport,
    ) -> Option<()> {
        let tick = self.tick();
        let guest = self.guests.get_mut(&from)?;
        let gets_a_copy = guest.asked.is_some() || guest.sending.is_some();
        let compared = is_compared(arrived.tick, self.rules.hash_every);
        let can_be = compared && arrived.tick > guest.copied && arrived.tick <= tick;
        if guest.arriving.is_none() || gets_a_copy || !can_be {
            return None;
        }
        if self.digests.get(&arrived.tick) != Some(&arrived.state) {
            guest.asked = Some(Asked::everything(tick));
            return Some(());
        }
        guest.arriving = None;
        guest.made = arrived.tick;
        // It says nothing more before it has the answer.
        guest.heard += self.rules.drop_after;
        let peer = guest.peer;
        send(link, from, Channel::Ordered, &Message::Arrived(arrived));
        self.events.push(SessionEvent::Joined(peer));
        if let Some(command) = self.characters.enter(peer, guest.plays) {
            guest.character = Character::Entering;
            self.order(command, Mine::Enter(peer));
        }
        Some(())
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
            let command = Open {
                peer,
                seq: numbered.seq,
                made: commands.made,
                command,
                bytes: numbered.command,
            };
            self.take_in(command);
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
            let old = |sending: &mut Sending| {
                tick.0.saturating_sub(sending.tick().0) > self.numbers.copy_too_old
            };
            // A newcomer never has all of a copy that is too old, so it takes the newer one instead.
            if guest.arriving.is_some() && guest.sending.take_if(old).is_some() {
                guest.asked = Some(Asked::everything(tick));
            }
            if let Some(asked) = guest.asked.take_if(|asked| asked.after <= tick) {
                if guest.arriving.is_some() && guest.copies >= self.numbers.copies_at_most {
                    failed.push((*from, WhyOver::TooSlow));
                    continue;
                }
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
                    // A state that no save can hold. The machine cannot be put right, and whoever plays at the host
                    // goes on.
                    failed.push((*from, WhyOver::Unconfirmed));
                }
            }
            let ahead = self.numbers.copy_ahead.max(1);
            guest
                .sending
                .take_if(|sending| sending.go_on(*from, link, ahead));
        }
        for (from, why) in failed {
            self.lose(from, why, link);
        }
    }

    /// Does not let a newcomer in and says why.
    fn refuse(&mut self, from: LinkId, reasons: Vec<Refusal>, link: &mut dyn Transport) {
        send(link, from, Channel::Ordered, &Message::Refuse(reasons));
        self.close(from, link);
    }

    fn close(&mut self, from: LinkId, link: &mut dyn Transport) {
        link.close(from);
        self.closed_now.insert(from);
        self.door.remove(from);
    }

    /// The session goes on without a machine. When it played, its character leaves with the next batch, and what the
    /// player wanted after that is not done any more.
    fn lose(&mut self, from: LinkId, why: WhyOver, link: &mut dyn Transport) {
        send(link, from, Channel::Ordered, &Message::Leave(why));
        self.close(from, link);
        let Some(guest) = self.guests.remove(&from) else {
            return;
        };
        // Nobody was told of a machine that never played.
        if guest.arriving.is_some() {
            return;
        }
        self.waiting.forget(guest.peer);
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
        let dropped = self.waiting.made(next, is_at_rest(&self.simulation));
        self.not_done(dropped);
        if is_compared(next, self.rules.hash_every) && !self.guests.is_empty() {
            let hashes = self.shards.hashes(self.simulation.sim().world().stores());
            self.keep_digest(next, &hashes);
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

    /// Keeps the digests of as many states as a message can be late without an end of the session.
    fn keep_digest(&mut self, tick: Tick, hashes: &ShardHashes) {
        if self.guests.values().all(|guest| guest.arriving.is_none()) {
            self.digests.clear();
            return;
        }
        self.digests.insert(tick, hashes.digest());
        let late = self.pace.ticks(self.rules.drop_after);
        self.digests.retain(|kept, _| kept.0 + late >= tick.0);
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

    /// Closes the batch of the next tick that has none and sends it to everybody.
    fn close_batch(&mut self, delay: u16, link: &mut dyn Transport) {
        let tick = self.closed().next();
        let (commands, skipped) = self.waiting.close(self.most());
        self.not_done(skipped);
        let named = self.dropped.len().min(limits::DROPPED_PER_BATCH);
        let mut closed = Closed {
            tick,
            delay,
            commands: Vec::with_capacity(commands.len()),
            dropped: self.dropped.drain(..named).collect(),
        };
        let mut ordered = Vec::with_capacity(commands.len());
        for open in commands {
            let Open {
                peer,
                seq,
                command,
                bytes,
                ..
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

    /// Goes on without the machines that say nothing for too long, and without the newcomers that take too long.
    fn lose_the_slow(&mut self, now: Duration, link: &mut dyn Transport) {
        for from in self.door.late(now, self.numbers.knocking) {
            self.lose(from, WhyOver::Silent, link);
        }
        let slow = self.guests.iter().filter_map(|(from, guest)| {
            // A machine that is getting the state has nothing to say meanwhile.
            let (since, most, why) = match guest.arriving {
                Some(since) => (since, self.numbers.arriving_at_most, WhyOver::TooSlow),
                None => (guest.heard, self.rules.drop_after, WhyOver::Silent),
            };
            (now.saturating_sub(since) > most).then_some((*from, why))
        });
        for (from, why) in slow.collect::<Vec<_>>() {
            self.lose(from, why, link);
        }
    }

    /// Goes on without the machines that are behind for too long. Those that are getting the state are, and have a time of
    /// their own.
    fn lose_those_behind(&mut self, now: Duration, link: &mut dyn Transport) {
        let tick = self.tick();
        let mut late = Vec::new();
        for (from, guest) in &mut self.guests {
            let behind = tick.0.saturating_sub(guest.made.0) > self.numbers.behind;
            if !behind || guest.arriving.is_some() {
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

/// Whether nobody moves after the last tick, as in a conversation.
fn is_at_rest(simulation: &Simulation) -> bool {
    rests(simulation.sim().world().stores().get(TALKS))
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
