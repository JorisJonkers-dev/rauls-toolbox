// SPDX-License-Identifier: GPL-3.0-only

//! What the mouse does.

use super::open::Open;
use super::{UiHost, at_step};
use crate::parts::Kind;
use crate::places::Rect;

impl UiHost {
    /// The mouse is at this point now. What can be used there gets the focus, or the slider that it
    /// holds follows it.
    pub fn point(&mut self, at: [f32; 2]) {
        if self.held.is_some() {
            return self.pull(at[0]);
        }
        if self.takes_letters() {
            return;
        }
        let places = std::mem::take(&mut self.places);
        if let Some(open) = self.front_mut()
            && let Some(part) = places.at(&open.tree, at)
            && open.focus.replace(part) != Some(part)
        {
            self.changed = true;
        }
        self.places = places;
    }

    /// The button of the mouse goes down at this point. Beside the field in which the player writes it
    /// ends the writing, and the text stays.
    pub fn press(&mut self, at: [f32; 2]) {
        if self.takes_letters() {
            let hit = |open: &Open| self.places.at(&open.tree, at) == open.focus;
            if self.front().is_some_and(hit) {
                return;
            }
            self.keep();
        }
        self.point(at);
        let Some(open) = self.front() else { return };
        let Some(part) = self.places.at(&open.tree, at) else {
            return;
        };
        let part = &open.tree.parts()[part];
        if part.locked {
            return;
        }
        let before = self.places.before.get(&part.id);
        if let Kind::Choice {
            options, chosen, ..
        } = &part.kind
            && before.is_some_and(|arrow| arrow.has(at))
        {
            if let Some(option) = chosen.checked_sub(1).and_then(|before| options.get(before)) {
                let option = option.clone();
                self.change(option.into());
            }
        } else if matches!(part.kind, Kind::Slider { .. }) {
            // Beside the line it only gets the focus. The knob is wider than an end of the line.
            let line = self.places.lines.get(&part.id);
            let room = self
                .places
                .parts
                .get(&part.id)
                .map(|rect| rect.height / 2.0);
            let is_on =
                |line: &Rect, room: f32| (line.left - room..=line.right() + room).contains(&at[0]);
            if line.zip(room).is_some_and(|(line, room)| is_on(line, room)) {
                self.held = Some(part.id.clone());
                self.pull(at[0]);
            }
        } else {
            self.activate();
        }
    }

    /// The button of the mouse goes up.
    pub fn release(&mut self) {
        self.held = None;
    }

    /// Whether the mouse holds a slider.
    #[must_use]
    pub const fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Moves the slider that the mouse holds.
    fn pull(&mut self, to: f32) {
        let line = self.held.as_ref().and_then(|id| self.places.lines.get(id));
        let (
            Some(line),
            Some(Kind::Slider {
                least, most, step, ..
            }),
        ) = (line, self.focus_kind())
        else {
            return;
        };
        if self.focus() != self.held.as_ref() || line.width <= 0.0 {
            return;
        }
        let range = [*least, *most, *step].map(i128::from);
        let part = f64::from(((to - line.left) / line.width).clamp(0.0, 1.0));
        let value = at_step(steps_at(part, range), range);
        self.change(value.into());
    }

    /// The wheel of the mouse turned at this point, so the innermost list there that can goes down this far.
    pub fn wheel(&mut self, at: [f32; 2], down: f32) {
        let Some(open) = self.front() else { return };
        for list in self.places.lists_at(&open.tree, at) {
            self.reveal = false;
            // One that is at its end leaves the way to the one around it.
            if self.scroll(list, down) {
                return;
            }
        }
    }
}

/// How many steps from the least value lie at this part of the line. The last step can be a short one.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a mouse is not that exact"
)]
fn steps_at(part: f64, [least, most, step]: [i128; 3]) -> i128 {
    if part >= 1.0 {
        return i128::MAX;
    }
    ((most - least) as f64 * part / step as f64).round() as i128
}
