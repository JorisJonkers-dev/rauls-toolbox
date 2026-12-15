// SPDX-License-Identifier: GPL-3.0-only
//! The asset pre-flight: what can be known about the assets of a manifest before the first one is written. It
//! finds the faults that would otherwise stop an install half way and leave part of the package written: an
//! operation this build does not know, a path that leaves its folder, a location that does not exist, a source
//! file that is not there and a file of the package that is missing.
//!
//! The check is a pure function over the assets and a [`SourceFacts`], which says what the folders and the package
//! hold; the install runner passes the facts of the real folders, a test passes a small fake. A source that
//! another asset of the same manifest writes is not missing: the schedule ([`ttwright_core::schedule`]) runs that
//! writer first.
//!
//! The manifest's own checks (a file's checksum, free space, a path that must not exist) are the other half of the
//! pre-flight; they run before this check, also before anything is written.

use std::borrow::Borrow;
use std::fmt;

use ttwright_contract::ErrorCode;
use ttwright_core::models::{Asset, AssetOpType};
use ttwright_core::path_utils::{PathFault, relative_path_fault};
use ttwright_core::schedule::{path_key, writes};

/// What a location of the manifest is, for the asset check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// A folder: its files are read and written one by one.
    Folder,
    /// An archive that assets are read from.
    SourceArchive,
    /// An archive that assets are written into; it is built when its files are all there.
    TargetArchive,
    /// No such location in the manifest.
    Unknown,
}

/// What the asset check needs to know about the outside world.
pub trait SourceFacts {
    /// What the location is.
    fn place(&self, location: i32) -> Place;

    /// Whether `path` is in the folder or archive of `location`: `Some(false)` is a definite no, and `None` is
    /// "cannot tell without doing the work" (an archive that is not opened here, a folder with an unbound
    /// variable).
    fn exists(&self, location: i32, path: &str) -> Option<bool>;

    /// Whether the package holds the file `path`.
    fn package_has(&self, path: &str) -> bool;
}

/// Which path of an asset a fault is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathRole {
    /// Where the asset reads from.
    Source,
    /// Where the asset writes to.
    Target,
}

impl fmt::Display for PathRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Source => "source",
            Self::Target => "target",
        })
    }
}

/// What is wrong with one asset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetProblemKind {
    /// The operation is not one this build implements.
    UnknownOperation {
        /// The operation number of the manifest.
        op: i32,
    },
    /// A path that cannot be joined to its folder: it climbs out of it, names a root or is empty.
    BadPath {
        /// Source or target.
        role: PathRole,
        /// The path as the manifest writes it.
        path: String,
        /// What is wrong with it.
        fault: PathFault,
    },
    /// The asset names a location the manifest does not have.
    UnknownLocation {
        /// The location number of the manifest.
        location: i32,
    },
    /// The source file is not in its folder or archive, and no asset of the manifest makes it.
    MissingSource {
        /// The location number of the manifest.
        location: i32,
        /// The path as the manifest writes it.
        path: String,
    },
    /// The package does not hold the file the operation takes its bytes (or its patch) from.
    MissingPackageFile {
        /// The path inside the package.
        path: String,
    },
}

/// A fault of one asset, found before anything was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetProblem {
    /// The asset's place in the manifest's list.
    pub index: usize,
    /// What is wrong.
    pub kind: AssetProblemKind,
}

impl AssetProblem {
    /// The error code an install that stops for this fault ends with.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        match self.kind {
            AssetProblemKind::UnknownOperation { .. } => ErrorCode::UnsupportedFeature,
            _ => ErrorCode::AssetFailed,
        }
    }

    /// The feature the fault names, for the codes that name one (`asset_op:3`).
    #[must_use]
    pub fn feature(&self) -> Option<String> {
        match self.kind {
            AssetProblemKind::UnknownOperation { op } => Some(format!("asset_op:{op}")),
            _ => None,
        }
    }
}

impl fmt::Display for AssetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "asset #{}: ", self.index)?;
        match &self.kind {
            AssetProblemKind::UnknownOperation { op } => {
                write!(f, "operation {op} is not one this build implements")
            }
            AssetProblemKind::BadPath { role, path, fault } => {
                let why = match fault {
                    PathFault::Empty => "is empty",
                    PathFault::Traversal => "climbs out of its folder",
                    PathFault::Absolute => "is not relative",
                };
                write!(f, "the {role} path {path:?} {why}")
            }
            AssetProblemKind::UnknownLocation { location } => {
                write!(f, "location {location} is not in the manifest")
            }
            AssetProblemKind::MissingSource { location, path } => {
                write!(
                    f,
                    "the source file {path:?} is not in location {location}, and no asset makes it"
                )
            }
            AssetProblemKind::MissingPackageFile { path } => {
                write!(f, "the package has no file {path:?}")
            }
        }
    }
}

/// The faults of `assets`, in manifest order of the assets and in the order of the checks within one asset: the
/// operation, the target, the source, the package file. Empty when nothing is wrong.
#[must_use]
pub fn check_assets<A: Borrow<Asset>>(assets: &[A], facts: &dyn SourceFacts) -> Vec<AssetProblem> {
    // What each asset writes, so that a source made by another asset is not reported missing.
    let made: Vec<(i32, String)> = assets.iter().map(|a| writes(a.borrow())).collect();
    let mut problems = Vec::new();
    for (at, asset) in assets.iter().enumerate() {
        let asset = asset.borrow();
        let mut found = |kind| {
            problems.push(AssetProblem {
                index: asset.index,
                kind,
            });
        };
        let Some(op) = asset.op_type_enum() else {
            found(AssetProblemKind::UnknownOperation { op: asset.op_type });
            continue;
        };
        match facts.place(asset.target_loc) {
            Place::Unknown => found(AssetProblemKind::UnknownLocation {
                location: asset.target_loc,
            }),
            Place::Folder => {
                if let Some(fault) = relative_path_fault(asset.effective_target_path()) {
                    found(AssetProblemKind::BadPath {
                        role: PathRole::Target,
                        path: asset.effective_target_path().to_owned(),
                        fault,
                    });
                }
            }
            Place::SourceArchive | Place::TargetArchive => {}
        }
        if op == AssetOpType::New {
            if !facts.package_has(&asset.source_path) {
                found(AssetProblemKind::MissingPackageFile {
                    path: asset.source_path.clone(),
                });
            }
            continue;
        }
        if op == AssetOpType::Patch {
            let patch = format!("{}.xd3", asset.effective_target_path());
            if !facts.package_has(&patch) {
                found(AssetProblemKind::MissingPackageFile { path: patch });
            }
        }
        match facts.place(asset.source_loc) {
            Place::Unknown => found(AssetProblemKind::UnknownLocation {
                location: asset.source_loc,
            }),
            Place::Folder => {
                if let Some(fault) = relative_path_fault(&asset.source_path) {
                    found(AssetProblemKind::BadPath {
                        role: PathRole::Source,
                        path: asset.source_path.clone(),
                        fault,
                    });
                } else if facts.exists(asset.source_loc, &asset.source_path) == Some(false)
                    && !made_by_another(&made, at, asset)
                {
                    found(AssetProblemKind::MissingSource {
                        location: asset.source_loc,
                        path: asset.source_path.clone(),
                    });
                }
            }
            Place::SourceArchive => {
                if facts.exists(asset.source_loc, &asset.source_path) == Some(false) {
                    found(AssetProblemKind::MissingSource {
                        location: asset.source_loc,
                        path: asset.source_path.clone(),
                    });
                }
            }
            // Left to the work itself: the manifests that are known do not read out of an archive being written.
            Place::TargetArchive => {}
        }
    }
    problems
}

/// Whether an asset other than the one at `at` writes the file `asset` reads.
fn made_by_another(made: &[(i32, String)], at: usize, asset: &Asset) -> bool {
    let key = (asset.source_loc, path_key(&asset.source_path));
    made.iter()
        .enumerate()
        .any(|(other, made)| other != at && *made == key)
}

/// The problems as the install reports them: the error code of the first, the feature it names, and every problem
/// as a line for the report. `None` when there is none.
///
/// An unknown operation outranks the others, since it is a package this build cannot install at all.
#[must_use]
pub fn failure(problems: &[AssetProblem]) -> Option<(ErrorCode, Option<String>, String)> {
    let lead = problems
        .iter()
        .find(|p| p.code() == ErrorCode::UnsupportedFeature)
        .or_else(|| problems.first())?;
    let shown: Vec<String> = problems.iter().take(10).map(ToString::to_string).collect();
    let more = problems.len().saturating_sub(shown.len());
    let mut message = format!(
        "The package cannot be installed; nothing was written. {}",
        shown.join("; ")
    );
    if more > 0 {
        message.push_str("; and ");
        message.push_str(&more.to_string());
        message.push_str(" more");
    }
    Some((lead.code(), lead.feature(), message))
}

#[cfg(test)]
#[path = "asset_check_tests.rs"]
mod tests;
