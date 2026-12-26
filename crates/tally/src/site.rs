// SPDX-License-Identifier: GPL-3.0-only
//! `tally site`: the files of the progress site: the pages, their pictures and their data. Everything but [`write`]
//! works on values. The same input gives the same bytes on every system.

use crate::history::History;
use crate::pages;
use crate::palette::Theme;
use crate::picture::{self, Bar, Card};
use crate::progress::{Progress, TrackRow};
use crate::tracks;
use crate::trend;
use std::fs;
use std::path::Path;

/// The folder of the progress pages in the folder of the site.
pub const FOLDER: &str = "progress";

/// The history in [`FOLDER`], which the next run goes on from.
pub const HISTORY: &str = "history.json";

/// One file of the site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// Relative to the folder of the site, with `/`.
    pub path: String,
    pub text: String,
}

/// The light and the dark picture that `draw` makes.
fn both(out: &mut Vec<File>, name: &str, draw: impl Fn(Theme) -> String) {
    for theme in Theme::ALL {
        out.push(File {
            path: format!("{FOLDER}/{name}-{}.svg", theme.name()),
            text: draw(theme),
        });
    }
}

fn pictures_of_track(out: &mut Vec<File>, t: &TrackRow) {
    let bar = |name: &str, counts| Bar {
        name: name.to_string(),
        counts,
    };
    let title = format!("{}: how many features are built", t.title);
    let card = Card {
        name: t.title.clone(),
        summary: t.summary.clone(),
        counts: t.counts,
    };
    both(out, &t.id, |theme| picture::card(theme, &title, &card));
    if t.capabilities.is_empty() {
        return;
    }
    let rows: Vec<Bar> = t
        .capabilities
        .iter()
        .map(|c| bar(&c.title, c.counts))
        .collect();
    let title = format!("{}: how many features of each part are built", t.title);
    both(out, &format!("{}/capabilities", t.id), |theme| {
        picture::bars(theme, &title, &rows)
    });
    for c in &t.capabilities {
        let rows: Vec<Bar> = c
            .feature_sets
            .iter()
            .map(|s| bar(&s.title, s.counts))
            .collect();
        let title = format!("{}, {}: how many features are built", t.title, c.title);
        both(out, &format!("{}/{}/feature-sets", t.id, c.id), |theme| {
            picture::bars(theme, &title, &rows)
        });
    }
}

/// The card of counts apart, for a page elsewhere. The bars of their parts are on their page.
fn picture_of_apart(out: &mut Vec<File>, t: &TrackRow) {
    let title = format!("{}: how many are built", t.title);
    let card = Card {
        name: t.title.clone(),
        summary: t.summary.clone(),
        counts: t.counts,
    };
    both(out, &t.id, |theme| picture::card(theme, &title, &card));
}

/// The pictures of every level, light and dark: a card per track, a bar per capability, a bar per feature set, and the
/// card of counts apart.
fn pictures(p: &Progress) -> Vec<File> {
    let mut out = Vec::new();
    for t in &p.tracks {
        pictures_of_track(&mut out, t);
    }
    for t in &p.apart {
        picture_of_apart(&mut out, t);
    }
    out
}

/// The history with today in it, and the trend picture of every track that has a feature.
///
/// # Errors
/// When the history cannot be written as JSON.
fn over_time(p: &Progress, h: &History) -> Result<Vec<File>, String> {
    let json = serde_json::to_string(h).map_err(|e| e.to_string())?;
    let mut out = vec![File {
        path: format!("{FOLDER}/{HISTORY}"),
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

/// Every file of the site.
///
/// # Errors
/// When the data cannot be written as JSON.
pub fn files(p: &Progress, h: &History) -> Result<Vec<File>, String> {
    let json = serde_json::to_string(p).map_err(|e| e.to_string())?;
    let file = |path: &str, text| File {
        path: format!("{FOLDER}/{path}"),
        text,
    };
    let mut out = vec![
        file("progress.json", json + "\n"),
        file("style.css", pages::style()),
        file("index.html", pages::index(p)),
        file(
            &format!("{}/index.html", tracks::RESERVED),
            pages::tooling(p),
        ),
    ];
    for t in &p.tracks {
        let over_time = trend::trend(Theme::Light, t, h).is_some();
        out.push(file(
            &format!("{}/index.html", t.id),
            pages::track(p, t, over_time),
        ));
        for c in &t.capabilities {
            out.push(file(
                &format!("{}/{}/index.html", t.id, c.id),
                pages::capability(p, t, c),
            ));
        }
    }
    for t in &p.apart {
        out.push(file(&format!("{}/index.html", t.id), pages::apart(p, t)));
    }
    out.append(&mut pictures(p));
    out.append(&mut over_time(p, h)?);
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
