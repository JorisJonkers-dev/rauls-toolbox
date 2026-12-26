// SPDX-License-Identifier: GPL-3.0-only

//! What somebody asks to hear.

use std::sync::Arc;

use bevy::math::Vec3;
use nvdata_resolve::FormId;

use crate::falloff::Falloff;

/// One sound that is to be heard. It is plain data: whoever asks knows nothing of files that are
/// read, of voices or of a sound device.
///
/// A sound lasts as long as its file, or with [`repeats`](Self::repeats) until somebody stops it or
/// its place is gone.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundRequest {
    /// Which sound: the path of its file in the game, such as `sound/door.wav`.
    pub file: Arc<str>,
    /// Where it comes from.
    pub place: Place,
    /// How loud it is when nothing takes anything off, from 0 for silence up to 1 for the file as it
    /// is. A number outside of that counts as the end that is nearer.
    pub loudness: f32,
    /// What it gets quieter with. It counts only for a sound that has a place.
    pub falloff: Falloff,
    /// What kind of sound it is.
    pub group: Group,
    /// Which sound of a group is heard when there are too many: the one with the higher number.
    pub importance: i32,
    /// Whether it begins again at its end.
    pub repeats: bool,
}

impl SoundRequest {
    /// A sound that is heard once and everywhere, as loud as its file.
    #[must_use]
    pub fn new(file: impl Into<Arc<str>>, group: Group) -> Self {
        Self {
            file: file.into(),
            place: Place::Everywhere,
            loudness: 1.0,
            falloff: Falloff::default(),
            group,
            importance: 0,
            repeats: false,
        }
    }
}

/// Where a sound comes from. Places have the axes and the unit of `nvengine_world::axes`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// From nowhere: it is as loud everywhere.
    Everywhere,
    /// From this place, for as long as it lasts.
    At(Vec3),
    /// From wherever this placed reference stands. When the reference is gone, a sound that repeats
    /// stops, and one that is heard once ends where it was.
    On(FormId),
}

/// What kind of sound it is. A group has a volume of its own and a number of voices that no other
/// group can take. [`Group::rules`] has a line for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// Menus and messages.
    Interface,
    /// The sound of a film.
    Films,
    /// Music.
    Music,
    /// What somebody says.
    Voices,
    /// Everything else in the world.
    Effects,
}

/// What a [`Group`] is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupRules {
    /// How many sounds of the group are heard at once at most.
    pub voices: usize,
    /// Whether its sounds stand still while the game is paused.
    pub pauses: bool,
    /// Whether its sounds go on when a game ends or another one is loaded.
    pub outlives_the_game: bool,
}

/// How many sounds are heard at once in all groups together. It is less than the sum of the groups,
/// so many effects make room for the others.
pub const MOST_VOICES: usize = 56;

impl Group {
    /// Every group. When there are too many sounds in all, those of an earlier one go first.
    pub const ALL: [Self; 5] = [
        Self::Interface,
        Self::Films,
        Self::Music,
        Self::Voices,
        Self::Effects,
    ];

    /// What it is allowed. All of these numbers are a choice of this engine and say nothing about a
    /// game.
    #[must_use]
    pub const fn rules(self) -> GroupRules {
        let (voices, pauses, outlives_the_game) = match self {
            Self::Interface => (8, false, true),
            // One that ends and the next one.
            Self::Films => (2, false, true),
            Self::Music => (4, false, false),
            Self::Voices => (8, true, false),
            Self::Effects => (48, true, false),
        };
        GroupRules {
            voices,
            pauses,
            outlives_the_game,
        }
    }

    /// Its place in [`Group::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_is_in_the_list_at_its_index() {
        for (at, group) in Group::ALL.into_iter().enumerate() {
            assert_eq!(group.index(), at);
            assert!(group.rules().voices < MOST_VOICES);
        }
    }
}
