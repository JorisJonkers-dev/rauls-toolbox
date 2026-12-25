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
    /// What `turn` was when room was made last. What was asked for since then is wanted now.
    tidied: u64,
}

#[derive(Debug)]
struct Kept {
    handle: Handle<SoundFile>,
    turn: u64,
    /// How much memory it takes. Nothing while it is being read.
    size: Option<usize>,
}

impl Shelf {
    /// Finds out how much memory the files take that were read since the last time.
    fn weigh(&mut self, assets: &Assets<SoundFile>) {
        for kept in self.files.values_mut().filter(|kept| kept.size.is_none()) {
            kept.size = assets.get(&kept.handle).map(SoundFile::size);
        }
    }

    /// Forgets what was not asked for in the longest time, until the rest has room. What is heard goes
    /// on, because it has a copy. What was asked for since the last time stays, whatever its size:
    /// somebody waits for it, and it would be read again at once.
    fn tidy(&mut self, room: usize, most: usize) {
        let tidied = std::mem::replace(&mut self.tidied, self.turn);
        let sizes = self.files.values().filter_map(|kept| kept.size);
        let mut size: usize = sizes.sum();
        if size <= room && self.files.len() <= most {
            return;
        }
        let mut oldest: Vec<_> = self.files.iter().collect();
        oldest.retain(|(_, kept)| kept.turn <= tidied);
        oldest.sort_unstable_by_key(|(_, kept)| kept.turn);
        let oldest: Vec<String> = oldest.into_iter().map(|(path, _)| path.clone()).collect();
        for path in oldest {
            if size <= room && self.files.len() <= most {
                return;
            }
            let gone = self.files.remove(&path).and_then(|kept| kept.size);
            size -= gone.unwrap_or_default();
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
            Some(file) => Answer::Ready(file.clone()),
        }
    }
}

/// Forgets the files for which there is no room. How large a file is comes out when it was read, and
/// nobody has to ask for another one after that, so there is a look at it in every frame.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
pub fn make_room(mut shelf: ResMut<'_, Shelf>, assets: Res<'_, Assets<SoundFile>>) {
    if assets.is_changed() {
        shelf.weigh(&assets);
    }
    shelf.tidy(ROOM, MOST_FILES);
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
    let turn = shelf.turn;
    for path in std::mem::take(&mut shelf.wanted) {
        let handle = loader.load(&path, ());
        let size = None;
        shelf.files.insert(path, Kept { handle, turn, size });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// A shelf with files of these sizes, the first of which was not asked for in the longest time. None
    /// was asked for in this frame.
    fn shelf(sizes: &[usize]) -> Shelf {
        let turn = sizes.len() as u64;
        let mut shelf = Shelf {
            turn,
            tidied: turn,
            ..Shelf::default()
        };
        for (turn, size) in (0_u64..).zip(sizes) {
            let kept = Kept {
                handle: Handle::default(),
                turn,
                size: Some(*size),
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

    #[test]
    fn what_somebody_waits_for_stays_until_he_has_it() {
        let mut shelf = shelf(&[9, 9]);
        shelf.tidied = 0;
        shelf.turn = 1;
        shelf.tidy(8, 9);
        assert_eq!(shelf.files.into_keys().collect::<Vec<_>>(), ["1"]);
    }

    #[test]
    fn a_file_that_was_read_makes_room_although_nobody_asks_for_another() {
        let mut assets = Assets::<SoundFile>::default();
        let mut shelf = shelf(&[1, 1]);
        let bytes: Arc<[u8]> = vec![0; 9].into();
        let long = SoundFile(Content::Long {
            rate: 1000,
            length: 9,
            bytes,
        });
        let kept = Kept {
            handle: assets.add(long),
            turn: 2,
            size: None,
        };
        shelf.files.insert("long".to_owned(), kept);
        shelf.tidy(9, 9);
        assert_eq!(shelf.files.len(), 3);
        shelf.weigh(&assets);
        shelf.tidy(9, 9);
        assert_eq!(shelf.files.into_keys().collect::<Vec<_>>(), ["long"]);
    }
}
