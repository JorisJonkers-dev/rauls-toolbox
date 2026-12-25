// SPDX-License-Identifier: GPL-3.0-only

//! Sounds that the player hears.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::Change;

use crate::ScriptEvent;

/// Plays sounds that end by themselves. Nobody waits for the end.
///
/// That a sound is a form is a `[hypothesis]`: no row of the catalogue takes one yet. A sound that lasts, such as that
/// of a radio, is state of the simulation and does not go through here.
pub trait Sound {
    /// Plays a sound where this reference stands, or everywhere when there is none.
    fn play(&mut self, sound: FormId, at: Option<FormId>);
}

/// A script played a sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundPlayed {
    /// Which one.
    pub sound: FormId,
    /// The reference that it comes from. Without one it is heard everywhere.
    pub at: Option<FormId>,
}

/// Plays nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullSound;

impl Sound for NullSound {
    fn play(&mut self, _: FormId, _: Option<FormId>) {}
}

/// Keeps every sound.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RecordingSound {
    /// The sounds, the oldest first.
    pub sounds: Vec<SoundPlayed>,
}

impl Sound for RecordingSound {
    fn play(&mut self, sound: FormId, at: Option<FormId>) {
        self.sounds.push(SoundPlayed { sound, at });
    }
}

/// The bridge: writes a [`SoundPlayed`] into the event log, like [`EventUi`](crate::capabilities::EventUi).
#[derive(Clone, Copy)]
pub struct EventSound<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> EventSound<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }
}

impl<E: From<ScriptEvent>> Sound for EventSound<'_, '_, E> {
    fn play(&mut self, sound: FormId, at: Option<FormId>) {
        let played = ScriptEvent::SoundPlayed(SoundPlayed { sound, at });
        self.0.borrow_mut().emit(played.into());
    }
}
