// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-tools
//! The external tools nvmod drives and how it trusts what they say: versioned contracts (a JSON Schema snapshot
//! per contract and version, with the rule that the current and the previous version are accepted and a newer
//! one is refused), and the one subprocess runner every tool call goes through (an argument vector, a timeout, an
//! output cap, a scrubbed environment, the tool's checksum re-verified before each run).
#![forbid(unsafe_code)]

mod acquire;
mod capabilities;
mod contract;
mod fetch;
mod lock;
mod negotiate;
mod runner;
mod source;
mod store;
mod toolbox;
mod trust;
mod usage;
mod verify;

pub use acquire::{Acquire, AcquireError, Acquired, Pin, pin_of};
pub use capabilities::{Capabilities, CapabilitiesError, Coverage};
pub use contract::{Contract, ContractError, SNAPSHOTS, Snapshot, builtin};
pub use fetch::RETRIES;
pub use lock::{
    Asset, AttestationPin, Kind, LOCK_SCHEMA_VERSION, Lock, SourcePin, ToolEntry, builtin_lock,
    platform,
};
pub use negotiate::{Handshake, negotiate};
pub use nvmod_runner::{
    Call, EXIT_REFUSED, EXIT_TOOL_FAILED, EXIT_VERIFICATION, Output, Runner, ToolError,
};
pub use runner::{Negotiation, call_contract, call_negotiated};
pub use source::{SourceCheck, verify_source_build};
pub use store::{Store, StoreState, exe_file};
pub use toolbox::{ToolState, Toolbox};
pub use trust::{Confirmed, TRUST_FILE, Trust};
pub use usage::{
    CommandNames, CommandUse, ExtenderUsage, NotRead, Place, ReadInPart, UsageRequest,
    extender_usage,
};
pub use verify::{Attestation, VerifyError, check_sha256, verify_attestation};
