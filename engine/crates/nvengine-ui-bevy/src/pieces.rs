// SPDX-License-Identifier: GPL-3.0-only

//! A menu as boxes with a colour and text in them, which is what Bevy draws. It is plain data, so a
//! test can read it, and only what is other than before goes to Bevy.

mod dots;
mod modern;
mod placed;
mod worn;

use bevy::color::{Alpha, Color};
use bevy::text::FontWeight;
use bevy::ui::{
    AlignItems, BorderRadius, FlexDirection, JustifyContent, Node, Overflow, PositionType, UiRect,
    Val, percent, px,
};
use nvengine_ui::tiles::GameFonts;
use nvengine_ui::{
    Arrangement, Colour, Dress, Font, Kind, Look, NodeId, Outfit, Part, Scroll, Shown, Side, Theme,
};

use crate::art::Shows;
use crate::display::Turning;
use crate::letters::Written;
use crate::measure;
use crate::spinner::Spins;

pub use dots::whole_lines;
pub use modern::Fade;
pub use placed::at;

/// One box.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// The number of the box that it is in. That one always comes before it.
    pub within: Option<usize>,
    /// Its size and place.
    pub node: Node,
    pub ground: Color,
    pub border: Color,
    /// The colours from its top to its bottom, or from its left to its right, instead of one ground.
    pub fade: Option<(Fade, bool)>,
    /// A field of this colour as large as it, with edges that are this soft: how far they go over into nothing is five and a half
    /// times as much.
    pub soft: Option<(Color, f32)>,
    /// The picture in it.
    pub shows: Option<Shows>,
    /// What turns in it.
    pub spins: Option<Spins>,
    /// It is a band that goes past as the player turns.
    pub turns: Option<Turning>,
    /// The text in it. Such a box holds no other.
    pub words: Option<Words>,
    /// The text in it in letters of the game. Such a box holds no other either.
    pub written: Option<Written>,
    /// How far what is in it is scrolled.
    pub down: f32,
    /// What it is of the menu, when somebody asks where that is.
    pub spot: Option<Spot>,
}

/// Text in a box.
#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub text: String,
    pub font: Font,
    pub size: f32,
    pub weight: FontWeight,
    /// How high a line is, as a part of how high the letters are.
    pub line: f32,
    pub colour: Color,
    /// At which side of the box its lines stand.
    pub set: Side,
    /// Whether it goes on in the next line when there is no more room.
    pub breaks: bool,
}

/// What a box is of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Spot {
    Part(NodeId),
    /// The line of a slider.
    Line(NodeId),
    /// The arrow of a choice that leads to the word before.
    Before(NodeId),
}

impl Piece {
    /// A box of which nothing is seen yet.
    fn new(within: Option<usize>, node: Node) -> Self {
        Self {
            within,
            node,
            ground: Color::NONE,
            border: Color::NONE,
            fade: None,
            soft: None,
            shows: None,
            spins: None,
            turns: None,
            words: None,
            written: None,
            down: 0.0,
            spot: None,
        }
    }
}

/// Makes everything in these boxes less solid. `solid` goes from 0 to 1.
pub fn lighter(pieces: &mut [Piece], solid: f32) {
    let less = |colour: &mut Color| *colour = colour.with_alpha(colour.alpha() * solid);
    for piece in pieces {
        less(&mut piece.ground);
        less(&mut piece.border);
        if let Some((fade, _)) = &mut piece.fade {
            for (_, colour) in fade {
                less(colour);
            }
        }
        if let Some((colour, _)) = &mut piece.soft {
            less(colour);
        }
        if let Some(shows) = &mut piece.shows {
            shows.solid *= solid;
        }
        if let Some(words) = &mut piece.words {
            less(&mut words.colour);
        }
        if let Some(written) = &mut piece.written {
            written.colours().for_each(less);
        }
    }
}

/// Puts a soft dark shade behind every picture and every letter of the player's game in these boxes. It is a part of their
/// textures, so nothing more is drawn.
pub fn shaded(pieces: &mut [Piece]) {
    for piece in pieces {
        if let Some(shows) = &mut piece.shows {
            shows.shaded = true;
        }
        if let Some(written) = &mut piece.written {
            written.shaded = true;
        }
    }
}

/// The boxes of what is on the screen. `screen` is how wide and how high that is, in the unit of the theme.
pub fn pieces(shown: &Shown<'_>, theme: &Theme, screen: [f32; 2]) -> Vec<Piece> {
    let mut build = Build::new(shown, theme);
    match shown.arrangement {
        Some(arrangement) => build.arranged(arrangement, screen),
        None => build.menu(screen[0]),
    }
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
    /// How everything looks that is drawn next.
    theme: Theme,
    /// Where the parts stand, when they have places.
    arrangement: Option<&'a Arrangement>,
    /// The fonts of the game that its letters can have.
    fonts: Option<&'a GameFonts>,
    /// What it wears of the game.
    outfit: Option<&'a Outfit>,
    /// Whether nobody asks where the parts are, because nobody can use them.
    is_below: bool,
    /// How wide it is where the next part goes. It has no end as long as nobody knows that.
    room: f32,
    /// Of each part, whether a list is in it.
    has_list: Vec<bool>,
    pieces: Vec<Piece>,
    /// How large a number of the arrangement is.
    unit: f32,
}

impl<'a> Build<'a> {
    fn new(shown: &'a Shown<'a>, theme: &Theme) -> Self {
        let tree = shown.tree;
        let mut has_list = vec![false; tree.parts().len()];
        for (at, part) in tree.parts().iter().enumerate() {
            if matches!(part.kind, Kind::List { .. }) {
                tree.around(at).for_each(|outer| has_list[outer] = true);
            }
        }
        Self {
            shown,
            theme: *theme,
            arrangement: None,
            fonts: None,
            outfit: None,
            is_below: false,
            room: f32::INFINITY,
            has_list,
            pieces: Vec::new(),
            unit: 1.0,
        }
    }

    fn put(&mut self, within: Option<usize>, node: Node) -> usize {
        self.pieces.push(Piece::new(within, node));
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
            font: self.theme.font,
            size,
            weight: FontWeight::NORMAL,
            line: LINE_OF_TEXT,
            colour: colour(letters),
            set: self.theme.set,
            breaks: self.theme.lines != 1,
        });
        at
    }

    /// A round corner, in a look that has any.
    fn round(&self, by: f32) -> BorderRadius {
        BorderRadius::all(px(if self.theme.round > 0.0 { by } else { 0.0 }))
    }

    /// The letters of what is on a part that can be used.
    fn letters_of(&self, at: usize) -> Colour {
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        match (part.off || part.locked, has_focus) {
            (false, false) => self.theme.letters,
            (false, true) => self.theme.bright,
            (true, false) => self.theme.faint,
            // It is seen where the focus is, and that nothing happens with it.
            (true, true) if self.theme.bare => self.theme.bright.dimmed(62),
            (true, true) => self.theme.quiet_letters,
        }
    }

    fn bold(&mut self, at: usize) {
        if let Some(words) = &mut self.pieces[at].words {
            words.weight = FontWeight::SEMIBOLD;
        }
    }

    fn heading(&mut self, at: usize) {
        self.bold(at);
        let font = self.theme.title_font;
        if let Some(words) = &mut self.pieces[at].words {
            words.font = font;
        }
    }

    /// The veil over the world, the ground of the menu, the menu, and what the part with the focus is
    /// for.
    fn menu(&mut self, screen: f32) {
        /// It takes no more of the screen than this.
        const MOST: f32 = 94.0;
        let theme = self.theme;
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
        let parts = self.shown.tree.parts();
        let is_wide = matches!(
            parts[0].kind,
            Kind::Column { wide: true } | Kind::List { wide: true }
        );
        // A menu with pages is as high on each of them, so what is below the pages stays where it is.
        let has_pages = parts
            .iter()
            .any(|part| matches!(part.kind, Kind::Tabs { .. }));
        let wide = if is_wide { theme.wide } else { theme.narrow };
        if theme.modern && screen.is_finite() {
            self.room = wide.min(MOST / 100.0 * screen) - 2.0 * LINE;
        }
        let ground = Node {
            width: px(wide),
            height: if has_pages { px(theme.high) } else { Val::Auto },
            max_width: percent(MOST),
            max_height: percent(90),
            ..Node::DEFAULT
        };
        self.ground(veil, &ground);
    }

    /// The box of the whole menu, with the mod whose menu it is, the menu, and what the part with the focus is for.
    fn ground(&mut self, within: usize, node: &Node) {
        let theme = self.theme;
        let parts = self.shown.tree.parts();
        let ground = Node {
            // However long a word of a mod is, it ends with the menu.
            overflow: Overflow::clip(),
            padding: UiRect::axes(px(3.2 * theme.gap), px(2.8 * theme.gap)),
            border: UiRect::all(px(if theme.bare || theme.modern {
                LINE
            } else {
                0.0
            })),
            border_radius: self.round(1.8 * theme.round),
            flex_shrink: 1.0,
            min_height: px(0),
            ..below(1.6 * theme.gap)
        };
        let ground = Node {
            width: node.width,
            height: node.height,
            max_width: node.max_width,
            max_height: node.max_height,
            flex_grow: node.flex_grow,
            ..ground
        };
        let around = self.room;
        let ground = if theme.modern {
            // Entries and texts are away from its sides by themselves.
            let ground = Node {
                padding: UiRect::axes(px(theme.gap), px(2.0 * theme.gap)),
                row_gap: px(theme.gap),
                ..ground
            };
            self.room -= 2.0 * theme.gap;
            // The menu below it does not shine through its letters.
            self.panel(within, ground, 2.0 * theme.round, theme.ground.at(255))
        } else {
            self.filled(within, ground, theme.ground)
        };
        if !theme.modern {
            self.pieces[ground].border = colour(theme.accent);
        }
        if let Some(name) = self.shown.of_mod {
            let line = format!("{}: {name}", self.shown.texts.of_mod);
            let line = self.words(ground, &line, theme.quiet, theme.quiet_letters);
            self.pieces[line].node.flex_shrink = 0.0;
            self.aside(line);
        }
        let first = self.pieces.len();
        self.part(ground, 0);
        // A menu that is higher than what is in it has its last parts at the lower end.
        self.pieces[first].node.flex_grow = 1.0;
        let elsewhere = self.arrangement.is_some_and(|all| all.about.is_some());
        if parts.iter().any(|part| part.about.is_some()) && !elsewhere {
            // It keeps its room, so nothing jumps when the focus goes to a part that has none.
            let about = Node {
                min_height: px(2.6 * theme.quiet),
                flex_shrink: 0.0,
                ..Node::DEFAULT
            };
            let about_box = self.put(Some(ground), about);
            self.words(about_box, self.about(), theme.quiet, theme.quiet_letters);
            self.aside(about_box);
        }
        self.room = around;
    }

    /// In a modern menu a line of text begins where the words of the entries begin.
    fn aside(&mut self, piece: usize) {
        if self.theme.modern {
            self.pieces[piece].node.padding = UiRect::horizontal(px(modern::INSIDE));
        }
    }

    /// The sentence about the part with the focus.
    fn about(&self) -> &'a str {
        let focus = self.shown.focus.map(|part| &self.shown.tree.parts()[part]);
        let about = focus.and_then(|part| part.about.as_deref());
        about.unwrap_or_default()
    }

    /// Whether a part has a place of its own, so that it is not drawn where the part around it is.
    fn is_placed(&self, at: usize) -> bool {
        let id = &self.shown.tree.parts()[at].id;
        self.arrangement
            .is_some_and(|all| all.placed.contains_key(id))
    }

    /// How a part looks that has no place of its own, when somebody says it.
    fn dress(&self, at: usize) -> Option<&'a Dress> {
        let id = &self.shown.tree.parts()[at].id;
        self.arrangement.and_then(|all| all.dress.get(id))
    }

    /// The room between parts below each other in this one.
    fn gap(&self, at: usize) -> f32 {
        let gap = self.dress(at).and_then(|dress| dress.gap);
        let gap = gap.map(|gap| gap * self.unit);
        gap.unwrap_or(if self.theme.modern {
            modern::BETWEEN
        } else {
            self.theme.gap
        })
    }

    /// A part below or beside those before it, unless it stands elsewhere or nowhere.
    fn part_inside(&mut self, within: usize, at: usize) -> bool {
        let has_no_place = self.arrangement.is_none() && self.shown.tree.parts()[at].beside;
        let is_here = !self.is_placed(at) && !has_no_place;
        if is_here {
            let letters = self.dress(at).and_then(|dress| dress.letters);
            let theme = self.lettered(letters.as_ref(), self.unit);
            self.part(within, at);
            self.theme = theme;
        }
        is_here
    }

    /// Whether somebody says how this part looks.
    fn is_dressed(&self, at: usize) -> bool {
        self.dress(at).is_some_and(|dress| dress.letters.is_some())
    }

    fn part(&mut self, within: usize, at: usize) {
        let shown = self.shown;
        let theme = self.theme;
        let part = &shown.tree.parts()[at];
        let first = self.pieces.len();
        match &part.kind {
            Kind::Column { .. } => {
                let column = self.put(Some(within), self.shrinks(at, below(self.gap(at))));
                self.inside(column, part);
            }
            Kind::Row { even } => self.in_a_row(within, at, *even),
            Kind::List { .. } => {
                self.list(within, at, |build, inside| build.inside(inside, part));
            }
            Kind::Tabs { shown: page, .. } => self.tabs(within, at, *page),
            // The tabs draw their pages, and a menu that has one of the others says where it is.
            Kind::Page { .. }
            | Kind::Moon { .. }
            | Kind::Picture { .. }
            | Kind::Spinner { .. }
            | Kind::Spot { .. } => {}
            Kind::Text { text, look } if theme.modern => {
                self.text_in_a_box(within, at, text, *look);
            }
            Kind::Text { text, look } => {
                let (size, letters) = match look {
                    Look::Title | Look::Written => (theme.title, theme.letters),
                    Look::Heading => (theme.heading, theme.letters),
                    Look::Plain => (theme.plain, theme.letters),
                    Look::Quiet => (theme.quiet, theme.quiet_letters),
                    Look::Warning => (theme.plain, theme.warning),
                };
                let words = self.words(within, text, size, letters);
                let node = &mut self.pieces[words].node;
                node.flex_shrink = 0.0;
                if matches!(look, Look::Title | Look::Heading | Look::Written) {
                    node.margin = UiRect::bottom(px(0.6 * theme.gap));
                    self.heading(words);
                }
            }
            Kind::Button { text } => {
                self.usable(within, at, text);
            }
            Kind::Unknown { text } => self.unknown(within, at, text),
            Kind::Switch { on, .. } => self.switch(within, at, *on),
            Kind::Slider {
                value, least, most, ..
            } if theme.modern => {
                let range = [*least, *value, *most];
                self.row_with_a_line(within, at, range, &value.to_string());
            }
            Kind::Slider {
                value, least, most, ..
            } => {
                let control = self.control(within, at);
                self.line(control, at, [*least, *value, *most]);
                let ends = [least, most].map(|end| end.to_string().len());
                // Most go up to 100 or a little more, so those with less have as much room.
                self.number(control, at, &value.to_string(), ends[0].max(ends[1]).max(3));
            }
            Kind::Choice {
                options, chosen, ..
            } => self.choice(within, at, options, *chosen),
            Kind::Field { value, .. } => self.field(within, at, value),
            Kind::Goal { text, done } => self.goal(within, text, *done),
            Kind::Bar { text, value, most } if theme.modern => {
                let is_in = part.parent.map(|around| &shown.tree.parts()[around].kind);
                if matches!(is_in, Some(Kind::Row { even: true })) {
                    self.tile(within, text, *value, *most);
                } else {
                    let number = format!("{value} / {most}");
                    self.row_with_a_line(within, at, [0, *value, *most], &number);
                }
            }
            Kind::Bar { value, most, .. } => {
                let control = self.control(within, at);
                self.line(control, at, [0, *value, *most]);
                let number = part.note.clone();
                let number = number.unwrap_or_else(|| format!("{value} / {most}"));
                let longest = number.len().max(format!("{most} / {most}").len());
                self.number(control, at, &number, longest);
            }
        }
        // What is in a part that is not known stands below its button and is no piece of it.
        let is_button = matches!(part.kind, Kind::Unknown { .. }) && part.action.is_some();
        self.told(first + usize::from(is_button), at);
    }

    /// Parts beside each other. When they are even, all are equally wide.
    fn in_a_row(&mut self, within: usize, at: usize, even: bool) {
        let shown = self.shown;
        let theme = self.theme;
        let parts = shown.tree.parts();
        let gap = self.dress(at).and_then(|dress| dress.gap);
        let gap = gap.map_or(theme.gap, |gap| gap * self.unit);
        let row = self.put(Some(within), beside(gap));
        let around = self.room;
        if even {
            let all = u16::try_from(parts[at].children.len()).unwrap_or(u16::MAX);
            let all = f32::from(all.max(1));
            self.room = (self.room - (all - 1.0) * gap) / all;
        }
        for &child in &parts[at].children {
            let first = self.pieces.len();
            if !self.part_inside(row, child) {
                continue;
            }
            if !even && let Some(letters) = self.dress(child).and_then(|dress| dress.letters) {
                let text = parts[child].kind.text();
                let width = measure::width(letters.font, letters.size * self.unit, text);
                self.room = (self.room - width.min(self.room) - gap).max(0.0);
            }
            let node = &mut self.pieces[first].node;
            if even {
                node.flex_grow = 1.0;
                node.flex_basis = px(0);
                node.min_width = px(0);
                // Buttons beside each other, such as those of a keyboard, have their text in the middle.
                if matches!(parts[child].kind, Kind::Button { .. }) {
                    node.justify_content = JustifyContent::Center;
                    node.padding = UiRect::axes(px(0.4 * theme.gap), node.padding.top);
                    self.pieces[first + 1].node.flex_grow = 0.0;
                }
            } else {
                node.flex_shrink = 1.0;
            }
        }
        self.room = around;
    }

    /// This box is what somebody hears who asks where the part is. A menu that is below another gets no spots: nobody
    /// asks about its parts while another menu is open. When a menu above it opens or closes, the spots of its lines
    /// come and go; they are matched in spite of that, so that their boxes stay and only the asking is dressed again.
    fn told(&mut self, piece: usize, at: usize) {
        let id = &self.shown.tree.parts()[at].id;
        if let Some(piece) = self.pieces.get_mut(piece).filter(|_| !self.is_below) {
            piece.spot = Some(Spot::Part(id.clone()));
        }
    }

    fn inside(&mut self, within: usize, part: &Part) {
        for &child in &part.children {
            self.part_inside(within, child);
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

    /// A list with this in it, and with a mark at its side that says where in it the player is.
    fn list(&mut self, within: usize, at: usize, fill: impl FnOnce(&mut Self, usize)) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let scroll = self.shown.scroll.get(&part.id).copied();
        let Scroll { down, view, all } = scroll.unwrap_or_default();
        // Less than a gap is only how the parts fall on whole pixels.
        let is_long = all > view + theme.gap;
        let between = self.gap(at);
        let list = Node {
            flex_shrink: 1.0,
            min_height: px(0),
            overflow: Overflow::scroll_y(),
            ..below(between)
        };
        let list = self.put(Some(within), list);
        self.pieces[list].down = down;
        let inside = Node {
            padding: UiRect::right(px(if is_long { 2.0 * theme.gap } else { 0.0 })),
            ..below(between)
        };
        let inside = self.put(Some(list), inside);
        let around = self.room;
        if is_long {
            self.room -= 2.0 * theme.gap;
        }
        fill(self, inside);
        self.room = around;
        if is_long {
            let (wide, solid) = if theme.modern {
                (0.4 * theme.gap, 60)
            } else {
                (0.6 * theme.gap, 110)
            };
            // The mark scrolls along with the list, so it goes down by that much more.
            let mark = Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(down + down * view / all),
                width: px(wide),
                height: px(view * view / all),
                border_radius: self.round(0.5 * wide),
                ..Node::DEFAULT
            };
            self.filled(list, mark, theme.quiet_letters.at(solid));
        }
    }

    /// The box of a part that can be used, with its text. It says that it has the focus.
    fn usable(&mut self, within: usize, at: usize, text: &str) -> usize {
        let theme = self.theme;
        if theme.modern {
            return self.entry(within, at, text);
        }
        let part = &self.shown.tree.parts()[at];
        let has_focus = self.shown.focus == Some(at);
        // Without a frame around the one with the focus every line begins where the title begins.
        let [across, down] = match (theme.bare, theme.framed) {
            (true, false) => [0.0, 0.1],
            (true, true) => [0.8, 0.1],
            (false, _) => [1.8, 0.6],
        };
        let node = Node {
            min_height: px(theme.row),
            padding: UiRect::axes(px(across * theme.gap), px(down * theme.gap)),
            border: UiRect::all(px(LINE)),
            border_radius: self.round(theme.round),
            ..beside(2.0 * theme.gap)
        };
        let ground = if theme.bare {
            theme.part.at(0)
        } else if has_focus {
            theme.focus
        } else if part.is_used() {
            theme.part
        } else {
            // A bar looks like nothing that one can press, and what is off nearly so.
            theme.part.at(if part.off { 110 } else { 0 })
        };
        let ground = if part.locked && !theme.bare && !has_focus {
            theme.part.at(110)
        } else {
            ground
        };
        let row = self.filled(within, node, ground);
        // The box is as large without the line as with it.
        let line = if has_focus && theme.framed {
            theme.accent
        } else {
            ground
        };
        self.pieces[row].border = colour(line);
        let words = self.words(row, text, theme.plain, self.letters_of(at));
        self.pieces[words].node.flex_grow = 1.0;
        row
    }

    /// The box on the right side of a part, for its value.
    fn control(&mut self, within: usize, at: usize) -> usize {
        let theme = self.theme;
        let text = self.shown.tree.parts()[at].kind.text();
        let row = self.usable(within, at, text);
        // The text takes the room that the value leaves, and begins at the left also where other lines do not.
        if let Some(words) = &mut self.pieces[row + 1].words {
            words.set = Side::Start;
        }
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

    /// The letters of the value of a part.
    fn value(&mut self, within: usize, at: usize, text: &str) -> usize {
        let letters = self.letters_of(at);
        self.words(within, text, self.theme.plain, letters)
    }

    /// The same for a number beside a line. It has room for so many letters, so the lines below each other are equally long.
    fn number(&mut self, within: usize, at: usize, text: &str, letters: usize) {
        /// How wide a digit is, as a part of how high the letters are. No font here has wider ones.
        const WIDE: f32 = 0.52;
        let words = self.value(within, at, text);
        let letters = f32::from(u8::try_from(letters).unwrap_or(u8::MAX));
        self.pieces[words].node.min_width = px(WIDE * letters * self.theme.plain);
        if let Some(words) = &mut self.pieces[words].words {
            words.set = Side::End;
        }
    }

    /// The names of the pages, and what is on this one.
    fn tabs(&mut self, within: usize, at: usize, page: usize) {
        let theme = self.theme;
        let parts = self.shown.tree.parts();
        let names = &parts[at].children;
        let page = names[page];
        if self.is_placed(at) && theme.modern {
            self.row_of_tabs(within, at, page);
            return;
        }
        // Names that have a place stand below each other in it, and what is on the page has a place too.
        if self.is_placed(at) {
            self.list(within, at, |build, inside| {
                for &name in names {
                    build.entry_of_page(inside, name, name == page);
                }
                build.inside(inside, &parts[page]);
            });
            return;
        }
        // A line under the pages sets apart what is below them.
        let node = Node {
            flex_grow: 1.0,
            padding: UiRect::bottom(px(1.6 * theme.gap)),
            margin: UiRect::bottom(px(0.6 * theme.gap)),
            border: UiRect::bottom(px(1)),
            ..below(1.4 * theme.gap)
        };
        let tabs = self.put(Some(within), self.shrinks(at, node));
        if theme.modern {
            self.pieces[tabs].border = colour(theme.line);
            self.row_of_tabs(tabs, at, page);
        } else {
            self.pieces[tabs].border = colour(theme.quiet_letters.at(70));
            let row = self.put(Some(tabs), beside(theme.gap));
            for &name in names {
                self.name_of_page(row, name, name == page);
            }
        }
        let inside = self.put(Some(tabs), self.shrinks(page, below(theme.gap)));
        self.inside(inside, &parts[page]);
    }

    /// The name of a page as an entry in a column.
    fn entry_of_page(&mut self, within: usize, at: usize, is_shown: bool) {
        let part = &self.shown.tree.parts()[at];
        let first = self.usable(within, at, part.kind.text());
        let has_focus = self.shown.focus == Some(at);
        if is_shown && !has_focus {
            let theme = self.theme;
            // It says which page is seen while the focus is on that page.
            let line = if theme.bare {
                theme.part.at(0)
            } else {
                theme.quiet_letters
            };
            self.pieces[first].border = colour(line);
            if let Some(words) = &mut self.pieces[first + 1].words {
                words.colour = colour(theme.accent);
            }
        }
        self.told(first, at);
    }

    fn name_of_page(&mut self, within: usize, at: usize, is_shown: bool) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let text = part.kind.text();
        let has_focus = self.shown.focus == Some(at);
        let node = Node {
            padding: UiRect::axes(px(1.6 * theme.gap), px(0.7 * theme.gap)),
            border: UiRect::all(px(LINE)),
            border_radius: self.round(theme.round),
            ..below(0.5 * theme.gap)
        };
        let ground = if has_focus && !theme.bare {
            theme.focus.at(255)
        } else {
            theme.part.at(0)
        };
        let name = self.filled(within, node, ground);
        if has_focus && theme.framed {
            self.pieces[name].border = colour(theme.accent);
        }
        self.told(name, at);
        let letters = if has_focus {
            theme.bright
        } else if is_shown {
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
            border_radius: self.round(1.5),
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
        if theme.modern {
            return self.pill(within, at, on);
        }
        let texts = self.shown.texts;
        let control = self.control(within, at);
        let words = if on { texts.on } else { texts.off };
        self.value(control, at, words);
        if theme.bare {
            // A small box, which is full when it is on.
            let side = 0.8 * theme.plain;
            let hole = Node {
                width: px(side),
                height: px(side),
                padding: UiRect::all(px(0.16 * side)),
                border: UiRect::all(px(LINE)),
                ..beside(0.0)
            };
            let hole = self.put(Some(control), hole);
            let letters = self.letters_of(at);
            self.pieces[hole].border = colour(letters);
            let full = Node {
                flex_grow: 1.0,
                height: percent(100),
                ..Node::DEFAULT
            };
            self.filled(hole, full, if on { letters } else { letters.at(0) });
            return;
        }
        let height = 0.56 * theme.row;
        let hole = Node {
            width: px(1.85 * height),
            height: px(height),
            padding: UiRect::all(px(0.14 * height)),
            border_radius: self.round(height / 2.0),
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
            border_radius: self.round(0.36 * height),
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
    fn line(&mut self, within: usize, at: usize, [least, value, most]: [i64; 3]) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let full = percent(100.0 * part_of(value, least, most));
        let high = 1.1 * theme.plain;
        // The box is as high as the knob, so the mouse has something to aim at.
        let node = Node {
            flex_grow: 1.0,
            height: px(high),
            ..beside(0.0)
        };
        let all = self.put(Some(within), node);
        let line = |width: Val| Node {
            position_type: PositionType::Absolute,
            left: px(0),
            width,
            top: px(0.38 * high),
            height: px(0.24 * high),
            border_radius: self.round(0.12 * high),
            ..Node::DEFAULT
        };
        let [empty, filled] = [line(percent(100)), line(full)];
        let (letters, accent) = if theme.bare {
            (self.letters_of(at), self.letters_of(at))
        } else if part.off || part.locked {
            (theme.faint, theme.faint)
        } else {
            (theme.letters, theme.accent)
        };
        let track = if part.off || part.locked {
            theme.faint
        } else {
            theme.quiet_letters
        };
        self.filled(all, empty, track.at(90));
        self.filled(all, filled, accent);
        if matches!(part.kind, Kind::Slider { .. }) {
            if !self.is_below {
                self.pieces[all].spot = Some(Spot::Line(part.id.clone()));
            }
            // Where nothing is round, a narrow bar.
            let wide = if theme.round > 0.0 { high } else { 0.36 * high };
            let node = Node {
                position_type: PositionType::Absolute,
                left: full,
                width: px(wide),
                height: px(high),
                margin: UiRect::left(px(-wide / 2.0)),
                border_radius: self.round(high / 2.0),
                ..Node::DEFAULT
            };
            self.filled(all, node, letters);
        }
    }

    fn choice(&mut self, within: usize, at: usize, options: &[String], chosen: usize) {
        let theme = self.theme;
        if theme.modern {
            return self.stepper(within, at, options, chosen);
        }
        let part = &self.shown.tree.parts()[at];
        let control = self.control(within, at);
        let is_used = !part.off && !part.locked;
        let accent = if theme.bare {
            self.letters_of(at)
        } else {
            theme.accent
        };
        let arrow = |is_there: bool| {
            if is_there && is_used {
                accent
            } else {
                theme.quiet_letters.at(70)
            }
        };
        let before = self.words(control, "\u{2039}", 1.1 * theme.plain, arrow(chosen > 0));
        self.value(control, at, &options[chosen]);
        let is_there = chosen + 1 < options.len();
        let after = self.words(control, "\u{203a}", 1.1 * theme.plain, arrow(is_there));
        for arrow in [before, after] {
            // Not every font has them.
            if let Some(words) = &mut self.pieces[arrow].words {
                words.font = Font::Plain;
            }
            // There is more to hit than the few points of the arrow.
            self.pieces[arrow].node.padding = UiRect::axes(px(0.5 * theme.gap), px(0));
        }
        if !self.is_below {
            self.pieces[before].spot = Some(Spot::Before(part.id.clone()));
        }
    }

    fn field(&mut self, within: usize, at: usize, value: &str) {
        let theme = self.theme;
        if theme.modern {
            return self.text_field(within, at, value);
        }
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
            border_radius: self.round(0.6 * theme.round),
            ..beside(0.0)
        };
        let ground = if theme.bare {
            theme.veil.at(0)
        } else {
            theme.veil.at(255)
        };
        let hole = self.filled(control, node, ground);
        if writing.is_some() {
            self.pieces[hole].border = colour(theme.accent);
        }
        let quiet = if theme.bare { theme.plain } else { theme.quiet };
        let words = match writing {
            Some(writing) => self.value(hole, at, &format!("{writing}|")),
            None if value.is_empty() => {
                let empty = self.shown.texts.empty;
                self.words(hole, empty, quiet, theme.quiet_letters)
            }
            None => self.words(hole, value, quiet, self.letters_of(at)),
        };
        if theme.bare {
            // Every value ends at the same side.
            self.pieces[words].node.flex_grow = 1.0;
            if let Some(words) = &mut self.pieces[words].words {
                words.set = Side::End;
            }
        }
    }

    /// A part that this engine does not know: its text or a button with it, and what is in it below.
    fn unknown(&mut self, within: usize, at: usize, text: &str) {
        let theme = self.theme;
        let part = &self.shown.tree.parts()[at];
        let column = self.put(Some(within), self.shrinks(at, below(theme.gap)));
        if part.action.is_some() {
            self.usable(column, at, text);
        } else if !text.is_empty() && theme.modern {
            self.text_in_a_box(column, at, text, Look::Plain);
        } else if !text.is_empty() {
            self.words(column, text, theme.plain, theme.letters);
        }
        self.inside(column, part);
    }
}

/// How wide the line around a part and around a box is.
const LINE: f32 = 2.0;
/// How high a line of text is, as a part of its letters. It is that of Bevy.
const LINE_OF_TEXT: f32 = 1.2;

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
