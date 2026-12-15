// SPDX-License-Identifier: GPL-3.0-only
//! A scratch Instance for the unit tests of this crate: a profile `Default` with lists, an INI and a save.

use nvdata_testkit::{TempDir, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_testkit::BaseBuilder;
use std::fs;

/// The folders of a scratch Instance, removed when it drops.
pub(crate) struct Scratch {
    pub(crate) _base: TempDir,
    pub(crate) _outer: TempDir,
    pub(crate) instance: NvmodInstance,
}

impl Scratch {
    /// Write `bytes` to `relative` under the profile folder of `Default`.
    pub(crate) fn put(&self, relative: &str, bytes: &[u8]) {
        write_file(&self.instance.profile_dir("Default"), relative, bytes);
    }

    /// The bytes of `relative` under the profile folder of `Default`.
    pub(crate) fn read(&self, relative: &str) -> Vec<u8> {
        let path = self.profile().join(relative);
        fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The profile folder of `Default`.
    pub(crate) fn profile(&self) -> std::path::PathBuf {
        self.instance.profile_dir("Default")
    }
}

/// An Instance with the profile `Default`: `modlist.txt`, `plugins.txt`, `loadorder.txt`, `fallout.ini`, a file
/// that is not tracked and one save.
pub(crate) fn scratch() -> Scratch {
    let base = TempDir::new("backup-base");
    BaseBuilder::steam().write(base.path());
    let outer = TempDir::new("backup-inst");
    let instance = NvmodInstance::create(&outer.path().join("inst"), base.path())
        .expect("create the Instance");
    instance.create_profile("Default").expect("profile");
    let s = Scratch {
        _base: base,
        _outer: outer,
        instance,
    };
    s.put("modlist.txt", b"+Far\r\n");
    s.put("plugins.txt", b"Far.esp\r\n");
    s.put("loadorder.txt", b"Far.esp\r\n");
    s.put("fallout.ini", b"[General]\r\n");
    s.put("notes.md", b"not tracked");
    s.put("saves/Save1.fos", b"save one");
    s
}
