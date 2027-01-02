// SPDX-License-Identifier: GPL-3.0-only

//! Raul's window without the window: the arguments it answers before a screen is looked for
//! ([`args`]), what a page may ask for ([`calls`]), what closing means for the runs ([`closing`]),
//! the folder that a player chooses ([`folder`]), where a link leads ([`link`]), one window at a
//! time ([`only`]), its size ([`size`]) and its run log ([`log`]).
//!
//! Nothing here knows Tauri. The program (`src/main.rs`, with the feature `window`) connects this to a window and is as
//! thin as it can be, because a test of it needs a screen and the web view of the system.

#![forbid(unsafe_code)]

pub mod args;
pub mod calls;
pub mod closing;
pub mod folder;
pub mod link;
pub mod log;
pub mod machine;
pub mod only;
pub mod size;
