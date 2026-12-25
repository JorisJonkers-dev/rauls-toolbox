// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! Checking a generated LOD folder: every file against the game's formats, and, with a reference folder, the two
//! against each other. The files in the archives at the top of a folder count as files of it. Reads only.

mod document;
pub mod known;
mod text;

use std::path::{Path, PathBuf};

use lodwright_contract::{BandsDoc, VerifyDoc};

pub use text::text;

use crate::Error;
use crate::generate::inside_git_tree;
use crate::load::{is_readable_folder, read_text};

/// What [`verify`] is asked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VerifyRequest {
    /// The generated folder.
    pub folder: PathBuf,
    /// Another generated folder to compare it with.
    pub reference: Option<PathBuf>,
    /// Count a terrain block as a difference when the overlap of its water with the reference's is under this, from
    /// 0 to 1. Needs a reference.
    pub water_iou: Option<f64>,
    /// Count a terrain block as a difference when its largest height difference is over this many game units. Needs
    /// a reference.
    pub height_tolerance: Option<f64>,
    /// A list of differences that are accepted (see [`known`]). Needs a reference.
    pub known_differences: Option<PathBuf>,
    /// Read a folder inside a git working tree too.
    pub allow_in_repo: bool,
}

impl VerifyRequest {
    /// The rules a request must follow before a file is read.
    fn check(&self) -> Result<(), Error> {
        let invalid = |text: &str| Err(Error::new("arguments_invalid", text));
        if self.water_iou.is_some_and(|t| !(0.0..=1.0).contains(&t)) {
            return invalid("the water overlap must be a number from 0 to 1");
        }
        if self
            .height_tolerance
            .is_some_and(|t| !t.is_finite() || t < 0.0)
        {
            return invalid("the height tolerance must be a number of game units, 0 or more");
        }
        if self.reference.is_none() {
            for (given, what) in [
                (self.water_iou.is_some(), "a limit for the water overlap"),
                (self.height_tolerance.is_some(), "a height tolerance"),
                (
                    self.known_differences.is_some(),
                    "a list of known differences",
                ),
            ] {
                if given {
                    return invalid(&format!("{what} needs a reference folder"));
                }
            }
        }
        Ok(())
    }
}

/// Whether the folder has no error and, with a reference, no difference that is not known.
#[must_use]
pub fn is_clean(doc: &VerifyDoc) -> bool {
    doc.ok && doc.differences.is_empty()
}

/// Whether the folder had no file of LOD at all, so that a verification without errors says nothing.
#[must_use]
pub fn is_empty(doc: &VerifyDoc) -> bool {
    let counted = [
        doc.terrain_blocks,
        doc.object_blocks,
        doc.tree_blocks,
        doc.textures,
        doc.settings,
    ];
    counted.iter().all(|count| *count == 0) && doc.errors.is_empty()
}

/// Read a list of known differences.
///
/// # Errors
/// `known_differences_invalid`, naming the file and what is wrong with it.
pub fn read_known(file: &Path) -> Result<std::collections::BTreeMap<String, known::Entry>, Error> {
    let invalid = |text: String| Error::new("known_differences_invalid", text);
    let text = read_text(file).map_err(|e| {
        invalid(format!(
            "cannot read the known-differences list {}: {e}",
            file.display()
        ))
    })?;
    known::parse(&text)
        .map_err(|e| invalid(format!("known-differences list {}: {e}", file.display())))
}

/// Refuse a folder that cannot be read, or that lies inside a git working tree. `role` is what it is for.
fn check_folder(role: &str, dir: &Path, allow_in_repo: bool) -> Result<(), Error> {
    if !is_readable_folder(dir) {
        return Err(Error::new(
            "folder_unreadable",
            format!("the {role} {} cannot be read as a folder", dir.display()),
        ));
    }
    // a folder generated from game data does not belong in a repository: refuse before reading a file of it
    if !allow_in_repo && inside_git_tree(dir) {
        return Err(Error::new(
            "folder_in_repo",
            format!(
                "the {role} {} is inside a git working tree; no file was read. Generated LOD comes from game data \
                 and does not belong in a repository: move it out",
                dir.display()
            ),
        ));
    }
    Ok(())
}

/// Check the folder of `request`, and compare it with its reference when it names one.
///
/// # Errors
/// `arguments_invalid`, `known_differences_invalid`, `folder_unreadable` or `folder_in_repo`, before a file of a
/// folder is read. A file with something wrong in it is a finding and no error.
pub fn verify(request: &VerifyRequest) -> Result<VerifyDoc, Error> {
    request.check()?;
    let known = request
        .known_differences
        .as_deref()
        .map(read_known)
        .transpose()?;
    let folder = request.folder.as_path();
    check_folder("folder", folder, request.allow_in_repo)?;
    let reference = request.reference.as_deref();
    if let Some(reference) = reference {
        check_folder("reference", reference, request.allow_in_repo)?;
    }
    let mut verification = lodwright_gen::verify_folder(folder);
    if let Some(reference) = reference {
        verification.differences = lodwright_gen::compare_folders(folder, reference);
    }
    let mut doc = document::verify_document(&verification);
    if let Some(reference) = reference {
        let blocks = lodwright_gen::compare_blocks(folder, reference);
        document::add_block_reports(&mut doc, &blocks, request.water_iou);
        document::add_terrain_report(&mut doc, &blocks, request.height_tolerance);
        document::add_far_metrics(&mut doc, &blocks);
        document::add_correlation_report(
            &mut doc,
            &lodwright_gen::compare_textures(folder, reference),
        );
    }
    if let Some(list) = &known {
        known::apply(&mut doc, list);
    }
    Ok(doc)
}

/// The minimum and maximum of each statistic over the verify documents in `files`: the reports of several runs of the
/// same inputs.
///
/// # Errors
/// `no_reports` without a file, and `report_invalid` for the first file that is no verify document.
pub fn bands(files: &[PathBuf]) -> Result<BandsDoc, Error> {
    if files.is_empty() {
        return Err(Error::new("no_reports", "no verify report was given"));
    }
    let docs = files
        .iter()
        .map(|file| {
            read_report(file).map_err(|e| {
                Error::new(
                    "report_invalid",
                    format!("{} is not a verify report: {e}", file.display()),
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(lodwright_contract::bands(&docs))
}

fn read_report(file: &Path) -> Result<VerifyDoc, String> {
    let text = read_text(file)?;
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    lodwright_contract::check_verify(&value).map_err(|e| e.to_string())?;
    serde_json::from_value(value).map_err(|e| e.to_string())
}

/// Bands as text: how many runs, then one line per statistic. Every line ends with a line break.
#[must_use]
pub fn bands_text(doc: &BandsDoc) -> String {
    use std::fmt::Write as _;
    doc.bands
        .iter()
        .fold(format!("{} runs\n", doc.runs), |mut text, b| {
            let _ = writeln!(
                text,
                "{} {} {} ({} runs)",
                b.statistic, b.min, b.max, b.runs
            );
            text
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verification_that_read_nothing_is_empty_and_one_with_an_error_is_not() {
        let mut doc = VerifyDoc::new();
        assert!(is_empty(&doc));
        doc.settings = 1;
        assert!(!is_empty(&doc));
        doc.settings = 0;
        doc.errors = vec![lodwright_contract::VerifyFinding {
            path: "Made up.bsa".into(),
            problem: "not a readable archive".into(),
        }];
        assert!(!is_empty(&doc));
    }
}
