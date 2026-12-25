// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-tools
//! The external tools the mod manager pins, and how it trusts them: a lock file with a checksum for each file, a fetch
//! that checks it, a store that checks it again, and the confirmation of a person for a tool without one. And what the
//! installed nv-rs says it can do, checked against the schema of that document.
#![forbid(unsafe_code)]

mod acquire;
mod capabilities;
mod contract;
mod fetch;
mod lock;
mod store;
mod toolbox;
mod trust;
mod usage;
mod verify;

pub use acquire::{Acquire, AcquireError, Acquired, Pin, pin_of};
pub use capabilities::{Capabilities, CapabilitiesError, Coverage};
pub use fetch::RETRIES;
pub use lock::{
    Asset, AttestationPin, Kind, LOCK_SCHEMA_VERSION, Lock, SourcePin, ToolEntry, builtin_lock,
    platform,
};
pub use store::{Store, StoreState, exe_file};
pub use toolbox::{ToolState, Toolbox};
pub use trust::{Confirmed, TRUST_FILE, Trust};
pub use usage::{
    CommandNames, CommandUse, ExtenderUsage, NotRead, Place, ReadInPart, UsageRequest,
    extender_usage,
};
pub use verify::{Attestation, VerifyError, check_sha256, verify_attestation};
