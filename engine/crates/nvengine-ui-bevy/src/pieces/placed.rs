// SPDX-License-Identifier: GPL-3.0-only

//! The boxes of a menu whose parts have places.

use std::time::Duration;

use bevy::ui::{
    AlignSelf, BorderRadius, FlexDirection, JustifyContent, Node, Overflow, PositionType, UiRect,
    percent, px,
};
use nvengine_assets::solid_in_light;
use nvengine_ui::{
    Arrangement, Band, Colour, Decor, Drawn, Font, Kind, Letters, Picture, Placed, Rect, Shown,
    Side, Theme,
};

use super::{Build, LINE, LINE_OF_TEXT, Spot, colour};
use crate::art::{Shows, Turn, What};
use crate::display::Turning;
use crate::letters::{Setting, Written};
use crate::spinner::Spins;

/// A soft edge of Bevy is a bell curve around the end of the box, and this counts its widths: so many further in the field is
/// even ([`EVEN`](nvengine_ui::contrast::EVEN)), and so many further out nobody sees it any more.
const SOFT_INSIDE: f32 = 3.0;
/// See [`SOFT_INSIDE`].
const SOFT_OUTSIDE: f32 = 2.5;

/// How the numbers of an arrangement come to the screen: how large one of them is, and where its left and upper end are.
#[derive(Clone, Copy)]
pub struct Unit {
    pub size: f32,
    start: [f32; 2],
}

/// The colour of letters of the game, so solid that dim ones look here as they do there.
pub fn as_the_game_mixes(Colour([red, green, blue, solid]): Colour) -> Colour {
    let share = |number: u8| f32::from(number) / 255.0;
    let bright = 0.3 * share(red) + 0.59 * share(green) + 0.11 * share(blue);
    let solid = solid_in_light(bright, share(solid));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 255"
    )]
    let solid = (solid * 255.0).round() as u8;
    Colour([red, green, blue, solid])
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

    pub fn of(self, rect: Rect) -> Rect {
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
pub fn at(rect: Rect) -> Node {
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
                keys: self.shown.keys,
            };
            let mut build = Build::new(&around, &self.theme);
            build.is_below = true;
            build.pieces = std::mem::take(&mut self.pieces);
            if below.has_parts {
                build.all(root, &below.arrangement, screen);
            } else {
                build.backdrop(root, &below.arrangement, arrangement, screen);
            }
            self.pieces = build.pieces;
        }
        self.all(root, arrangement, screen);
    }

    /// From now on everything is in the fonts and the colours of this one.
    fn of(&mut self, arrangement: &'a Arrangement) {
        self.fonts = Some(&arrangement.fonts);
        self.outfit = arrangement.outfit.as_deref();
        if let Some(outfit) = self.outfit {
            self.theme = outfit.dress(&self.theme);
        }
        if arrangement.is_of_a_file {
            self.theme.palette = self.theme.of_files;
        }
    }

    /// Only what lies below the parts of a menu, with this one above it.
    fn backdrop(
        &mut self,
        root: usize,
        arrangement: &'a Arrangement,
        above: &Arrangement,
        screen: [f32; 2],
    ) {
        self.of(arrangement);
        let unit = Unit::new(arrangement.units, screen);
        let mut decor: Vec<_> = arrangement.decor.iter().collect();
        let is_shade = |decor: &Decor| matches!(decor.what, Drawn::Shade { .. });
        // What makes it dark behind the letters is there once. A menu out of a file brings none.
        let is_dark = above.decor.iter().any(is_shade);
        // A ground goes with the letters on it.
        let is_ground = |decor: &Decor| matches!(decor.what, Drawn::Soft(..));
        decor.retain(|decor| {
            decor.depth < 0.0 && !is_ground(decor) && !(is_dark && is_shade(decor))
        });
        decor.sort_by(|one, other| one.depth.total_cmp(&other.depth));
        for decor in decor {
            self.decor(root, decor, unit);
        }
    }

    fn all(&mut self, root: usize, arrangement: &'a Arrangement, screen: [f32; 2]) {
        self.arrangement = Some(arrangement);
        self.of(arrangement);
        let unit = Unit::new(arrangement.units, screen);
        self.unit = unit.size;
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
        // Nobody uses a menu that another one is above.
        let lines = if self.is_below {
            None
        } else {
            Some(&arrangement.lines)
        };
        for (id, line) in lines.into_iter().flatten() {
            let line = self.put(Some(root), at(unit.of(*line)));
            self.pieces[line].spot = Some(Spot::Line(id.clone()));
        }
        if let Some(about) = &arrangement.about {
            let (within, rect) = self.clipped(root, about.clip, about.rect, unit);
            let theme = self.lettered(about.letters.as_ref(), unit.size);
            // It is there without words too, so nothing else changes when the focus comes to a part that has some.
            let words = self.about();
            let letters = self.theme.letters;
            let holder = self.line_of_text(within, rect, words, self.theme.plain, letters);
            self.pieces[holder].node.justify_content = end(about.snug.unwrap_or_default());
            self.theme = theme;
        }
        if let Some(about) = &arrangement.about_box {
            self.about_box(root, about, unit);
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
    pub fn lettered(&mut self, letters: Option<&Letters>, unit: f32) -> Theme {
        let before = self.theme;
        if let Some(letters) = letters {
            self.theme = before.written(&Letters {
                size: letters.size * unit,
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
        // On a page of ours a text that is too long ends with dots, whatever its letters are.
        if let Font::Game(number) = self.theme.font
            && !self.theme.worn
            && let Some(font) = self.fonts.and_then(|fonts| fonts.get(number))
        {
            let how = Setting {
                room: rect.width,
                unit: size / font.table().height(),
                colour: colour(as_the_game_mixes(letters)),
                set: self.theme.set,
                lines: self.theme.lines,
            };
            let written = Written::new(text, font, self.theme.font, how);
            let node = Node {
                height: px(written.height),
                flex_shrink: 0.0,
                ..Node::DEFAULT
            };
            let holder = self.put(Some(within), at(rect));
            let words = self.put(Some(holder), node);
            self.pieces[words].written = Some(written);
            return holder;
        }
        // Bevy puts a text that has one line at the left, so one that ends at the right is as wide as its letters.
        let ends_elsewhere = self.theme.lines == 1 && self.theme.set != Side::Start;
        if self.theme.modern || ends_elsewhere {
            let holder = self.put(Some(within), at(rect));
            let (font, lines) = (self.theme.font, self.theme.lines);
            let words = [size, rect.width];
            let words = self.written(holder, text, words, lines, (font, letters));
            // A line that does not go on in the next one is no wider than its letters.
            self.pieces[words].node.align_self = match self.theme.set {
                Side::Start => AlignSelf::Stretch,
                Side::Middle => AlignSelf::Center,
                Side::End => AlignSelf::End,
            };
            return holder;
        }
        let most = f32::from(self.theme.lines) * LINE_OF_TEXT * size;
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
            Drawn::Fill(paint) | Drawn::Veil(paint) => {
                self.filled(within, at(rect), palette.paint(*paint));
            }
            Drawn::Fade { from, to, across } => {
                let node = self.put(Some(within), at(rect));
                let colours = [*from, *to].map(|paint| colour(palette.paint(paint)));
                let [from, to] = colours;
                self.pieces[node].fade = Some((vec![(0.0, from), (1.0, to)], *across));
            }
            Drawn::Shade { stops, across } => {
                let node = self.put(Some(within), at(rect));
                let stops = stops.iter();
                let stops = stops.map(|(at, paint)| (*at, colour(palette.paint(*paint))));
                self.pieces[node].fade = Some((stops.collect(), *across));
            }
            Drawn::Soft(paint, over) => {
                let [inside, outside] = [SOFT_INSIDE, SOFT_OUTSIDE];
                let soft = over * unit.size / (inside + outside);
                let more = inside * soft;
                let rect = Rect {
                    left: rect.left - more,
                    top: rect.top - more,
                    width: rect.width + 2.0 * more,
                    height: rect.height + 2.0 * more,
                };
                let node = self.put(Some(within), at(rect));
                self.pieces[node].soft = Some((colour(palette.paint(*paint)), soft));
            }
            Drawn::Panel(round) => {
                self.panel(within, at(rect), round * unit.size, self.theme.ground);
            }
            Drawn::Track(share) => {
                let node = Node {
                    flex_direction: FlexDirection::Row,
                    ..at(rect)
                };
                let holder = self.put(Some(within), node);
                self.track(holder, *share, self.theme.accent);
            }
            Drawn::Moon(moon) => self.moon(within, rect, *moon),
            Drawn::Spinner(spinner, share) => {
                let node = self.put(Some(within), at(rect));
                self.pieces[node].spins = Some(Spins {
                    spinner: *spinner,
                    share: *share,
                });
            }
            Drawn::Hints(hints, letters) => {
                self.hints(within, rect, hints, letters.size * unit.size);
            }
            Drawn::Frame(paint, wide) => {
                let node = self.put(Some(within), at(rect));
                self.lines(node, wide * unit.size, palette.paint(*paint));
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
            Drawn::Band(band) => self.band(within, rect, band, unit),
            Drawn::Words(text, letters) => {
                let theme = self.lettered(Some(letters), unit.size);
                let paint = palette.paint(letters.paint);
                self.line_of_text(within, rect, text, self.theme.plain, paint);
                self.theme = theme;
            }
        }
    }

    /// A window, and in it a band that has everything twice. What turns it moves only the band.
    fn band(&mut self, within: usize, rect: Rect, band: &Band, unit: Unit) {
        let window = Node {
            overflow: Overflow::clip(),
            ..at(rect)
        };
        let window = self.put(Some(within), window);
        let whole = band.whole * unit.size;
        let long = Rect {
            left: 0.0,
            top: 0.0,
            width: 2.0 * whole,
            height: rect.height,
        };
        let holder = self.put(Some(window), at(long));
        self.pieces[holder].turns = Some(Turning {
            whole,
            ahead: band.ahead * unit.size,
        });
        let unit = Unit {
            start: [0.0; 2],
            ..unit
        };
        for from in [0.0, band.whole] {
            for (place, what) in &band.things {
                let place = Rect {
                    left: from + place.left,
                    ..*place
                };
                self.decor(holder, &Decor::among(place, what.clone()), unit);
            }
        }
    }

    pub fn picture(
        &mut self,
        within: usize,
        rect: Rect,
        picture: &Picture,
        unit: Unit,
        turn: Option<Turn>,
    ) {
        let [above, under] = picture.round.map(|round| px(round * unit.size).into());
        let node = Node {
            border_radius: BorderRadius {
                top_left: above,
                top_right: above,
                bottom_left: under,
                bottom_right: under,
            },
            ..at(rect)
        };
        let node = self.put(Some(within), node);
        let tint = picture.tint.map(|tint| self.theme.palette.paint(tint));
        self.pieces[node].shows = Some(Shows {
            what: What::File(picture.from.clone()),
            tones: self.theme.tones.filter(|_| picture.toned),
            cut: picture.cut,
            tint: tint.map(colour),
            solid: f32::from(picture.solid) / 255.0,
            size: [rect.width, rect.height],
            unit: unit.size,
            turn,
            shaded: false,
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

    /// One of the buttons that stand beside each other, and all of them are equally high. A text among them is the one where the
    /// player is, and has a frame, as the files of the games have it around the name of a page.
    fn one_of_a_row(&mut self, holder: usize, part: usize) {
        let first = self.pieces.len();
        if let Kind::Text { text, .. } = &self.shown.tree.parts()[part].kind {
            let row = self.usable(holder, part, text);
            self.pieces[row].border = colour(self.theme.letters);
            self.pieces[row].node.border_radius = BorderRadius::ZERO;
        } else {
            self.part(holder, part);
        }
        if let [row, words, ..] = &mut self.pieces[first..] {
            row.node.justify_content = end(self.theme.set);
            words.node.flex_grow = 0.0;
        }
    }

    /// A part at its place, with everything in it that has none.
    fn placed(&mut self, root: usize, part: usize, placed: &Placed, unit: Unit) {
        let theme = self.lettered(placed.letters.as_ref(), unit.size);
        let (within, rect) = self.clipped(root, placed.clip, placed.rect, unit);
        if placed.hollow {
            self.hollow(within, part, rect);
            self.theme = theme;
            return;
        }
        self.room = rect.width;
        let kind = &self.shown.tree.parts()[part].kind;
        if let (Kind::Text { text, .. }, Some(_), false) = (kind, placed.letters, placed.in_a_row) {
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
        if placed.in_a_row {
            self.one_of_a_row(holder, part);
            self.theme = theme;
            return;
        }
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
            self.pieces[holder].border = colour(self.line_of_a_box());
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
