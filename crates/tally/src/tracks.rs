// SPDX-License-Identifier: GPL-3.0-only
//! `tracks.toml`, next to the catalogues of a repository: the tracks a reader sees, the capabilities of each, their
//! titles and their order. A catalogue names its track in its own `tally.toml` ([`crate::progress`]).

use crate::catalogue::Error;
use crate::ids::tally_ids_gen as idg;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// A track may not have this id: `tally site` keeps its folder for the page of the project's own tools.
pub const RESERVED: &str = "tooling";

/// The name of the file.
pub const FILE: &str = "tracks.toml";

/// The tracks, in the order a reader sees them.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Tracks {
    #[serde(default)]
    pub track: Vec<Track>,
    #[serde(default)]
    pub apart: Vec<Apart>,
}

/// Counts that stand under the tracks and in no total of them ([`crate::apart`]).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Apart {
    /// No track has the same id: both are folders of the site.
    pub id: String,
    pub title: String,
    /// One line for a card of the progress pages.
    pub summary: Option<String>,
    /// The file with the counts, from the root of the repository.
    pub file: String,
}

/// One track, with its capabilities in the order a reader sees them.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub id: String,
    pub title: String,
    /// One line for a card of the progress pages.
    pub summary: Option<String>,
    #[serde(default)]
    pub capability: Vec<Capability>,
}

/// One capability of a track. Several catalogues may feed it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub id: String,
    pub title: String,
    /// One line for a card of the progress pages.
    pub summary: Option<String>,
}

impl Tracks {
    /// The track with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Track> {
        self.track.iter().find(|t| t.id == id)
    }

    /// The track ids, for a message.
    #[must_use]
    pub fn names(&self) -> String {
        names(self.track.iter().map(|t| t.id.as_str()))
    }
}

impl Track {
    /// The capability with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Capability> {
        self.capability.iter().find(|c| c.id == id)
    }
}

fn names<'a>(ids: impl Iterator<Item = &'a str>) -> String {
    let ids: Vec<String> = ids.map(|i| format!("`{i}`")).collect();
    if ids.is_empty() {
        "none".into()
    } else {
        ids.join(", ")
    }
}

/// Parses the text of `tracks.toml`.
///
/// # Errors
/// When it is not such a file, an id is not a valid segment or is used twice in its list, or a title is empty.
pub fn parse(text: &str) -> Result<Tracks, String> {
    let tracks: Tracks = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    check_list(
        "track",
        tracks
            .track
            .iter()
            .map(|t| (t.id.as_str(), t.title.as_str())),
    )?;
    // The ids of the tracks count as used.
    let taken = tracks.track.iter().map(|t| t.id.as_str());
    check_ids(
        "counts apart",
        tracks
            .apart
            .iter()
            .map(|a| (a.id.as_str(), a.title.as_str())),
        taken.chain([RESERVED]).collect(),
    )?;
    if tracks.get(RESERVED).is_some() {
        return Err(format!(
            "a track may not have the id `{RESERVED}`, which is the page of the project's own tools"
        ));
    }
    for t in &tracks.track {
        check_list(
            &format!("track `{}`: capability", t.id),
            t.capability
                .iter()
                .map(|c| (c.id.as_str(), c.title.as_str())),
        )?;
    }
    Ok(tracks)
}

fn check_list<'a>(
    what: &str,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
) -> Result<(), String> {
    check_ids(what, rows, BTreeSet::new())
}

/// As [`check_list`], with ids that are used already.
fn check_ids<'a>(
    what: &str,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    mut seen: BTreeSet<&'a str>,
) -> Result<(), String> {
    for (id, title) in rows {
        if !idg::valid_segment(id) {
            return Err(format!(
                "{what} id `{id}` must be lower-case letters, digits and `_`, starting with a letter, not a Rust keyword"
            ));
        }
        if title.trim().is_empty() {
            return Err(format!("{what} `{id}` has an empty title"));
        }
        if !seen.insert(id) {
            return Err(format!("{what} `{id}` is listed twice"));
        }
    }
    Ok(())
}

/// Reads the tracks file.
///
/// # Errors
/// When it cannot be read or does not parse.
pub fn load(path: &Path) -> Result<Tracks, Error> {
    let place = path.display().to_string();
    let text = fs::read_to_string(path).map_err(|e| Error::Run(e.to_string()).at(&place))?;
    parse(&text).map_err(|e| Error::Data(e).at(&place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    #[test]
    fn tracks_and_capabilities_keep_the_order_of_the_file() {
        covers(&[ids::progress::model::TRACKS]);
        let t = parse(
            "[[track]]\nid = \"raul\"\ntitle = \"Raul\"\n\
             [[track.capability]]\nid = \"play\"\ntitle = \"Play\"\n\
             [[track.capability]]\nid = \"diagnose\"\ntitle = \"Diagnose\"\n\
             [[track]]\nid = \"engine\"\ntitle = \"Engine\"\n",
        )
        .unwrap();
        assert_eq!(t.names(), "`raul`, `engine`");
        let raul = t.get("raul").unwrap();
        let ids: Vec<&str> = raul.capability.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["play", "diagnose"]);
        assert_eq!(raul.get("play").unwrap().title, "Play");
        assert!(raul.get("other").is_none());
        assert!(t.get("other").is_none());
    }

    #[test]
    fn a_wrong_tracks_file_is_refused_with_the_reason() {
        covers(&[ids::check::progress::TRACKS_FILE]);
        let track = "[[track]]\nid = \"raul\"\ntitle = \"Raul\"\n";
        let play = "[[track.capability]]\nid = \"play\"\ntitle = \"Play\"\n";
        for (text, says) in [
            (format!("{track}{track}"), "track `raul` is listed twice"),
            (
                format!("{track}{play}{play}"),
                "track `raul`: capability `play` is listed twice",
            ),
            (track.replace("raul", "Raul-1"), "must be lower-case"),
            (track.replace("\"Raul\"", "\" \""), "empty title"),
            (format!("{track}colour = 1\n"), "unknown field"),
            (track.replace("raul", "tooling"), "may not have the id"),
        ] {
            let e = parse(&text).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
    }

    #[test]
    fn counts_apart_have_an_id_that_no_track_has() {
        covers(&[ids::check::progress::TRACKS_FILE]);
        let track = "[[track]]\nid = \"raul\"\ntitle = \"Raul\"\n";
        let apart = "[[apart]]\nid = \"scripts\"\ntitle = \"Scripts\"\nfile = \"counts.toml\"\n";
        let t = parse(&format!("{track}{apart}")).unwrap();
        assert_eq!(t.apart[0].file, "counts.toml");
        assert!(t.get("scripts").is_none());
        for (text, says) in [
            (apart.replace("scripts", "raul"), "`raul` is listed twice"),
            (
                apart.replace("scripts", RESERVED),
                "`tooling` is listed twice",
            ),
            (format!("{apart}{apart}"), "`scripts` is listed twice"),
            (apart.replace("file", "path"), "unknown field"),
        ] {
            let e = parse(&format!("{track}{text}")).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
    }

    #[test]
    fn the_same_capability_id_may_be_in_two_tracks() {
        let one = "[[track.capability]]\nid = \"saves\"\ntitle = \"Saves\"\n";
        let text = format!(
            "[[track]]\nid = \"engine\"\ntitle = \"Engine\"\n{one}[[track]]\nid = \"foundations\"\ntitle = \"Foundations\"\n{one}"
        );
        assert_eq!(parse(&text).unwrap().track.len(), 2);
    }

    #[test]
    fn the_tracks_of_this_repository_have_their_capabilities() {
        covers(&[ids::progress::model::TRACKS]);
        let t = parse(include_str!("../../../catalogue/tracks.toml")).unwrap();
        let counts: Vec<(&str, usize)> = t
            .track
            .iter()
            .map(|t| (t.id.as_str(), t.capability.len()))
            .collect();
        assert_eq!(counts, [("raul", 11), ("engine", 16), ("foundations", 9)]);
    }

    #[test]
    fn a_missing_tracks_file_is_named() {
        let e = load(Path::new("no/such/tracks.toml")).unwrap_err();
        assert!(
            matches!(&e, Error::Run(e) if e.starts_with("no/such/tracks.toml: ")),
            "{e}"
        );
    }

    #[test]
    fn no_tracks_are_named_as_none() {
        assert_eq!(Tracks::default().names(), "none");
    }
}
