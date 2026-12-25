// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-testkit
#![allow(clippy::missing_panics_doc, clippy::must_use_candidate)]
//! Fakes for programs that tests start and for what nv-rs says it can do. Nothing here is a real nv-rs file or game file.

// Test support: it builds fixtures with `install`, which is not product code (ADR-0005).
#![allow(clippy::disallowed_methods)]

use nvdata_testkit::write_file;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Write an executable shell script `name` into `dir` and return its path.
///
/// The script is never written through a descriptor of this process. A test binary runs tests on several threads,
/// and a thread that forks while another still holds a file open for writing hands that descriptor to its child
/// until the child execs; running the file then fails with `ETXTBSY` ("Text file busy"). So the bytes go to a
/// plain staging file, and a short-lived `install` process copies it into place with the executable bit set. The
/// descriptor open for writing exists only in that process, which is gone when this function returns.
///
/// Windows has neither the executable bit nor that race, so the file is written directly there.
pub fn write_script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let bytes = format!("#!/bin/sh\n{body}\n");
    let bytes = bytes.as_bytes();
    let path = dir.join(name);
    if cfg!(windows) {
        write_file(dir, name, bytes);
        return path;
    }
    let staging = dir.join(format!(".{name}.staging"));
    write_file(dir, &format!(".{name}.staging"), bytes);
    let status = Command::new("install")
        .args(["-m", "755"])
        .arg(&staging)
        .arg(&path)
        .status()
        .expect("run install");
    assert!(status.success());
    std::fs::remove_file(&staging).expect("remove the staging file");
    path
}

/// A synthetic `capabilities.json` of nv-rs's schema: per extender `(id, name, implemented, total)`, with made up
/// command names (`Command1`, `Command2`, ...) for the implemented ones.
pub fn capabilities_json(extenders: &[(&str, &str, u64, u64)]) -> String {
    let list: Vec<String> = extenders
        .iter()
        .map(|(id, name, implemented, total)| {
            let names: Vec<String> = (1..=*implemented).map(|n| format!("\"Command{n}\"")).collect();
            format!(
                "{{\"id\":\"{id}\",\"name\":\"{name}\",\"commands\":{{\"implemented\":{implemented},\"total\":{total},\"implemented_names\":[{}]}}}}",
                names.join(",")
            )
        })
        .collect();
    format!(
        "{{\"schema_version\":1,\"extenders\":[{}]}}",
        list.join(",")
    )
}
