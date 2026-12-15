// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Installing a newer raul over the running one (ADR-0020): the portable core, tested on synthetic folders.
//! Nothing here touches the network or starts a program; the verified, staged files come from the caller.

pub mod extract;
pub mod fetch;
pub mod flow;
pub mod install;
pub mod layout;
pub mod selfcheck;
pub mod swap;
pub mod verify;
