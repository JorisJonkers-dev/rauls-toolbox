// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! `version()` and `product_version()` on executables and DLLs (cargo feature `executable-versions`), and
//! `is_executable()` (every build), on files on disk: opens the file, hands the reader to the strict version-block
//! read of `nvdata_pe`, and calls `loot-condition-interpreter` on the block that was validated. An edge file.
//!
//! The interpreter never opens the file that was checked: the validated `VS_VERSIONINFO` block is written, inside a
//! minimal image, to a private temporary directory that is removed again. The file name is never part of the
//! expression the interpreter parses.

#[cfg(feature = "executable-versions")]
use loot_condition_interpreter::{Expression, GameType, State};
#[cfg(feature = "executable-versions")]
use loot_core::condition::Arg;
use loot_core::condition::ConditionError;
#[cfg(feature = "executable-versions")]
use nvdata_pe::PeSpec;
use nvdata_pe::{FileSource, product_version_string, version_block};
use std::path::Path;
#[cfg(feature = "executable-versions")]
use std::path::PathBuf;

/// The error of a condition function whose file cannot be read as a PE image: the path and the reason.
fn bad(path: &Path, why: &str) -> ConditionError {
    ConditionError::Environment(format!("{}: {why}", path.display()))
}

/// The validated version block of the file, when `function` can have a value for it: for `product_version` the
/// block must also hold a `ProductVersion` string.
fn read_block(path: &Path, function: &str) -> Result<Option<Vec<u8>>, ConditionError> {
    let mut file = FileSource::open(path).map_err(|error| bad(path, &error.to_string()))?;
    let Some(block) = version_block(&mut file).map_err(|error| bad(path, error.0))? else {
        return Ok(None);
    };
    if function == "product_version"
        && product_version_string(&block)
            .map_err(|why| bad(path, why))?
            .is_none()
    {
        return Ok(None);
    }
    Ok(Some(block))
}

/// Check that evaluating `function` on the file at `path` cannot take unbounded memory or time.
///
/// Returns `Ok(false)` when the file certainly has no value for the function (the condition is then false,
/// as in LOOT, and the interpreter is not called), `Ok(true)` when it may be called.
///
/// # Errors
/// [`ConditionError::Environment`] when the file is not a PE image or any size in it is out of bounds.
pub fn preflight(path: &Path, function: &str) -> Result<bool, ConditionError> {
    read_block(path, function).map(|block| block.is_some())
}

/// `is_executable(path)`: whether the file at `path` reads as a Windows executable, as `loot-condition-interpreter`
/// decides it (its PE reader walks the headers, the section table and the version resource if there is one without
/// an error). The walk here is this module's bounded one, so a file the interpreter would read with an absurd size
/// is refused (false) instead of being read. A missing file or a directory is false.
#[must_use]
pub fn is_executable(path: &Path) -> bool {
    path.is_file() && read_block(path, "version").is_ok()
}

/// A private directory under the temporary directory (mode 0700, created fresh, so nothing can be waiting in it),
/// removed with its content when dropped.
#[cfg(feature = "executable-versions")]
struct Scratch(PathBuf);

#[cfg(feature = "executable-versions")]
impl Scratch {
    fn new() -> std::io::Result<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::DirBuilderExt;
        use std::sync::atomic::{AtomicUsize, Ordering};
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let path = std::env::temp_dir().join(format!(
            "loot-rs-pe-{}-{}-{nanos}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut builder = std::fs::DirBuilder::new();
        // Windows has no mode; its temporary folder is private to the user by default.
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(&path)?;
        Ok(Self(path))
    }
}

#[cfg(feature = "executable-versions")]
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Evaluate `version(...)` or `product_version(...)` (`name`, with its `args`) on the file at `resolved`, which
/// the caller found under `Data`, if it did. A missing file is false.
///
/// # Errors
/// [`ConditionError::Syntax`] for a call the interpreter rejects, [`ConditionError::Unsupported`] for a
/// plugin file, [`ConditionError::Environment`] for a file that cannot be read as a PE image.
#[cfg(feature = "executable-versions")]
pub fn evaluate(name: &str, args: &[Arg], resolved: Option<&Path>) -> Result<bool, ConditionError> {
    let syntax = |text: String| ConditionError::Syntax(text);
    if args.len() != 3 {
        return Err(syntax(format!(
            "{name}() takes 3 arguments, got {}",
            args.len()
        )));
    }
    // By the name in the condition, so that a plugin that is not installed is as unsupported as one that is.
    let Arg::Str(wanted) = &args[0] else {
        return Err(syntax(format!(
            "{name}() expects a quoted string as argument 1"
        )));
    };
    let extension = Path::new(wanted)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if matches!(extension.as_deref(), Some("esp" | "esm" | "esl" | "ghost")) {
        return Err(ConditionError::Unsupported(name.to_string()));
    }
    // The rest of the call is rebuilt as text for the interpreter, so it must be plain: a version in quotes with no
    // control character, and one of the six comparison operators.
    let mut rest = Vec::new();
    for arg in &args[1..] {
        match arg {
            Arg::Str(text) if !text.chars().any(char::is_control) && !text.contains('"') => {
                rest.push(arg.to_string());
            }
            Arg::Word(op) if matches!(op.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") => {
                rest.push(arg.to_string());
            }
            _ => {
                return Err(syntax(format!(
                    "{name}() has an argument that is not a plain version or comparison"
                )));
            }
        }
    }
    let Some(path) = resolved.filter(|path| path.is_file()) else {
        return Ok(false);
    };
    let Some(block) = read_block(path, name)? else {
        return Ok(false);
    };
    let scratch =
        Scratch::new().map_err(|error| bad(path, &format!("no scratch directory: {error}")))?;
    let image = PeSpec::with_block(block).build();
    std::fs::write(scratch.0.join("v.dll"), image)
        .map_err(|error| bad(path, &format!("scratch file: {error}")))?;
    let text = format!("{name}(\"v.dll\", {})", rest.join(", "));
    let expression: Expression = text.parse().map_err(|error| syntax(format!("{error}")))?;
    // The game makes no difference to `version()` and `product_version()`, the only functions that get here.
    let state = State::new(GameType::FalloutNV, scratch.0.clone());
    expression
        .eval(&state)
        .map_err(|error| ConditionError::Environment(error.to_string()))
}

#[cfg(all(test, feature = "executable-versions"))]
#[path = "exe_version_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "exe_version_reader_tests.rs"]
mod reader_tests;
