// SPDX-License-Identifier: GPL-3.0-only

//! Writing into a field, with a keyboard or with the one on the screen.

use super::UiHost;
use super::open::Open;
use crate::keyboard::{self, Key};
use crate::model::{Owner, UiAction};
use crate::parts::Kind;
use crate::tree::{Limits, UiTree};

impl UiHost {
    /// Writes letters into the field that is written in, as many as fit.
    pub fn write(&mut self, letters: &str) {
        let Some(open) = self.open.last() else { return };
        let field = open.focus.map(|part| &open.tree.parts()[part].kind);
        let (Some(writing), Some(Kind::Field { most, .. })) = (&mut self.writing, field) else {
            return;
        };
        let room = most.saturating_sub(writing.text.chars().count());
        let letters = letters.chars().filter(|letter| !letter.is_control());
        writing.text.extend(letters.take(room));
        self.written();
    }

    /// Takes away the last letter that was written.
    pub fn erase(&mut self) {
        if let Some(writing) = &mut self.writing {
            writing.text.pop();
            self.written();
        }
    }

    fn written(&mut self) {
        self.changed = true;
        if self
            .writing
            .as_ref()
            .is_some_and(|writing| writing.keys.is_some())
        {
            self.show_keys();
        }
    }

    /// Keeps what was written.
    pub(super) fn keep(&mut self) {
        if let Some(writing) = self.writing.take() {
            self.change(writing.text.into());
            self.touch();
        }
    }

    pub(super) fn press_key(&mut self, action: &UiAction) {
        match keyboard::pressed(action) {
            Some(Key::Letter(letter)) => {
                self.write(&letter);
                self.capitals(false);
            }
            Some(Key::Shift) => {
                let capitals = self
                    .writing
                    .as_ref()
                    .is_some_and(|writing| writing.capitals);
                self.capitals(!capitals);
            }
            Some(Key::Erase) => self.erase(),
            Some(Key::Done) => self.keep(),
            Some(Key::Cancel) => self.back(),
            None => {}
        }
    }

    fn capitals(&mut self, capitals: bool) {
        if let Some(writing) = &mut self.writing
            && std::mem::replace(&mut writing.capitals, capitals) != capitals
        {
            self.show_keys();
        }
    }

    /// Shows the keyboard on the screen, with what is written now.
    pub(super) fn show_keys(&mut self) {
        let Some(label) = self.open.last().and_then(|open| {
            let part = &open.tree.parts()[open.focus?];
            Some(part.kind.text().to_owned())
        }) else {
            return;
        };
        let Some(writing) = &mut self.writing else {
            return;
        };
        let model = keyboard::menu(self.texts, &label, &writing.text, writing.capitals);
        let checked = UiTree::check(&model, &Limits::OF_THE_ENGINE);
        if let (Some(keys), Ok(tree)) = (&mut writing.keys, checked) {
            keys.becomes(model, tree.into());
        } else if let Ok(mut keys) = Open::new(Owner::Engine, model, self.number) {
            self.number += 1;
            keys.focus = keys.tree.find(&keyboard::FIRST.into());
            writing.keys = Some(Box::new(keys));
        }
        self.touch();
    }
}
