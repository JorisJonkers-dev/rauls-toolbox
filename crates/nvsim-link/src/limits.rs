// SPDX-License-Identifier: GPL-3.0-only

//! How much a machine holds for the others and how long it waits for them. All of it is a choice of this engine, and
//! nobody has measured it in a real session yet.

use std::time::Duration;

use nvsim_net::limits::MESSAGE_BYTES;

/// How long a machine can take from its first packet until the link is there. Lost packets are sent again after 1, 3 and
/// 7 seconds, so four in a row can be lost.
pub const KNOCKING_WITHIN: Duration = Duration::from_secs(10);

/// How long nothing at all can arrive on a link before it is gone. It counts from the first time that this side asked
/// whether the other one is still there, so [`ALIVE_EVERY`] comes on top. It is longer than the 10 seconds after which a session
/// sends a silent player away, so that the session decides that, and it survives a program that stands still for a while.
pub const SILENT_AFTER: Duration = Duration::from_secs(30);

/// How often a machine that has nothing to say shows that it is there. Five of these can be lost in a row, and routers
/// that forget a silent link do so after 30 seconds at the earliest.
pub const ALIVE_EVERY: Duration = Duration::from_secs(5);

/// How many connections a machine has at most: its links, those that knock, and those that are ending. A session has six
/// players at most, and one who joins knocks at several addresses at once.
pub const LINES: usize = 40;

/// How many of them can knock at the same time. Only a machine that knows the word of the code counts.
pub const KNOCKING: usize = 16;

/// How long a link can stay without a first message. The program does not know of it until then, so nobody else would
/// end it.
pub const FIRST_MESSAGE_WITHIN: Duration = Duration::from_secs(30);

/// How long a closed link waits until everything on the ordered channel has arrived.
pub const CLOSING_WITHIN: Duration = Duration::from_secs(5);

/// How many messages of the bulk channel are on their way at once. The pieces of a copy have 16 KiB, so this is half a
/// megabyte in every round trip: 6 MB in a second when one takes 80 milliseconds.
pub const BULK_AT_ONCE: usize = 32;

/// How many bytes of the bulk channel are on their way at once. It is less than [`RECEIVE_WINDOW`], so there is always
/// room for the other channels.
pub const BULK_BYTES_AT_ONCE: usize = 1024 * 1024;

/// How many messages of the latest channel that are too large for a packet are on their way at once. When these have not
/// arrived yet, the network does not keep up. The newest one then waits for room, and takes the place of the one that
/// waited before.
pub const LARGE_LATEST_AT_ONCE: usize = 4;

/// How many streams the other side can have open: one for the ordered channel and one for each message above, and room
/// for those that this side has read but not given back yet.
pub const STREAMS: u32 = 64;

/// How many bytes can arrive between two looks at the network. It holds what can be on its way on all channels, and is
/// enough for 40 MB in a second when a frame and a round trip take 100 milliseconds.
pub const RECEIVE_WINDOW: u32 = 4 * 1024 * 1024;

/// How many bytes the library keeps until they have arrived, whatever the other side says that it can take. The bulk
/// channel never fills it, so the ordered one always finds room.
pub const SEND_WINDOW: u64 = RECEIVE_WINDOW as u64;

/// How many bytes of one stream can arrive between two looks: a message of any size, with room for the next one.
pub const STREAM_WINDOW: u32 = 512 * 1024;

/// How many bytes of messages that are not complete yet a machine keeps for one link. An honest machine never has more on
/// its way than one message on the ordered channel and those that the other limits allow.
pub const HALF_ARRIVED: usize =
    BULK_BYTES_AT_ONCE + (LARGE_LATEST_AT_ONCE + 2) * (MESSAGE_BYTES + 8);

/// How many bytes wait for one link, also before it is there. A session looks at how much is waiting, so there are more
/// only when the other side takes nothing. Then the link is gone, before the memory is.
pub const WAITING_BYTES: usize = 32 * 1024 * 1024;

/// How many bytes of the latest channel wait when the network does not take them at once: a few packets. The newest ones
/// stay.
pub const LATEST_WAITING: usize = 6 * 1024;

/// How many bytes of the latest channel can arrive with one packet and more. They are read after every packet.
pub const LATEST_ARRIVED: usize = 64 * 1024;

/// How many packets one call reads. The rest waits for the next call, so that a flood does not hold up a frame:
/// these take four milliseconds when a stranger knocks with every one of them.
pub const PACKETS_PER_POLL: usize = 1024;

/// How many bytes the system keeps in each direction while nobody looks. It is asked for and can be less. Windows has 64
/// KiB by default, which is not enough for a slow frame while a copy arrives.
pub const SOCKET_BYTES: usize = 1024 * 1024;

/// The longest packet that is read. The library sends none over 1200 bytes and takes none over 1472.
pub const PACKET_BYTES: usize = 2048;
