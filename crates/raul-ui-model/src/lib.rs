// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The view model of the Toolbox GUI (ADR-0003, ADR-0007), moved from nvmod-rs with its history.
//!
//! Nothing here knows a GUI toolkit, a window or a process: every type is plain data and every transition is a
//! pure method, so the whole behaviour of the wizards, the command palette and the keymap is tested with
//! `cargo test`. A toolkit adapter renders these values and forwards user intent as inputs.
//!
//! * [`route`]: the screens, the left rail and the `Ctrl+1` to `Ctrl+8` mapping.
//! * [`events`]: the `raul-events` stream of the driver commands (`raul ttw`, `raul lod generate`).
//! * [`error`]: exit classes of the command line and the error shape every screen shows.
//! * [`changes`]: what changed since the current version of a profile, for the changes bar and its dialog.
//! * [`copy`]: the plain, self-contained text an error's "Copy details" button puts on the clipboard.
//! * [`eta`]: minutes-left estimate, per-profile job keys and status line text.
//! * [`job`]: the job events and the table that orders and de-duplicates them.
//! * [`doctor`] and [`mods`]: the state of the Doctor and Mods screens.
//! * [`setup`]: the real `raul setup --json` event stream and the setup wizard it drives.
//! * [`wizard`]: the install and FOMOD, MO2 import and TTW wizards.
//! * [`keymap`] and [`palette`]: the shortcuts and the command palette.
//! * [`pages`]: the pages and flows of the minimum viable Toolbox, one module each.

#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]
#![cfg_attr(test, allow(clippy::assert_is_empty))]
#![forbid(unsafe_code)]

#[cfg(test)]
use raul_testkit as _;

pub mod changes;
pub mod copy;
pub mod dialog;
pub mod doctor;
pub mod error;
pub mod eta;
pub mod events;
pub mod job;
pub mod keymap;
pub mod menu;
pub mod mod_groups;
pub mod mods;
pub mod pages;
pub mod palette;
pub mod profiles;
pub mod progress;
pub mod route;
pub mod setup;
pub mod toast;
pub mod wizard;

pub use copy::copy_details;
pub use error::{ExitClass, Load, ViewError};
pub use route::{Route, Screen};
