// SPDX-License-Identifier: GPL-3.0-only

//! The preview of an option of the picture, in the settings out of a file. No game has one, so no file has a place for it: it
//! goes where nothing of the file is, beside the options.

use nvsim_menu::{Justify, Words};

use super::draw::{OF_OURS, about_letters, common, our_letters};
use super::{Face, letters, units};
use crate::arrange::{Arrangement, Asked, Decor, Drawn, Letters, Paint, Placed, Side, Tint};
use crate::looks::{REST, drawn as px};
use crate::places::Rect;
use crate::screens::settings::{self, APPLY, Compared, ENLARGED, SPLIT, WHOLE, compare};
use crate::tiles::art::Art;

/// How far it stays from the sides of the screen.
const MARGIN: f32 = 40.0;
/// How far it stays from what the file has.
const GAP: f32 = 14.0;
/// The frame around an entry of a list goes so far beyond the list. It comes and goes with the focus, and the preview stays.
const FRAME: f32 = 12.0;
/// The least and the most that it is wide. In a smaller one nobody sees a difference.
const WIDE: [f32; 2] = [240.0, 640.0];
/// How far the dark ground goes beyond the picture and what is said below it, and how solid it is.
const AROUND: f32 = 8.0;
/// See [`AROUND`].
const GROUND: u8 = 235;
/// How wide a picture is for its height, as on most screens.
const SHAPE: f32 = 16.0 / 9.0;

/// The place of the preview, and all of the room there from its upper end on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Room {
    pub picture: Rect,
    /// Where the room ends below it.
    pub end: f32,
}

/// The largest picture that has room on a screen of this size beside what is there already, with a foot of this height below it.
/// It stands as near as it can to `beside`.
fn room(taken: &[Rect], beside: Rect, [wide, high]: [f32; 2], foot: f32) -> Option<Room> {
    let ends = |length: f32, of: fn(&Rect) -> [f32; 2]| {
        let of_these = taken.iter().flat_map(|rect| {
            let [from, to] = of(rect);
            [from - GAP, to + GAP]
        });
        let is_inside = |end: &f32| (MARGIN..=length - MARGIN).contains(end);
        let mut ends: Vec<_> = of_these.filter(is_inside).collect();
        ends.extend([MARGIN, length - MARGIN]);
        ends.sort_by(f32::total_cmp);
        ends.dedup();
        ends
    };
    let across = ends(wide, |rect| [rect.left, rect.right()]);
    let down = ends(high, |rect| [rect.top, rect.bottom()]);
    // Of two with room for the same picture the higher one has more room for what is said below it.
    let mut best: Option<(f32, Rect)> = None;
    let is_better = |width: f32, free: Rect, best: Option<(f32, Rect)>| {
        best.is_none_or(|(widest, best)| {
            let more = width - widest;
            more > 0.5 || (more > -0.5 && free.height > best.height + 0.5)
        })
    };
    for (at, left) in across.iter().enumerate() {
        for right in &across[at + 1..] {
            for (at, top) in down.iter().enumerate() {
                for bottom in &down[at + 1..] {
                    let free = Rect {
                        left: *left,
                        top: *top,
                        width: right - left,
                        height: bottom - top,
                    };
                    let width = free.width.min((free.height - foot) * SHAPE).min(WIDE[1]);
                    if width >= WIDE[0]
                        && is_better(width, free, best)
                        && taken.iter().all(|rect| common(*rect, free).is_none())
                    {
                        best = Some((width, free));
                    }
                }
            }
        }
    }
    let (width, free) = best?;
    let height = width / SHAPE;
    let is_left = free.left + free.width / 2.0 < beside.left + beside.width / 2.0;
    let picture = Rect {
        left: if is_left {
            free.right() - width
        } else {
            free.left
        },
        top: beside
            .top
            .clamp(free.top, (free.bottom() - foot - height).max(free.top)),
        width,
        height,
    };
    Some(Room {
        picture,
        end: free.bottom(),
    })
}

/// The letters of the game for something of ours beside the tiles, at this side and this bright.
fn written(of_ours: Letters, set: Side, light: u8) -> Letters {
    Letters {
        set,
        lines: 1,
        paint: Paint::new(Tint::FirstScreen, light),
        ..of_ours
    }
}

impl Face {
    /// Says where the preview goes in the settings, and puts what belongs to it there. The lists reach so far as these say.
    pub(super) fn show_preview(
        asked: &Asked<'_>,
        lists: &[Rect],
        all: &mut Arrangement,
        art: &mut Art<'_>,
    ) {
        if *asked.menu != settings::id() {
            return;
        }
        // The options need more room than the names of their pages.
        let options = lists.iter().copied();
        let Some(options) = options.max_by(|one, other| one.width.total_cmp(&other.width)) else {
            return;
        };
        let (screen, unit) = units(asked.screen);
        let of_ours = our_letters(unit, art);
        let line = 1.5 * of_ours.size;
        let parts = all.placed.values().filter(|part| part.clip.is_none());
        let parts = parts.chain(&all.about).map(|placed| placed.rect);
        let mut taken = lists.to_vec();
        taken.extend(parts.filter(|rect| rect.width > 0.0 && rect.height > 0.0));
        let Some(room) = room(&taken, options, screen, line + GAP) else {
            return;
        };
        all.preview = Some(room.picture);
        let has = |id: &str| asked.tree.find(&id.into()).is_some();
        // Above every tile, as nothing of the file is there but its grounds.
        let tiles = all.decor.iter().map(|decor| decor.depth);
        let depth = tiles.fold(0.0, f32::max) + 1.0;
        let how = compared(asked, unit, depth, of_ours, art);
        if has(SPLIT) {
            compare(asked, room.picture, &how, all);
        }
        if has(ENLARGED) {
            let wide = 150.0 * how.unit;
            let gap = 14.0 * how.unit;
            let top = room.picture.bottom() - how.ground[0] - gap;
            let (ground, inside) = how.ground([room.picture.left + gap, top], wide);
            all.decor.push(ground);
            let placed = Placed {
                depth,
                ..Placed::at(inside).with(how.letters)
            };
            all.placed.insert(ENLARGED.into(), placed);
        }
        buttons(asked, room.picture, &how, of_ours, all, art);
        let mut end = room.picture.bottom() + GAP + of_ours.size;
        if has(SPLIT) {
            let letters = about_letters(asked, unit, art);
            end = facts(asked, room, end, &how, letters, all, art);
        }
        if has(SPLIT) || has(APPLY) {
            // The picture behind a menu can be bright.
            let ground = Rect {
                left: room.picture.left - AROUND,
                top: room.picture.top - AROUND,
                width: room.picture.width + 2.0 * AROUND,
                height: end - room.picture.top + 2.0 * AROUND,
            };
            all.decor.push(Decor {
                depth: depth - 0.5,
                ..Decor::among(ground, Drawn::Fill(Paint::dark(GROUND)))
            });
        }
    }
}

/// So much room a list needs, with the frame around its entries.
pub fn around(list: Rect) -> Rect {
    Rect {
        left: list.left - FRAME,
        width: list.width + 2.0 * FRAME,
        ..list
    }
}

/// A key before what it does. A file has no picture of a key.
fn with_its_key(key: &str, does: &str) -> String {
    if key.is_empty() {
        does.to_owned()
    } else {
        format!("{key}) {does}")
    }
}

/// A text in the letters of [`OF_OURS`], to know how large it is.
fn one_line(text: &str) -> Words {
    Words {
        text: text.into(),
        font: OF_OURS.into(),
        justify: Justify::Left,
        wrap: None,
        lines: None,
    }
}

/// The look of the two pictures in the colours and the letters of the game.
fn compared(
    asked: &Asked<'_>,
    unit: f32,
    depth: f32,
    of_ours: Letters,
    art: &mut Art<'_>,
) -> Compared {
    let font = art.font(OF_OURS.into());
    let wide = |word: &str| letters::extent(&one_line(word), font.as_deref())[0];
    let light = |light: u8| Paint::new(Tint::FirstScreen, light);
    Compared {
        unit: px(1.0) * unit,
        depth,
        line: [light(REST), light(100)],
        around: light(REST),
        letters: written(of_ours, Side::Middle, 100),
        // A line of a font of the game has room around its letters already.
        ground: [of_ours.size + 4.0, 2.0],
        wide: [asked.texts.before, asked.texts.after].map(wide),
    }
}

/// The two buttons below the picture, each with its key.
fn buttons(
    asked: &Asked<'_>,
    picture: Rect,
    how: &Compared,
    of_ours: Letters,
    all: &mut Arrangement,
    art: &mut Art<'_>,
) {
    let font = art.font(OF_OURS.into());
    let wide = |words: &str| letters::extent(&one_line(words), font.as_deref())[0];
    let (texts, keys) = (asked.texts, asked.keys);
    let both = [
        (WHOLE, texts.full_screen, &keys.preview, Side::Start),
        (APPLY, texts.apply, &keys.apply, Side::End),
    ];
    // Below a narrow picture they are smaller, so that there is room between them.
    let all_of_it: f32 = both
        .iter()
        .map(|(_, does, key, _)| wide(&with_its_key(key, does)))
        .sum();
    let share = ((picture.width - 2.0 * GAP) / all_of_it).min(1.0);
    for (id, does, key, set) in both {
        if asked.tree.find(&id.into()).is_none() {
            continue;
        }
        let words = with_its_key(key, does);
        let width = share * wide(&words);
        let rect = Rect {
            left: match set {
                Side::End => picture.right() - width,
                _ => picture.left,
            },
            top: picture.bottom() + GAP,
            width,
            height: of_ours.size,
        };
        let letters = written(of_ours, set, 100);
        let size = share * letters.size;
        let words = Drawn::Words(words, Letters { size, ..letters });
        all.decor.push(how.put(rect, words));
        let placed = Placed {
            depth: how.depth,
            ..Placed::shown_by_decor(rect)
        };
        all.placed.insert(id.into(), placed);
    }
}

/// What there is to know about the option below its preview, as much of it as there is room for: what it is now and what the
/// picture costs, and the other option without which it does nothing. Gives where the last of it ends.
fn facts(
    asked: &Asked<'_>,
    room: Room,
    mut end: f32,
    how: &Compared,
    letters: Letters,
    all: &mut Arrangement,
    art: &mut Art<'_>,
) -> f32 {
    let part = asked.focus.map(|focus| &asked.tree.parts()[focus]);
    let font = art.font(OF_OURS.into());
    let width = room.picture.width;
    let mut is_first = true;
    for [what, is] in part.iter().flat_map(|part| &part.facts) {
        let text = format!("{what}: {is}");
        let words = Words {
            wrap: Some(width),
            ..one_line(&text)
        };
        let [_, high] = letters::extent(&words, font.as_deref());
        // The first one is as far from the buttons as those are from the picture.
        let top = if is_first { end + GAP } else { end };
        if top + high + AROUND > room.end {
            break;
        }
        is_first = false;
        let rect = Rect {
            left: room.picture.left,
            top,
            width,
            height: high,
        };
        let letters = Letters {
            lines: 0,
            ..letters
        };
        all.decor.push(how.put(rect, Drawn::Words(text, letters)));
        end = top + high;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn rect(left: f32, top: f32, width: f32, height: f32) -> Rect {
        Rect {
            left,
            top,
            width,
            height,
        }
    }

    #[test]
    fn the_preview_stands_where_nothing_is_and_nearest_to_the_options() {
        let options = rect(480.0, 260.0, 820.0, 430.0);
        let pages = rect(1460.0, 260.0, 200.0, 290.0);
        let taken = [around(options), pages, rect(80.0, 870.0, 860.0, 60.0)];
        let found = room(&taken, options, [1706.0, 960.0], 40.0).unwrap();
        // The left side is the wider one, and there it begins as high as the options.
        let wide = 480.0 - FRAME - GAP - MARGIN;
        let picture = rect(MARGIN, 260.0, wide, wide / SHAPE);
        assert!(
            (found.picture.left - picture.left).abs() < 0.1
                && (found.picture.top - picture.top).abs() < 0.1
                && (found.picture.width - picture.width).abs() < 0.1
                && (found.picture.height - picture.height).abs() < 0.1,
            "{found:?}"
        );
        assert!(
            taken
                .iter()
                .all(|one| common(*one, found.picture).is_none())
        );
        assert!((found.end - (870.0 - GAP)).abs() < 0.1);
    }

    #[test]
    fn a_narrow_screen_has_it_above_the_options_and_a_full_one_has_none() {
        let options = rect(260.0, 260.0, 820.0, 430.0);
        let pages = rect(1090.0, 260.0, 150.0, 290.0);
        let taken = [around(options), pages, rect(60.0, 820.0, 1160.0, 100.0)];
        let found = room(&taken, options, [1280.0, 960.0], 40.0).unwrap();
        assert!(found.picture.bottom() + 40.0 <= 260.0, "{found:?}");
        let full = rect(100.0, 100.0, 1080.0, 760.0);
        assert_eq!(room(&[full], full, [1280.0, 960.0], 40.0), None);
    }

    #[test]
    fn a_key_is_written_before_what_it_does() {
        assert_eq!(with_its_key("E", "Apply"), "E) Apply");
        assert_eq!(with_its_key("", "Apply"), "Apply");
    }
}
