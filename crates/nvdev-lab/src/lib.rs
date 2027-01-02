// SPDX-License-Identifier: GPL-3.0-only

//! The development lab.
//!
//! The lab runs tests and checks for developers and their agents and keeps what it finds in a
//! store outside the repository. This crate is the whole logic: typed requests and results,
//! the run store, the path sandbox, redaction and the output policy. [`jobs`] makes each request a
//! job of Raul's registry. A build of `raul` with the feature `lab` has them as commands
//! (`cargo xtask lab …`) and as tools (`raul mcp --tools lab`).
//!
//! Two rules shape every type here:
//!
//! - A request names things by id, never by path.
//! - A result holds numbers, verdicts and redacted text. It never holds bytes of a game file,
//!   and what the lab learns from game data leaves only as [`policy::Class::LocalOnly`].
//!
//! [`observe`] is the other way round: it writes the small synthetic plugins and script texts
//! the open observation requests need and reads the numbers a run prints back.

#![forbid(unsafe_code)]

pub mod driver;
pub mod jobs;
mod lab;
pub mod observe;
pub mod policy;
pub mod redact;
pub mod request;
pub mod sandbox;
pub mod store;

pub use lab::{Lab, LabConfig, LabError};
