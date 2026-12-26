// SPDX-License-Identifier: GPL-3.0-only

//! What can go wrong, always with the file, and the wall that a panic does not pass.

use std::fmt;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

/// Why there is no answer.
#[derive(Debug)]
pub enum Failure {
    /// The system does not give the file or the folder.
    System {
        /// The file or the folder.
        path: PathBuf,
        /// What the system says.
        error: io::Error,
    },
    /// The file is no whole plugin.
    Damaged {
        /// The file.
        path: PathBuf,
        /// What is wrong with it.
        reason: String,
    },
    /// The caller asked for something that cannot be, such as a record type of five letters.
    Asked(String),
    /// A panic outside the work on any one file.
    Fault(String),
}

impl Failure {
    /// A failure of the system at this path.
    pub fn system(path: &Path, error: impl Into<io::Error>) -> Self {
        Self::System {
            path: path.to_owned(),
            error: error.into(),
        }
    }

    /// A plugin file that is not whole.
    pub fn damaged(path: &Path, reason: impl fmt::Display) -> Self {
        Self::Damaged {
            path: path.to_owned(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System { path, error } => write!(f, "{}: {error}", path.display()),
            Self::Damaged { path, reason } => write!(f, "{}: {reason}", path.display()),
            Self::Asked(what) | Self::Fault(what) => f.write_str(what),
        }
    }
}

impl std::error::Error for Failure {}

// With `panic = "abort"` a panic would end Python, and `guarded` could not help.
#[cfg(not(panic = "unwind"))]
compile_error!("the library for Python needs panic = \"unwind\"");

/// Does the work, on a file when `path` names one. A panic in it is a fault of ours. It becomes a failure that names the
/// file and never passes on to Python.
///
/// # Errors
/// What `work` gives, and [`Failure::Damaged`] or [`Failure::Fault`] after a panic.
pub fn guarded<T>(
    path: Option<&Path>,
    work: impl FnOnce() -> Result<T, Failure>,
) -> Result<T, Failure> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|panic| {
        let said = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("no message");
        let reason =
            format!("a fault in this library stopped the reading, please report it: {said}");
        Err(match path {
            Some(path) => Failure::damaged(path, reason),
            None => Failure::Fault(reason),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_is_a_failure_that_names_the_file() {
        let (path, number) = (Path::new("Broken.esp"), 7);
        let failed = guarded::<()>(Some(path), || panic!("made up {number}")).unwrap_err();
        assert!(
            matches!(&failed, Failure::Damaged { path, .. } if path == Path::new("Broken.esp"))
        );
        let text = failed.to_string();
        assert!(
            text.starts_with("Broken.esp: ") && text.ends_with("made up 7"),
            "{text}"
        );
        let failed = guarded::<()>(None, || panic!("plain")).unwrap_err();
        assert!(matches!(&failed, Failure::Fault(said) if said.ends_with("plain")));
    }

    #[test]
    fn what_the_work_gives_passes() {
        assert_eq!(guarded(None, || Ok(3)).unwrap(), 3);
        let asked = guarded::<()>(None, || Err(Failure::Asked("no".into())));
        assert_eq!(asked.unwrap_err().to_string(), "no");
    }
}
