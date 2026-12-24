// SPDX-License-Identifier: GPL-3.0-only
//! `tally site`: the files of the progress site. Everything but [`write`] works on values, so that the pages and
//! pictures are tested without a folder.

use crate::history::History;
use crate::palette::Theme;
use crate::picture::{self, Bar};
use crate::progress::{Progress, TrackRow};
use crate::trend;
use std::fs;
use std::path::Path;

/// The folder of the progress pages in the folder of the site.
pub const FOLDER: &str = "progress";

/// One file of the site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Relative to the folder of the site, with `/`.
    pub path: String,
    pub text: String,
}

fn both(out: &mut Vec<File>, name: &str, title: &str, rows: &[Bar]) {
    for theme in Theme::ALL {
        out.push(File {
            path: format!("{FOLDER}/{name}-{}.svg", theme.name()),
            text: picture::bars(theme, title, rows),
        });
    }
}

fn pictures_of_track(out: &mut Vec<File>, t: &TrackRow) {
    let bar = |name: &str, counts| Bar {
        name: name.to_string(),
        counts,
    };
    let title = format!("{}: how many features are built", t.title);
    both(out, &t.id, &title, &[bar(&t.title, t.counts)]);
    if t.capabilities.is_empty() {
        return;
    }
    let rows: Vec<Bar> = t
        .capabilities
        .iter()
        .map(|c| bar(&c.title, c.counts))
        .collect();
    let title = format!("{}: how many features of each part are built", t.title);
    both(out, &format!("{}/capabilities", t.id), &title, &rows);
    for c in &t.capabilities {
        let rows: Vec<Bar> = c
            .feature_sets
            .iter()
            .map(|s| bar(&s.title, s.counts))
            .collect();
        let title = format!("{}, {}: how many features are built", t.title, c.title);
        both(
            out,
            &format!("{}/{}/feature-sets", t.id, c.id),
            &title,
            &rows,
        );
    }
}

/// The pictures of every level, light and dark: one bar per track, a bar per capability, a bar per feature set.
#[must_use]
pub fn pictures(p: &Progress) -> Vec<File> {
    let mut out = Vec::new();
    for t in &p.tracks {
        pictures_of_track(&mut out, t);
    }
    out
}

/// The history with today in it, and the trend picture of every track that has a feature.
///
/// # Errors
/// When the history cannot be written as JSON.
pub fn over_time(p: &Progress, h: &History) -> Result<Vec<File>, String> {
    let json = serde_json::to_string(h).map_err(|e| e.to_string())?;
    let mut out = vec![File {
        path: format!("{FOLDER}/history.json"),
        text: json + "\n",
    }];
    for t in &p.tracks {
        for theme in Theme::ALL {
            let text = trend::trend(theme, t, h);
            out.extend(text.map(|text| File {
                path: format!("{FOLDER}/{}/trend-{}.svg", t.id, theme.name()),
                text,
            }));
        }
    }
    Ok(out)
}

/// Writes the files under `dir`, folders included. A file that is already there is replaced; others stay.
///
/// # Errors
/// When a folder or a file cannot be written.
pub fn write(dir: &Path, files: &[File]) -> Result<(), String> {
    for f in files {
        let path = dir.join(&f.path);
        let at = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(at)?;
        }
        fs::write(&path, &f.text).map_err(at)?;
    }
    Ok(())
}
