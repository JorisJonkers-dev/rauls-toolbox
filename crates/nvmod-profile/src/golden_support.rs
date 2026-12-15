// SPDX-License-Identifier: GPL-3.0-only
//! A scratch Instance with a profile `Default`, for the unit tests of this crate.

use nvdata_testkit::TempDir;
use nvmod_instance::NvmodInstance;
use nvmod_testkit::BaseBuilder;
use std::path::{Path, PathBuf};

/// The folders of a scratch Instance, removed when it drops. [`Holder::path`] is the Instance root.
pub(crate) struct Holder {
    _base: TempDir,
    _outer: TempDir,
    root: PathBuf,
}

impl Holder {
    /// The root folder of the Instance.
    pub(crate) fn path(&self) -> &Path {
        &self.root
    }
}

/// A new Instance over a generated base copy, with the profile `Default`.
pub(crate) fn instance() -> (Holder, NvmodInstance) {
    let base = TempDir::new("profile-base");
    BaseBuilder::steam().write(base.path());
    let outer = TempDir::new("profile-inst");
    let root = outer.path().join("inst");
    let instance = NvmodInstance::create(&root, base.path()).expect("create the Instance");
    instance
        .create_profile("Default")
        .expect("create the profile");
    (
        Holder {
            _base: base,
            _outer: outer,
            root,
        },
        instance,
    )
}
