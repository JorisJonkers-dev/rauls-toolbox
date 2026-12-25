// SPDX-License-Identifier: GPL-3.0-only

//! What a package is and what is in it: `raul ttw inspect` and `raul ttw extract`.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_job::{Entry, Face, Faces, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ttwright_api::package::Inspected;
use ttwright_contract::ErrorCode;

use super::{failure_of, inspected, why_not};

/// What `ttw inspect` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct InspectRequest {
    /// The package: the `.mpi` file, or the folder that it was unpacked into.
    pub package: PathBuf,
}

/// A folder or an archive that a package reads beside the games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct Location {
    /// The name that the package gives it.
    pub name: String,
    /// Whether the package cannot be installed without it.
    pub required: bool,
}

/// What a package says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct InspectOutcome {
    /// Its title.
    pub title: Option<String>,
    /// Its version.
    pub version: Option<String>,
    /// Who made it.
    pub author: Option<String>,
    /// How many files the install makes.
    pub files: u64,
    /// The games that it reads.
    pub games: Vec<String>,
    /// The other folders and archives that it reads.
    pub locations: Vec<Location>,
    /// Why Raul does not install it. Empty when it does.
    pub problems: Vec<String>,
}

impl InspectOutcome {
    fn of(package: Inspected) -> Self {
        let problems = why_not(&package);
        let needs = package.needs.unwrap_or_default();
        let games = [
            (needs.games.fallout3, "Fallout 3"),
            (needs.games.falloutnv, "Fallout: New Vegas"),
            (needs.games.oblivion, "Oblivion"),
        ];
        Self {
            title: package.title,
            version: package.version,
            author: package.author,
            files: u64::try_from(package.assets).unwrap_or(u64::MAX),
            games: games
                .into_iter()
                .filter(|(needed, _)| *needed)
                .map(|(_, name)| name.to_owned())
                .collect(),
            locations: needs
                .locations
                .into_iter()
                .map(|location| Location {
                    name: location.name,
                    required: location.required,
                })
                .collect(),
            problems,
        }
    }
}

fn text(package: &InspectOutcome) -> String {
    let or_unknown = |value: &Option<String>| value.clone().unwrap_or_else(|| "unknown".to_owned());
    let mut lines = vec![
        format!("title\t{}", or_unknown(&package.title)),
        format!("version\t{}", or_unknown(&package.version)),
        format!("author\t{}", or_unknown(&package.author)),
        format!("files\t{}", package.files),
        format!("games\t{}", package.games.join(", ")),
    ];
    for location in &package.locations {
        let need = if location.required {
            "needed"
        } else {
            "optional"
        };
        lines.push(format!("also reads\t{} ({need})", location.name));
    }
    if package.problems.is_empty() {
        lines.push("Raul installs this package.".to_owned());
    }
    for problem in &package.problems {
        lines.push(format!("Raul does not install this package: {problem}"));
    }
    lines.join("\n")
}

const INSPECT_HELP: &str = "Reads the title, the version, the author and the needs of a package, and says whether Raul \
installs it. Nothing else of the package is unpacked, so it is quick, and nothing is written. The package is the .mpi \
file, or the folder that raul ttw extract made of one. The exit code is 0 when Raul installs the package, 1 when it \
does not, 2 when the file is no package and 3 when the package is damaged.";

/// `ttw inspect`: what a package says about itself.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub(super) fn inspect() -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InspectRequest, InspectOutcome>(
        &["ttw", "inspect"],
        "Say what a package is and whether Raul installs it.",
        INSPECT_HELP,
        "ttw-install",
    )
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .path_param("package")
    .positional("package")
    .report(true)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        |request: InspectRequest, _: &mut dyn ProgressSink, _: &CancelToken| match inspected(
            &request.package,
            &[],
        ) {
            Ok(package) => Outcome::Completed(InspectOutcome::of(package)),
            Err(failure) => Outcome::Failed(failure),
        },
        text,
        |package: &InspectOutcome| {
            if package.problems.is_empty() {
                Verdict::Clean
            } else {
                Verdict::Problem
            }
        },
    )))
}

/// What `ttw extract` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExtractRequest {
    /// The package: the `.mpi` file.
    pub package: PathBuf,
    /// The folder to make for the files. One that is there already is refused.
    pub into: PathBuf,
}

/// What `ttw extract` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(super) struct ExtractOutcome {
    /// The new folder.
    pub folder: PathBuf,
}

const EXTRACT_HELP: &str = "Unpacks every file of a package into a new folder, for a look at its parts. An install \
does not need this. A folder that is there already is refused, and nothing is left when the package is damaged, a file \
cannot be written, or the command is stopped. The exit code is 0 when it is done, 2 when the file is no package or the \
folder exists, 3 when the package is damaged and 4 when a file cannot be written.";

/// `ttw extract`: the files of a package.
///
/// # Errors
///
/// Fails when the spec is malformed, which a test of this crate rules out.
pub(super) fn extract() -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ExtractRequest, ExtractOutcome>(
        &["ttw", "extract"],
        "Unpack a package into a new folder.",
        EXTRACT_HELP,
        "ttw-install",
    )
    .faces(Faces::only(Face::Cli).with(Face::Window))
    .changes(true)
    .no_plan("It only makes one new folder, which the command names.")
    .path_param("package")
    .path_param("into")
    .positional("package")
    .positional("into")
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        |request: ExtractRequest, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            progress.report(&Event::new("unpacking the package", 0, 0));
            match ttwright_api::package::extract(&request.package, &request.into, cancel) {
                Ok(()) => Outcome::Completed(ExtractOutcome {
                    folder: request.into,
                }),
                Err(error) => match ttwright_api::classify(&error) {
                    stopped if stopped.code == ErrorCode::Cancelled => Outcome::Cancelled,
                    error => Outcome::<_, Failure>::Failed(failure_of(&error)),
                },
            }
        },
        |made: &ExtractOutcome| format!("the package is in {}", made.folder.display()),
        |_| Verdict::Clean,
    )))
}
