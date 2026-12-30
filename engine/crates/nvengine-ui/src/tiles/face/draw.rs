// SPDX-License-Identifier: GPL-3.0-only

//! The arrangement of a menu from its tiles.

use std::collections::{HashMap, HashSet};

use nvsim_menu::{Justify, Rect as TileRect, Seen, Tint as TileTint, Value, What, Zoom};

use super::{
    Added, Area, Clicked, Face, Filled, Held, TILE, TileId, find, ground, high, is_target, preview,
    units,
};
use crate::arrange::{
    Arrangement, Asked, Band, Cut, Decor, Drawn, Font, Letters, Paint, Picture, Placed, Side,
    Source, Tint, Within,
};
use crate::bindings::{Sets, Turns};
use crate::looks::REST;
use crate::model::NodeId;
use crate::parts::{Kind, Look};
use crate::places::{Rect, usable};
use crate::screens::settings::name_of_part;
use crate::stand_in;
use crate::tiles::art::{Art, below_textures};
use crate::tiles::fonts::{GameFont, GameFonts};
use crate::tiles::letters;
use crate::tree::Part;

/// The words for the colours of the interface. The first one is `[documented]`, claim C12 of `specs/menus/menu-files.md`. The
/// others are those that the files of both games have, and which colour each means follows from its name `[observed]` (C51).
///
/// Files of mods also calculate with them, taking one away and adding it again, so each has a number: its place here, from 1 on. What
/// the numbers of the original are nobody published, and nothing depends on them as long as they differ `[hypothesis]` (C74).
const TINTS: [(&str, Tint); 6] = [
    ("hudmain", Tint::Main),
    ("hudalt", Tint::Second),
    ("terminal", Tint::Computer),
    ("pipboy", Tint::Wrist),
    ("mainmenu", Tint::FirstScreen),
    ("nosystemcolor", Tint::Own(crate::Colour([u8::MAX; 4]))),
];
/// The font of the game for what the engine writes beside the tiles of a file: the smaller one of those for menus.
pub const OF_OURS: u8 = 3;
/// How solid something is of which nothing happens now, in a file that has no trait for that. In percent.
const OFF: u16 = 45;
/// How far the number of a slider stays from the end of its row.
const ASIDE: f32 = 6.0;
/// How deep the picture behind everything lies: below every tile.
const BEHIND: f32 = -1.0e6;
/// The most letters of a text that is taken from a file for a button.
const LONGEST: usize = 200;
/// The most tiles of a file that become buttons. Each step of a controller looks at all of them, and nobody goes through more
/// than these.
const MOST: usize = 500;

/// What came of the places of the parts, for whoever counts them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placing {
    /// The places of the parts that have a tile, without the lists around rows.
    pub places: Vec<Rect>,
    /// The parts whose tile is hidden or has no size, so that the engine has to draw them itself.
    pub without_a_size: usize,
    /// The pictures that are drawn.
    pub pictures: usize,
    /// The models that are seen in the file and that nothing here draws.
    pub models: usize,
}

/// What a tile belongs to.
#[derive(Debug, Clone, Copy, Default)]
struct Of {
    held: Option<usize>,
    area: Option<usize>,
}

/// What was drawn of a part.
#[derive(Debug, Clone, Copy, Default)]
struct Drawing {
    around: Option<Rect>,
    top: f32,
}

/// The tiles of a menu while it is drawn.
struct Drawings {
    /// Which part and which list each of them belongs to.
    owners: HashMap<TileId, Of>,
    /// What is seen of each list.
    areas: Vec<Rect>,
    /// What cuts off the rows of each list. A list of the games cuts them at its ends and not at its sides: its file says so
    /// for the rows and not for the text in them. The second one is for all else in it, such as its arrows: only whole rows are
    /// seen, and the arrows stand at the ends of the list.
    windows: Vec<[Rect; 2]>,
    /// How far each list reaches, with the marks beside it and the frame around its entries.
    reach: Vec<Rect>,
    /// What was drawn of each part that has a tile.
    parts: Vec<Drawing>,
    /// What was drawn of each tile that can be clicked and belongs to no part.
    free: HashMap<TileId, Drawing>,
    /// The tiles whose words the engine writes itself, and how and from where the file would have written them.
    words: HashMap<TileId, Option<(Letters, f32)>>,
    /// The letters of what the engine writes where the file has none.
    ours: Letters,
    /// How deep the lowest tile lies that is a text or belongs to a part or to a list.
    lowest: f32,
}

const fn rect(
    TileRect {
        x,
        y,
        width,
        height,
    }: TileRect,
) -> Rect {
    Rect {
        left: x,
        top: y,
        width,
        height,
    }
}

fn joined(one: Option<Rect>, other: Rect) -> Rect {
    one.map_or(other, |one| ground::joined(one, other))
}

/// What two rectangles have in common, or nothing.
pub fn common(one: Rect, other: Rect) -> Option<Rect> {
    let (left, top) = (one.left.max(other.left), one.top.max(other.top));
    let common = Rect {
        left,
        top,
        width: one.right().min(other.right()) - left,
        height: one.bottom().min(other.bottom()) - top,
    };
    (common.width > 0.0 && common.height > 0.0).then_some(common)
}

const fn middle(rect: Rect) -> [f32; 2] {
    [rect.left + rect.width / 2.0, rect.top + rect.height / 2.0]
}

/// Whether the engine draws a part in the place of its tile. The mouse takes hold of the line of a slider, so the binding has
/// to say where its line is. Any other part with a value has it in the file when the binding says where.
const fn is_drawn_by_us(kind: &Kind, sets: &Sets) -> bool {
    match kind {
        Kind::Unknown { .. } => true,
        Kind::Slider { .. } => sets.line.is_none(),
        Kind::Switch { .. } => sets.value.is_none() && sets.on.is_none(),
        Kind::Choice { .. } | Kind::Field { .. } => sets.value.is_none(),
        Kind::Bar { .. } => sets.value.is_none() && sets.amount.is_none(),
        _ => false,
    }
}

fn paint(seen: &Seen, alpha: u8) -> Paint {
    let tint = match &seen.tint {
        TileTint::System(colour) => named(colour),
        TileTint::Own([red, green, blue]) => {
            Tint::Own(crate::Colour([*red, *green, *blue, u8::MAX]))
        }
    };
    Paint {
        tint,
        light: u8::try_from(u16::from(seen.light) * 100 / 255).unwrap_or(100),
        solid: alpha,
    }
}

/// The words for the colours of the interface with their numbers.
pub fn numbers_of_colours() -> impl Iterator<Item = (&'static str, f32)> {
    let names = TINTS.iter().map(|(name, _)| *name);
    names.zip((1_u8..).map(f32::from))
}

fn named(colour: &Value) -> Tint {
    let (name, number) = (colour.text(), colour.number());
    let colours = numbers_of_colours().zip(TINTS);
    let mut colours = colours.map(|((name, number), (_, tint))| (name, number, tint));
    colours
        .find(|(its_name, its_number, _)| {
            name.eq_ignore_ascii_case(its_name) || (number - its_number).abs() < 0.5
        })
        .map_or(Tint::Main, |(_, _, tint)| tint)
}

fn letters_of(words: &nvsim_menu::Words, paint: Paint, font: Option<&GameFont>) -> Letters {
    Letters {
        font: Font::Game(u8::try_from(words.font).unwrap_or(1)),
        size: letters::size(words.font, font),
        paint,
        set: match words.justify {
            Justify::Left => Side::Start,
            Justify::Center => Side::Middle,
            Justify::Right => Side::End,
        },
        lines: words
            .lines
            .map_or(0, |lines| u16::try_from(lines).unwrap_or(u16::MAX)),
    }
}

/// What is drawn for a tile, its place, and the part of that in which something is seen.
pub fn drawn(seen: &Seen, solid: u8, art: &mut Art<'_>) -> Option<(Drawn, Rect, Rect)> {
    let paint = paint(seen, solid);
    match &seen.what {
        What::Nothing | What::Model(_) => None,
        What::Words(words) => {
            if words.text.trim().is_empty() {
                return None;
            }
            let font = art.font(words.font);
            let font = font.as_deref();
            let place = rect(letters::place(words, seen.rect, font));
            let there = rect(letters::seen(words, seen.rect, font));
            let text = Drawn::Words(words.text.to_string(), letters_of(words, paint, font));
            Some((text, place, there))
        }
        What::Picture(picture) => {
            let texture = art.texture(picture)?;
            let cut = match (texture.part, texture.zoom(picture), picture.repeat) {
                // No percent hides it.
                (_, Zoom::Percent(percent), _) if percent <= 0.0 => return None,
                (Some(part), Zoom::Fit | Zoom::Unsaid, _) => Cut::Share(part, Within::Whole),
                (Some(part), Zoom::Percent(percent), _) => {
                    Cut::Share(part, Within::Part(picture.from, percent))
                }
                (None, _, true) => Cut::Repeat,
                (None, Zoom::Fit | Zoom::Unsaid, false) => Cut::Whole,
                (None, Zoom::Percent(percent), false) => Cut::Part(picture.from, percent),
            };
            let is_white =
                paint.tint == Tint::Own(crate::Colour([u8::MAX; 4])) && paint.light == 100;
            let there = rect(seen.rect);
            let picture = Drawn::Picture(Picture {
                from: Source::Game(texture.path),
                cut,
                tint: (!is_white).then_some(Paint {
                    solid: u8::MAX,
                    ..paint
                }),
                solid,
                toned: false,
                round: [0.0; 2],
            });
            Some((picture, there, there))
        }
    }
}

/// The picture of a tile as a band that goes past, with all of it in its own size.
fn band(seen: &Seen, what: &Drawn, turns: Turns, art: &mut Art<'_>) -> Drawn {
    let (What::Picture(tile), Drawn::Picture(shown)) = (&seen.what, what) else {
        return what.clone();
    };
    #[expect(clippy::cast_precision_loss, reason = "no picture is so high")]
    let high = match (tile.zoom, art.size(tile)) {
        (Zoom::Percent(percent), Some([_, high])) => high as f32 * percent / 100.0,
        _ => seen.rect.height,
    };
    let strip = art.strip(tile).filter(|_| tile.zoom == Zoom::Fit);
    let (cut, wide) = match (strip, &shown.cut) {
        (Some((all, times)), _) => (Cut::Share(all, Within::Whole), seen.rect.width * times),
        (None, Cut::Share(part, _)) => (Cut::Share(*part, Within::Whole), turns.whole),
        _ => (Cut::Whole, turns.whole),
    };
    let whole = Rect {
        width: wide,
        height: high,
        ..Rect::default()
    };
    let picture = Picture {
        cut,
        ..shown.clone()
    };
    Drawn::Band(Band {
        things: vec![(whole, Drawn::Picture(picture))],
        whole: wide,
        ahead: turns.ahead,
    })
}

/// What is seen beyond the end of a picture that is smaller than its place: its last dots go on. The files of both games make
/// lines and grounds of any size out of a picture of a few dots without a zoom `[observed]` (C57).
fn edges(seen: &Seen, what: &Drawn, place: Rect, art: &mut Art<'_>) -> Vec<(Rect, Drawn)> {
    let (What::Picture(tile), Drawn::Picture(shown)) = (&seen.what, what) else {
        return Vec::new();
    };
    let zoom = art.texture(tile).map(|texture| texture.zoom(tile));
    let (Some(Zoom::Percent(percent)), false) = (zoom, tile.repeat) else {
        return Vec::new();
    };
    let Some(size) = art.size(tile) else {
        return Vec::new();
    };
    #[expect(clippy::cast_precision_loss, reason = "no picture is so large")]
    let size = size.map(|length| (length as f32).max(1.0));
    let part = match shown.cut {
        Cut::Share(part, _) => part,
        _ => [0.0, 0.0, 1.0, 1.0],
    };
    let from = [0, 1].map(|axis| tile.from[axis].clamp(0.0, size[axis]));
    let there = [0, 1].map(|axis| (size[axis] - from[axis]) * percent / 100.0);
    let [wide, high] = [there[0].min(place.width), there[1].min(place.height)];
    let [right, under] = [place.width - wide, place.height - high];
    // A share of the picture that is the middle of its last dot, so that none of its neighbours gets into it.
    let last = |axis: usize| (size[axis] - 0.6) / size[axis];
    let dot = |axis: usize| 0.2 / size[axis];
    let seen_of = |axis: usize, length: f32| length * 100.0 / percent / size[axis];
    let share = |[left, top, wide, high]: [f32; 4]| {
        let [x, y, across, down] = part;
        let share = [
            x + left * across,
            y + top * down,
            wide * across,
            high * down,
        ];
        Drawn::Picture(Picture {
            cut: Cut::Share(share, Within::Whole),
            ..shown.clone()
        })
    };
    let begin = [0, 1].map(|axis| from[axis] / size[axis]);
    let mut all = Vec::new();
    if right > GAP && high > 0.0 {
        let rect = Rect {
            left: place.left + wide,
            width: right,
            height: high,
            ..place
        };
        all.push((rect, share([last(0), begin[1], dot(0), seen_of(1, high)])));
    }
    if under > GAP && wide > 0.0 {
        let rect = Rect {
            top: place.top + high,
            width: wide,
            height: under,
            ..place
        };
        all.push((rect, share([begin[0], last(1), seen_of(0, wide), dot(1)])));
    }
    if right > GAP && under > GAP {
        let rect = Rect {
            left: place.left + wide,
            top: place.top + high,
            width: right,
            height: under,
        };
        all.push((rect, share([last(0), last(1), dot(0), dot(1)])));
    }
    all
}

/// A picture that is less than this smaller than its place has its size.
const GAP: f32 = 0.5;

/// How much smaller the letters are made at once when there is more to read than the file has room for, and how small they get.
const SMALLER: [f32; 5] = [1.0, 0.92, 0.84, 0.76, 0.7];

/// How large the letters of a text are, as a share of what the file says, so that all of it is in the window of its tile. The games
/// have a bar beside it that the player moves, and here nobody has to.
fn share_that_fits(words: &nvsim_menu::Words, seen: &Seen, font: Option<&GameFont>) -> f32 {
    let Some(cut) = seen.cut else { return 1.0 };
    let room = cut.y + cut.height - seen.rect.y;
    let mut shares = SMALLER.into_iter();
    let fits = |share: &f32| {
        let words = nvsim_menu::Words {
            wrap: words.wrap.map(|wrap| wrap / share),
            ..words.clone()
        };
        letters::extent(&words, font)[1] * share <= room
    };
    shares.find(fits).unwrap_or(SMALLER[SMALLER.len() - 1])
}

/// Where the text about the part with the focus goes, when the file has a tile for it.
fn place_of_about(
    asked: &Asked<'_>,
    seen: &Seen,
    solid: u8,
    depth: f32,
    unit: f32,
    art: &mut Art<'_>,
) -> Placed {
    let placed = match &seen.what {
        What::Words(words) => {
            let font = art.font(words.font);
            let font = font.as_deref();
            let place = rect(letters::place(words, seen.rect, font));
            let about = asked.focus.map(|part| &asked.tree.parts()[part]);
            let about = about.and_then(|part| part.about.as_deref());
            let says = nvsim_menu::Words {
                text: about.unwrap_or_default().into(),
                ..words.clone()
            };
            let letters = letters_of(words, paint(seen, solid), font);
            Placed::at(place).with(Letters {
                size: letters.size * share_that_fits(&says, seen, font),
                ..letters
            })
        }
        _ => Placed::at(rect(seen.rect)).with(about_letters(asked, unit, art)),
    };
    Placed { depth, ..placed }
}

/// How much of the screen a picture fills at least that is the backdrop of a menu.
const LARGE: f32 = 0.25;

/// How deep the tiles of a menu lie, by their place in the order from back to front.
struct Depths {
    /// The place of the first tile that belongs to a part. What lies below it is the backdrop, which is also seen around a menu
    /// above this one.
    first: usize,
    /// The place of the uppermost large picture below that.
    picture: Option<usize>,
    /// How many tiles there are.
    all: usize,
}

#[expect(clippy::cast_precision_loss, reason = "no menu has so many tiles")]
impl Depths {
    /// The depth of the tile at this place. What is in a list is no backdrop, such as the frame around a row, which a mod has a
    /// little below the names. So it lies between the backdrop and the parts, unless the picture of the menu covers it.
    fn of(&self, at: usize, is_in_a_list: bool) -> f32 {
        if at >= self.first {
            (at - self.first + 1) as f32
        } else if is_in_a_list && self.picture.is_none_or(|picture| at > picture) {
            at as f32 / self.all as f32
        } else {
            at as f32 - self.first as f32
        }
    }

    /// The depth of what makes everything behind a menu dark, its picture too, and nothing else of it.
    fn above_the_backdrop(&self) -> f32 {
        self.picture.map_or(-0.5, |picture| picture as f32 + 0.5) - self.first as f32
    }
}

impl Face {
    /// Which part and which list each tile belongs to, each tile before those in it, and the tiles that can be clicked and
    /// belong to none. A tile around one of ours is a region of the menu and no button.
    fn owners(&mut self, filled: &Filled<'_>) -> (HashMap<TileId, Of>, Vec<TileId>) {
        let held = filled.held.iter().enumerate();
        // Of two parts with one tile the later one has it.
        let held: HashMap<_, _> = held.map(|(at, held)| (held.tile, at)).collect();
        let areas = filled.areas.iter().enumerate();
        let areas: HashMap<_, _> = areas.map(|(at, area)| (area.into, at)).collect();
        let mut all = HashMap::new();
        let mut order = Vec::new();
        let mut next = vec![(self.tree.menu(), Of::default())];
        while let Some((tile, around)) = next.pop() {
            let of = Of {
                held: held.get(&tile).copied().or(around.held),
                area: around.area,
            };
            all.insert(tile, of);
            order.push(tile);
            let inside = Of {
                area: areas.get(&tile).copied().or(around.area),
                ..of
            };
            let children: Vec<_> = self.tree.children(tile).collect();
            next.extend(children.into_iter().rev().map(|child| (child, inside)));
        }
        let mut around = HashSet::new();
        for tile in held.keys().chain(areas.keys()) {
            let mut next = self.tree.parent(*tile);
            while let Some(tile) = next.filter(|tile| around.insert(*tile)) {
                next = self.tree.parent(tile);
            }
        }
        order.retain(|tile| {
            let is_free = all[tile].held.is_none() && !around.contains(tile);
            is_free
                && !areas.contains_key(tile)
                && self.tree.seen(*tile).is_some()
                && is_target(&mut self.tree, *tile)
        });
        (all, order)
    }

    /// The arrangement, and what came of the places of the parts. Nothing when there is no room for what the file lacks.
    pub fn draw(
        &mut self,
        asked: &Asked<'_>,
        filled: &Filled<'_>,
        art: &mut Art<'_>,
    ) -> (Option<Arrangement>, Placing) {
        let ([wide, tall], unit) = units(asked.screen);
        let screen = Rect {
            width: wide,
            height: tall,
            ..Rect::default()
        };
        let mut all = Arrangement {
            units: [wide, tall],
            around: self.binding.around,
            is_of_a_file: true,
            ..Arrangement::default()
        };
        let (owners, free) = self.owners(filled);
        let made = |area: &Area| self.rows.get(&asked.tree.parts()[area.list].id);
        let areas: Vec<_> = filled
            .areas
            .iter()
            .map(|area| {
                let view = self.view(area.into, screen);
                let whole = made(area).and_then(|made| made.whole);
                Rect {
                    height: whole.unwrap_or(view.height),
                    ..view
                }
            })
            .collect();
        let windows = filled.areas.iter().zip(&areas).map(|(area, view)| {
            let made = made(area);
            let rows = if made.is_some_and(|made| made.beside.is_some()) {
                // They do not go past each other, and the files of the games let them stand half above their tile.
                Rect {
                    top: 0.0,
                    height: tall,
                    ..*view
                }
            } else if made.is_some_and(|made| made.list_box.is_some()) {
                Rect {
                    left: 0.0,
                    width: wide,
                    ..*view
                }
            } else {
                *view
            };
            let all_of_it = Rect {
                height: rows.height.max(self.view(area.into, screen).height),
                ..rows
            };
            [rows, all_of_it]
        });
        let mut drawings = Drawings {
            owners,
            windows: windows.collect(),
            reach: areas.iter().copied().map(preview::around).collect(),
            areas,
            parts: vec![Drawing::default(); filled.held.len()],
            free: free
                .iter()
                .map(|tile| (*tile, Drawing::default()))
                .collect(),
            words: self.words_of_ours(asked, filled),
            ours: our_letters(unit, art),
            lowest: 0.0,
        };
        all.decor.extend(self.behind(screen, art));
        let mut placing = self.draw_tiles(asked, filled, art, &mut drawings, &mut all);
        self.place_parts(asked, filled, &drawings, (&mut all, &mut placing), art);
        self.place_ours(asked, unit, art, &mut all);
        let lists = lists(asked, &all);
        self.find_added(asked, &free, &drawings, &lists, &mut all);
        if all.about.is_none() {
            let mut about = stand_in::about(asked, 3.0);
            about.rect = scaled(about.rect, unit);
            all.about = Some(about.with(about_letters(asked, unit, art)));
        }
        let preview = Self::show_preview(asked, &drawings.reach, &mut all, art);
        let of_ours = our_letters(unit, art);
        let is_whole =
            self.binding.only || put_aside(asked, &self.binding.parts, unit, of_ours, &mut all);
        // The directions lead into a list only when it is somewhere.
        for (list, place) in self::lists(asked, &all) {
            all.placed.insert(list, Placed::shown_by_decor(place));
        }
        let lists = filled.areas.iter().zip(&drawings.reach);
        let lists = lists.filter(|(area, _)| asked.tree.is_shown(area.list));
        let read = ground::Read {
            lists: lists.map(|(_, reach)| *reach).collect(),
            preview,
            lowest: drawings.lowest,
            asked,
        };
        self.darken(&read, &mut all);
        self.show_focus(asked, unit, &mut all);
        all.fonts = fonts_in(&all, art);
        if self.clicked == Clicked::Now {
            self.clicked = Clicked::Seen;
        }
        (is_whole.then_some(all), placing)
    }

    /// The tiles whose words the engine writes itself.
    fn words_of_ours(
        &self,
        asked: &Asked<'_>,
        filled: &Filled<'_>,
    ) -> HashMap<TileId, Option<(Letters, f32)>> {
        let parts = asked.tree.parts();
        let held = filled.held.iter().filter(|held| {
            held.part
                .is_some_and(|part| is_drawn_by_us(&parts[part].kind, held.sets))
        });
        let tiles = held.filter_map(|held| {
            let path = held.sets.text.as_deref()?;
            find::of_trait(&self.tree, held.tile, path)
        });
        tiles.map(|(tile, _)| (tile, None)).collect()
    }

    /// The picture behind everything: the first one of the binding that the player has.
    fn behind(&self, screen: Rect, art: &mut Art<'_>) -> Option<Decor> {
        let mut paths = self.binding.behind.iter().map(|path| below_textures(path));
        let path = paths.find(|path| art.files.picture_size(path).is_some())?;
        let picture = Picture {
            from: Source::Game(path),
            ..Picture::free("")
        };
        Some(Decor {
            depth: BEHIND,
            ..Decor::below(screen, Drawn::Picture(picture))
        })
    }

    /// How deep the tiles lie that are drawn in this order.
    fn depths(&self, order: &[TileId], screen: Rect, drawings: &Drawings) -> Depths {
        let owner = |tile: &TileId| drawings.owners.get(tile).copied().unwrap_or_default();
        let is_of_a_part = |tile: &TileId| owner(tile).held.is_some();
        let first = order.iter().position(is_of_a_part).unwrap_or(order.len());
        let is_large = |tile: &TileId| {
            let seen = self.tree.seen(*tile);
            seen.is_some_and(|seen| {
                let size = seen.rect.width * seen.rect.height;
                let is_a_picture = matches!(seen.what, What::Picture(_));
                is_a_picture && size >= LARGE * screen.width * screen.height
            })
        };
        let mut below = order[..first].iter();
        let picture = below.rposition(|tile| owner(tile).area.is_none() && is_large(tile));
        Depths {
            first,
            picture,
            all: order.len(),
        }
    }

    /// Draws every tile, those behind first, and counts what is seen of the pictures and the models.
    fn draw_tiles(
        &mut self,
        asked: &Asked<'_>,
        filled: &Filled<'_>,
        art: &mut Art<'_>,
        drawings: &mut Drawings,
        all: &mut Arrangement,
    ) -> Placing {
        let ([width, height], unit) = units(asked.screen);
        let screen = Rect {
            width,
            height,
            ..Rect::default()
        };
        let parts = asked.tree.parts();
        let order = self.tree.back_to_front();
        let depths = self.depths(&order, screen, drawings);
        if self.binding.veil {
            let paint = stand_in::modern::paint_of_a_veil(asked.theme);
            all.decor.push(Decor {
                depth: depths.above_the_backdrop(),
                ..Decor::below(screen, Drawn::Veil(paint))
            });
        }
        let about = self.binding.about.as_deref();
        let about = about.and_then(|path| find::tile(&self.tree, self.tree.menu(), path));
        let mut placing = Placing::default();
        for (at, tile) in order.iter().enumerate() {
            let (Some(seen), Some(of)) = (self.tree.seen(*tile), drawings.owners.get(tile)) else {
                continue;
            };
            let depth = depths.of(at, of.area.is_some());
            let held = of.held.map(|at| &filled.held[at]);
            let part = held.map(|held| held.part);
            if part == Some(None) {
                continue;
            }
            let is_off = held.is_some_and(|held| {
                let part = held.part.map(|part| &parts[part]);
                let says_it = held.sets.off.is_some() || held.sets.usable.is_some();
                !says_it && part.is_some_and(|part| part.off || part.locked)
            });
            let solid = if is_off {
                u8::try_from(u16::from(seen.alpha) * OFF / 100).unwrap_or(u8::MAX)
            } else {
                seen.alpha
            };
            placing.models += usize::from(matches!(seen.what, What::Model(_)));
            if about == Some(*tile) {
                all.about = Some(place_of_about(asked, seen, solid, depth, unit, art));
                continue;
            }
            if let (Some(own), What::Words(words)) = (drawings.words.get_mut(tile), &seen.what) {
                // The engine makes them dim by itself when the part cannot be used.
                let font = art.font(words.font);
                let letters = letters_of(words, paint(seen, seen.alpha), font.as_deref());
                *own = Some((letters, seen.rect.x));
                continue;
            }
            let clip = seen.cut.map(rect);
            let which = usize::from(of.held.is_none());
            let area = of.area.map(|area| drawings.windows[area][which]);
            let clip = match (clip, area) {
                (Some(clip), Some(area)) => Some(common(clip, area).unwrap_or_default()),
                (clip, area) => clip.or(area),
            };
            let window = clip.map_or(Some(screen), |clip| common(clip, screen));
            let Some((what, rect, there)) = drawn(seen, solid, art) else {
                continue;
            };
            let turns = held.filter(|held| held.tile == *tile);
            let turns = turns.and_then(|held| held.sets.turns);
            let what = turns.map_or_else(|| what.clone(), |turns| band(seen, &what, turns, art));
            let drawing = match of.held {
                Some(held) => Some(&mut drawings.parts[held]),
                None => drawings.free.get_mut(tile),
            };
            if let Some(drawing) = drawing {
                drawing.around = Some(joined(drawing.around, there));
                drawing.top = depth;
            }
            let Some(shown) = window.and_then(|window| common(rect, window)) else {
                continue;
            };
            // The names of pages can be longer than their list, and the marks of the others stand beside it.
            if let Some(area) = of.area
                && let Some(shown) = common(there, shown)
            {
                drawings.reach[area] = joined(Some(drawings.reach[area]), shown);
            }
            if of.area.is_some() || of.held.is_some() || matches!(what, Drawn::Words(..)) {
                drawings.lowest = drawings.lowest.min(depth);
            }
            placing.pictures += usize::from(matches!(what, Drawn::Picture(_)));
            let edges = edges(seen, &what, rect, art);
            for (rect, what) in std::iter::once((rect, what)).chain(edges) {
                all.decor.push(Decor {
                    rect,
                    depth,
                    what,
                    clip,
                });
            }
        }
        placing
    }

    /// The number of a slider at the right end of its row, in the letters of its name, where the binding has room for one. A
    /// slider that cannot be moved has none, as its file shows no line for it either.
    fn number(
        &self,
        held: &Held<'_>,
        part: &Part,
        row: Rect,
        art: &mut Art<'_>,
    ) -> Option<(Rect, Drawn)> {
        let (Some(wide), Kind::Slider { value, .. }) = (held.sets.number, &part.kind) else {
            return None;
        };
        if part.off || part.locked {
            return None;
        }
        let name = self.tile_that_says(held.tile, part.kind.text())?;
        let seen = self.tree.seen(name)?;
        let What::Words(words) = &seen.what else {
            return None;
        };
        let font = art.font(words.font);
        let name = rect(letters::place(words, seen.rect, font.as_deref()));
        let letters = Letters {
            set: Side::End,
            lines: 1,
            ..letters_of(words, paint(seen, seen.alpha), font.as_deref())
        };
        let rect = Rect {
            left: row.right() - wide,
            width: wide - ASIDE,
            ..name
        };
        Some((rect, Drawn::Words(value.to_string(), letters)))
    }

    /// Gives the lists and the parts their places.
    fn place_parts(
        &mut self,
        asked: &Asked<'_>,
        filled: &Filled<'_>,
        drawings: &Drawings,
        (all, placing): (&mut Arrangement, &mut Placing),
        art: &mut Art<'_>,
    ) {
        let parts = asked.tree.parts();
        for (area, view) in filled.areas.iter().zip(&drawings.areas) {
            let placed = Placed::shown_by_decor(*view);
            all.placed.insert(parts[area.list].id.clone(), placed);
        }
        self.tiles.clear();
        for (held, drawing) in filled.held.iter().zip(&drawings.parts) {
            let Some(part) = held.part.filter(|part| asked.tree.is_shown(*part)) else {
                continue;
            };
            let id = &parts[part].id;
            self.tiles.insert(id.clone(), held.tile);
            let of = drawings.owners.get(&held.tile);
            let area = of.and_then(|of| of.area);
            let Some(place) = self.place(held.tile, drawing.around) else {
                placing.without_a_size += 1;
                continue;
            };
            placing.places.push(place);
            // Nobody sees where the focus is when a file has an entry out of sight. The rows of a list come into it.
            if area.is_none() && self.in_sight(held.tile, place, all.units).is_none() {
                continue;
            }
            let placed = if is_drawn_by_us(&parts[part].kind, held.sets) {
                let path = held.sets.text.as_deref();
                let words = path.and_then(|path| find::of_trait(&self.tree, held.tile, path));
                match words.and_then(|(tile, _)| *drawings.words.get(&tile)?) {
                    Some((letters, from)) => {
                        Placed::at(beginning_at(place, from, letters.set)).with(rested(letters))
                    }
                    None => Placed::at(place).with(rested(drawings.ours)),
                }
            } else {
                if let Some(line) = self.line(held) {
                    all.lines.insert(id.clone(), line);
                }
                let clip = area.map(|area| drawings.windows[area][0]);
                let number = self.number(held, &parts[part], place, art);
                all.decor.extend(number.map(|(rect, what)| Decor {
                    rect,
                    depth: drawing.top,
                    what,
                    clip,
                }));
                Placed::shown_by_decor(place)
            };
            let placed = Placed {
                clip: area.map(|area| drawings.windows[area][0]),
                depth: drawing.top.max(0.0),
                ..placed
            };
            all.placed.insert(id.clone(), placed);
        }
    }

    /// Puts the parts for which the file has no tile where the binding says, in letters of the game.
    fn place_ours(&self, asked: &Asked<'_>, unit: f32, art: &mut Art<'_>, all: &mut Arrangement) {
        if self.binding.ours.is_empty() {
            return;
        }
        let height = stand_in::line(asked, stand_in::ENTRY) * unit;
        for ours in &self.binding.ours {
            let part = asked.tree.find(&ours.part.as_str().into());
            let Some(part) = part.filter(|part| asked.tree.is_shown(*part)) else {
                continue;
            };
            let place = Rect {
                left: ours.across.on(all.units[0]),
                top: ours.down.on(all.units[1]),
                width: ours.width,
                height,
            };
            let letters = numbered_letters(ours.font.unwrap_or(OF_OURS), unit, art);
            let like = find::tile(&self.tree, self.tree.menu(), &ours.like);
            let like = like.and_then(|tile| self.tree.seen(tile));
            let tint = like.map_or(letters.paint.tint, |seen| paint(seen, u8::MAX).tint);
            let letters = Letters {
                paint: Paint {
                    tint,
                    ..letters.paint
                },
                set: ours.set,
                lines: 1,
                ..letters
            };
            #[expect(clippy::cast_precision_loss, reason = "no menu has so many parts")]
            let placed = Placed {
                depth: all.decor.len() as f32,
                ..Placed::at(place).with(letters)
            };
            let part = &asked.tree.parts()[part];
            // What was said is a sentence. The others are the buttons for the sections, and the name of the one where the player is.
            let is_a_sentence = matches!(part.kind, Kind::Text { look, .. } if look != Look::Plain);
            let placed = Placed {
                in_a_row: !is_a_sentence,
                ..placed
            };
            all.placed.insert(part.id.clone(), placed);
        }
    }

    /// The line on which the mouse moves the value of a slider.
    fn line(&self, held: &Held<'_>) -> Option<Rect> {
        let path = held.sets.line.as_deref()?;
        let line = find::tile(&self.tree, held.tile, path)?;
        let line = rect(self.tree.seen(line)?.rect);
        (line.width > 0.0).then_some(line)
    }

    /// What is seen of a list: the place of the tile in which its rows go. Without a size it goes on to the end of the screen.
    fn view(&self, into: TileId, screen: Rect) -> Rect {
        let place = self.tree.seen(into).map_or(screen, |seen| rect(seen.rect));
        let or = |size: f32, rest: f32| if size > 0.0 { size } else { rest.max(0.0) };
        Rect {
            width: or(place.width, screen.width - place.left),
            height: or(place.height, screen.height - place.top),
            ..place
        }
    }

    /// The part of the place of a tile that can be seen: on the screen, and in the window of the file that it goes with.
    fn in_sight(&self, tile: TileId, place: Rect, [width, height]: [f32; 2]) -> Option<Rect> {
        let screen = Rect {
            width,
            height,
            ..Rect::default()
        };
        let place = common(place, screen)?;
        match self.tree.seen(tile).and_then(|seen| seen.cut) {
            Some(cut) => common(place, rect(cut)),
            None => Some(place),
        }
    }

    /// Where a tile is: as it says itself, or as what is seen of it.
    fn place(&self, tile: TileId, around: Option<Rect>) -> Option<Rect> {
        let seen = self.tree.seen(tile)?;
        let own = rect(seen.rect);
        let has_a_size = own.width > 0.0 && own.height > 0.0;
        // The place of a text says where it begins, and it can go to the left from there.
        if has_a_size && !matches!(seen.what, What::Words(_)) {
            return Some(own);
        }
        let around = around.filter(|around| around.width > 0.0 && around.height > 0.0);
        around.or_else(|| {
            let high = high(&self.tree, tile);
            (own.width > 0.0 && high > 0.0).then_some(Rect {
                height: high,
                ..own
            })
        })
    }

    /// Finds what can be clicked and is no part of ours, and gives each that has a button already its place.
    fn find_added(
        &mut self,
        asked: &Asked<'_>,
        free: &[TileId],
        drawings: &Drawings,
        lists: &[(NodeId, Rect)],
        all: &mut Arrangement,
    ) {
        let bound: Vec<_> = all
            .placed
            .values()
            .map(|placed| (middle(placed.rect), placed.depth))
            .collect();
        let mut added: Vec<(Added, Rect, f32)> = Vec::new();
        for (number, tile) in free.iter().enumerate() {
            if added.len() == MOST {
                break;
            }
            let drawing = drawings.free.get(tile).copied().unwrap_or_default();
            let of = drawings.owners.get(tile).copied().unwrap_or_default();
            let Some(place) = self.place(*tile, drawing.around) else {
                continue;
            };
            let place = self.in_sight(*tile, place, all.units);
            let place = match of.area {
                Some(area) => place.and_then(|place| common(place, drawings.areas[area])),
                None => place,
            };
            let Some(place) = place else {
                continue;
            };
            // What lies behind parts of ours catches the clicks beside them, and nobody means it.
            let is_behind =
                |(middle, depth): &([f32; 2], f32)| place.has(*middle) && drawing.top <= *depth;
            if bound.iter().any(is_behind) {
                continue;
            }
            let path = self.tree.path(*tile);
            let path = path.unwrap_or_else(|| format!("{number}"));
            let of = Added {
                node: format!("{TILE}{}", name_of_part(&path)).as_str().into(),
                text: self.label(*tile, asked),
                list: lists
                    .iter()
                    .find(|(_, around)| around.has(middle(place)))
                    .and_then(|(list, _)| holds(asked, list)),
                tile: *tile,
            };
            if added.iter().all(|(other, ..)| other.node != of.node) {
                added.push((of, place, drawing.top));
            }
        }
        for part in asked.tree.parts() {
            if !part.id.as_str().starts_with(TILE) {
                continue;
            }
            let tile = added.iter().find(|(added, ..)| added.node == part.id);
            // One that went away is nowhere until the menu of ours has it no more.
            let (place, top) = tile.map_or_else(Default::default, |(_, place, top)| (*place, *top));
            let placed = Placed {
                depth: top.max(0.0),
                ..Placed::shown_by_decor(place)
            };
            all.placed.insert(part.id.clone(), placed);
            if let Some((added, ..)) = tile {
                self.tiles.insert(part.id.clone(), added.tile);
            }
        }
        self.added = added.into_iter().map(|(added, ..)| added).collect();
    }

    /// What a button says: the texts in the tile, or beside it when it only hears the clicks, or its name.
    fn label(&self, tile: TileId, asked: &Asked<'_>) -> String {
        let of = |tile: TileId| {
            let mut texts = Vec::new();
            let mut next = vec![tile];
            while let Some(tile) = next.pop() {
                if let Some(What::Words(words)) = self.tree.seen(tile).map(|seen| &seen.what) {
                    texts.push(words.text.trim().to_owned());
                }
                let children: Vec<_> = self.tree.children(tile).collect();
                next.extend(children.into_iter().rev());
            }
            texts.retain(|text| !text.is_empty());
            texts.join(" ")
        };
        let own = of(tile);
        let text = if own.is_empty() {
            self.tree.name(tile).unwrap_or_default().trim().to_owned()
        } else {
            own
        };
        let text: String = text
            .chars()
            .map(|letter| if letter.is_control() { ' ' } else { letter })
            .take(LONGEST)
            .collect();
        if text.trim().is_empty() {
            asked.texts.button.to_owned()
        } else {
            text
        }
    }

    /// Puts a line around the part with the focus when the file does not show it, or when the player wants to see it well.
    fn show_focus(&self, asked: &Asked<'_>, unit: f32, all: &mut Arrangement) {
        let Some(focus) = asked.focus.map(|part| &asked.tree.parts()[part].id) else {
            return;
        };
        let is_lit = self.lit.as_ref().is_some_and(|(_, is_lit)| *is_lit);
        let Some(placed) = all.placed.get(focus).filter(|placed| placed.hollow) else {
            return;
        };
        if (is_lit && !asked.theme.framed) || placed.rect.width <= 0.0 {
            return;
        }
        let room = 4.0 * unit;
        let place = Rect {
            left: placed.rect.left - room,
            top: placed.rect.top - room,
            width: placed.rect.width + 2.0 * room,
            height: placed.rect.height + 2.0 * room,
        };
        all.decor.push(Decor {
            rect: place,
            depth: placed.depth,
            what: Drawn::Frame(Paint::new(Tint::FirstScreen, 100), 2.0 * unit),
            clip: None,
        });
    }
}

/// The fonts of the game that something here is written in.
fn fonts_in(all: &Arrangement, art: &mut Art<'_>) -> GameFonts {
    let words = all.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Words(_, letters) => Some(letters),
        _ => None,
    });
    let parts = all.placed.values().chain(&all.about);
    let letters = words.chain(parts.filter_map(|placed| placed.letters.as_ref()));
    let mut fonts = GameFonts::default();
    for letters in letters {
        if let Font::Game(number) = letters.font
            && fonts.get(number).is_none()
            && let Some(font) = art.font(number.into())
        {
            fonts.put(&font);
        }
    }
    fonts
}

/// The lists that have no place of their own, because the file has their entries one by one, each with the place around those.
fn lists(asked: &Asked<'_>, all: &Arrangement) -> Vec<(NodeId, Rect)> {
    let parts = asked.tree.parts().iter().enumerate();
    let lists = parts.filter(|(at, part)| {
        matches!(part.kind, Kind::List { .. } | Kind::Tabs { .. })
            && asked.tree.is_shown(*at)
            && !all.placed.contains_key(&part.id)
    });
    let around = lists.filter_map(|(_, list)| {
        let entries = list.children.iter();
        let places = entries.filter_map(|entry| all.placed.get(&asked.tree.parts()[*entry].id));
        let places = places.filter(|placed| placed.rect.width > 0.0);
        let around = places.fold(None, |around, placed| Some(joined(around, placed.rect)));
        Some((list.id.clone(), around?))
    });
    around.collect()
}

/// The part into which something goes that stands among the entries of this list. Tabs hold pages and nothing else, so what
/// stands beside their names goes into the part around them.
fn holds(asked: &Asked<'_>, list: &NodeId) -> Option<NodeId> {
    let parts = asked.tree.parts();
    let at = parts.iter().position(|part| part.id == *list)?;
    let is_tabs = |at: &usize| matches!(parts[*at].kind, Kind::Tabs { .. });
    let mut outwards = std::iter::once(at).chain(asked.tree.around(at));
    outwards
        .find(|at| !is_tabs(at))
        .map(|at| parts[at].id.clone())
}

/// Puts the parts that the file does not have below each other at the lower left end, in letters of ours. Says whether there
/// was room for them. A text that the binding knows and has no tile for is one that the file says in its own way, and one that
/// only stands beside our own menu is left out.
fn put_aside(
    asked: &Asked<'_>,
    bound: &[crate::bindings::Bound],
    unit: f32,
    of_ours: Letters,
    all: &mut Arrangement,
) -> bool {
    let parts = asked.tree.parts();
    let is_covered = |part: usize| {
        let mut around = std::iter::once(part).chain(asked.tree.around(part));
        around.any(|one| {
            let placed = all.placed.get(&parts[one].id);
            placed.is_some_and(|placed| one == part || !placed.hollow)
        })
    };
    let texts = (0..parts.len()).filter(|&at| {
        let id = parts[at].id.as_str();
        let is_text = matches!(&parts[at].kind, Kind::Text { text, .. } if !text.is_empty());
        let mut around = std::iter::once(at).chain(asked.tree.around(at));
        is_text
            && !around.any(|one| parts[one].beside)
            && asked.tree.is_shown(at)
            && !bound.iter().any(|bound| bound.part == id)
    });
    let mut aside: Vec<_> = texts.chain(usable(asked.tree)).collect();
    aside.retain(|part| !is_covered(*part));
    aside.sort_unstable();
    let line = stand_in::line(asked, stand_in::ENTRY) * unit;
    let about = all.about.map_or(all.units[1], |about| about.rect.top);
    let own = stand_in::about(asked, 0.0).rect;
    let [left, wide] = [own.left * unit, own.width * unit];
    // Above the sentence about the part with the focus, when that is at the lower end.
    let end = if about > all.units[1] / 2.0 {
        about
    } else {
        own.bottom() * unit
    };
    let mut top = end - line;
    for &part in aside.iter().rev() {
        if top < 0.0 {
            return false;
        }
        // The file can have entries of its own there, so it is on the side where there are none, or above them.
        let places = |top: f32| {
            let whole = Rect {
                left,
                top,
                width: wide,
                height: line,
            };
            let half = Rect {
                width: 0.5 * wide,
                ..whole
            };
            let other = Rect {
                left: left + 0.5 * wide,
                ..half
            };
            [
                (whole, Side::Start),
                (half, Side::Start),
                (other, Side::End),
            ]
        };
        let is_free = |place: Rect| {
            let mut others = all.placed.values().filter(|other| other.rect.width > 0.0);
            others.all(|other| common(other.rect, place).is_none())
        };
        let above = std::iter::successors(Some(top), |top| Some(top - line));
        let mut places_above = above.take_while(|top| *top >= 0.0).flat_map(places);
        // A file with an entry on every line of the screen has no such place.
        let (place, set) = places_above
            .find(|(place, _)| is_free(*place))
            .unwrap_or(places(top)[0]);
        top = place.top;
        #[expect(clippy::cast_precision_loss, reason = "no menu has so many parts")]
        let ours = Placed {
            depth: all.decor.len() as f32,
            ..Placed::at(place).with(Letters { set, ..of_ours })
        };
        all.placed.insert(parts[part].id.clone(), ours);
        top -= line;
    }
    true
}

/// The letters of what the engine writes beside the tiles of a file: those of the game, so that all of the menu looks the
/// same, and free ones when the player does not have them.
pub fn our_letters(unit: f32, art: &mut Art<'_>) -> Letters {
    numbered_letters(OF_OURS, unit, art)
}

/// Letters of the font with this number, or free ones where the player does not have it.
fn numbered_letters(number: u8, unit: f32, art: &mut Art<'_>) -> Letters {
    let letters = Letters {
        paint: Paint::new(Tint::FirstScreen, REST),
        ..stand_in::letters(stand_in::ENTRY * unit, REST, Side::Start)
    };
    match art.font(number.into()) {
        Some(font) => Letters {
            font: Font::Game(number),
            size: font.table().height(),
            ..letters
        },
        None => letters,
    }
}

pub fn about_letters(asked: &Asked<'_>, unit: f32, art: &mut Art<'_>) -> Letters {
    let letters = our_letters(unit, art);
    let size = match letters.font {
        Font::Game(_) => letters.size,
        _ => asked.theme.quiet * unit,
    };
    Letters {
        lines: 3,
        size,
        ..letters
    }
}

/// The place of a row that the engine draws, as far from both of its sides as the words of the file are from the side at which
/// they begin.
fn beginning_at(row: Rect, from: f32, set: Side) -> Rect {
    let aside = match set {
        Side::Start => from - row.left,
        Side::Middle => 0.0,
        Side::End => row.right() - from,
    };
    // A file can have its words outside of the row.
    let aside = aside.clamp(0.0, row.width / 10.0);
    Rect {
        left: row.left + aside,
        width: row.width - 2.0 * aside,
        ..row
    }
}

/// The same letters, so bright that the part with the focus is brighter.
fn rested(letters: Letters) -> Letters {
    let paint = Paint {
        light: letters.paint.light.min(REST + 8),
        ..letters.paint
    };
    Letters { paint, ..letters }
}

fn scaled(rect: Rect, by: f32) -> Rect {
    Rect {
        left: rect.left * by,
        top: rect.top * by,
        width: rect.width * by,
        height: rect.height * by,
    }
}
