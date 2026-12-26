// SPDX-License-Identifier: GPL-3.0-only

//! The boxes of a menu whose parts have places.

use std::time::Duration;

use bevy::ui::{FlexDirection, JustifyContent, Node, Overflow, PositionType, UiRect, percent, px};
use nvengine_ui::{
    Arrangement, Decor, Drawn, Kind, Letters, Picture, Placed, Rect, Shown, Side, Theme,
};

use super::{Build, LINE, colour};
use crate::art::{Shows, Turn};

/// How the numbers of an arrangement come to the screen: how large one of them is, and where its left and upper end are.
#[derive(Clone, Copy)]
struct Unit {
    size: f32,
    start: [f32; 2],
}

impl Unit {
    /// All of the arrangement is on the screen, and one that was made for another shape stands in the middle.
    fn new(units: [f32; 2], screen: [f32; 2]) -> Self {
        let size = (screen[0] / units[0]).min(screen[1] / units[1]);
        let size = if size.is_finite() && size > 0.0 {
            size
        } else {
            1.0
        };
        let start = [0, 1].map(|axis| (screen[axis] - units[axis] * size) / 2.0);
        Self { size, start }
    }

    fn of(self, rect: Rect) -> Rect {
        Rect {
            left: self.start[0] + rect.left * self.size,
            top: self.start[1] + rect.top * self.size,
            width: rect.width * self.size,
            height: rect.height * self.size,
        }
    }
}

/// Something with a place, which the depth puts in order.
#[derive(Clone, Copy)]
enum Stands<'a> {
    Decor(&'a Decor),
    Part(usize, &'a Placed),
}

/// A box at this place.
fn at(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(rect.left),
        top: px(rect.top),
        width: px(rect.width),
        height: px(rect.height),
        flex_direction: FlexDirection::Column,
        ..Node::DEFAULT
    }
}

const fn end(side: Side) -> JustifyContent {
    match side {
        Side::Start => JustifyContent::Start,
        Side::Middle => JustifyContent::Center,
        Side::End => JustifyContent::End,
    }
}

impl<'a> Build<'a> {
    /// Everything on the screen: the menu that is seen around this one, and then this one.
    pub fn arranged(&mut self, arrangement: &'a Arrangement, screen: [f32; 2]) {
        let root = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            overflow: Overflow::clip(),
            ..Node::DEFAULT
        };
        let root = self.put(None, root);
        for below in self.shown.below {
            let around = Shown {
                tree: &below.tree,
                arrangement: Some(&below.arrangement),
                below: &[],
                of_mod: below.of_mod.as_deref(),
                focus: None,
                writing: None,
                scroll: &below.scroll,
                texts: self.shown.texts,
            };
            let mut build = Build::new(&around, &self.theme);
            build.is_below = true;
            build.pieces = std::mem::take(&mut self.pieces);
            if below.has_parts {
                build.all(root, &below.arrangement, screen);
            } else {
                build.backdrop(root, &below.arrangement, screen);
            }
            self.pieces = build.pieces;
        }
        self.all(root, arrangement, screen);
    }

    /// Only what lies below the parts of a menu.
    fn backdrop(&mut self, root: usize, arrangement: &'a Arrangement, screen: [f32; 2]) {
        let unit = Unit::new(arrangement.units, screen);
        let mut decor: Vec<_> = arrangement.decor.iter().collect();
        decor.retain(|decor| decor.depth < 0.0);
        decor.sort_by(|one, other| one.depth.total_cmp(&other.depth));
        for decor in decor {
            self.decor(root, decor, unit);
        }
    }

    fn all(&mut self, root: usize, arrangement: &'a Arrangement, screen: [f32; 2]) {
        self.arrangement = Some(arrangement);
        let unit = Unit::new(arrangement.units, screen);
        let tree = self.shown.tree;
        let decor = arrangement.decor.iter();
        let decor = decor.map(|decor| (decor.depth, Stands::Decor(decor)));
        let parts = tree.parts().iter().enumerate().filter_map(|(at, part)| {
            let placed = arrangement.placed.get(&part.id)?;
            let part = Stands::Part(at, placed);
            tree.is_shown(at).then_some((placed.depth, part))
        });
        let mut all: Vec<_> = decor.chain(parts).collect();
        // Those of one depth stay in this order.
        all.sort_by(|(one, _), (other, _)| one.total_cmp(other));
        for (_, one) in all {
            match one {
                Stands::Decor(decor) => self.decor(root, decor, unit),
                Stands::Part(at, placed) => self.placed(root, at, placed, unit),
            }
        }
        if let Some(about) = &arrangement.about {
            let (within, rect) = self.clipped(root, about.clip, about.rect, unit);
            let theme = self.lettered(about.letters.as_ref(), unit);
            // It is there without words too, so nothing else changes when the focus comes to a part that has some.
            let words = self.about();
            let letters = self.theme.letters;
            let holder = self.line_of_text(within, rect, words, self.theme.plain, letters);
            self.pieces[holder].node.justify_content = end(about.snug.unwrap_or_default());
            self.theme = theme;
        }
        let first = arrangement.placed.get(&tree.parts()[0].id);
        let has_box = first.is_some_and(|first| !first.bare);
        // Nobody passes a menu of a mod off as one of the engine, whoever says where its parts stand.
        if let Some(name) = self.shown.of_mod.filter(|_| !has_box) {
            let theme = self.theme;
            let line = format!("{}: {name}", self.shown.texts.of_mod);
            let rect = Rect {
                left: 2.0 * theme.gap,
                top: 2.0 * theme.gap,
                width: screen[0] - 4.0 * theme.gap,
                height: 2.0 * theme.quiet,
            };
            self.line_of_text(root, rect, &line, theme.quiet, theme.letters);
        }
    }

    /// From now on everything has these letters. Gives the theme of before.
    fn lettered(&mut self, letters: Option<&Letters>, unit: Unit) -> Theme {
        let before = self.theme;
        if let Some(letters) = letters {
            self.theme = before.written(&Letters {
                size: letters.size * unit.size,
                ..*letters
            });
        }
        before
    }

    /// The box in which something with this place goes, and its place in there.
    fn clipped(
        &mut self,
        root: usize,
        clip: Option<Rect>,
        rect: Rect,
        unit: Unit,
    ) -> (usize, Rect) {
        let rect = unit.of(rect);
        let Some(clip) = clip.map(|clip| unit.of(clip)) else {
            return (root, rect);
        };
        let node = Node {
            overflow: Overflow::clip(),
            ..at(clip)
        };
        let within = self.put(Some(root), node);
        let rect = Rect {
            left: rect.left - clip.left,
            top: rect.top - clip.top,
            ..rect
        };
        (within, rect)
    }

    /// Words at a place, with the letters of the theme. Gives the box around them, and the words are the next one.
    fn line_of_text(
        &mut self,
        within: usize,
        rect: Rect,
        text: &str,
        size: f32,
        letters: nvengine_ui::Colour,
    ) -> usize {
        /// How high a line is, as a part of its letters. It is that of Bevy.
        const HIGH: f32 = 1.2;
        let most = f32::from(self.theme.lines) * HIGH * size;
        let node = at(rect);
        let node = if most > 0.0 {
            Node {
                max_height: px(most),
                overflow: Overflow::clip(),
                ..node
            }
        } else {
            node
        };
        let holder = self.put(Some(within), node);
        self.words(holder, text, size, letters);
        holder
    }

    fn decor(&mut self, root: usize, decor: &Decor, unit: Unit) {
        let (within, rect) = self.clipped(root, decor.clip, decor.rect, unit);
        let palette = self.theme.palette;
        match &decor.what {
            Drawn::Fill(paint) => {
                self.filled(within, at(rect), palette.paint(*paint));
            }
            Drawn::Fade { from, to, across } => {
                let node = self.put(Some(within), at(rect));
                let colours = [*from, *to].map(|paint| colour(palette.paint(paint)));
                self.pieces[node].fade = Some((colours, *across));
            }
            Drawn::Frame(paint, wide) => {
                let node = Node {
                    border: UiRect::all(px(wide * unit.size)),
                    ..at(rect)
                };
                let node = self.put(Some(within), node);
                self.pieces[node].border = colour(palette.paint(*paint));
            }
            Drawn::Picture(picture) => self.picture(within, rect, picture, unit, None),
            Drawn::Turns(pictures, each, over) => {
                // The number of the first box is that of no other place.
                let place = self.pieces.len();
                for (number, picture) in pictures.iter().enumerate() {
                    let turn = Turn {
                        place,
                        number,
                        // The first one stays when nothing may move.
                        each: if self.theme.still {
                            Duration::ZERO
                        } else {
                            *each
                        },
                        over: *over,
                    };
                    self.picture(within, rect, picture, unit, Some(turn));
                }
            }
            Drawn::Words(text, letters) => {
                let theme = self.lettered(Some(letters), unit);
                let paint = palette.paint(letters.paint);
                self.line_of_text(within, rect, text, self.theme.plain, paint);
                self.theme = theme;
            }
        }
    }

    fn picture(
        &mut self,
        within: usize,
        rect: Rect,
        picture: &Picture,
        unit: Unit,
        turn: Option<Turn>,
    ) {
        let node = self.put(Some(within), at(rect));
        let tint = picture.tint.map(|tint| self.theme.palette.paint(tint));
        self.pieces[node].shows = Some(Shows {
            from: picture.from.clone(),
            cut: picture.cut,
            tint: tint.map(colour),
            solid: f32::from(picture.solid) / 255.0,
            size: [rect.width, rect.height],
            unit: unit.size,
            turn,
        });
    }

    /// The place of a part that something else shows. A list has as much in it as it is scrolled, or Bevy would say that it is
    /// at its start.
    fn hollow(&mut self, within: usize, part: usize, rect: Rect) {
        let of = &self.shown.tree.parts()[part];
        let holder = self.put(Some(within), at(rect));
        self.told(holder, part);
        if matches!(of.kind, Kind::List { .. } | Kind::Tabs { .. }) {
            let scroll = self.shown.scroll.get(&of.id).copied();
            let down = scroll.unwrap_or_default().down;
            self.pieces[holder].node.overflow = Overflow::scroll_y();
            self.pieces[holder].down = down;
            let inside = Node {
                height: px(rect.height + down),
                flex_shrink: 0.0,
                ..Node::DEFAULT
            };
            self.put(Some(holder), inside);
        }
    }

    /// A part at its place, with everything in it that has none.
    fn placed(&mut self, root: usize, part: usize, placed: &Placed, unit: Unit) {
        let theme = self.lettered(placed.letters.as_ref(), unit);
        let (within, rect) = self.clipped(root, placed.clip, placed.rect, unit);
        if placed.hollow {
            self.hollow(within, part, rect);
            self.theme = theme;
            return;
        }
        let kind = &self.shown.tree.parts()[part].kind;
        if let (Kind::Text { text, .. }, Some(_)) = (kind, placed.letters) {
            let holder =
                self.line_of_text(within, rect, text, self.theme.plain, self.theme.letters);
            self.pieces[holder].node.justify_content = end(placed.snug.unwrap_or_default());
            self.told(holder + 1, part);
            self.theme = theme;
            return;
        }
        let holder = Node {
            justify_content: end(placed.snug.unwrap_or_default()),
            ..at(rect)
        };
        let mut holder = self.put(Some(within), holder);
        let grows = if placed.snug.is_none() { 1.0 } else { 0.0 };
        let fits = Node {
            max_height: percent(100),
            flex_grow: grows,
            flex_shrink: 1.0,
            min_height: px(0),
            ..Node::DEFAULT
        };
        if part == 0 && !placed.bare {
            self.ground(holder, &fits);
            self.theme = theme;
            return;
        }
        if !placed.bare {
            let theme = self.theme;
            let node = Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(1.6 * theme.gap)),
                border: UiRect::all(px(LINE)),
                border_radius: self.round(theme.round),
                ..fits.clone()
            };
            holder = self.filled(holder, node, theme.ground);
            self.pieces[holder].border = colour(theme.accent);
        }
        let first = self.pieces.len();
        self.part(holder, part);
        if let Some(piece) = self.pieces.get_mut(first) {
            let node = &mut piece.node;
            node.max_height = fits.max_height;
            node.flex_grow = fits.flex_grow;
            node.flex_shrink = fits.flex_shrink;
            // A list gets smaller than what is in it. Anything else has a place that is large enough, or runs over it.
            if !matches!(kind, Kind::Text { .. }) {
                node.min_height = fits.min_height;
            }
        }
        self.theme = theme;
    }
}
