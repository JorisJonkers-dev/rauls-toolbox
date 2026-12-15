// SPDX-License-Identifier: GPL-3.0-only

//! Walking a folder of loose files.

use std::fs;
use std::path::{Path, PathBuf};

use crate::vfs::Problem;

/// A file found below a folder.
pub(crate) struct Found {
    /// The path relative to the folder, with `/` between its parts.
    pub spelling: String,
    /// The file on disk.
    pub disk_path: PathBuf,
}

/// Every file below `root`, sorted by spelling. What is skipped is added to `problems`.
pub(crate) fn walk(source: &str, root: &Path, problems: &mut Vec<Problem>) -> Vec<Found> {
    let mut found = Vec::new();
    // Without the real location of the root, a link cannot be judged; then no link is mounted.
    let real_root = fs::canonicalize(root).ok();
    let mut pending = vec![(root.to_path_buf(), String::new())];
    while let Some((folder, prefix)) = pending.pop() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) => {
                problems.push(Problem::Unreadable {
                    source: source.to_owned(),
                    path: prefix.trim_end_matches('/').to_owned(),
                    detail: error.to_string(),
                });
                continue;
            }
        };
        for entry in entries.filter_map(Result::ok) {
            let name = match entry.file_name().into_string() {
                Ok(name) => name,
                Err(name) => {
                    problems.push(Problem::NotUnicode {
                        source: source.to_owned(),
                        path: format!("{prefix}{}", name.to_string_lossy()),
                    });
                    continue;
                }
            };
            let spelling = format!("{prefix}{name}");
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                let target = fs::canonicalize(entry.path()).ok();
                let inside = match (&target, &real_root) {
                    (Some(target), Some(real_root)) => target.starts_with(real_root),
                    _ => false,
                };
                if !inside {
                    problems.push(Problem::SymlinkEscape {
                        source: source.to_owned(),
                        path: spelling,
                    });
                } else if target.is_some_and(|target| target.is_dir()) {
                    problems.push(Problem::SymlinkFolderSkipped {
                        source: source.to_owned(),
                        path: spelling,
                    });
                } else {
                    found.push(Found {
                        spelling,
                        disk_path: entry.path(),
                    });
                }
            } else if kind.is_dir() {
                pending.push((entry.path(), format!("{spelling}/")));
            } else if kind.is_file() {
                found.push(Found {
                    spelling,
                    disk_path: entry.path(),
                });
            }
        }
    }
    found.sort_by(|left, right| left.spelling.cmp(&right.spelling));
    found
}
