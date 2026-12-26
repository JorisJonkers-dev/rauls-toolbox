// SPDX-License-Identifier: GPL-3.0-only

//! What the machines of a session say to each other.

use std::fmt;
use std::num::NonZeroU32;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvbase_schema::{Contract, ReadPolicy, Refused};
use nvsim_core::{ModId, PeerId, Place, Tick};

use crate::bytes::{Malformed, Reader, TooLarge, Writer};
use crate::limits;

/// One message.
///
/// Its bytes begin with the version of the protocol as a `u32`, and that never changes. So a machine with another version
/// is recognised by any message, and nothing else of it is looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A newcomer asks whether it may join.
    Hello(Hello),
    /// The host says under which rules. The player reads them and agrees, or goes away.
    Offer(Rules),
    /// The player agrees, and plays the character with this number. The program of the player has made it, and whoever
    /// joins the domains knows what it means.
    Accept(u64),
    /// The host does not let the newcomer in. These are the first differences.
    Refuse(Vec<Refusal>),
    /// The newcomer is this player from now on. A copy of the state and every batch after it follow.
    Admit(PeerId),
    /// The newcomer has caught up. The host says the same back when its state was that one too, and the newcomer plays
    /// from then on. If not, a newer copy follows.
    Arrived(Arrived),
    /// What a player asks for, and how far their machine is.
    Commands(Commands),
    /// The commands of one tick, from the host.
    Batch(Batch),
    /// A piece of a copy of the state, from the host.
    Piece(Piece),
    /// The sender ends the session for the receiver.
    Leave(WhyOver),
    /// The hashes of the host's state after one tick, or a part of them.
    Hashes(Hashes),
    /// A player's state differs, and this is what it needs.
    Repair(RepairRequest),
}

/// Both sides run the same version of the engine, and a difference would only hide a fault.
impl Contract for Message {
    const NAME: &'static str = "co-op protocol";
    const CURRENT: u32 = 3;
    const POLICY: ReadPolicy = ReadPolicy::ExactlyCurrent;
}

/// What a newcomer has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    /// The digest of its launch plan, which proves the same plugins.
    pub plan_digest: Sha256,
    /// Its mods that change the game, in their order.
    pub gameplay_mods: Vec<ModPin>,
    /// Its mods that only show something.
    pub display_mods: Vec<ModId>,
}

/// A mod and the program that it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModPin {
    /// The mod.
    pub id: ModId,
    /// The digest of its program.
    pub program: Sha256,
}

/// The rules of a session. The host sets them, and they stay as they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rules {
    /// The digest of the launch plan that everybody has.
    pub plan_digest: Sha256,
    /// The mods that change the game, in their order. Everybody has the same.
    pub gameplay_mods: Vec<ModPin>,
    /// Whether a player may have mods of their own that only show something.
    pub display_mods_allowed: bool,
    /// How many ticks a second has, at most [`limits::TICK_RATE`].
    pub tick_rate: NonZeroU32,
    /// The most ticks between closing a batch and making its tick, at least 1.
    pub max_delay: u16,
    /// How long a machine may stay behind, or say nothing, before the session goes on without it. One of
    /// [`limits::DROP_AFTER`].
    pub drop_after: Duration,
    /// How many players there can be, the one at the host included.
    pub max_peers: u8,
    /// Every machine hashes its state in each tick whose number is a multiple of this.
    pub hash_every: NonZeroU32,
}

/// Why a newcomer is not let in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The host has another version of the protocol, this one.
    Version(u32),
    /// The launch plans differ, so the plugins do.
    Plan,
    /// The host has this mod, and the newcomer does not.
    ModMissing(ModId),
    /// The newcomer has this mod, and the host does not.
    ModTooMany(ModId),
    /// Both have this mod in different versions.
    ModDiffers(ModId),
    /// Both have the same mods in different orders.
    ModOrder,
    /// This mod only shows something, and the host does not want such mods.
    DisplayMod(ModId),
    /// There is no place left.
    Full,
    /// Somebody who is in the session plays the character that the newcomer brings.
    Taken,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(host) => write!(f, "the host uses version {host} of the co-op protocol"),
            Self::Plan => f.write_str("the host plays with other plugins"),
            Self::ModMissing(id) => write!(f, "the mod `{id}` of the host is missing"),
            Self::ModTooMany(id) => write!(f, "the host does not have the mod `{id}`"),
            Self::ModDiffers(id) => write!(f, "the host has another version of the mod `{id}`"),
            Self::ModOrder => f.write_str("the host has the mods in another order"),
            Self::DisplayMod(id) => write!(f, "the host does not allow the display mod `{id}`"),
            Self::Full => f.write_str("the session is full"),
            Self::Taken => f.write_str("somebody in the session plays this character"),
        }
    }
}

/// How far a newcomer is, for the host to compare. It says this once for every copy that it got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrived {
    /// The last tick that it made.
    pub tick: Tick,
    /// The digest of all hashes of its state at the end of that tick.
    pub state: Sha256,
}

/// The commands of one player. A message without a command only says how far the machine is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commands {
    /// The last tick that the machine made.
    pub made: Tick,
    /// The new commands, in the order of their numbers. The host knows whose they are from the link.
    pub commands: Vec<Numbered>,
}

/// A command with its number among those of its player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbered {
    /// The number, which only rises.
    pub seq: u64,
    /// The command, as the simulation writes it.
    pub command: Vec<u8>,
}

/// What every machine puts into one tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    /// The tick.
    pub tick: Tick,
    /// How many ticks before its tick the host closes a batch now.
    pub delay: u16,
    /// The commands.
    pub commands: Vec<Ordered>,
    /// The commands that are in no batch because their player sent too many, by player and number.
    pub dropped: Vec<(PeerId, u64)>,
}

/// A command of a batch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ordered {
    /// Whose it is.
    pub peer: PeerId,
    /// Its number among those of that player.
    pub seq: u64,
    /// The command, as the simulation writes it.
    pub command: Vec<u8>,
}

/// A piece of a copy. The copy itself is a save file or a part of one, so it says by itself whether it is whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    /// The number of the copy among those that the host sent on this link. A newer copy takes the place of an older one.
    pub copy: u32,
    /// What was copied.
    pub of: Copied,
    /// The copy is the state at the end of this tick.
    pub tick: Tick,
    /// Which piece this is, from 0.
    pub index: u32,
    /// How many pieces there are.
    pub count: u32,
    /// The bytes of the piece.
    pub bytes: Vec<u8>,
}

/// What a copy holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copied {
    /// The whole state, as a save.
    Whole,
    /// Some shards.
    Shards,
}

/// Some of the hashes of the host's state at the end of one tick. Together the parts name every shard that has a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hashes {
    /// The tick.
    pub tick: Tick,
    /// Which part this is, from 0.
    pub part: u16,
    /// How many parts there are.
    pub parts: u16,
    /// The shards with their hashes.
    pub shards: Vec<(ShardName, Sha256)>,
}

/// A shard as another machine names it. The receiver looks up whether it has such a store.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ShardName {
    /// The name of the store.
    pub store: String,
    /// Which part of the store.
    pub place: Place,
}

/// What a player needs from the host, whose state is right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepairRequest {
    /// The host answers when it has made this tick, with its state at the end of the last tick that it has made then.
    pub after: Tick,
    /// What the player needs.
    pub wanted: Wanted,
}

/// How much of the state a player needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    /// All of it.
    Whole,
    /// These shards, at least one.
    Shards(Vec<ShardName>),
}

/// Why a session is over for a machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WhyOver {
    /// The player left, or the host ended the session.
    Left,
    /// The machine was behind for too long.
    Behind,
    /// The link was too slow for a copy of the state.
    TooSlow,
    /// Nothing was heard for too long.
    Silent,
    /// The link was closed.
    LinkGone,
    /// The other side sent something that cannot be.
    Broken,
    /// No state was compared for too long, so nothing is known to be right.
    Unconfirmed,
    /// The player at the host sent this one away.
    SentAway,
}

impl fmt::Display for WhyOver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Left => "the session was left",
            Self::Behind => "the machine was behind the host for too long",
            Self::TooSlow => "the link was too slow for a copy of the game",
            Self::Silent => "nothing was heard for too long",
            Self::LinkGone => "the link was closed",
            Self::Broken => "a message made no sense",
            Self::Unconfirmed => "the game was not compared with the host's for too long",
            Self::SentAway => "the host sent the player away",
        })
    }
}

/// Bytes that this program cannot read as a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// The sender has another version of the protocol.
    Version(Refused),
    /// There are more bytes than a message can have.
    TooLarge(TooLarge),
    /// They are no message of this version.
    Malformed(Malformed),
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(refused) => write!(f, "{}: {refused}", Message::NAME),
            Self::TooLarge(error) => error.fmt(f),
            Self::Malformed(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Unreadable {}

impl From<Malformed> for Unreadable {
    fn from(error: Malformed) -> Self {
        Self::Malformed(error)
    }
}

const HELLO: u8 = 1;
const OFFER: u8 = 2;
const ACCEPT: u8 = 3;
const REFUSE: u8 = 4;
const ADMIT: u8 = 5;
const ARRIVED: u8 = 6;
const COMMANDS: u8 = 7;
const BATCH: u8 = 8;
const PIECE: u8 = 9;
const LEAVE: u8 = 10;
const HASHES: u8 = 11;
const REPAIR: u8 = 12;

impl Message {
    /// The bytes of the message.
    ///
    /// # Errors
    ///
    /// Returns [`TooLarge`] when something is over the [`limits`], because nobody would read it.
    pub fn to_bytes(&self) -> Result<Vec<u8>, TooLarge> {
        let mut out = Writer::default();
        out.u32(Self::CURRENT);
        match self {
            Self::Hello(hello) => {
                out.u8(HELLO);
                hello.write(&mut out)?;
            }
            Self::Offer(rules) => {
                out.u8(OFFER);
                rules.write(&mut out)?;
            }
            Self::Accept(character) => {
                out.u8(ACCEPT);
                out.u64(*character);
            }
            Self::Refuse(reasons) => {
                out.u8(REFUSE);
                let most = limits::DIFFERENCES;
                out.list("reasons", reasons, most, |out, reason| reason.write(out))?;
            }
            Self::Admit(peer) => {
                out.u8(ADMIT);
                out.u16(peer.0);
            }
            Self::Arrived(Arrived { tick, state }) => {
                out.u8(ARRIVED);
                out.u64(tick.0);
                out.digest(state);
            }
            Self::Commands(commands) => {
                out.u8(COMMANDS);
                commands.write(&mut out)?;
            }
            Self::Batch(batch) => {
                out.u8(BATCH);
                batch.write(&mut out)?;
            }
            Self::Piece(piece) => {
                out.u8(PIECE);
                piece.write(&mut out)?;
            }
            Self::Leave(why) => {
                out.u8(LEAVE);
                out.u8(why.number());
            }
            Self::Hashes(hashes) => {
                out.u8(HASHES);
                hashes.write(&mut out)?;
            }
            Self::Repair(request) => {
                out.u8(REPAIR);
                request.write(&mut out)?;
            }
        }
        out.finish(limits::MESSAGE_BYTES)
    }

    /// Reads a message. What it accepts, [`Message::to_bytes`] writes again byte for byte.
    ///
    /// # Errors
    ///
    /// Returns [`Unreadable`]. With another version nothing but the version was read.
    pub fn read(bytes: &[u8]) -> Result<Self, Unreadable> {
        let (len, most) = (bytes.len(), limits::MESSAGE_BYTES);
        if len > most {
            let what = "bytes in a message";
            return Err(Unreadable::TooLarge(TooLarge { what, len, most }));
        }
        let mut input = Reader::new(bytes);
        Self::accept(input.u32()?).map_err(Unreadable::Version)?;
        let message = match input.u8()? {
            HELLO => Self::Hello(Hello::read(&mut input)?),
            OFFER => Self::Offer(Rules::read(&mut input)?),
            ACCEPT => Self::Accept(input.u64()?),
            REFUSE => Self::Refuse(input.list(limits::DIFFERENCES, Refusal::read)?),
            ADMIT => Self::Admit(PeerId(input.u16()?)),
            ARRIVED => Self::Arrived(Arrived {
                tick: Tick(input.u64()?),
                state: input.digest()?,
            }),
            COMMANDS => Self::Commands(Commands::read(&mut input)?),
            BATCH => Self::Batch(Batch::read(&mut input)?),
            PIECE => Self::Piece(Piece::read(&mut input)?),
            LEAVE => Self::Leave(WhyOver::read(&mut input)?),
            HASHES => Self::Hashes(Hashes::read(&mut input)?),
            REPAIR => Self::Repair(RepairRequest::read(&mut input)?),
            _ => return Err(input.wrong("there is no such message").into()),
        };
        input.finish()?;
        Ok(message)
    }
}

fn write_mod(id: &ModId, out: &mut Writer) -> Result<(), TooLarge> {
    let most = limits::MOD_BYTES;
    out.bytes("bytes in the id of a mod", id.as_str().as_bytes(), most)
}

fn read_mod(input: &mut Reader<'_>) -> Result<ModId, Malformed> {
    let id = input.text(limits::MOD_BYTES)?.parse();
    id.map_err(|_| input.wrong("a text is not the id of a mod"))
}

fn write_pins(pins: &[ModPin], out: &mut Writer) -> Result<(), TooLarge> {
    out.list("mods", pins, limits::MODS, |out, pin| {
        write_mod(&pin.id, out)?;
        out.digest(&pin.program);
        Ok(())
    })
}

fn read_pins(input: &mut Reader<'_>) -> Result<Vec<ModPin>, Malformed> {
    input.list(limits::MODS, |input| {
        Ok(ModPin {
            id: read_mod(input)?,
            program: input.digest()?,
        })
    })
}

/// The digest of the plan, the gameplay mods, the display mods.
impl Hello {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.digest(&self.plan_digest);
        write_pins(&self.gameplay_mods, out)?;
        out.list("mods", &self.display_mods, limits::MODS, |out, id| {
            write_mod(id, out)
        })
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        Ok(Self {
            plan_digest: input.digest()?,
            gameplay_mods: read_pins(input)?,
            display_mods: input.list(limits::MODS, read_mod)?,
        })
    }
}

/// The fields in their order, the time in milliseconds as a `u32`.
impl Rules {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.digest(&self.plan_digest);
        write_pins(&self.gameplay_mods, out)?;
        out.bool(self.display_mods_allowed);
        out.u32(self.tick_rate.get());
        out.u16(self.max_delay);
        out.u32(u32::try_from(self.drop_after.as_millis()).unwrap_or(u32::MAX));
        out.u8(self.max_peers);
        out.u32(self.hash_every.get());
        Ok(())
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        Ok(Self {
            plan_digest: input.digest()?,
            gameplay_mods: read_pins(input)?,
            display_mods_allowed: input.bool()?,
            tick_rate: read_rate(input)?,
            max_delay: read_delay(input)?,
            drop_after: read_drop_after(input)?,
            max_peers: input.u8()?,
            hash_every: NonZeroU32::new(input.u32()?)
                .ok_or(input.wrong("a rule is 0 that cannot be"))?,
        })
    }
}

fn read_rate(input: &mut Reader<'_>) -> Result<NonZeroU32, Malformed> {
    let rate = NonZeroU32::new(input.u32()?);
    let rate = rate.filter(|rate| rate.get() <= limits::TICK_RATE);
    rate.ok_or(input.wrong("a second cannot have this many ticks"))
}

fn read_drop_after(input: &mut Reader<'_>) -> Result<Duration, Malformed> {
    let time = Duration::from_millis(input.u32()?.into());
    if limits::DROP_AFTER.contains(&time) {
        Ok(time)
    } else {
        Err(input.wrong("nobody waits this long for a machine"))
    }
}

fn read_delay(input: &mut Reader<'_>) -> Result<u16, Malformed> {
    let delay = input.u16()?;
    if (1..=limits::DELAY).contains(&delay) {
        Ok(delay)
    } else {
        Err(input.wrong("a delay cannot have this many ticks"))
    }
}

/// The number of the reason, then what it names.
impl Refusal {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        let (number, id) = match self {
            Self::Version(host) => {
                out.u8(1);
                out.u32(*host);
                return Ok(());
            }
            Self::Plan => (2, None),
            Self::ModMissing(id) => (3, Some(id)),
            Self::ModTooMany(id) => (4, Some(id)),
            Self::ModDiffers(id) => (5, Some(id)),
            Self::ModOrder => (6, None),
            Self::DisplayMod(id) => (7, Some(id)),
            Self::Full => (8, None),
            Self::Taken => (9, None),
        };
        out.u8(number);
        id.map_or(Ok(()), |id| write_mod(id, out))
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        Ok(match input.u8()? {
            1 => Self::Version(input.u32()?),
            2 => Self::Plan,
            3 => Self::ModMissing(read_mod(input)?),
            4 => Self::ModTooMany(read_mod(input)?),
            5 => Self::ModDiffers(read_mod(input)?),
            6 => Self::ModOrder,
            7 => Self::DisplayMod(read_mod(input)?),
            8 => Self::Full,
            9 => Self::Taken,
            _ => return Err(input.wrong("there is no such reason")),
        })
    }
}

/// The tick, then for every command its number and its bytes.
impl Commands {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.u64(self.made.0);
        let most = limits::COMMANDS_PER_MESSAGE;
        out.list("commands", &self.commands, most, |out, numbered| {
            out.u64(numbered.seq);
            write_command(&numbered.command, out)
        })
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        Ok(Self {
            made: Tick(input.u64()?),
            commands: input.list(limits::COMMANDS_PER_MESSAGE, |input| {
                Ok(Numbered {
                    seq: input.u64()?,
                    command: read_command(input)?,
                })
            })?,
        })
    }
}

fn write_command(command: &[u8], out: &mut Writer) -> Result<(), TooLarge> {
    out.bytes("bytes in a command", command, limits::COMMAND_BYTES)
}

fn read_command(input: &mut Reader<'_>) -> Result<Vec<u8>, Malformed> {
    Ok(input.bytes(limits::COMMAND_BYTES)?.to_vec())
}

/// The tick and the delay, for every command its player, its number and its bytes, and for every dropped one its player
/// and its number.
impl Batch {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.u64(self.tick.0);
        out.u16(self.delay);
        let most = limits::COMMANDS_PER_BATCH;
        out.list("commands", &self.commands, most, |out, ordered| {
            out.u16(ordered.peer.0);
            out.u64(ordered.seq);
            write_command(&ordered.command, out)
        })?;
        let most = limits::DROPPED_PER_BATCH;
        out.list("commands", &self.dropped, most, |out, (peer, seq)| {
            out.u16(peer.0);
            out.u64(*seq);
            Ok(())
        })
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        Ok(Self {
            tick: Tick(input.u64()?),
            delay: read_delay(input)?,
            commands: input.list(limits::COMMANDS_PER_BATCH, |input| {
                Ok(Ordered {
                    peer: PeerId(input.u16()?),
                    seq: input.u64()?,
                    command: read_command(input)?,
                })
            })?,
            dropped: input.list(limits::DROPPED_PER_BATCH, |input| {
                Ok((PeerId(input.u16()?), input.u64()?))
            })?,
        })
    }
}

/// The number of the copy, whether it is the whole state, the tick, which piece of how many, and its bytes.
impl Piece {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.u32(self.copy);
        out.bool(self.of == Copied::Whole);
        out.u64(self.tick.0);
        out.u32(self.index);
        out.u32(self.count);
        out.bytes("bytes in a piece", &self.bytes, limits::PIECE_BYTES)
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        let piece = Self {
            copy: input.u32()?,
            of: if input.bool()? {
                Copied::Whole
            } else {
                Copied::Shards
            },
            tick: Tick(input.u64()?),
            index: input.u32()?,
            count: input.u32()?,
            bytes: input.bytes(limits::PIECE_BYTES)?.to_vec(),
        };
        if piece.count > limits::PIECES || piece.index >= piece.count {
            return Err(input.wrong("there is no such piece"));
        }
        Ok(piece)
    }
}

/// The tick, which part of how many, and for every shard its name and its hash.
impl Hashes {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.u64(self.tick.0);
        out.u16(self.part);
        out.u16(self.parts);
        let most = limits::SHARDS_PER_MESSAGE;
        out.list("shards", &self.shards, most, |out, (name, hash)| {
            name.write(out)?;
            out.digest(hash);
            Ok(())
        })
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        let (tick, part, parts) = (Tick(input.u64()?), input.u16()?, input.u16()?);
        if parts > limits::HASH_PARTS || part >= parts {
            return Err(input.wrong("there is no such part of the hashes"));
        }
        let shards = input.list(limits::SHARDS_PER_MESSAGE, |input| {
            Ok((ShardName::read(input)?, input.digest()?))
        })?;
        Ok(Self {
            tick,
            part,
            parts,
            shards,
        })
    }
}

/// The name of the store, then 0 for the whole store, 1 with two `i32` for a cell, or 2 with a `u16` for a player.
impl ShardName {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        let most = limits::STORE_BYTES;
        out.bytes("bytes in the name of a store", self.store.as_bytes(), most)?;
        match self.place {
            Place::Whole => out.u8(0),
            Place::Cell { x, y } => {
                out.u8(1);
                out.u32(x.cast_unsigned());
                out.u32(y.cast_unsigned());
            }
            Place::Player(peer) => {
                out.u8(2);
                out.u16(peer.0);
            }
        }
        Ok(())
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        let store = input.text(limits::STORE_BYTES)?.to_owned();
        let place = match input.u8()? {
            0 => Place::Whole,
            1 => Place::Cell {
                x: input.u32()?.cast_signed(),
                y: input.u32()?.cast_signed(),
            },
            2 => Place::Player(PeerId(input.u16()?)),
            _ => return Err(input.wrong("there is no such place")),
        };
        Ok(Self { store, place })
    }
}

/// The tick, whether it is the whole state, and the shards when it is not.
impl RepairRequest {
    fn write(&self, out: &mut Writer) -> Result<(), TooLarge> {
        out.u64(self.after.0);
        out.bool(self.wanted == Wanted::Whole);
        match &self.wanted {
            Wanted::Whole => Ok(()),
            Wanted::Shards(shards) => {
                let most = limits::SHARDS_PER_REQUEST;
                out.list("shards", shards, most, |out, name| name.write(out))
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        let after = Tick(input.u64()?);
        let wanted = if input.bool()? {
            Wanted::Whole
        } else {
            let shards = input.list(limits::SHARDS_PER_REQUEST, ShardName::read)?;
            if shards.is_empty() {
                return Err(input.wrong("a repair of no shard was asked for"));
            }
            Wanted::Shards(shards)
        };
        Ok(Self { after, wanted })
    }
}

impl WhyOver {
    /// Every reason. Its place, counted from 1, is its number in a message.
    const ALL: [Self; 8] = [
        Self::Left,
        Self::Behind,
        Self::TooSlow,
        Self::Silent,
        Self::LinkGone,
        Self::Broken,
        Self::Unconfirmed,
        Self::SentAway,
    ];

    fn number(self) -> u8 {
        (1..)
            .zip(Self::ALL)
            .find_map(|(number, why)| (why == self).then_some(number))
            .expect("every reason is in the list")
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, Malformed> {
        let number = input.u8()?;
        let reason = (1..).zip(Self::ALL).find(|(at, _)| *at == number);
        let (_, reason) = reason.ok_or(input.wrong("there is no such reason"))?;
        Ok(reason)
    }
}

#[cfg(test)]
mod tests;
