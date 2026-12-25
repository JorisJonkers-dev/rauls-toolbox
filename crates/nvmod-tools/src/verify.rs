// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-tools
//! The checks that decide whether a downloaded tool is trusted, in one place: the response must be well formed,
//! its SHA-256 must be the pinned one, and its build attestation must name the pinned repository and workflow. The
//! attestation is checked through the `gh attestation verify` command: no maintained in-process verifier was
//! adopted (docs/DECISIONS.md), and a missing `gh` fails closed.

use nvbase_digest::Sha256;
use nvbase_process::{CommandLine, Limits, RunError};
use std::path::Path;
use std::time::Duration;

/// Why a download was not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyError {
    /// A checksum, an attestation or a response did not check out; nothing was installed.
    Verification(String),
    /// The fetch itself failed, after the retries.
    Failed(String),
}

impl std::fmt::Display for VerifyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (VerifyError::Verification(why) | VerifyError::Failed(why)) = self;
        f.write_str(why)
    }
}

impl std::error::Error for VerifyError {}

/// Check that a download with the SHA-256 `actual` is the `expected` one (hex, either case). `name` and `source` say what was checked and
/// where the expected value came from, for the message.
///
/// # Errors
/// `Verification` with both hashes when they differ.
pub fn check_sha256(
    name: &str,
    source: &str,
    actual: &Sha256,
    expected: &str,
) -> Result<(), VerifyError> {
    let actual = actual.to_hex();
    if actual.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err(VerifyError::Verification(format!(
            "checksum mismatch for {name}: {source} says {expected}, the download is {actual}"
        )))
    }
}

/// The identity a build attestation must name.
#[derive(Debug, Clone, Copy)]
pub struct Attestation<'a> {
    /// The repository, `owner/name`.
    pub repository: &'a str,
    /// The workflow file in that repository that built it, such as `.github/workflows/release.yml`; `None`
    /// checks the repository only.
    pub workflow: Option<&'a str>,
}

/// Verify the attestation of `file` with `gh attestation verify`, against the repository and workflow.
///
/// # Errors
/// `Verification` when `gh` cannot be run (the check fails closed, with a message that says so) or when it rejects
/// the file, which includes a file with no attestation.
pub fn verify_attestation(
    gh: &Path,
    file: &Path,
    identity: &Attestation,
) -> Result<(), VerifyError> {
    let mut call = CommandLine::new(gh)
        .arg("attestation")
        .arg("verify")
        .arg(file)
        .arg("--repo")
        .arg(identity.repository);
    if let Some(workflow) = identity.workflow {
        call = call
            .arg("--signer-workflow")
            .arg(format!("{}/{workflow}", identity.repository));
    }
    let name = file
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let limits = Limits {
        time: Duration::from_secs(120),
        output: 4 * 1024 * 1024,
    };
    let out = call.run(&limits).map_err(|e| match e {
        RunError::NotStarted(reason) => VerifyError::Verification(format!(
            "attestation could not be checked, cannot run {} (install the GitHub CLI, `gh`, or pass its path): {reason}",
            gh.display()
        )),
        other => VerifyError::Verification(format!("attestation could not be checked: {other}")),
    })?;
    if out.code == Some(0) {
        Ok(())
    } else {
        Err(VerifyError::Verification(format!(
            "attestation verification failed for {name} (a missing attestation counts as failed): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};

    #[test]
    fn known_digests() {
        covers(&[ids::tools::pins::SHA256]);
        for (bytes, digest) in [
            (
                &b""[..],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                &b"abc"[..],
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
        ] {
            assert!(check_sha256("known", "the standard", &Sha256::of(bytes), digest).is_ok());
        }
    }

    #[test]
    fn a_checksum_is_compared_ignoring_case_and_a_mismatch_shows_both() {
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(check_sha256("a", "the lock", &Sha256::of(b"abc"), abc).is_ok());
        assert!(
            check_sha256(
                "a",
                "the lock",
                &Sha256::of(b"abc"),
                &abc.to_ascii_uppercase()
            )
            .is_ok()
        );
        let why = check_sha256("a.bin", "the lock", &Sha256::of(b"abd"), abc)
            .unwrap_err()
            .to_string();
        assert!(
            why.contains("a.bin") && why.contains("the lock says") && why.contains(abc),
            "{why}"
        );
    }

    #[test]
    fn a_missing_gh_fails_closed_and_says_how_to_fix_it() {
        let why = verify_attestation(
            Path::new("/nonexistent/gh"),
            Path::new("tool"),
            &Attestation {
                repository: "o/r",
                workflow: None,
            },
        )
        .unwrap_err();
        assert!(
            matches!(&why, VerifyError::Verification(m) if m.contains("GitHub CLI")),
            "{why}"
        );
    }
}
