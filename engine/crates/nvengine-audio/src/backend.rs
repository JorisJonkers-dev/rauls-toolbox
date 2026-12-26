// SPDX-License-Identifier: GPL-3.0-only

//! What plays the sounds that are heard.

use std::fmt;
use std::time::Duration;

use bevy::ecs::resource::Resource;
use bevy::math::{Quat, Vec3};

use crate::file::SoundFile;

/// One sound that was asked for. No two have the same number, and a later one has a higher number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VoiceId(pub u64);

/// How a sound is heard in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceState {
    /// How loud it is, from 0 to 1, with everything in it: the sound itself, the distance and the
    /// volumes of the player.
    pub loudness: f32,
    /// Where it comes from, for left and right only. Without a place it is the same on both sides. A
    /// sound either has a place all the time or never.
    pub place: Option<Vec3>,
    /// Whether it stands still.
    pub paused: bool,
}

/// Where the sounds are heard from, with the axes and the unit of `nvengine_world::axes`.
///
/// As a resource it is where the next frame is heard from.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub struct Ear {
    /// Where it is.
    pub place: Vec3,
    /// How it is turned. Without a turn it listens along -Z, and up is Y.
    pub rotation: Quat,
}

/// Something that plays sounds, such as an audio library.
///
/// It exists so that the rest of the engine knows no audio library and no test needs a sound device.
/// A backend decides nothing: which sounds are heard and how loud they are is worked out in
/// [`Sounds`](crate::Sounds). It never waits, because it is called in a frame.
pub trait SoundBackend: Send + Sync + 'static {
    /// Begins a sound. It plays to its end once, or again and again when it `repeats`.
    ///
    /// # Errors
    ///
    /// Returns why the sound cannot be played, for the run log. Then there is no voice. One that repeats is asked for
    /// again in the next frame.
    fn start(
        &mut self,
        voice: VoiceId,
        file: &SoundFile,
        state: VoiceState,
        repeats: bool,
    ) -> Result<(), String>;

    /// Changes how a sound is heard. It is called only when something is other than before.
    fn change(&mut self, voice: VoiceId, state: VoiceState);

    /// Ends a sound before its end.
    fn stop(&mut self, voice: VoiceId);

    /// The sounds that came to their end since it was last asked, each once. One that was stopped is
    /// not among them.
    fn ended(&mut self) -> Vec<VoiceId>;

    /// How far a sound got, when it plays: which moment of it is heard next. It stands still where the sound does.
    fn position(&self, voice: VoiceId) -> Option<Duration>;

    /// Moves the ear.
    fn listen(&mut self, ear: Ear);
}

/// The backend that is switched on. There is none at first, and then nothing is heard.
#[derive(Resource, Default)]
// state: presentation
pub struct Speaker {
    backend: Option<Box<dyn SoundBackend>>,
    /// Whether the backend was just switched on and plays nothing yet.
    new: bool,
}

impl fmt::Debug for Speaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Speaker")
            .field("on", &self.backend.is_some())
            .finish_non_exhaustive()
    }
}

impl Speaker {
    /// Switches a backend on, in the place of the one before. Sounds that repeat begin again in it,
    /// and those that are heard once are over.
    pub fn switch_to(&mut self, backend: impl SoundBackend) {
        self.backend = Some(Box::new(backend));
        self.new = true;
    }

    /// Whether there is a backend.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.backend.is_some()
    }

    /// The backend, and whether it is another one than in the last frame.
    pub(crate) fn backend(&mut self) -> (Option<&mut dyn SoundBackend>, bool) {
        let new = std::mem::take(&mut self.new);
        (self.backend.as_deref_mut().map(|one| one as _), new)
    }
}
