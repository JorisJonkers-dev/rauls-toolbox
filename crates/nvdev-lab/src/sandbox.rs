// SPDX-License-Identifier: GPL-3.0-only

//! The path sandbox.
//!
//! The lab writes only below folders it owns. A [`Sandbox`] is one such folder. It turns a
//! relative name into a path below the folder and refuses every name that would leave it,
//! directly or through a symbolic link.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use nvbase_paths::{RelPath, RelPathError};

/// A folder the lab may write below.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sandbox {
    root: PathBuf,
}

/// Why a name was refused.
#[derive(Debug)]
pub enum SandboxError {
    /// The name is not a plain relative path.
    Name(RelPathError),
    /// A part of the path is a symbolic link.
    Link(PathBuf),
    /// The path resolves to a place outside the sandbox.
    Outside(PathBuf),
    /// The file system refused a question.
    Io(io::Error),
}

impl fmt::Display for SandboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(error) => write!(f, "refused: {error}"),
            Self::Link(_) => f.write_str("refused: a part of the path is a symbolic link"),
            Self::Outside(_) => f.write_str("refused: the path leaves the folder of the lab"),
            Self::Io(error) => write!(f, "the file system refused: {}", error.kind()),
        }
    }
}

impl std::error::Error for SandboxError {}

impl From<io::Error> for SandboxError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl Sandbox {
    /// Opens the sandbox at `root`, creating the folder when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns an error when the folder cannot be created or resolved.
    pub fn open(root: &Path) -> Result<Self, SandboxError> {
        std::fs::create_dir_all(root)?;
        Ok(Self {
            root: root.canonicalize()?,
        })
    }

    /// The folder, with every symbolic link resolved.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The path of `name` below the sandbox.
    ///
    /// The path need not exist. No part of it that does exist may be a symbolic link.
    ///
    /// # Errors
    ///
    /// Returns a [`SandboxError`] when the name is absolute, steps up with `..`, or passes
    /// through a symbolic link.
    pub fn resolve(&self, name: &str) -> Result<PathBuf, SandboxError> {
        let relative = RelPath::parse(name).map_err(SandboxError::Name)?;
        let mut path = self.root.clone();
        for part in relative.as_str().split('/') {
            path.push(part);
            match std::fs::symlink_metadata(&path) {
                Ok(found) if found.file_type().is_symlink() => {
                    return Err(SandboxError::Link(path));
                }
                Ok(_) => {
                    if !path.canonicalize()?.starts_with(&self.root) {
                        return Err(SandboxError::Outside(path));
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(path)
    }

    /// Writes `bytes` to `name` below the sandbox, creating the folders above it.
    ///
    /// # Errors
    ///
    /// Returns a [`SandboxError`] when the name is refused or the write fails.
    pub fn write(&self, name: &str, bytes: &[u8]) -> Result<PathBuf, SandboxError> {
        let path = self.resolve(name)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // The folders above may have been swapped for a link since `resolve` looked.
        let path = self.resolve(name)?;
        std::fs::write(&path, bytes)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox() -> (tempfile::TempDir, Sandbox) {
        let dir = tempfile::tempdir().unwrap();
        let sandbox = Sandbox::open(&dir.path().join("lab")).unwrap();
        (dir, sandbox)
    }

    #[test]
    fn a_plain_name_resolves_below_the_root() {
        let (_dir, sandbox) = sandbox();
        let path = sandbox.resolve("fixtures/a.esp").unwrap();
        assert!(path.starts_with(sandbox.root()));
        assert!(path.ends_with("fixtures/a.esp"));
    }

    #[test]
    fn names_that_leave_the_root_are_refused() {
        let (_dir, sandbox) = sandbox();
        for name in [
            "../a",
            "a/../../b",
            "/etc/passwd",
            "C:\\x",
            "",
            "a\\..\\..\\b",
        ] {
            assert!(
                matches!(sandbox.resolve(name), Err(SandboxError::Name(_))),
                "{name}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_out_of_the_root_is_refused() {
        let (dir, sandbox) = sandbox();
        let outside = dir.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, sandbox.root().join("escape")).unwrap();
        assert!(matches!(
            sandbox.resolve("escape/a.txt"),
            Err(SandboxError::Link(_))
        ));
        assert!(sandbox.write("escape/a.txt", b"x").is_err());
        assert!(!outside.join("a.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_as_the_last_part_is_refused() {
        let (dir, sandbox) = sandbox();
        let target = dir.path().join("target.txt");
        std::fs::write(&target, b"keep").unwrap();
        std::os::unix::fs::symlink(&target, sandbox.root().join("link.txt")).unwrap();
        assert!(sandbox.write("link.txt", b"overwritten").is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
    }

    #[test]
    fn write_creates_the_folders_above_the_file() {
        let (_dir, sandbox) = sandbox();
        let path = sandbox.write("a/b/c.bin", b"abc").unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"abc");
    }

    #[test]
    fn error_text_never_names_a_path() {
        let error = SandboxError::Outside(PathBuf::from("/home/madeup/x"));
        assert!(!error.to_string().contains("madeup"));
    }
}
