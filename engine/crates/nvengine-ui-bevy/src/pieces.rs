// SPDX-License-Identifier: GPL-3.0-only

//! A menu as boxes with a colour and text in them, which is what Bevy draws. It is plain data, so a
//! test can read it, and only what is other than before goes to Bevy.

use bevy::color::Color;
use bevy::text::FontWeight;
use bevy::ui::{
    AlignItems, BorderRadius, FlexDirection, JustifyContent, Node, Overflow, PositionType, UiRect,
    Val, percent, px,
};
use nvengine_ui::{Colour, Kind, Look, NodeId, Part, Scroll, Shown, Theme};

/// One box.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// The number of the box that it is in. That one always comes before it.
    pub within: Option<usize>,
    /// Its size and place.
    pub node: Node,
    pub ground: Color,
    pub border: Color,
    /// The text in it. Such a box holds no other.
    pub words: Option<Words>,
    /// How far what is in it is scrolled.
    pub down: f32,
    /// What it is of the menu, when somebody asks where that is.
    pub spot: Option<Spot>,
}

/// Text in a box.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub text: String,
    pub size: f32,
    pub weight: FontWeight,
    pub colour: Color,
}

/// What a box is of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    Part(NodeId),
    /// The line of a slider.
    Line(NodeId),
}

/// The boxes of what is on the screen.
pub fn pieces(shown: &Shown<'_>, theme: &Theme) -> Vec<Piece> {
    let tree = shown.tree;
    let mut has_list = vec![false; tree.parts().len()];
    for (at, part) in tree.parts().iter().enumerate() {
        if matches!(part.kind, Kind::List { .. }) {
            tree.around(at).for_each(|outer| has_list[outer] = true);
        }
    }
    let mut build = Build {
        shown,
        theme,
        has_list,
        pieces: Vec::new(),
    };
    build.menu();
    build.pieces
}

const fn colour(Colour([red, green, blue, solid]): Colour) -> Color {
    Color::srgba_u8(red, green, blue, solid)
}

/// Boxes below each other.
fn below(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        flex_shrink: 0.0,
        ..Node::DEFAULT
    }
}

/// Boxes beside each other.
fn beside(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(gap),
        flex_shrink: 0.0,
        ..Node::DEFAULT
    }
}

struct Build<'a> {
    shown: &'a Shown<'a>,
    theme: &'a Theme,
    /// Of each part, whether a list is in it.
    has_list: Vec<bool>,
    pieces: Vec<Piece>,
}

impl Build<'_> {
    fn put(&mut self, within: Option<usize>, node: Node) -> usize {
        self.pieces.push(Piece {
            within,
            node,
            ground: Color::NONE,
            border: Color::NONE,
            words: None,
            down: 0.0,
            spot: None,
        });
        self.pieces.len() - 1
    }

    /// A box with this colour behind it.
    fn filled(&mut self, within: usize, node: Node, ground: Colour) -> usize {
        let at = self.put(Some(within), node);
        self.pieces[at].ground = colour(ground);
        at
    }

    fn words(&mut self, within: usize, text: &str, size: f32, letters: Colour) -> usize {
        let at = self.put(Some(within), Node::DEFAULT);
        self.pieces[at].words = Some(Words {
            text: text.to_owned(),
            size,
            weight: FontWeight::NORMAL,
            colour: colour(letters),
        });
        at
    }

    fn bold(&mut self, at: usize) {
        if let Some(words) = &mut self.pieces[at].words {
            words.weight = FontWeight::SEMIBOLD;
        }
    }

    /// The veil over the world, the ground of the menu, the menu, and what the part with the focus is
    /// for.
    fn menu(&mut self) {
        let theme = self.theme;
        let parts = self.shown.tree.parts();
        let veil = Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..Node::DEFAULT
        };
        let veil = self.put(None, veil);
        self.pieces[veil].ground = colour(theme.veil);
        let is_wide = matches!(
            parts[0].kind,
            Kind::Column { wide: true } | Kind::List { wide: true }
        );
        // A menu with pages is as high on each of them, so what is below the pages stays where it is.
        let has_pages = parts
            .iter()
            .any(|part| matches!(part.kind, Kind::Tabs { .. }));
        let ground = Node {
            width: px(if is_wide { theme.wide } else { theme.narrow }),
            height: if has_pages { px(theme.high) } else { Val::Auto },
            max_width: percent(94),
            max_height: percent(90),
            // However long a word of a mod is, it ends with the menu.
            overflow: Overflow::clip(),
            padding: UiRect::axes(px(3.2 * theme.gap), px(2.8 * theme.gap)),
            border_radius: BorderRadius::all(px(1.8 * theme.round)),
            ..below(1.6 * theme.gap)
        };
        let ground = self.filled(veil, ground, theme.ground);
        if let Some(name) = self.shown.of_mod {
            let line = format!("{}: {name}", self.shown.texts.of_mod);
            let line = self.words(ground, &line, theme.quiet, theme.quiet_letters);
            self.pieces[line].node.flex_shrink = 0.0;
        }
        let first = self.pieces.len();
        self.part(ground, 0);
        // A menu that is higher than what is in it has its last parts at the lower end.
        self.pieces[first].node.flex_grow = 1.0;
        if parts.iter().any(|part| part.about.is_some()) {
            // It keeps its room, so nothing jumps when the focus goes to a part that has none.
            let about = Node {
                min_height: px(2.6 * theme.quiet),
                flex_shrink: 0.0,
                ..Node::DEFAULT
            };
            let about_box = self.put(Some(ground), about);
            let focus = self.shown.focus.map(|part| &parts[part]);
            let about = focus.and_then(|part| part.about.as_deref());
            let about = about.unwrap_or_default();
            self.words(about_box, about, theme.quiet, theme.quiet_letters);
        }
    }

    fn part(&mut self, within: usize, at: usize) {
        let shown = self.shown;
        let theme = self.theme;
        let part = &shown.tree.parts()[at];
        let first = self.pieces.len();
        match &part.kind {
            Kind::Column { .. } => {
                let column = self.put(Some(within), self.shrinks(at, below(theme.gap)));
                self.inside(column, part);
            }
            Kind::Row { even } => {
                let row = self.put(Some(within), beside(theme.gap));
                for &child in &part.children {
                    let first = self.pieces.len();
                    self.part(row, child);
                    let node = &mut self.pieces[first].node;
                    if *even {
                        node.flex_grow = 1.0;
                        node.flex_basis = px(0);
                        node.min_width = px(0);
                        // Buttons beside each other, such as those of a keyboard, have their text in the
                        // middle.
                        if matches!(shown.tree.parts()[child].kind, Kind::Button { .. }) {
                            node.justify_content = JustifyContent::Center;
                            self.pieces[first + 1].node.flex_grow = 0.0;
                        }
                    } else {
                        node.flex_shrink = 1.0;
                    }
                }
            }
            Kind::List { .. } => self.list(within, part),
            Kind::Tabs { shown: page } => {
                // A line under the pages sets apart what is below them.
                let node = Node {
                    flex_grow: 1.0,
                    padding: UiRect::bottom(px(1.6 * theme.gap)),
                    margin: UiRect::bottom(px(0.6 * theme.gap)),
                    border: UiRect::bottom(px(1)),
                    ..below(1.4 * theme.gap)
                };
                let tabs = self.put(Some(within), self.shrinks(at, node));
                self.pieces[tabs].border = colour(theme.quiet_letters.at(70));
                let names = self.put(Some(tabs), beside(theme.gap));
                for (number, &child) in part.children.iter().enumerate() {
                    self.name_of_page(names, child, number == *page);
                }
                let page = part.children[*page];
                let inside = self.put(Some(tabs), self.shrinks(page, below(theme.gap)));
                self.inside(inside, &shown.tree.parts()[page]);
            }
            // The tabs draw their pages.
            Kind::Page { .. } => {}
            Kind::Text { text, look } => {
                let (size, letters) = match look {
                    Look::Title => (theme.title, theme.letters),
                    Look::Heading => (theme.heading, theme.letters),
                    Look::Plain => (theme.plain, theme.letters),
                    Look::Quiet => (theme.quiet, theme.quiet_letters),
                    Look::Warning => (theme.plain, theme.warning),
                };
                let words = self.words(within, text, size, letters);
                let node = &mut self.pieces[words].node;
                node.flex_shrink = 0.0;
                if matches!(look, Look::Title | Look::Heading) {
                    node.margin = UiRect::bottom(px(0.6 * theme.gap));
                    self.bold(words);
                }
            }
            Kind::Button { text } => {
                self.usable(within, at, text);
            }
            Kind::Unknown { text } => self.unknown(within, at, text),
            Kind::Switch { on, .. } => self.switch(within, at, *on),
            Kind::Slider {
                value, least, most, ..
            } => {
                let control = self.control(within, at);
                self.line(control, Some(&part.id), [*least, *value, *most]);
                self.value(control, &value.to_string());
            }
            Kind::Choice {
                options, chosen, ..
            } => self.choice(within, at, options, *chosen),
            Kind::Field { value, .. } => self.field(within, at, value),
            Kind::Bar { value, most, .. } => {
                let control = self.control(within, at);
                self.line(control, None, [0, *value, *most]);
                self.value(control, &format!("{value} / {most}"));
            }
        }
        // What is in a part that is not known stands below its button and is no piece of it.
        let is_button = matches!(part.kind, Kind::Unknown { .. }) && part.action.is_some();
        if let Some(piece) = self.pieces.get_mut(first + usize::from(is_button)) {
            piece.spot = Some(Spot::Part(part.id.clone()));
        }
    }

    fn inside(&mut self, within: usize, part: &Part) {
        for &child in &part.children {
            self.part(within, child);
        }
    }

    /// A box that gets smaller than what is in it, when a list in it can scroll.
    fn shrinks(&self, at: usize, node: Node) -> Node {
        if !self.has_list[at] {
            return node;
        }
        Node {
            flex_shrink: 1.0,
            min_height: px(0),
            ..node
        }
    }

    /// A list, with a mark at its side that says where in it the player is.
    fn list(&mut self, within: usize, part: &Part) {
        let theme = self.theme;
        let scroll = self.shown.scroll.get(&part.id).copied();
        let Scroll { down, view, all } = scroll.unwrap_or_default();
        // Less than a gap is only how the parts fall on whole pixels.
        let is_long = all > view + theme.gap;
        let list = Node {
            flex_shrink: 1.0,
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..below(theme.gap)
        };
        let list = self.put(Some(within), list);
        self.pieces[list].down = down;
        let inside = Node {
            padding: UiRect::right(px(if is_long { 2.0 * theme.gap } else { 0.0 })),
            ..below(theme.gap)
        };
        let inside = self.put(Some(list), inside);
        self.inside(inside, part);
        if is_long {
            // The mark scrolls along with the list, so it goes down by that much more.
            let mark = Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(down + down * view / all),
                width: px(0.6 * theme.gap),
                height: px(view * view / all),
                border_radius: BorderRadius::all(px(0.3 * theme.gap)),
                ..Node::DEFAULT
            };
            self.filled(list, mark, theme.quiet_letters.at(110));
        }
    }

    /// The box of a part that can be used, with its text. It says that it has the focus.
    fn usable(&mut self, within: usize, at: usize, text: &str) -> usize {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        let node = Node {
            min_height: px(theme.row),
            padding: UiRect::axes(px(1.8 * theme.gap), px(0.6 * theme.gap)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(theme.round)),
            ..beside(2.0 * theme.gap)
        };
        let ground = if has_focus {
            theme.focus
        } else if part.is_used() {
            theme.part
        } else {
            // A bar looks like nothing that one can press, and what is off nearly so.
            theme.part.at(if part.off { 110 } else { 0 })
        };
        let row = self.filled(within, node, ground);
        // The box is as large without the line as with it.
        let line = if has_focus { theme.accent } else { ground };
        self.pieces[row].border = colour(line);
        let letters = if part.off {
            theme.quiet_letters
        } else {
            theme.letters
        };
        let words = self.words(row, text, theme.plain, letters);
        self.pieces[words].node.flex_grow = 1.0;
        row
    }

    /// The box on the right side of a part, for its value.
    fn control(&mut self, within: usize, at: usize) -> usize {
        let theme = self.theme;
        let text = self.shown.tree.parts()[at].kind.text();
        let row = self.usable(within, at, text);
        // The text takes the room that the value leaves.
        let words = &mut self.pieces[row + 1].node;
        words.flex_basis = px(0);
        words.min_width = px(0);
        let control = Node {
            width: percent(48),
            justify_content: JustifyContent::End,
            ..beside(1.6 * theme.gap)
        };
        self.put(Some(row), control)
    }

    /// The letters of a value.
    fn value(&mut self, within: usize, text: &str) -> usize {
        let letters = self.theme.letters;
        self.words(within, text, self.theme.plain, letters)
    }

    fn name_of_page(&mut self, within: usize, at: usize, is_shown: bool) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let text = part.kind.text();
        let has_focus = self.shown.focus == Some(at);
        let node = Node {
            padding: UiRect::axes(px(1.6 * theme.gap), px(0.7 * theme.gap)),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(theme.round)),
            ..below(0.5 * theme.gap)
        };
        let ground = if has_focus {
            theme.focus.at(255)
        } else {
            theme.part.at(0)
        };
        let name = self.filled(within, node, ground);
        if has_focus {
            self.pieces[name].border = colour(theme.accent);
        }
        self.pieces[name].spot = Some(Spot::Part(part.id.clone()));
        let letters = if is_shown {
            theme.letters
        } else {
            theme.quiet_letters
        };
        let words = self.words(name, text, theme.plain, letters);
        if is_shown {
            self.bold(words);
        }
        let line = Node {
            height: px(3),
            border_radius: BorderRadius::all(px(1.5)),
            ..Node::DEFAULT
        };
        let shown = if is_shown {
            theme.accent
        } else {
            theme.accent.at(0)
        };
        self.filled(name, line, shown);
    }

    fn switch(&mut self, within: usize, at: usize, on: bool) {
        let theme = self.theme;
        let texts = self.shown.texts;
        let control = self.control(within, at);
        let words = if on { texts.on } else { texts.off };
        self.words(control, words, theme.plain, theme.letters);
        let height = 0.56 * theme.row;
        let hole = Node {
            width: px(1.85 * height),
            height: px(height),
            padding: UiRect::all(px(0.14 * height)),
            border_radius: BorderRadius::all(px(height / 2.0)),
            justify_content: if on {
                JustifyContent::End
            } else {
                JustifyContent::Start
            },
            ..beside(0.0)
        };
        let ground = if on {
            theme.accent
        } else {
            theme.quiet_letters.at(90)
        };
        let hole = self.filled(control, hole, ground);
        let knob = Node {
            width: px(0.72 * height),
            height: px(0.72 * height),
            border_radius: BorderRadius::all(px(0.36 * height)),
            ..Node::DEFAULT
        };
        let knob_colour = if on {
            theme.ground.at(255)
        } else {
            theme.letters
        };
        self.filled(hole, knob, knob_colour);
    }

    /// A line that is full up to the value. That of a slider has a knob, and it is told where it is.
    fn line(&mut self, within: usize, slider: Option<&NodeId>, [least, value, most]: [i64; 3]) {
        let theme = self.theme;
        let full = percent(100.0 * part_of(value, least, most));
        let knob = 1.1 * theme.plain;
        // The box is as high as the knob, so the mouse has something to aim at.
        let node = Node {
            flex_grow: 1.0,
            height: px(knob),
            ..beside(0.0)
        };
        let all = self.put(Some(within), node);
        let line = |width: Val| Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width,
            top: px(0.38 * knob),
            height: px(0.24 * knob),
            border_radius: BorderRadius::all(px(0.12 * knob)),
            ..Node::DEFAULT
        };
        self.filled(all, line(percent(100)), theme.quiet_letters.at(90));
        self.filled(all, line(full), theme.accent);
        if let Some(id) = slider {
            self.pieces[all].spot = Some(Spot::Line(id.clone()));
            let node = Node {
                position_type: PositionType::Absolute,
                left: full,
                width: px(knob),
                height: px(knob),
                margin: UiRect::left(px(-knob / 2.0)),
                border_radius: BorderRadius::all(px(knob / 2.0)),
                ..Node::DEFAULT
            };
            self.filled(all, node, theme.letters);
        }
    }

    fn choice(&mut self, within: usize, at: usize, options: &[String], chosen: usize) {
        let theme = self.theme;
        let control = self.control(within, at);
        let arrow = |is_there: bool| {
            if is_there {
                theme.accent
            } else {
                theme.quiet_letters.at(70)
            }
        };
        self.words(control, "\u{2039}", theme.heading, arrow(chosen > 0));
        self.value(control, &options[chosen]);
        let is_there = chosen + 1 < options.len();
        self.words(control, "\u{203a}", theme.heading, arrow(is_there));
    }

    fn field(&mut self, within: usize, at: usize, value: &str) {
        let theme = self.theme;
        let has_focus = self.shown.focus == Some(at);
        let writing = self.shown.writing.filter(|_| has_focus);
        let control = self.control(within, at);
        let node = Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            min_height: px(0.7 * theme.row),
            padding: UiRect::axes(px(theme.gap), px(0.4 * theme.gap)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(0.6 * theme.round)),
            ..beside(0.0)
        };
        let hole = self.filled(control, node, theme.veil.at(255));
        if writing.is_some() {
            self.pieces[hole].border = colour(theme.accent);
        }
        match writing {
            Some(writing) => self.value(hole, &format!("{writing}|")),
            None if value.is_empty() => {
                let empty = self.shown.texts.empty;
                self.words(hole, empty, theme.quiet, theme.quiet_letters)
            }
            None => self.words(hole, value, theme.quiet, theme.letters),
        };
    }

    /// A part that this engine does not know: its text or a button with it, and what is in it below.
    fn unknown(&mut self, within: usize, at: usize, text: &str) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let column = self.put(Some(within), self.shrinks(at, below(theme.gap)));
        if part.action.is_some() {
            self.usable(column, at, text);
        } else if !text.is_empty() {
            self.words(column, text, theme.plain, theme.letters);
        }
        self.inside(column, part);
    }
}

/// How far a value is on its way from the least to the most: between 0 and 1.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "it is the length of a line on the screen"
)]
fn part_of(value: i64, least: i64, most: i64) -> f32 {
    let [value, least, most] = [value, least, most].map(|number| number as f64);
    (((value - least) / (most - least)) as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
