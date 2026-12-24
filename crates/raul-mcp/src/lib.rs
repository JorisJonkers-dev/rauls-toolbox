// SPDX-License-Identifier: GPL-3.0-only

//! The tool server of Raul: the jobs of a registry as MCP tools.
//!
//! The player's tool set reads and plans only: a tool is a job whose spec shows the `mcp` face and changes nothing, or
//! the plan of a job that does change something. The lab's set offers such a job itself as well. The input schema of a tool is the request's schema without the parameters the tool server may not pass (paths), its output
//! schema is the outcome's. A job runs inside the server's process, on a thread of its own, with its progress sent as
//! progress notifications and the client's cancel passed to the job.
//!
//! [`tools`], [`prepare`] and [`result_of`] are pure; [`drive`] runs a job; [`JobServer`] puts them behind
//! `ServerHandler`.

#![forbid(unsafe_code)]

mod drive;
mod pure;
mod server;

pub use drive::drive;
pub use pure::{prepare, result_of, tools};
pub use server::{JobServer, ServeError, serve, serve_stdio};
