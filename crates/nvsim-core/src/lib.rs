// SPDX-License-Identifier: GPL-3.0-only

//! What every simulation crate shares, without a rule of the game.
//!
//! - A **command** is a request from outside the simulation to change it. The [`Inbox`] takes every command once and
//!   gives one [`CommandBatch`] per tick, in one order on every machine. A [`Gate`] checks each one, and each gets an
//!   [`Answer`].
//! - An **event** says what happened. The [`EventLog`] is one list for all domains, and every reader keeps its own
//!   position in it.
//! - A **form** is what the plugins say about one thing. Each [`Form`] is made from its record when the game starts,
//!   and the [`FormTable`] never changes after that. Systems and scripts ask [`Forms`]. What play changes of a form is
//!   in the [`Overrides`], and [`Forms`] looks there first.
//! - **State** lives in a [`Store`] per domain, and all of them are in [`Stores`]. A store knows what changed and who
//!   changed it. [`StateHash`] turns all state into one digest that is the same on every machine. [`Start`] fills the
//!   stores when a game starts.
//! - A **system** ([`SimSystem`]) is a part of the simulation that runs once per tick. The [`Schedule`] gives the
//!   systems one order, from what each states with [`Access`]. Whoever writes, writes through a [`Change`].
//! - A [`SimWorld`] owns all of that. Only a [`SimLoop`] can move it on, one tick at a time: the commands of the tick,
//!   then the systems. The [`TickClock`] says how many ticks a piece of wall time is.
//! - What can be read of a world is its [`WorldState`]. A clone of it follows the world when it takes in the
//!   [`TickChanges`] of every tick, so another thread can read while the world makes the next one.
//! - A reader outside gets owned rows: a [`Projection`] says how a row is made, and a [`ProjectionDelta`] holds what
//!   changed since the reader was last told.
//! - A **shard** is a part of a store, such as what stands in one cell. A [`ShardMap`] gives a hash of each, takes some
//!   out as a [`ShardSnapshot`], and [`SimLoop::repair`] puts them in the place of those of another machine.
//!
//! The types of commands and events are parameters. Each domain crate owns its own.

#![forbid(unsafe_code)]

mod change;
mod clock;
mod command;
mod event;
mod form;
mod hash;
mod ids;
mod permission;
mod project;
mod save;
mod schedule;
mod shard;
mod sim_loop;
mod start;
mod state;
mod store;
mod stores;
#[cfg(test)]
mod testing;
mod world;

pub use change::Change;
pub use clock::{Advance, TickClock};
pub use command::{
    Answer, Answered, CommandBatch, CommandEnvelope, CommandSource, Gate, Inbox, NotTaken, Refusal,
};
pub use event::{EventLog, EventRecord, EventSeq, Expired, Origin};
#[cfg(feature = "counted")]
pub use form::forms_looked_at;
pub use form::{
    ChangeableForm, Creator, Form, FormError, FormFault, FormKind, FormKinds, FormProblem,
    FormRecord, FormTable, Forms, KindTwice, Overrides, OverridesSection, RestoredOverrides,
};
pub use hash::{HashState, Precision, StateHash};
pub use ids::{ModId, NotAModId, PeerId, StoreId, SystemId, Tick};
pub use permission::{Grants, Guarded, Level, Permission};
pub use project::{Projection, ProjectionDelta, Subscription};
pub use save::{CoreSection, DomainSection, SaveCommand, read_named, write_named};
pub use schedule::{Access, NoOrder, Schedule, SimSystem};
pub use shard::{Place, RepairReport, ShardHashes, ShardId, ShardMap, ShardSnapshot, Sharding};
pub use sim_loop::{SimLoop, Stepped};
pub use start::Start;
pub use state::{TickChanges, WorldState};
pub use store::{Changes, Mark, Store, StoreKey, StoreMut};
pub use stores::{StoreTwice, Stores};
pub use world::{Apply, NoStore, SimWorld, StepReport};
