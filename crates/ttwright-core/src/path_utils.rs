// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use anyhow::{Result, bail};
use std::path::{Component, Path, PathBuf};

/// Why a path from a manifest cannot be joined to a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathFault {
    /// Nothing is left of the path once `.` is dropped.
    Empty,
    /// A `..` segment: the path may leave its folder.
    Traversal,
    /// A root or a drive: the path names a place, not a place inside a folder.
    Absolute,
}

/// What is wrong with the manifest-relative path `relative_path`, if anything; the rule of [`safe_join`], without
/// a folder to join it to. `\` and `/` both separate.
#[must_use]
pub fn relative_path_fault(relative_path: &str) -> Option<PathFault> {
    let normalized = relative_path.replace('\\', "/");
    let relative = Path::new(normalized.trim_start_matches("./"));
    let mut any = false;
    for component in relative.components() {
        match component {
            Component::Normal(_) => any = true,
            Component::CurDir => {}
            Component::ParentDir => return Some(PathFault::Traversal),
            Component::RootDir | Component::Prefix(_) => return Some(PathFault::Absolute),
        }
    }
    (!any).then_some(PathFault::Empty)
}

/// Join a manifest/archive-relative path to a trusted base directory.
///
/// The MPI manifest and archive names are package-controlled input. Keep them
/// relative so they cannot escape the user-selected game/output directories.
pub fn safe_join(base: &Path, relative_path: &str) -> Result<PathBuf> {
    match relative_path_fault(relative_path) {
        Some(PathFault::Empty) => bail!("Refusing empty relative path"),
        Some(PathFault::Traversal) => {
            bail!("Refusing path traversal outside base directory: {relative_path}")
        }
        Some(PathFault::Absolute) => bail!("Refusing absolute path: {relative_path}"),
        None => {}
    }
    let normalized = relative_path.replace('\\', "/");
    let mut clean = PathBuf::new();
    for component in Path::new(normalized.trim_start_matches("./")).components() {
        if let Component::Normal(part) = component {
            clean.push(part);
        }
    }
    Ok(base.join(clean))
}

#[cfg(test)]
mod tests {
    use super::{PathFault, relative_path_fault, safe_join};
    use std::path::Path;

    #[test]
    fn a_path_is_judged_without_a_folder() {
        assert_eq!(relative_path_fault(r"Data\Meshes\file.nif"), None);
        assert_eq!(relative_path_fault("./a/./b"), None);
        assert_eq!(
            relative_path_fault(r"..\..\escaped.txt"),
            Some(PathFault::Traversal)
        );
        assert_eq!(relative_path_fault("a/../b"), Some(PathFault::Traversal));
        assert_eq!(
            relative_path_fault("/etc/passwd"),
            Some(PathFault::Absolute)
        );
        assert_eq!(relative_path_fault(""), Some(PathFault::Empty));
        assert_eq!(relative_path_fault("./"), Some(PathFault::Empty));
        assert_eq!(relative_path_fault("."), Some(PathFault::Empty));
    }

    #[test]
    fn safe_join_allows_normal_relative_paths() {
        let joined = safe_join(Path::new("/tmp/install"), r"Data\Meshes\file.nif").unwrap();
        assert_eq!(joined, Path::new("/tmp/install/Data/Meshes/file.nif"));
    }

    #[test]
    fn safe_join_rejects_parent_segments() {
        let err = safe_join(Path::new("/tmp/install"), "../outside.txt").unwrap_err();
        assert!(err.to_string().contains("path traversal"));
    }

    #[test]
    fn safe_join_rejects_absolute_paths() {
        let err = safe_join(Path::new("/tmp/install"), "/etc/passwd").unwrap_err();
        assert!(err.to_string().contains("absolute path"));
    }

    #[test]
    fn safe_join_rejects_empty_paths() {
        let err = safe_join(Path::new("/tmp/install"), "./").unwrap_err();
        assert!(err.to_string().contains("empty relative path"));
    }
}
