// SPDX-License-Identifier: GPL-3.0-only

//! Where the wrist computer stands when the player has no menu file for it, and how it looks: like the settings, with the names of
//! the pages at the top, the rows on the left, and what there is to say about the row with the focus on the right.
//!
//! That the list stands at the left and the picture with its figures at the right is as in the original: claims C16 and C23 of
//! `specs/menus/wrist-computer.md`. Everything else is ours.

use crate::arrange::{
    Around, Arrangement, Asked, Decor, Drawn, Dress, Letters, Picture, Placed, Side, Source,
};
use crate::looks::drawn as px;
use crate::model::NodeId;
use crate::parts::Kind;
use crate::places::Rect;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::tree::Part;

/// How high the letters of the title are, and the name of a page.
const TITLE: f32 = 88.0;
const NAME: f32 = 62.0;
/// How wide one of the figures at the upper end is, and one of the sections at the lower end.
const CARD: f32 = 190.0;
const SECTION: f32 = 150.0;
/// How large the picture beside the list is at most.
const PICTURE: f32 = 380.0;

/// Puts everything where it stands.
pub fn stand_in(menu: &Asked<'_>) -> Arrangement {
    let page = Page::of(menu);
    let mut all = page.arrangement();
    all.around = Around::Backdrop;
    let keys = menu.keys;
    all.decor.extend([
        modern::veil_of_a_page(menu),
        modern::hints(
            menu,
            &[
                (&[&keys.back], menu.texts.key_to_the_game),
                (&[&keys.confirm], menu.texts.key_choose),
                (
                    &[&keys.previous, &keys.next],
                    menu.texts.wrist.key_other_page,
                ),
            ],
        ),
    ]);
    let mut on = On {
        menu,
        page,
        left: page.side - modern::INSIDE,
        all: &mut all,
    };
    on.head();
    on.pages();
    on.beside();
    on.sections();
    all
}

/// Whether a part is the list of the objectives of a quest. Its id names the quest, because the place in a list is
/// kept by the id of the list.
fn is_objectives(id: &NodeId) -> bool {
    id.as_str().starts_with("list objectives")
}

/// The paper on which it is drawn.
struct On<'a, 'b> {
    menu: &'a Asked<'b>,
    page: Page,
    /// Where the rows begin.
    left: f32,
    all: &'a mut Arrangement,
}

impl On<'_, '_> {
    fn part(&self, id: &str) -> Option<&Part> {
        let at = self.menu.tree.find(&id.into())?;
        Some(&self.menu.tree.parts()[at])
    }

    fn inside(&self, id: &str) -> Vec<Part> {
        let parts = self.menu.tree.parts();
        let children = self.part(id).map(|part| &part.children[..]);
        let children = children.unwrap_or_default().iter();
        children.map(|child| parts[*child].clone()).collect()
    }

    /// The list of the objectives of a quest, when the page has one.
    fn objectives(&self) -> Option<&Part> {
        self.menu
            .tree
            .parts()
            .iter()
            .find(|part| is_objectives(&part.id))
    }

    fn put(&mut self, part: &Part, rect: Rect, letters: Letters) {
        self.all
            .placed
            .insert(part.id.clone(), Placed::at(rect).with(letters));
    }

    fn words(&mut self, rect: Rect, text: &str, letters: Letters) {
        let words = Drawn::Words(text.to_owned(), letters);
        self.all.decor.push(Decor::among(rect, words));
    }

    /// The upper end of the names of the pages, and of the rows below them.
    fn top(&self) -> f32 {
        let low = self.page.low;
        72.0 * low * low + TITLE * low + 4.0
    }

    /// Where the rows and what is beside them end.
    fn end(&self) -> f32 {
        self.page.foot() - 60.0
    }

    /// How wide the rows are. What is beside them has the rest, when that is enough.
    fn rows(&self) -> (f32, Option<f32>) {
        let room = self.page.wide - self.page.side - self.left;
        if room > 900.0 {
            let rows = 0.52 * room;
            (rows, Some(room - rows - 60.0))
        } else {
            (room, None)
        }
    }

    /// The title, and at the right of it the figures that the player always sees.
    fn head(&mut self) {
        let (theme, page) = (self.menu.theme, self.page);
        let size = TITLE * page.low;
        let top = 72.0 * page.low * page.low;
        if let Some(title) = self.part("title").cloned() {
            let rect = Page::at(page.side, top, 0.32 * page.wide, 0.95 * size);
            self.put(&title, rect, modern::title(theme, size));
        }
        let mut right = page.wide - page.side;
        for card in self.inside("cards").into_iter().rev() {
            // A place and a time are longer than a number.
            let alone = matches!(card.kind, Kind::Text { .. }) && card.note.is_none();
            let wide = if alone { 2.0 * CARD } else { CARD };
            if right - wide < page.side + 0.32 * page.wide {
                break;
            }
            right -= wide;
            let set = |letters: Letters| Letters {
                set: Side::End,
                ..letters
            };
            let whole = Page::at(right, top, wide - 12.0, 70.0);
            let text = card.kind.text().to_owned();
            if alone {
                let rect = Page::at(right, top + 26.0, wide - 12.0, 38.0);
                self.words(rect, &text, set(strong(theme, 26.0)));
            } else {
                let name = Page::at(right, top, wide - 12.0, 28.0);
                let value = Page::at(right, top + 27.0, wide - 12.0, 38.0);
                self.words(name, &text, set(quiet(theme, 19.0)));
                let note = card.note.clone().unwrap_or_default();
                self.words(value, &note, set(strong(theme, 27.0)));
            }
            self.all
                .placed
                .insert(card.id.clone(), Placed::shown_by_decor(whole));
        }
    }

    /// The names of the pages, and the rows of each. A page that has pages of its own has their names above their rows.
    fn pages(&mut self) {
        let theme = self.menu.theme;
        let (mut wide, mut room) = self.rows();
        // When a page lists the objectives of a quest beside its quests, the two share the room, also where it is
        // little: claim C28 of `specs/menus/wrist-computer.md`.
        if self.objectives().is_some() {
            let total = self.page.wide - self.page.side - self.left;
            wide = 0.52 * total;
            room = Some(total - wide - 60.0);
        }
        let top = self.top();
        let first = top + NAME + 14.0;
        let parts = self.menu.tree.parts();
        for (at, part) in parts.iter().enumerate() {
            let around = |kind: fn(&Kind) -> bool| {
                let around = self.menu.tree.around(at);
                around.filter(|one| kind(&parts[*one].kind)).count()
            };
            let depth = around(|kind| matches!(kind, Kind::Tabs { .. }));
            let depth = f32::from(u8::try_from(depth).unwrap_or(u8::MAX));
            match part.kind {
                Kind::Tabs { .. } => {
                    let down = top + (NAME + 14.0) * depth;
                    let wide = if depth > 0.0 {
                        wide
                    } else {
                        self.page.wide - self.page.side - self.page.side
                    };
                    let rect = Page::at(self.page.side, down, wide, NAME);
                    self.put(part, rect, strong(theme, 28.0));
                }
                Kind::List { .. } => {
                    let first = first + (NAME + 14.0) * (depth - 1.0).max(0.0);
                    // It ends where a line ends, so none is cut there.
                    let high = modern::ROW * ((self.end() - first) / modern::ROW).floor();
                    // The objectives stand beside the list of the quests, where what is said about the row with the
                    // focus would stand: claim C28.
                    let (left, wide) = if is_objectives(&part.id) {
                        (self.left + wide + 60.0, room.unwrap_or(wide))
                    } else {
                        (self.left, wide)
                    };
                    let rect = Page::at(left, first, wide, high);
                    let letters = Letters {
                        lines: 0,
                        ..modern::letters(theme, 24.0)
                    };
                    self.put(part, rect, letters);
                    let close = Dress {
                        letters: None,
                        gap: Some(0.0),
                    };
                    self.all.dress.insert(part.id.clone(), close);
                    // One that is done or has failed is dark: claim C28. How dark a row looks is ours, as the mark
                    // itself is: `[hypothesis]`, with the request `menu-quest-marks`.
                    if part.id.as_str() == "list quests" {
                        for row in self.inside("list quests") {
                            let is_dark = row
                                .facts
                                .iter()
                                .any(|[what, is]| what == "bright" && is == "no");
                            if is_dark {
                                let letters = Some(quiet(theme, 24.0));
                                self.all.dress.insert(row.id, Dress { letters, gap: None });
                            }
                        }
                    }
                    // An objective that is done is dark as well: claim C28. In the file of the game nothing reads
                    // that yet, so it is only in our own face.
                    if is_objectives(&part.id) {
                        for row in self.inside(part.id.as_str()) {
                            if matches!(row.kind, Kind::Goal { done: true, .. }) {
                                let letters = Some(quiet(theme, 24.0));
                                self.all.dress.insert(row.id, Dress { letters, gap: None });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// What there is to say about the row with the focus.
    fn beside(&mut self) {
        // When the objectives of the quest with the focus stand at the right, this has no room there: claim C28.
        if self.objectives().is_some() {
            return;
        }
        let theme = self.menu.theme;
        let (rows, room) = self.rows();
        let Some(room) = room else {
            self.all.about = Some(modern::about(self.menu));
            return;
        };
        let left = self.left + rows + 60.0;
        let mut top = self.top() + NAME + 14.0;
        if let Some(map) = self.part("map").cloned() {
            self.map(&map);
            return;
        }
        if let Some(part) = self.part("picture").cloned()
            && let Kind::Picture { from, .. } = &part.kind
        {
            let size = PICTURE.min(room).min(0.5 * (self.end() - top));
            let rect = Page::at(left + (room - size) / 2.0, top, size, size);
            let picture = picture_of(from.clone());
            self.all
                .decor
                .push(Decor::among(rect, Drawn::Picture(picture)));
            self.all
                .placed
                .insert(part.id, Placed::shown_by_decor(rect));
            top += size + 24.0;
        }
        for id in [
            "thing-weight",
            "thing-value",
            "thing-condition",
            super::SAID,
        ] {
            let Some(part) = self.part(id).cloned() else {
                continue;
            };
            let line = Page::at(left, top, room, 38.0);
            let text = part.kind.text().to_owned();
            let name = if part.note.is_some() {
                quiet(theme, 24.0)
            } else {
                modern::letters(theme, 24.0)
            };
            self.words(line, &text, name);
            if let Some(note) = &part.note {
                let letters = Letters {
                    set: Side::End,
                    ..strong(theme, 26.0)
                };
                self.words(line, note, letters);
            }
            self.all
                .placed
                .insert(part.id, Placed::shown_by_decor(line));
            top += 46.0;
        }
        let about = Page::at(left, top + 8.0, room, self.end() - top - 8.0);
        let letters = Letters {
            lines: 0,
            ..modern::letters(theme, 22.0)
        };
        self.all.about = Some(Placed::at(about).with(letters));
    }

    /// The part of the map around the player, and where he is in it.
    fn map(&mut self, map: &Part) {
        let Kind::Picture { from, .. } = &map.kind else {
            return;
        };
        let theme = self.menu.theme;
        let top = self.top() + NAME + 14.0;
        let room = self.page.wide - 2.0 * self.page.side;
        let rect = Page::at(self.page.side, top, room, self.end() - top);
        let you = self.part("you").cloned();
        let Some((you, Kind::Spot { at, .. })) = you.as_ref().map(|part| (part, &part.kind)) else {
            return;
        };
        // All of the map is as high as three such windows.
        let size = 3.0 * rect.height;
        let place = at.map(|share| f32::from(share) / f32::from(u16::MAX));
        let begins = |middle: f32, share: f32, window: f32| begins(middle, share, window, size);
        let whole = Rect {
            left: rect.left + begins(rect.width / 2.0, place[0], rect.width),
            top: rect.top + begins(rect.height / 2.0, place[1], rect.height),
            width: size,
            height: size,
        };
        let clip = Some(rect);
        let picture = Drawn::Picture(picture_of(from.clone()));
        self.all.decor.push(Decor {
            clip,
            ..Decor::among(whole, picture)
        });
        let mark = px(16.0);
        let here = Rect {
            left: whole.left + place[0] * size - mark / 2.0,
            top: whole.top + place[1] * size - mark / 2.0,
            width: mark,
            height: mark,
        };
        let frame = Drawn::Frame(modern::ours(theme.accent), px(3.0));
        self.all.decor.push(Decor::among(here, frame));
        self.all
            .placed
            .insert(map.id.clone(), Placed::shown_by_decor(rect));
        self.all
            .placed
            .insert(you.id.clone(), Placed::shown_by_decor(here));
    }

    /// The three sections and the order of the list, at the lower right end.
    fn sections(&mut self) {
        let theme = self.menu.theme;
        let focus = self
            .menu
            .focus
            .map(|focus| &self.menu.tree.parts()[focus].id);
        let focus = focus.cloned();
        let top = self.page.foot() - 7.0;
        let mut right = self.page.wide - self.page.side;
        for part in self.inside("sections").into_iter().rev() {
            if matches!(part.kind, Kind::Choice { .. }) {
                let wide = 420.0;
                right -= wide;
                let rect = Page::at(right, top, wide, 48.0);
                self.put(&part, rect, modern::letters(theme, 22.0));
                right -= 30.0;
                continue;
            }
            right -= SECTION;
            let rect = Page::at(right, top, SECTION - 10.0, 48.0);
            let is_here = matches!(part.kind, Kind::Text { .. });
            let letters = if is_here {
                strong(theme, 24.0)
            } else {
                quiet(theme, 24.0)
            };
            let letters = Letters {
                set: Side::Middle,
                ..letters
            };
            let inside = Page::at(right, top + 7.0, SECTION - 10.0, 36.0);
            let text = part.kind.text().to_owned();
            self.words(inside, &text, letters);
            let has_focus = focus.as_ref() == Some(&part.id);
            if is_here || has_focus {
                let line = if has_focus { theme.accent } else { theme.line };
                let frame = Drawn::Frame(modern::ours(line), px(2.0));
                self.all.decor.push(Decor::among(rect, frame));
            }
            self.all
                .placed
                .insert(part.id, Placed::shown_by_decor(rect));
        }
    }
}

fn picture_of(from: Source) -> Picture {
    Picture {
        from,
        ..Picture::free("")
    }
}

/// Where a window of this size begins on the whole map, so that the player stands in its middle. A map that is larger than the
/// window slides under it; a wide window holds all of a smaller one, which stands at its upper left end.
fn begins(middle: f32, share: f32, window: f32, size: f32) -> f32 {
    (middle - share * size).clamp((window - size).min(0.0), 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn where_the_window_begins_on_a_map_that_is_smaller_than_it() {
        // The Data page on a wide screen: the window beside the list is wider than the map is high.
        assert_eq!(begins(1164.0, 0.25, 2328.0, 2094.0), 0.0);
        // A map that is larger than the window slides under it, so that the player stands in its middle.
        assert_eq!(begins(50.0, 0.25, 100.0, 300.0), -25.0);
    }
}
