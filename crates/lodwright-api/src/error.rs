// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! The error of a call: a stable code, a summary for people and an optional technical detail.

use nvbase_paths::tilde;
use std::fmt;

use serde::Serialize;

/// Why a call failed. `code` is what callers match on; `summary` is prose and never contains a path taken from the
/// data folder or a command line; `detail` carries the technical cause when there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Error {
    /// Stable identifier in `snake_case`, for example `plugin_not_found`.
    pub code: &'static str,
    /// One sentence for people.
    pub summary: String,
    /// The technical cause (an operating system or format error), when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// What a run that was refused with `memory_limit` needs. No other error has it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<MemoryNeed>,
}

/// What a run needs that was refused for its memory, so that a caller does not read a number out of the summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MemoryNeed {
    /// The number of the request that is too small: `limits.memory_cap_mib` or `limits.memory_mib`.
    pub limit: &'static str,
    /// The number in MiB with which the run is not refused at its start. For `limits.memory_mib` that is what the plugins
    /// need, because it refuses a run for nothing else. For `limits.memory_cap_mib` it is what the whole run needs, with
    /// room for a program that holds a little more by the next try. It is `None` when that was not counted to its end:
    /// the plugins or the worlds alone were too much, or a step held more than was foreseen. Then more is needed than
    /// the summary says.
    pub enough_mib: Option<u64>,
}

impl Error {
    /// An error with `code` and `summary` and no detail.
    pub fn new(code: &'static str, summary: impl Into<String>) -> Self {
        Self {
            code,
            summary: summary.into(),
            detail: None,
            memory: None,
        }
    }

    /// The same error with what the refused run needs.
    #[must_use]
    pub(crate) fn with_memory(mut self, limit: &'static str, enough_mib: Option<u64>) -> Self {
        self.memory = Some(MemoryNeed { limit, enough_mib });
        self
    }

    /// The same error with `detail`.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The error as one block of text to paste into a bug report: the library and its version, the code, the
    /// summary and the detail. The home folder is shown as `~`.
    #[must_use]
    pub fn copy_text(&self) -> String {
        self.copy_text_at(home().as_deref())
    }

    /// The error on one line: the summary, and the detail when there is one. The home folder is shown as `~`.
    #[must_use]
    pub fn line(&self) -> String {
        match &self.detail {
            Some(detail) => without_home(&format!("{}: {detail}", self.summary)),
            None => without_home(&self.summary),
        }
    }

    /// [`Error::copy_text`] with the home folder given, so the replacement does not depend on the environment.
    fn copy_text_at(&self, home: Option<&str>) -> String {
        let mut text = format!(
            "lodwright {} (api {})\nerror: {}\n{}",
            env!("CARGO_PKG_VERSION"),
            crate::API_VERSION,
            self.code,
            self.summary
        );
        if let Some(detail) = &self.detail {
            text.push_str("\ndetail: ");
            text.push_str(detail);
        }
        match home {
            Some(home) => tilde(&text, home),
            None => text,
        }
    }
}

/// `text` with the home folder of this person shown as `~`, so that it can be copied into a report.
#[must_use]
pub fn without_home(text: &str) -> String {
    home().map_or_else(|| text.to_owned(), |home| tilde(text, &home))
}

/// The home folder, when it is long enough that replacing it cannot hit unrelated text.
fn home() -> Option<String> {
    ["HOME", "USERPROFILE"]
        .iter()
        .filter_map(|name| std::env::var(name).ok())
        .map(|h| h.trim_end_matches(['/', '\\']).to_owned())
        .find(|h| h.len() > 1)
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.summary)
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::Error;
    use lodwright_testkit::{covers, ids};

    #[test]
    fn the_copy_text_names_the_version_the_code_the_summary_and_the_detail() {
        covers(&[ids::generate::run::TYPED_ERRORS]);
        let text = Error::new("output_failed", "cannot write the manifest")
            .with_detail("disk full")
            .copy_text();
        let want = format!(
            "lodwright {} (api {})\nerror: output_failed\ncannot write the manifest\ndetail: disk full",
            env!("CARGO_PKG_VERSION"),
            crate::API_VERSION
        );
        assert_eq!(text, want);
    }

    #[test]
    fn the_copy_text_shows_the_home_folder_as_a_tilde() {
        covers(&[ids::generate::run::TYPED_ERRORS]);
        let home = "/users/player";
        let text = Error::new("output_failed", "cannot write")
            .with_detail(format!("{home}/out/x.nif"))
            .copy_text_at(Some(home));
        assert!(text.ends_with("detail: ~/out/x.nif"), "{text}");
        assert!(!text.contains(home));
    }

    #[test]
    fn only_a_path_that_starts_at_the_home_folder_is_rewritten() {
        let home = "/users/player";
        let text = Error::new("output_failed", "cannot write /users/player2/x")
            .with_detail(format!("{home}/out and /srv{home}/y and {home}"))
            .copy_text_at(Some(home));
        assert!(text.contains("cannot write /users/player2/x"), "{text}");
        assert!(
            text.ends_with("detail: ~/out and /srv/users/player/y and ~"),
            "{text}"
        );
    }

    #[test]
    fn the_line_is_the_summary_with_the_detail_behind_it() {
        let e = Error::new("output_failed", "cannot write the manifest");
        assert_eq!(e.line(), "cannot write the manifest");
        assert_eq!(
            e.with_detail("disk full").line(),
            "cannot write the manifest: disk full"
        );
    }

    #[test]
    fn display_is_the_summary_only() {
        let e = Error::new("no_worlds", "no worlds").with_detail("x");
        assert_eq!(e.to_string(), "no worlds");
    }
}
