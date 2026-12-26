// SPDX-License-Identifier: GPL-3.0-only

//! The host for code mods.
//!
//! A code mod is a program by a mod author that the engine runs in a sandbox. This crate holds
//! everything about that which does not depend on the sandbox technology:
//!
//! - the [`Manifest`] a mod ships, and the checks on it;
//! - the [`Offer`] of the engine: the interface, the events, the rows and the hooks that a mod can
//!   ask for, each with its permission;
//! - the versions of the [`Interface`] whose mods still run;
//! - the [`order`] in which mods run;
//! - the [`GrantSet`], which says what the player allows one program of a mod;
//! - the [`Limits`] of every mod, and what happens when one goes over them or fails;
//! - the [`ModRuntime`] seam: the one trait a sandbox technology implements;
//! - the [`CodeModHost`], which loads mods through a runtime and calls them;
//! - the [`EngineRows`], which stand behind the rows of the function table when a mod calls one;
//! - the [`data_rows`], through which a mod reads and changes what it keeps in the game, and
//!   [`CodeModHost::open_data`], which gives it that before the first tick;
//! - the [`News`] of a tick, of which a mod gets a [`Delivery`] with what it wants to know.
//!
//! The host is headless: it links no Bevy and needs no game. It asks for no time and no chance, and
//! it goes through everything in an order that the Profile gives, so the same calls give the same
//! commands, answers and costs on every machine. `nvengine-codemod-wasm` is the runtime for
//! WebAssembly components. The tests here run the host against a fake one, and that crate runs the
//! same tests with real programs.

#![forbid(unsafe_code)]

mod border;
mod budget;
mod call;
mod data;
mod forms;
mod grant;
mod host;
mod interface;
mod load;
mod loaded;
mod manifest;
mod news;
mod note;
mod offer;
mod open;
mod order;
mod permission;
mod runtime;
mod text;

pub use border::{BadValue, MOST_TEXT_BYTES, form};
pub use budget::{AskedBudget, Budget, Cost, Limit, Limits, Over, Usage};
pub use call::{Caller, EngineRows};
pub use data::{change_data, data_rows, read_data};
pub use grant::{GrantSet, PermissionGroup, Standing, groups};
pub use host::{CodeModHost, HookResult, Turn};
pub use interface::Interface;
pub use load::{LoadError, ModFiles, NotLoaded, Setup, Started};
pub use loaded::{Disabled, LoadedMod, ModStatus};
pub use manifest::{
    Interest, MOST_MANIFEST_BYTES, MOST_NAME, Manifest, ManifestProblem, RuntimeKind,
    SCHEMA_VERSION, Scope, license_is_compatible, parse_manifest,
};
pub use news::{Changed, Delivery, EventKind, Happened, News, RowChange, RowKind, Ticket};
pub use note::{Note, What};
pub use offer::{Misfit, Offer, Offered};
pub use open::{NoCleanUp, OpenedData, OtherSource};
pub use order::{Order, OrderProblem, order};
pub use permission::{LOG, TEST, parse_permission};
pub use runtime::{
    FunctionId, HookId, HostCalls, KeptValue, ModInstance, ModRuntime, Names, Ran, Refused, Reply,
    Trap,
};
pub use text::{MOST_SHOWN, shown};
