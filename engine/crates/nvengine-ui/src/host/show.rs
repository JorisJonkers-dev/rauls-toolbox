// SPDX-License-Identifier: GPL-3.0-only

//! Showing what is open, and scrolling to what has the focus.

use super::{Drawn, UiHost};
use crate::model::Owner;
use crate::parts::Kind;
use crate::places::{Direction, Places, Scroll, usable};
use crate::renderer::{Shown, UiRenderer};
use crate::theme::Theme;
use crate::tree::UiTree;

impl UiHost {
    /// Shows what changed since the last call, and hears from the renderer where the parts are. Call it
    /// once in every frame.
    pub fn show(&mut self, on: &mut impl UiRenderer, theme: &Theme) {
        // A renderer that knows at once where the parts are gets a second look, because the part with
        // the focus may have to come into view.
        for _ in 0..2 {
            let now = Drawn {
                menu: self.front().map(|open| open.number),
                theme: *theme,
                screen: on.screen(),
            };
            if self.drawn.is_none_or(|drawn| drawn.menu != now.menu) {
                self.places = Places::new();
            } else {
                // They are told only when something moved, and the focus moves without that.
                if let Some(places) = on.places() {
                    self.hear(places);
                }
                self.show_focus();
            }
            if !self.changed && self.drawn == Some(now) {
                return;
            }
            self.changed = false;
            self.drawn = Some(now);
            self.arrange(theme, now.screen);
            on.draw(self.shown().as_ref(), theme);
        }
    }

    /// What is on the screen now.
    #[must_use]
    pub fn shown(&self) -> Option<Shown<'_>> {
        let open = self.front()?;
        let writing = self
            .writing
            .as_ref()
            .filter(|writing| writing.keys.is_none());
        let of_mod = self.top().and_then(|(owner, _)| match owner {
            Owner::Mod(id) => Some(id.as_str()),
            Owner::Engine => None,
        });
        Some(Shown {
            tree: &open.tree,
            // What was asked for the last picture says nothing about what changed since then.
            arrangement: self.face.on_top.as_ref().filter(|_| !self.changed),
            below: if self.changed { &[] } else { &self.face.below },
            of_mod,
            focus: open.focus,
            writing: writing.map(|writing| writing.text.as_str()),
            scroll: &open.scroll,
            texts: self.texts,
            keys: &self.keys,
        })
    }

    /// Takes where the parts are. They were drawn with the lists as far down as they were then.
    fn hear(&mut self, places: Places) {
        let Some(open) = self.front() else { return };
        let tree = open.tree.clone();
        let wanted = open.scroll.clone();
        self.places = places;
        let is_list = |part: &usize| {
            matches!(
                tree.parts()[*part].kind,
                Kind::List { .. } | Kind::Tabs { .. }
            )
        };
        let lists: Vec<_> = (0..tree.parts().len()).filter(is_list).collect();
        for &list in &lists {
            let id = &tree.parts()[list].id;
            let drawn = self.places.scroll.get(id).copied().unwrap_or_default();
            let wanted = wanted.get(id).copied().unwrap_or_default().down;
            self.places.shift(&tree, list, drawn - wanted);
            self.places.scroll.insert(id.clone(), wanted);
        }
        self.show_focus();
        // What scrolls gets a mark at its side, and then some of it can be longer than it was.
        self.reveal &= self.changed;
        for list in lists {
            // What is in it may be less than before.
            self.scroll(list, 0.0);
        }
    }

    /// Scrolls the lists around the part with the focus so that it is seen, when the player went there.
    /// That is done again when the places are heard, because those of now can be from before a change.
    fn show_focus(&mut self) {
        if !self.reveal {
            return;
        }
        let Some(open) = self.front() else { return };
        let Some(focus) = open.focus else { return };
        let tree = open.tree.clone();
        for list in tree.scrolled_by(focus) {
            let place = |part: usize| self.places.parts.get(&tree.parts()[part].id);
            let (Some(view), Some(rect)) = (place(list), place(focus)) else {
                continue;
            };
            let scrolls = |part: usize| tree.scrolled_by(part).any(|one| one == list);
            let mut inside = usable(&tree).filter(|&part| scrolls(part));
            let below = rect.bottom() - view.bottom();
            let by = if inside.next() == Some(focus) {
                // What stands above the first one is its heading, so as much of it is seen as there is
                // room for.
                below
            } else {
                below.max(0.0)
            };
            // Of a part that is higher than the list the upper end is seen.
            self.scroll(list, by.min(rect.top - view.top));
        }
    }

    /// Whether more of the part with the focus lies in this direction than is seen of its list: it is out of
    /// view, or it is higher than the list.
    pub(super) fn is_beyond(&self, focus: usize, direction: Direction) -> bool {
        let Some(open) = self.front() else {
            return false;
        };
        let tree = &open.tree;
        let place = |part: usize| self.places.parts.get(&tree.parts()[part].id);
        let list = list_around(tree, focus).and_then(place);
        let (Some(view), Some(rect)) = (list, place(focus)) else {
            return false;
        };
        (self.places.is_hidden(tree, focus) || rect.height > view.height)
            && match direction {
                Direction::Up => rect.top < view.top,
                Direction::Down => rect.bottom() > view.bottom(),
                Direction::Left | Direction::Right => false,
            }
    }

    /// Whether both parts scroll with the same list.
    pub(super) fn is_in_list_of(&self, part: usize, other: usize) -> bool {
        self.front()
            .is_some_and(|open| list_around(&open.tree, part) == list_around(&open.tree, other))
    }

    /// Moves the list around the part with the focus up or down by half of what is seen of it, and says
    /// whether it moved. So a text for which there is no room beside the parts that can be used is read
    /// with the directions alone.
    pub(super) fn read_on(&mut self, focus: usize, direction: Direction) -> bool {
        let half = match direction {
            Direction::Up => -0.5,
            Direction::Down => 0.5,
            Direction::Left | Direction::Right => return false,
        };
        let Some(open) = self.front() else {
            return false;
        };
        // The player went to a part and does not see it yet, so that comes first.
        let is_seen = self.places.is_seen(&open.tree, focus);
        let list = list_around(&open.tree, focus).filter(|_| is_seen || !self.reveal);
        let Some(list) = list else { return false };
        let id = open.tree.parts()[list].id.clone();
        let Some(view) = self.places.parts.get(&id).map(|view| view.height) else {
            return false;
        };
        let down = |host: &Self| {
            let scroll = host.front().and_then(|open| open.scroll.get(&id));
            scroll.map_or(0.0, |scroll| scroll.down)
        };
        let before = down(self);
        self.scroll(list, half * view);
        // Less than that is only how the parts fall on whole pixels.
        let moved = (down(self) - before).abs() > 0.5;
        if moved {
            self.reveal = false;
        }
        moved
    }

    /// Scrolls a list down, as far as it goes, and says whether that was anywhere.
    pub(super) fn scroll(&mut self, list: usize, down: f32) -> bool {
        let far = |host: &Self| {
            let open = host.front()?;
            let scroll = open.scroll.get(&open.tree.parts()[list].id);
            Some(scroll.map_or(0.0, |scroll| scroll.down))
        };
        let before = far(self);
        let places = std::mem::take(&mut self.places);
        self.places = self.scrolled(places, list, down);
        far(self) != before
    }

    fn scrolled(&mut self, mut places: Places, list: usize, down: f32) -> Places {
        let Some(open) = self.front_mut() else {
            return places;
        };
        let id = open.tree.parts()[list].id.clone();
        let Some(view) = places.parts.get(&id).copied() else {
            return places;
        };
        let before = open.scroll.get(&id).copied();
        let now = before.unwrap_or_default().down;
        let inside = open.tree.moved_by(list);
        let inside = inside.filter_map(|part| places.parts.get(&open.tree.parts()[part].id));
        let end = inside.map(|rect| rect.bottom() + now).fold(0.0, f32::max);
        let all = (end - view.top).max(view.height);
        let to = (now + down).clamp(0.0, all - view.height);
        let new = Scroll {
            down: to,
            view: view.height,
            all,
        };
        places.shift(&open.tree, list, now - to);
        let differs = |old: Scroll| {
            let by = [old.down - to, old.view - new.view, old.all - all];
            by.iter().any(|by| by.abs() > 0.01)
        };
        if before.is_none_or(differs) {
            open.scroll.insert(id, new);
            self.changed = true;
        }
        places
    }
}

/// The nearest list around a part.
fn list_around(tree: &UiTree, part: usize) -> Option<usize> {
    tree.scrolled_by(part).next()
}
