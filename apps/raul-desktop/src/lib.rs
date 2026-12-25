// SPDX-License-Identifier: GPL-3.0-only

//! Raul's window without the window: where a link leads ([`link`]).
//!
//! Nothing here knows Tauri. The program (`src/main.rs`, with the feature `window`) connects this to a window and is as
//! thin as it can be, because a test of it needs a screen and the web view of the system.

#![forbid(unsafe_code)]

pub mod link;
