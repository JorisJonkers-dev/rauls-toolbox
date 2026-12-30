// SPDX-License-Identifier: GPL-3.0-only

//! The text file in which a mod names its pieces.

use super::{Goes, MENUS, path_in};

/// How long a list may be. The longest one that was read has 18 KB.
const MOST_BYTES: usize = 1 << 20;

/// A piece as a list names it.
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub(super) struct Named<'t> {
    pub file: &'t str,
    pub into: Goes,
    pub tile: Option<&'t str>,
    /// The line under it. Nothing: there is none, or it is the next piece already.
    pub condition: Option<&'t str>,
}

/// Reads a list `[observed]` (C69): a line with the piece, the menu and perhaps a tile, and under it the condition. Empty
/// lines and those that begin with a semicolon say nothing, and neither does a line that belongs to no piece.
pub(super) fn read(text: &str) -> Vec<Named<'_>> {
    let end = (0..=text.len().min(MOST_BYTES)).rev();
    let end = end.into_iter().find(|end| text.is_char_boundary(*end));
    let text = &text[..end.unwrap_or(0)];
    let mut all: Vec<Named<'_>> = Vec::new();
    let mut is_open = false;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(named) = piece(line) {
            all.push(named);
            is_open = true;
        } else if let Some(last) = all.last_mut().filter(|_| is_open) {
            last.condition = Some(line);
            is_open = false;
        }
    }
    all
}

/// A line that names a piece. The list that comes with the organizer itself writes one colon and not two, so a file name ends
/// at the first one either way.
fn piece(line: &str) -> Option<Named<'_>> {
    let mut words = line.split(':').map(str::trim);
    let mut words = words.by_ref().filter(|word| !word.is_empty());
    let (file, into, tile) = (words.next()?, words.next()?, words.next());
    // A condition can have a colon in the name of a plugin. No name of a piece begins as a condition does.
    if file.starts_with(['#', '?', '!']) || words.next().is_some() {
        return None;
    }
    let into = into.strip_prefix('@').map_or_else(
        || Goes::Menu(into.to_lowercase()),
        |file| Goes::File(path_in(MENUS, file)),
    );
    Some(Named {
        file,
        into,
        tile,
        condition: None,
    })
}
