// SPDX-License-Identifier: GPL-3.0-only

//! A list of files with size and digest, and the check of a folder against it.

use std::fs::File;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use nvplay_contract::digest::{ALGORITHM, Digest};

/// One file an install must have.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ManifestEntry {
    /// The path below the root, with `/` between its parts.
    pub path: String,
    /// The size of the file in bytes.
    pub size: u64,
    /// The digest of the file's bytes: algorithm name, colon, hex digits.
    pub digest: String,
}

/// The files an install must have.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    /// The entries, sorted by path.
    pub entries: Vec<ManifestEntry>,
}

/// Why an entry was not checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedReason {
    /// The path is absolute, empty, or has a `..` part: it could point outside the root.
    UnsafePath,
    /// The digest names an algorithm this crate cannot compute.
    UnknownAlgorithm,
}

/// The result of checking a folder against a manifest. Paths are the manifest's own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Verification {
    /// Files of the manifest that are not in the folder.
    pub missing: Vec<String>,
    /// Files whose size or digest differs from the manifest.
    pub changed: Vec<String>,
    /// Entries that were not checked, with the reason.
    pub refused: Vec<(String, RefusedReason)>,
    /// How many files matched.
    pub matched: usize,
}

impl Verification {
    /// Whether every entry of the manifest was checked and matched.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty() && self.changed.is_empty() && self.refused.is_empty()
    }
}

/// The digest of a file's bytes, as a manifest writes it.
///
/// # Errors
///
/// Returns the I/O error when the file cannot be read.
pub fn file_digest(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Digest::new();
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        digest.write(&buffer[..read]);
    }
    Ok(digest.text())
}

/// The path below `root` that a manifest path names, or `None` when it could leave the root.
fn safe_join(root: &Path, manifest_path: &str) -> Option<PathBuf> {
    if manifest_path.is_empty() || manifest_path.contains('\\') || manifest_path.contains(':') {
        return None;
    }
    let relative = Path::new(manifest_path);
    let mut joined = root.to_path_buf();
    for component in relative.components() {
        match component {
            Component::Normal(part) => joined.push(part),
            _ => return None,
        }
    }
    Some(joined)
}

impl Manifest {
    /// A manifest of every file below `root`. Symbolic links are not followed and not listed.
    ///
    /// # Errors
    ///
    /// Returns the I/O error when a folder or a file cannot be read, or when a file name is
    /// not valid Unicode.
    pub fn of_folder(root: &Path) -> io::Result<Self> {
        let mut entries = Vec::new();
        let mut pending = vec![(root.to_path_buf(), String::new())];
        while let Some((folder, prefix)) = pending.pop() {
            for entry in std::fs::read_dir(&folder)? {
                let entry = entry?;
                let name = entry.file_name().into_string().map_err(|name| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("file name is not Unicode: {}", name.display()),
                    )
                })?;
                let path = format!("{prefix}{name}");
                let kind = entry.file_type()?;
                if kind.is_dir() {
                    pending.push((entry.path(), format!("{path}/")));
                } else if kind.is_file() {
                    entries.push(ManifestEntry {
                        path,
                        size: entry.metadata()?.len(),
                        digest: file_digest(&entry.path())?,
                    });
                }
            }
        }
        entries.sort();
        Ok(Self { entries })
    }
}

/// Checks the files below `root` against `manifest`.
///
/// Files in the folder that the manifest does not list are not reported: mods and saves add
/// files, and that is not damage.
///
/// # Errors
///
/// Returns the I/O error when a file that exists cannot be read. A file that does not exist
/// is not an error; it is listed as missing.
pub fn verify(root: &Path, manifest: &Manifest) -> io::Result<Verification> {
    let mut result = Verification::default();
    for entry in &manifest.entries {
        let Some(path) = safe_join(root, &entry.path) else {
            result
                .refused
                .push((entry.path.clone(), RefusedReason::UnsafePath));
            continue;
        };
        if entry.digest.split_once(':').map(|(name, _)| name) != Some(ALGORITHM) {
            result
                .refused
                .push((entry.path.clone(), RefusedReason::UnknownAlgorithm));
            continue;
        }
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => metadata,
            Ok(_) => {
                result.missing.push(entry.path.clone());
                continue;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                result.missing.push(entry.path.clone());
                continue;
            }
            Err(error) => return Err(error),
        };
        if metadata.len() != entry.size || file_digest(&path)? != entry.digest {
            result.changed.push(entry.path.clone());
        } else {
            result.matched += 1;
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_path_never_leaves_the_root() {
        let root = Path::new("/made/up/root");
        assert_eq!(
            safe_join(root, "Data/a.bin"),
            Some(root.join("Data").join("a.bin"))
        );
        for unsafe_path in [
            "",
            "../a",
            "Data/../../a",
            "/etc/passwd",
            "C:/x",
            "a\\b",
            "./a",
        ] {
            assert_eq!(safe_join(root, unsafe_path), None, "{unsafe_path}");
        }
    }
}
