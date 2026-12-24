// SPDX-License-Identifier: GPL-3.0-only

//! Asset groups and picks ([ADR 0054](../../../docs/adr/0054-asset-groups-and-picks.md)).
//!
//! Raul sorts every file of every mod into one named asset group (roads, rocks, architecture and
//! so on) by a rule set that is data, and a Profile may pick, per group, the mod that wins it.
//! This crate is the pure part of that, with no input and output:
//!
//! - [`RuleSet`]: the versioned rule file and its validating loader; [`RuleSet::shipped`] is the
//!   set Raul ships.
//! - [`classify`]: files, a rule set and a [`UseTable`] in; a [`Classification`] out, with the
//!   deciding rule of every file and the disagreements between path rules and use rules.
//! - [`Picks`]: the ordered picks of a Profile, with validation and the serde form that a Profile
//!   and a mod list embed ([`PickRule`] names a group and a mod, never a file).
//! - [`resolve`]: the winner of every file under the picks, with the reason and the warnings;
//!   [`PickRanks`] feeds the same picks to `nvdata-vfs` as its third ordering input, so that the
//!   two agree (a property test in `tests/agree_with_vfs.rs` holds them to it).
//! - [`preview`]: facts per group and mod for the conflict view.
//!
//! Paths are folded by [`nvdata_vfs::VPath`], the one folding rule.

#![forbid(unsafe_code)]

mod classify;
mod edit;
mod facts;
mod gather;
mod id;
mod order;
mod picks;
mod preview;
mod read;
mod report;
mod resolve;
mod ruleset;
mod store;
mod stored;

pub use classify::{Classification, Decision, Disagreement, Placed, UseTable, classify};
pub use edit::{EditError, clear_picks, set_pick};
pub use facts::{format_name, mesh_texture_paths, texture_facts};
pub use gather::{Listed, Listing, ModDir, list_mods, read_mesh_table, read_offerings};
pub use id::{
    EmptyModId, FileKind, GroupId, MAX_NAME, ModId, ModIdentity, NameRefused, OTHER, UseKind,
};
pub use order::PickOrder;
pub use picks::{PICKS_SCHEMA_VERSION, Pick, PickProblem, PickRanks, PickRule, Picks, PicksError};
pub use preview::{FileFacts, ModFacts, Offering, Preview, TextureFacts, preview};
pub use read::{
    ArchiveFiles, MAX_FACTS_BYTES, ModFile, ModFiles, ReadError, read_file_facts,
    read_mesh_textures, read_mod_files,
};
pub use report::{
    DimensionRow, DisagreementRow, FormatRow, GroupRow, GroupsReport, ModRow, PickRow, WarningRow,
    groups_report,
};
pub use resolve::{
    Candidate, Layer, MeshTextures, Reason, Resolution, Resolved, Source, Warning, resolve,
};
pub use ruleset::{
    GroupDef, MAX_BYTES, PathRule, Placement, Prefer, Rule, RuleSet, RuleSetError, SCHEMA_VERSION,
    UseRule, VariantRule,
};
pub use store::{
    CheckedPicks, InstanceRules, PROFILE_FILE, RULES_FILE, StoreError, load_checked, load_picks,
    load_rules, save_picks,
};
pub use stored::{StoredError, from_stored, to_stored};
