// SPDX-License-Identifier: GPL-3.0-only

//! The menus as plain text: for tests, and for whoever hears the screen instead of seeing it.

use crate::model::NodeId;
use crate::parts::{Kind, Look};
use crate::places::{Places, Rect};
use crate::renderer::{Shown, UiRenderer};
use crate::theme::Theme;
use crate::tree::Part;

/// Writes the menu on top as lines of text. A letter is one wide and a line is one high, and that is
/// where it says the parts are.
#[derive(Debug, Clone)]
pub struct PlainText {
    text: String,
    places: Option<Places>,
    /// The most lines that a list has.
    lines: usize,
}

impl Default for PlainText {
    fn default() -> Self {
        Self::with_lists_of(usize::MAX)
    }
}

impl PlainText {
    /// One whose lists show this many lines and scroll when there are more.
    #[must_use]
    pub const fn with_lists_of(lines: usize) -> Self {
        Self {
            text: String::new(),
            places: None,
            lines,
        }
    }

    /// What was drawn last. The part with the focus has `>` in front of it, and what it is for is the
    /// last line. Below that a menu of a mod has the name of the mod.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl UiRenderer for PlainText {
    fn draw(&mut self, shown: Option<&Shown<'_>>, _: &Theme) {
        let mut all = Block::default();
        if let Some(shown) = shown {
            all = self.block(shown, 0);
            let focus = shown.focus.map(|part| &shown.tree.parts()[part]);
            if let Some(about) = focus.and_then(|part| part.about.as_ref()) {
                all.lines.extend([String::new(), about.clone()]);
            }
            if let Some(name) = shown.of_mod {
                all.lines.push(format!("{}: {name}", shown.texts.of_mod));
            }
        }
        let lines: Vec<_> = all.lines.iter().map(|line| line.trim_end()).collect();
        self.text = lines.join("\n");
        self.places = Some(all.places);
    }

    fn places(&mut self) -> Option<Places> {
        self.places.take()
    }
}

impl PlainText {
    /// A part with everything in it.
    fn block(&self, shown: &Shown<'_>, at: usize) -> Block {
        let part = &shown.tree.parts()[at];
        let mark = if shown.focus == Some(at) { "> " } else { "  " };
        let own = line(shown, part, at);
        let own = if shown.tree.is_used(at) {
            format!("{mark}{own}")
        } else {
            own
        };
        let inside = |keep: fn(&Kind) -> bool| {
            let children = if keep(&part.kind) {
                &part.children[..]
            } else {
                &[]
            };
            children.iter().map(|&child| self.block(shown, child))
        };
        let mut block = Block::default();
        match &part.kind {
            Kind::Column { .. } => inside(|_| true).for_each(|child| block.below(child)),
            Kind::Row { .. } => inside(|_| true).for_each(|child| block.beside(child)),
            Kind::List { .. } => {
                inside(|_| true).for_each(|child| block.below(child));
                let scroll = shown.scroll.get(&part.id).copied();
                let down = block.cut(scroll.unwrap_or_default().down, self.lines);
                block.places.scroll.insert(part.id.clone(), down);
            }
            Kind::Tabs { shown: page, .. } => {
                for &page in &part.children {
                    block.beside(self.block(shown, page));
                }
                for &child in &shown.tree.parts()[part.children[*page]].children {
                    block.below(self.block(shown, child));
                }
            }
            // What is on a page comes below the names of all pages.
            Kind::Page { .. } => block = Block::of(&part.id, &own),
            _ => {
                if !own.trim().is_empty() {
                    block = Block::of(&part.id, &own);
                }
                inside(|_| true).for_each(|child| block.below(child));
                return block;
            }
        }
        let all = block.size();
        block.places.parts.entry(part.id.clone()).or_insert(all);
        block
    }
}

/// What a part says about itself, with its value.
fn line(shown: &Shown<'_>, part: &Part, at: usize) -> String {
    let own = match &part.kind {
        Kind::Text { text, look } => match look {
            Look::Title | Look::Written => format!("# {text}"),
            Look::Heading => format!("## {text}"),
            Look::Warning => format!("! {text}"),
            Look::Plain | Look::Quiet => text.clone(),
        },
        Kind::Page { title } => {
            let is_shown = part
                .parent
                .is_none_or(|tabs| shown.tree.is_shown_in(tabs, at));
            let mark = if is_shown { "*" } else { "" };
            format!("[{title}{mark}]")
        }
        Kind::Unknown { text } if part.action.is_none() => text.clone(),
        Kind::Moon { text, .. } | Kind::Spot { text, .. } => text.clone(),
        Kind::Picture { .. } | Kind::Spinner { .. } => String::new(),
        Kind::Goal { text, done } => format!("[{}] {text}", if *done { "x" } else { " " }),
        Kind::Button { text } | Kind::Unknown { text } => format!("[{text}]"),
        kind => format!("{}: {}", kind.text(), stands(shown, part, at)),
    };
    let own = match note_beside(part) {
        Some(note) => format!("{own} {note}"),
        None => own,
    };
    let own = if part.changed {
        format!("{own} *")
    } else {
        own
    };
    if part.off || part.locked {
        return format!("{own} ({})", shown.texts.cannot_be_used);
    }
    own
}

/// The value of a part, as text.
fn stands(shown: &Shown<'_>, part: &Part, at: usize) -> String {
    let texts = shown.texts;
    match &part.kind {
        Kind::Switch { on, .. } => (if *on { texts.on } else { texts.off }).to_owned(),
        Kind::Slider {
            value, least, most, ..
        } => format!("{value} ({least}\u{2013}{most})"),
        Kind::Choice {
            options, chosen, ..
        } => {
            format!("{} ({})", options[*chosen], options.join(", "))
        }
        Kind::Field { value, .. } => match shown.writing.filter(|_| shown.focus == Some(at)) {
            Some(writing) => format!("{writing}|"),
            None if value.is_empty() => texts.empty.to_owned(),
            None => value.clone(),
        },
        Kind::Bar { value, most, .. } => match &part.note {
            Some(note) => note.clone(),
            None => format!("{value}/{most}"),
        },
        _ => String::new(),
    }
}

/// What stands beside the text of a part. The note of a bar is its value in other words and stands in its place.
fn note_beside(part: &Part) -> Option<&str> {
    let is_value = matches!(part.kind, Kind::Bar { .. });
    part.note.as_deref().filter(|_| !is_value)
}

/// What to say when the focus came to a part or its value is another one: what it is called, what it
/// is, how it stands and what it is for.
#[must_use]
pub fn spoken(shown: &Shown<'_>) -> Option<String> {
    let at = shown.focus?;
    let part = &shown.tree.parts()[at];
    let texts = shown.texts;
    let what = match part.kind {
        Kind::Button { .. } | Kind::Unknown { .. } => texts.button,
        Kind::Switch { .. } => texts.switch,
        Kind::Slider { .. } => texts.slider,
        Kind::Choice { .. } => texts.choice,
        Kind::Field { .. } => texts.field,
        Kind::Page { .. } => texts.page,
        _ => "",
    };
    let stands = stands(shown, part, at);
    let locked = if part.locked {
        texts.cannot_be_used
    } else {
        ""
    };
    let changed = if part.changed { texts.is_changed } else { "" };
    let note = note_beside(part).unwrap_or_default();
    let said = [part.kind.text(), note, what, &stands, changed, locked];
    let said: Vec<_> = said.into_iter().filter(|said| !said.is_empty()).collect();
    let about = part.about.as_ref().map(|about| format!(" {about}"));
    Some(format!("{}.{}", said.join(", "), about.unwrap_or_default()))
}

/// Lines of text, and where in them the parts are.
#[derive(Debug, Default)]
struct Block {
    lines: Vec<String>,
    places: Places,
}

impl Block {
    fn of(id: &NodeId, text: &str) -> Self {
        let mut block = Self {
            lines: text.lines().map(str::to_owned).collect(),
            places: Places::new(),
        };
        let all = block.size();
        block.places.lines.insert(id.clone(), all);
        block.places.parts.insert(id.clone(), all);
        block
    }

    fn width(&self) -> usize {
        let widths = self.lines.iter().map(|line| line.chars().count());
        widths.max().unwrap_or_default()
    }

    fn size(&self) -> Rect {
        Rect {
            left: 0.0,
            top: 0.0,
            width: small(self.width()),
            height: small(self.lines.len()),
        }
    }

    fn take(&mut self, mut places: Places, [right, down]: [usize; 2]) {
        for rect in places.parts.values_mut().chain(places.lines.values_mut()) {
            rect.left += small(right);
            rect.top += small(down);
        }
        self.places.parts.extend(places.parts);
        self.places.lines.extend(places.lines);
        self.places.scroll.extend(places.scroll);
    }

    fn below(&mut self, other: Self) {
        self.take(other.places, [0, self.lines.len()]);
        self.lines.extend(other.lines);
    }

    fn beside(&mut self, other: Self) {
        let right = match self.width() {
            0 => 0,
            width => width + 2,
        };
        self.take(other.places, [right, 0]);
        let lines = self.lines.len().max(other.lines.len());
        self.lines.resize(lines, String::new());
        for (line, more) in self.lines.iter_mut().zip(other.lines) {
            let room = right - line.chars().count();
            line.extend(std::iter::repeat_n(' ', room));
            line.push_str(&more);
        }
    }

    /// Leaves this many lines from this one on, and says how many are gone above them.
    fn cut(&mut self, down: f32, lines: usize) -> f32 {
        let last = self.lines.len().saturating_sub(lines);
        let first = (0..last).find(|&line| small(line) >= down).unwrap_or(last);
        self.lines.drain(..first);
        self.lines.truncate(lines);
        let down = small(first);
        for rect in self
            .places
            .parts
            .values_mut()
            .chain(self.places.lines.values_mut())
        {
            rect.top -= down;
        }
        down
    }
}

/// A number of letters or lines as a place.
fn small(number: usize) -> f32 {
    f32::from(u16::try_from(number).unwrap_or(u16::MAX))
}
