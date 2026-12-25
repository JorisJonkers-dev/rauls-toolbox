// SPDX-License-Identifier: GPL-3.0-only

//! The files of sounds that were read, for as long as there is room.

use std::collections::{BTreeSet, HashMap};

use bevy::asset::{Assets, Handle};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use nvengine_assets::{AssetLoader, GameFiles};

use crate::file::{Answer, Content, SoundFile, SoundFiles};

/// How much memory the files take that nobody hears at the moment, in bytes. A sound that is heard
/// again is then not read again.
pub const ROOM: usize = 64 * 1024 * 1024;

/// How many files are remembered at most, also those that are missing.
pub const MOST_FILES: usize = 2048;

/// The files that were asked for, and those that somebody waits for.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Shelf {
    files: HashMap<String, Kept>,
    wanted: BTreeSet<String>,
    /// How often something was asked for. It says what was not asked for in the longest time.
    turn: u64,
}

#[derive(Debug)]
struct Kept {
    handle: Handle<SoundFile>,
    turn: u64,
    size: usize,
}

impl Shelf {
    /// Forgets what was not asked for in the longest time, until the rest has room. What is heard goes
    /// on, because it has a copy.
    fn tidy(&mut self, room: usize, most: usize) {
        let mut size: usize = self.files.values().map(|kept| kept.size).sum();
        if size <= room && self.files.len() <= most {
            return;
        }
        let mut oldest: Vec<_> = self.files.iter().collect();
        oldest.sort_unstable_by_key(|(_, kept)| kept.turn);
        let oldest: Vec<String> = oldest.into_iter().map(|(path, _)| path.clone()).collect();
        for path in oldest {
            if size <= room && self.files.len() <= most {
                return;
            }
            size -= self.files.remove(&path).map_or(0, |kept| kept.size);
        }
    }
}

/// The shelf together with what is on it.
pub struct Reading<'a> {
    pub shelf: &'a mut Shelf,
    pub assets: &'a Assets<SoundFile>,
}

impl SoundFiles for Reading<'_> {
    fn get(&mut self, path: &str) -> Answer {
        self.shelf.turn += 1;
        let Some(kept) = self.shelf.files.get_mut(path) else {
            self.shelf.wanted.insert(path.to_owned());
            return Answer::Loading;
        };
        kept.turn = self.shelf.turn;
        match self.assets.get(&kept.handle) {
            None => Answer::Loading,
            Some(SoundFile(Content::Nothing)) => Answer::Nothing,
            Some(file) => {
                kept.size = file.size();
                Answer::Ready(file.clone())
            }
        }
    }
}

/// Has the files read that somebody waits for, on another thread.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
pub fn fetch(
    mut shelf: ResMut<'_, Shelf>,
    files: Res<'_, GameFiles>,
    mut loader: AssetLoader<'_, SoundFile>,
) {
    if files.is_changed() {
        // Another game can have another file at the same path.
        shelf.files.clear();
    }
    if shelf.wanted.is_empty() {
        return;
    }
    let turn = shelf.turn;
    for path in std::mem::take(&mut shelf.wanted) {
        let handle = loader.load(&path, ());
        let size = 0;
        shelf.files.insert(path, Kept { handle, turn, size });
    }
    shelf.tidy(ROOM, MOST_FILES);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shelf with files of these sizes, the first of which was not asked for in the longest time.
    fn shelf(sizes: &[usize]) -> Shelf {
        let mut shelf = Shelf::default();
        for (turn, size) in (0_u64..).zip(sizes) {
            let kept = Kept {
                handle: Handle::default(),
                turn,
                size: *size,
            };
            shelf.files.insert(turn.to_string(), kept);
        }
        shelf
    }

    fn left(mut shelf: Shelf, room: usize, most: usize) -> Vec<String> {
        shelf.tidy(room, most);
        let mut left: Vec<_> = shelf.files.into_keys().collect();
        left.sort_unstable();
        left
    }

    #[test]
    fn what_was_not_asked_for_in_the_longest_time_makes_room() {
        assert_eq!(left(shelf(&[4, 4, 4]), 12, 3), ["0", "1", "2"]);
        assert_eq!(left(shelf(&[4, 4, 4]), 11, 3), ["1", "2"]);
        assert_eq!(left(shelf(&[1, 1, 9]), 9, 3), ["2"]);
        assert_eq!(left(shelf(&[0, 0, 0]), 9, 2), ["1", "2"]);
    }
}
