// SPDX-License-Identifier: GPL-3.0-only

//! Messages on the player's screen.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::Change;

use crate::{ScriptEvent, Value};

/// Shows messages to the player. Nobody waits for an answer.
///
/// A message is a form of a plugin: `[documented]` by <https://geckwiki.com/index.php?title=Scripting_for_Beginners>. A
/// function whose script brings the text itself gets a method of its own together with its row.
pub trait Ui {
    /// Shows a message with these values in it to these players. Whoever shows it takes the text from the files of the
    /// player.
    fn show_message(&mut self, to: &[FormId], message: FormId, args: &[Value]);
}

/// A script showed a message.
#[derive(Debug, Clone, PartialEq)]
pub struct MessageShown {
    /// The characters of the players who see it.
    pub to: Vec<FormId>,
    /// Which one.
    pub message: FormId,
    /// The values in it.
    pub args: Vec<Value>,
}

/// Shows nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullUi;

impl Ui for NullUi {
    fn show_message(&mut self, _: &[FormId], _: FormId, _: &[Value]) {}
}

/// Keeps every message.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingUi {
    /// The messages, the oldest first.
    pub messages: Vec<MessageShown>,
}

impl Ui for RecordingUi {
    fn show_message(&mut self, to: &[FormId], message: FormId, args: &[Value]) {
        let (to, args) = (to.to_vec(), args.to_vec());
        self.messages.push(MessageShown { to, message, args });
    }
}

/// The bridge: writes a [`MessageShown`] into the event log.
///
/// All bridges of one script share its [`Change`], so what they write has the script as its origin and stands in the
/// order in which it happened.
#[derive(Clone, Copy)]
pub struct EventUi<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> EventUi<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }
}

impl<E: From<ScriptEvent>> Ui for EventUi<'_, '_, E> {
    fn show_message(&mut self, to: &[FormId], message: FormId, args: &[Value]) {
        let (to, args) = (to.to_vec(), args.to_vec());
        let shown = ScriptEvent::MessageShown(MessageShown { to, message, args });
        self.0.borrow_mut().emit(shown.into());
    }
}
