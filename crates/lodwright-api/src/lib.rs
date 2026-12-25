// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! The library API of lodwright: generate LOD in process, with progress, cancel and copyable errors.
//!
//! A caller builds a [`GenerateRequest`] from a `lodwright-request` document, passes a [`Progress`] receiver and a
//! [`CancelToken`], and gets a [`GenerateOutcome`] or an [`Error`]:
//!
//! ```no_run
//! use lodwright_api::{CancelToken, GenerateOutcome, GenerateRequest, ProgressEvent, generate};
//! use lodwright_contract::Request;
//!
//! let request = GenerateRequest::new(Request::new("/data", &["Base.esm"], "/lod-out"));
//! let cancel = CancelToken::new(); // a clone can cancel from another thread
//! let mut progress = |event: &ProgressEvent| eprintln!("{} {:?}/{:?}", event.label_key(), event.done, event.total);
//! match generate(&request, &mut progress, &cancel) {
//!     Ok(GenerateOutcome::Done { result }) => println!("{}", result.code),
//!     Ok(GenerateOutcome::Cancelled) => println!("stopped; the next run resumes"),
//!     Err(e) => println!("{}", e.copy_text()),
//! }
//! ```
//!
//! The library prints nothing and never ends the process; the `lodwright` command line is a wrapper over it.
//! [`API_VERSION`] is the version of this interface; `lodwright --version --json` lists it as the `lodwright-api`
//! contract.

#![forbid(unsafe_code)]

mod budget;
mod defaults;
mod error;
mod generate;
pub mod heightmap;
pub mod landmarks;
pub mod load;
mod pack;
pub mod probe;
pub mod process;
mod profile;
mod progress;
mod shipped;
mod staging;
pub mod terrain_plan;
pub mod verify;

/// The identity of this generator build: its version and a hash of the code and lock file that decide what a run
/// writes. An output whose manifest names another build is rebuilt whole (#422).
pub const BUILD: &str = env!("LODWRIGHT_BUILD");

pub use defaults::request_defaults;
pub use error::{Error, without_home};
pub use generate::{GenerateOutcome, GenerateRequest, check_output, generate};
pub use lodwright_contract::{API_CONTRACT, API_VERSION};
pub use process::{peak_memory_mib, process_cpu_ms, reset_peak_memory};
pub use progress::{CancelToken, NoProgress, Progress, ProgressEvent, ProgressSink, Step};
