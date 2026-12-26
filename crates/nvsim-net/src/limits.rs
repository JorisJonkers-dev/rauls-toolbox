// SPDX-License-Identifier: GPL-3.0-only

//! How much one message can hold. All of it is a choice of this engine, and a change of a number is a new version of the
//! protocol, because the other side refuses what is over its own limit.

use std::ops::RangeInclusive;
use std::time::Duration;

/// The most bytes of a message. A longer one is refused before it is looked at.
pub const MESSAGE_BYTES: usize = 256 * 1024;

/// The most bytes of one command, without its number.
pub const COMMAND_BYTES: usize = 1024;

/// The most commands in one message of a player.
pub const COMMANDS_PER_MESSAGE: usize = 128;

/// The most commands of all players together in the batch of one tick.
pub const COMMANDS_PER_BATCH: usize = 1024;

/// The most commands that a batch can name as dropped.
pub const DROPPED_PER_BATCH: usize = 1024;

/// The most mods in a list.
pub const MODS: usize = 1024;

/// The most bytes in the id of a mod.
pub const MOD_BYTES: usize = 64;

/// The most bytes in the name of a game.
pub const GAME_BYTES: usize = 64;

/// The most plugins in a list. With names of 25 letters as many fit into a message.
pub const PLUGINS: usize = 4096;

/// The most bytes in the name of a plugin. It is a file, and no usual disk has a longer name: 255 letters of up to four
/// bytes.
pub const PLUGIN_BYTES: usize = 255 * 4;

/// The most differences that a refusal names.
pub const DIFFERENCES: usize = 16;

/// The most bytes in one piece of a copy.
pub const PIECE_BYTES: usize = 16 * 1024;

/// The most pieces of a copy. Together they are as large as the largest save.
pub const PIECES: u32 = 1 << 16;

/// The most shards in one message of hashes.
pub const SHARDS_PER_MESSAGE: usize = 1024;

/// The most messages into which the hashes of one tick are split. A state with more shards cannot be compared.
pub const HASH_PARTS: u16 = 64;

/// The most shards that one request for a repair names. Who needs more asks for the whole state.
pub const SHARDS_PER_REQUEST: usize = 64;

/// The most bytes in the name of a store.
pub const STORE_BYTES: usize = 64;

/// The longest delay in ticks between closing a batch and making its tick that a host can ask for.
pub const DELAY: u16 = 600;

/// The most ticks in a second that a host can ask for.
pub const TICK_RATE: u32 = 240;

/// How long a host can let a machine stay behind or say nothing.
pub const DROP_AFTER: RangeInclusive<Duration> = Duration::from_secs(1)..=Duration::from_mins(10);
