// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-testkit
//! Builders for test data about mod management: MO2 instances, base game stand-ins, archives of mods, links and fake
//! tool releases. The generators of game-format files (PE, BSA, plugins, saves) and the temporary folders are in
//! `nvdata-testkit`; this crate re-exports none of them. Every file the tests, golden files and fuzz seeds use is made
//! in code: real game files and mod files never enter the repository (`scripts/repo_guards.py` enforces it).
#![forbid(unsafe_code)]

mod archive;
mod base;
mod links;
mod mo2;
mod nvrs;
mod standin;

// The ids of the feature catalogue (catalogue/, docs/TESTING.md "Feature catalogue"), written by build.rs: a test says
// which promises it proves with `covers(&[ids::area::group::ITEM])`, and an id the catalogue lacks does not compile.
#[allow(missing_docs)]
mod tally {
    include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));
}
pub use tally::{Id, covers, ids};

pub use archive::{RarBuilder, RarFormat, TarBuilder, ZipBuilder};
pub use base::{BaseBuilder, Store, snapshot};
pub use links::{link_count, same_file};
pub use mo2::{Mo2Builder, ModSpec};
pub use nvrs::{
    FAKE_ASSET, FAKE_BUILT_BANNER, FAKE_CHECK_REFUSED, FAKE_FAILING_RELEASE_BINARY,
    FAKE_RELEASE_BINARY, FakeNvRs, FakeRelease, FakeServer, Reply, capabilities_json,
    fake_failing_release_binary, fake_release_binary, nv_viewer_name, write_executable,
    write_script,
};
pub use standin::Standin;
