// SPDX-License-Identifier: GPL-3.0-only

//! What is seen of each tile: where it is, what lies above what, its colour, and what is drawn in it.

use std::fmt;
use std::sync::Arc;

use nvdata_menu::Object;

use crate::names::NameId;
use crate::tree::{HEIGHT, MENU, NONE, TileId, TileTree, WIDTH};
use crate::value::{Length, Value, equal};

/// A rectangle in the units of menu files. The corner is the upper left one, and y goes down.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    /// The left edge.
    pub x: f32,
    /// The upper edge.
    pub y: f32,
    /// The width.
    pub width: f32,
    /// The height.
    pub height: f32,
}

impl Rect {
    /// Whether a point lies in it. The left and the upper edge belong to it.
    #[must_use]
    pub fn holds(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }

    /// What two rectangles have in common, without a size when they have nothing.
    #[must_use]
    pub fn and(&self, other: &Self) -> Self {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        Self {
            x,
            y,
            width: ((self.x + self.width).min(other.x + other.width) - x).max(0.0),
            height: ((self.y + self.height).min(other.y + other.height) - y).max(0.0),
        }
    }
}

/// How a tile is seen. A tile that is hidden, or that lies in a hidden one, has none.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    /// Where it is on the screen.
    pub rect: Rect,
    /// What overlaps is drawn by this number, the higher one above; [`TileTree::back_to_front`] gives the whole order.
    pub depth: f32,
    /// Only what lies in this rectangle is drawn, when there is one.
    pub cut: Option<Rect>,
    /// How solid it is, from 0 to 255.
    pub alpha: u8,
    /// Its colour.
    pub tint: Tint,
    /// How bright that colour is, from 0 to 255 (C47).
    pub light: u8,
    /// What is drawn there.
    pub what: What,
}

/// The colour of a tile.
#[derive(Debug, Clone, PartialEq)]
pub enum Tint {
    /// A colour of the interface, as the file names it (C12).
    System(Value),
    /// Red, green and blue of the file's own, from 0 to 255 (C15).
    Own([u8; 3]),
}

/// What is drawn for a tile.
#[derive(Clone, PartialEq)]
pub enum What {
    /// Nothing: a region, or the menu itself (C4).
    Nothing,
    /// A picture (C14).
    Picture(Picture),
    /// A text (C15).
    Words(Words),
    /// A model that moves; the path of its file as it is written (C4).
    Model(Arc<str>),
}

impl fmt::Debug for What {
    /// Without the path of the model, so that no name of a file gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nothing => f.write_str("Nothing"),
            Self::Picture(picture) => write!(f, "{picture:?}"),
            Self::Words(words) => write!(f, "{words:?}"),
            Self::Model(file) => write!(f, "Model({:?})", Length(file)),
        }
    }
}

/// A picture in a tile `[documented]` (C14).
#[derive(Clone, PartialEq)]
pub struct Picture {
    /// The path of the texture below the folder of textures, as it is written.
    pub file: Arc<str>,
    /// The file with several pictures that it is one of, or an empty text.
    pub atlas: Arc<str>,
    /// How large it is drawn.
    pub zoom: Zoom,
    /// It is repeated when the tile is larger.
    pub repeat: bool,
    /// The point of the texture that goes to the upper left corner.
    pub from: [f32; 2],
}

impl fmt::Debug for Picture {
    /// Without the paths, so that no name of a file gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            file,
            atlas,
            zoom,
            repeat,
            from,
        } = self;
        let (file, atlas) = (Length(file), Length(atlas));
        write!(
            f,
            "Picture(file {file:?}, atlas {atlas:?}, zoom {zoom:?}, repeat {repeat}, from {from:?})"
        )
    }
}

/// How large a picture is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Zoom {
    /// It fills the tile instead of being cut.
    Fit,
    /// So many per cent of its own size; 0 hides it.
    Percent(f32),
    /// The file does not say. A picture that is a file of its own is drawn in its own size then (C57), and one that is a part of
    /// a larger one fills the tile (C77).
    Unsaid,
}

/// A text in a tile `[documented]` (C15).
#[derive(Clone, PartialEq)]
pub struct Words {
    /// What is shown.
    pub text: Arc<str>,
    /// The number of a font that there is.
    pub font: u16,
    /// Where the text begins from the x of the tile.
    pub justify: Justify,
    /// The widest that a line may be before it breaks.
    pub wrap: Option<f32>,
    /// The most lines that are shown.
    pub lines: Option<u32>,
}

impl fmt::Debug for Words {
    /// Without the text, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            text,
            font,
            justify,
            wrap,
            lines,
        } = self;
        let text = Length(text);
        write!(
            f,
            "Words(text {text:?}, font {font}, justify {justify:?}, wrap {wrap:?}, lines {lines:?})"
        )
    }
}

/// Where a text begins from the x of its tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Justify {
    /// It begins there.
    Left,
    /// Its middle is there.
    Center,
    /// It ends there.
    Right,
}

/// What a tile hands on to the tiles in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Around {
    /// Where x, y and depth of the tiles in it count from.
    x: f32,
    y: f32,
    depth: f32,
    /// The depth of the tile itself, which a tile in it has that names none.
    level: f32,
    hidden: bool,
    /// The colour of the interface.
    tint: Option<Value>,
    /// What cuts the tiles in it that ask for it.
    window: Option<Rect>,
}

const X: NameId = NameId::of_format("x");
const Y: NameId = NameId::of_format("y");
const LOCUS: NameId = NameId::of_format("locus");
const DEPTH: NameId = NameId::of_format("depth");
const VISIBLE: NameId = NameId::of_format("visible");
const ALPHA: NameId = NameId::of_format("alpha");
const CLIPS: NameId = NameId::of_format("clips");
const CLIP_WINDOW: NameId = NameId::of_format("clipwindow");
const SYSTEM_COLOR: NameId = NameId::of_format("systemcolor");
const RED: NameId = NameId::of_format("red");
const GREEN: NameId = NameId::of_format("green");
const BLUE: NameId = NameId::of_format("blue");
const BRIGHTNESS: NameId = NameId::of_format("brightness");
const FILE: NameId = NameId::of_format("filename");
const ATLAS: NameId = NameId::of_format("texatlas");
const ZOOM: NameId = NameId::of_format("zoom");
const TILE: NameId = NameId::of_format("tile");
const CROP_X: NameId = NameId::of_format("cropx");
const CROP_Y: NameId = NameId::of_format("cropy");
const STRING: NameId = NameId::of_format("string");
const FONT: NameId = NameId::of_format("font");
const JUSTIFY: NameId = NameId::of_format("justify");
const WRAP_WIDTH: NameId = NameId::of_format("wrapwidth");
const WRAP_LINES: NameId = NameId::of_format("wraplines");

impl TileTree {
    /// How a tile is seen since the last [`settle`](Self::settle), or nothing when it is hidden or gone.
    #[must_use]
    pub fn seen(&self, tile: TileId) -> Option<&Seen> {
        self.tile(self.slot(tile)?).seen.as_ref()
    }

    /// The words of a text, also of one that is hidden. Nothing for any other tile.
    #[must_use]
    pub fn words(&self, tile: TileId) -> Option<Words> {
        let slot = self.slot(tile)?;
        if self.tile(slot).kind != Object::Text {
            return None;
        }
        match self.what(slot) {
            What::Words(words) => Some(words),
            _ => None,
        }
    }

    /// Whether a tile is a text whose width or height another tile reads.
    fn is_size_read(&self, slot: u32) -> bool {
        let is_read = |name| {
            let size = self.find_trait(slot, name);
            size.is_some_and(|size| {
                let mut users = self.users[self.users_of(size)].iter();
                users.any(|user| self.traits[*user as usize].tile != slot)
            })
        };
        self.tile(slot).kind == Object::Text && (is_read(WIDTH) || is_read(HEIGHT))
    }

    /// The tiles that are seen, the one at the back first `[documented]` (C11): by their depth, and of two with one
    /// depth the one that stands first in the file, so that a tile lies above the one that it is in.
    #[must_use]
    pub fn back_to_front(&self) -> Vec<TileId> {
        let mut seen: Vec<_> = self
            .tiles
            .iter()
            .zip(0_u32..)
            .filter_map(|(tile, slot)| Some((tile.seen.as_ref()?.depth, tile.order, slot)))
            .collect();
        seen.sort_unstable_by(|one, two| one.0.total_cmp(&two.0).then(one.1.cmp(&two.1)));
        seen.into_iter().map(|(_, _, slot)| self.id(slot)).collect()
    }

    /// Works out what is seen of the tiles whose traits changed, and of those in them.
    pub(crate) fn look(&mut self) {
        let mut stale = std::mem::take(&mut self.stale);
        // What is in no tile is the screen, or another menu.
        stale.retain(|slot| {
            *slot == MENU || (self.tile(*slot).alive && self.tile(*slot).parent != NONE)
        });
        stale.sort_unstable_by_key(|slot| self.tile(*slot).order);
        let mut next = Vec::new();
        for slot in stale {
            if self.tile(slot).stale {
                next.push(slot);
            }
            while let Some(slot) = next.pop() {
                self.look_at(slot, &mut next);
            }
        }
    }

    /// Looks at one tile. The tiles in it follow when they get something else from it.
    fn look_at(&mut self, slot: u32, next: &mut Vec<u32>) {
        let parent = self.tile(slot).parent;
        let none = Around::default();
        let around = if parent == NONE {
            &none
        } else {
            &self.tile(parent).around
        };
        let (seen, inside) = self.see(slot, around);
        let id = self.id(slot);
        if seen.is_none() && self.is_size_read(slot) {
            self.settled.hidden.push(id);
        }
        let tile = &mut self.tiles[slot as usize];
        tile.stale = false;
        if tile.around != inside {
            tile.around = inside;
            next.extend(&tile.children);
        }
        if tile.seen != seen {
            let depth = |seen: &Option<Seen>| seen.as_ref().map(|seen| seen.depth);
            self.settled.order |= depth(&tile.seen) != depth(&seen);
            tile.seen = seen;
            self.settled.changed.push(id);
        }
    }

    /// The value of a trait that somebody gave.
    pub(crate) fn given(&self, slot: u32, name: NameId) -> Option<&Value> {
        let found = &self.traits[self.find_trait(slot, name)? as usize];
        found.given.then_some(&found.value)
    }

    fn see(&self, slot: u32, around: &Around) -> (Option<Seen>, Around) {
        let number = |name| self.worth(slot, name).number();
        let is_on = |name| self.worth(slot, name).holds();
        if around.hidden || !is_on(VISIBLE) {
            // Nothing in it is seen, wherever it is (C10).
            let hidden = Around {
                hidden: true,
                ..Around::default()
            };
            return (None, hidden);
        }
        let mut inside = around.clone();
        let rect = Rect {
            x: near(around.x + number(X)),
            y: near(around.y + number(Y)),
            width: near(number(WIDTH)),
            height: near(number(HEIGHT)),
        };
        // A tile without a depth of its own lies above the one that it is in (C11): it has the same depth and stands
        // after it in the file.
        let depth = self
            .given(slot, DEPTH)
            .map_or(around.level, |own| near(around.depth + own.number()));
        // Where a tile has a locus, what is in it counts from it, and otherwise from where the tile itself counts from
        // [documented] (C9, and specs/script/xnvse-ui.md, C16, which has it for the depth too).
        if is_on(LOCUS) {
            inside.x = rect.x;
            inside.y = rect.y;
            inside.depth = depth;
        }
        inside.level = depth;
        let cut = around.window.filter(|_| is_on(CLIPS));
        if is_on(CLIP_WINDOW) {
            inside.window = Some(cut.map_or(rect, |cut| cut.and(&rect)));
        }
        let own = [RED, GREEN, BLUE].map(|name| self.given(slot, name));
        let own = own.map(|value| value.map_or(255, |value| byte(value.number())));
        match self.given(slot, SYSTEM_COLOR) {
            // A 0 names no colour, and ends that of the tile around [hypothesis].
            Some(Value::Number(0.0)) => inside.tint = None,
            Some(tint) => inside.tint = Some(tint.clone()),
            None => {}
        }
        // An element that copies these from one without a colour gets 255 for each, which names no colour (C76).
        let of_its_own = own != [255; 3] && self.given(slot, SYSTEM_COLOR).is_none();
        let tint = match &inside.tint {
            // A colour of the file's own counts for more than one that comes from around [hypothesis].
            Some(tint) if !of_its_own => Tint::System(tint.clone()),
            _ => Tint::Own(own),
        };
        let seen = Seen {
            rect,
            depth,
            cut,
            alpha: byte(number(ALPHA)),
            tint,
            light: byte(number(BRIGHTNESS)),
            what: self.what(slot),
        };
        (Some(seen), inside)
    }

    fn what(&self, slot: u32) -> What {
        let number = |name| self.worth(slot, name).number();
        let text = |name| self.worth(slot, name).text();
        let file = text(FILE);
        match self.tile(slot).kind {
            // The map of the world is a hotrect that names a file, and so are the cursors on the screens of the computers (C65).
            Object::HotRect if file.is_empty() => What::Nothing,
            Object::Image | Object::HotRect => What::Picture(Picture {
                file,
                atlas: text(ATLAS),
                zoom: match self.given(slot, ZOOM).map(Value::number) {
                    None => Zoom::Unsaid,
                    // Less than nothing can only be meant as the one number below it that has a meaning.
                    Some(zoom) if zoom < 0.0 => Zoom::Fit,
                    Some(zoom) => Zoom::Percent(zoom),
                },
                repeat: self.worth(slot, TILE).holds(),
                from: [number(CROP_X), number(CROP_Y)],
            }),
            Object::Text => What::Words(Words {
                text: text(STRING),
                font: self.font(number(FONT)),
                justify: self.justify(&self.worth(slot, JUSTIFY)),
                // Nothing given means that nothing limits it [hypothesis].
                wrap: Some(number(WRAP_WIDTH)).filter(|wrap| *wrap > 0.0),
                lines: Some(whole(number(WRAP_LINES))).filter(|lines| *lines > 0),
            }),
            // Which trait names the file of a model is not published; the one of a picture is [hypothesis].
            Object::Nif => What::Model(file),
            Object::Menu | Object::Rect | Object::Template => What::Nothing,
        }
    }

    /// The side that a value means: a word, or the number that somebody gave that word. A file can add up two of them of which
    /// one is always left out, and then only the number is there.
    fn justify(&self, value: &Value) -> Justify {
        let is = |word: &str| {
            let number = self.words.get(word);
            *value.text() == *word || number.is_some_and(|number| equal(*number, value.number()))
        };
        if is("center") {
            Justify::Center
        } else if is("right") {
            Justify::Right
        } else {
            Justify::Left
        }
    }

    /// A number that is no font means font 1 `[documented]` (C15).
    fn font(&self, number: f32) -> u16 {
        self.fonts
            .iter()
            .copied()
            .find(|font| f32::from(*font).total_cmp(&number).is_eq())
            .unwrap_or(1)
    }
}

/// A place that is far beyond any screen stays where it can still be counted with.
fn near(number: f32) -> f32 {
    const FAR: f32 = 1e9;
    number.clamp(-FAR, FAR)
}

/// A number from 0 to 255.
fn byte(number: f32) -> u8 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the range is that of the type"
    )]
    let byte = number.clamp(0.0, 255.0).round() as u8;
    byte
}

/// A number without what stands after its dot, and 0 for one below it.
fn whole(number: f32) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a number outside the range becomes the end of it"
    )]
    let whole = number as u32;
    whole
}

#[cfg(test)]
mod tests {
    use super::{Rect, byte, near, whole};

    const fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn a_rectangle_holds_its_left_and_upper_edge() {
        let rect = rect(10.0, 20.0, 5.0, 5.0);
        assert!(rect.holds(10.0, 20.0) && rect.holds(14.9, 24.9));
        assert!(!rect.holds(15.0, 20.0) && !rect.holds(10.0, 25.0) && !rect.holds(9.9, 20.0));
    }

    #[test]
    fn two_rectangles_have_their_overlap_in_common() {
        let one = rect(0.0, 0.0, 10.0, 10.0);
        assert_eq!(
            one.and(&rect(5.0, -5.0, 20.0, 10.0)),
            rect(5.0, 0.0, 5.0, 5.0)
        );
        assert_eq!(one.and(&rect(30.0, 0.0, 5.0, 5.0)).width, 0.0);
    }

    #[test]
    fn numbers_stay_in_their_range() {
        assert_eq!([-1.0, 0.4, 0.5, 254.6, 1e9].map(byte), [0, 0, 1, 255, 255]);
        assert_eq!([-1.0, 1.9, 1e20].map(whole), [0, 1, u32::MAX]);
        assert_eq!([5.5, 1e30, -1e30].map(near), [5.5, 1e9, -1e9]);
    }
}
