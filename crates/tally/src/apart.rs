// SPDX-License-Identifier: GPL-3.0-only
//! Counts that stand apart: something else than features, counted by another program of the repository, such as the script
//! functions of each extender. `tracks.toml` names the file that the program writes. The counts are drawn like a track with
//! its capabilities, and no total of a track has them.

use crate::catalogue::Error;
use crate::progress::{CapabilityRow, TrackRow};
use crate::stage::StageCounts;
use crate::tracks::Apart;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;

/// The file with the counts.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    /// All there are. One that is in several bars counts once, so this can be less than the sum of the bars.
    total: usize,
    built: usize,
    #[serde(default)]
    bar: Vec<Bar>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bar {
    id: String,
    title: String,
    total: usize,
    built: usize,
}

/// What is built is not known to be tested, so it is in the stage "Built".
fn counts(what: &str, total: usize, built: usize) -> Result<StageCounts, String> {
    let not_built = total.checked_sub(built).ok_or_else(|| {
        format!("{what}: {built} of {total} are built, which is more than there are")
    })?;
    Ok(StageCounts {
        total,
        not_built,
        built,
        usable: built,
        ..StageCounts::default()
    })
}

fn parse(from: &Apart, text: &str) -> Result<TrackRow, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    let mut seen = BTreeSet::new();
    let mut parts = Vec::new();
    for bar in file.bar {
        if bar.title.trim().is_empty() {
            return Err(format!("the bar `{}` has an empty title", bar.id));
        }
        if bar.total > file.total || bar.built > file.built {
            return Err(format!(
                "the bar `{}` has more than there are in all",
                bar.id
            ));
        }
        if !seen.insert(bar.id.clone()) {
            return Err(format!("the bar `{}` is there twice", bar.id));
        }
        parts.push(CapabilityRow {
            counts: counts(&bar.title, bar.total, bar.built)?,
            id: bar.id,
            title: bar.title,
            summary: None,
            feature_sets: Vec::new(),
        });
    }
    Ok(TrackRow {
        id: from.id.clone(),
        title: from.title.clone(),
        summary: from.summary.clone(),
        counts: counts(&from.title, file.total, file.built)?,
        catalogues: Vec::new(),
        empty_catalogues: Vec::new(),
        capabilities: parts,
    })
}

/// Reads the counts that `from` names, in the repository at `root`.
///
/// # Errors
/// When the file cannot be read, does not parse, or says that more is built than there is.
pub fn load(root: &Path, from: &Apart) -> Result<TrackRow, Error> {
    let text = std::fs::read_to_string(root.join(&from.file))
        .map_err(|e| Error::Run(e.to_string()).at(&from.file))?;
    parse(from, &text).map_err(|e| Error::Data(e).at(&from.file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};
    use crate::tracks;

    fn from(file: &str) -> Apart {
        Apart {
            id: "scripts".into(),
            title: "Scripts".into(),
            summary: None,
            file: file.into(),
        }
    }

    const FILE: &str =
        "total = 5\nbuilt = 2\n\n[[bar]]\nid = \"one\"\ntitle = \"One\"\ntotal = 4\nbuilt = 2\n";

    #[test]
    fn what_is_built_and_what_is_not_make_the_total() {
        covers(&[ids::progress::model::TRACKS]);
        let row = parse(&from("counts.toml"), FILE).unwrap();
        let all = row.counts;
        assert_eq!(
            (all.total, all.not_built, all.built, all.usable),
            (5, 3, 2, 2)
        );
        assert_eq!((all.tested, all.proven), (0, 0));
        let one = &row.capabilities[0];
        assert_eq!((one.title.as_str(), one.counts.total), ("One", 4));
    }

    #[test]
    fn a_wrong_file_is_refused_with_the_reason() {
        covers(&[ids::check::progress::TRACKS_FILE]);
        let bar = &FILE[FILE.find("[[bar]]").unwrap()..];
        for (text, says) in [
            (
                FILE.replacen("built = 2", "built = 9", 1),
                "Scripts: 9 of 5 are built",
            ),
            (
                FILE.replace("total = 4", "total = 6"),
                "the bar `one` has more than there are in all",
            ),
            (
                FILE.replace("total = 4", "total = 1"),
                "One: 2 of 1 are built",
            ),
            (format!("{FILE}{bar}"), "the bar `one` is there twice"),
            (
                FILE.replace("\"One\"", "\" \""),
                "the bar `one` has an empty title",
            ),
            (FILE.replace("built", "tested"), "unknown field"),
        ] {
            let e = parse(&from("counts.toml"), &text).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
        let e = load(Path::new("no/such"), &from("counts.toml")).unwrap_err();
        assert!(
            matches!(&e, Error::Run(e) if e.starts_with("counts.toml: ")),
            "{e}"
        );
    }

    #[test]
    fn the_counts_that_this_repository_names_can_be_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tracks = tracks::load(&root.join("catalogue").join(tracks::FILE)).unwrap();
        assert_ne!(tracks.apart, []);
        for apart in &tracks.apart {
            let row = load(&root, apart).unwrap();
            assert_ne!(row.capabilities, []);
        }
    }
}
