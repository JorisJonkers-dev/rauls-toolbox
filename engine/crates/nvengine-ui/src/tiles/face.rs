// SPDX-License-Identifier: GPL-3.0-only

//! The tiles of one menu that is open: they get the values of the parts of ours, and are worked out.

mod draw;
mod ground;
mod list_box;
mod outfit;
mod preview;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use nvdata_menu::MenuDoc;
use nvsim_menu::{Settled, Setup, TileId, TileTree, TreeProblem, Value, What, Words, Zoom};

use super::art::Art;
use super::{find, letters};
use crate::arrange::{Asked, Source};
use crate::bindings::{
    Beside, Binding, Bound, Hangs, ListBox, Ours, Plain, Put, Row, Rows, Sets, word_of,
};
use crate::model::NodeId;
use crate::parts::{Kind, Look};
use crate::texts::Texts;
use crate::tree::Part;

pub use draw::Placing;

/// How high the screen is in the units of a menu file. That it is the same on every screen, and that the width follows the
/// shape, is a `[hypothesis]` (C29 of `specs/menus/menu-files.md`).
const HIGH: f32 = 960.0;
/// What the program says of the screen beside its size. Both games ship with 15 for the two settings of the edge that stays
/// free, and menu files read twice `cropx` where something begins at the side `[observed]`; that they are the same is a
/// `[hypothesis]`, as is the 1 (C48 of `specs/menus/menu-files.md`).
const OF_THE_SCREEN: [(&str, f32); 3] = [
    ("cropx", 15.0),
    ("cropy", 15.0),
    ("resolutionconverter", 1.0),
];
/// The numbers of words that menu files calculate with. The first is `[documented]` (C14); that the sides have these is a
/// `[hypothesis]`: any three that differ do, because a file only adds one of them to nothing (C50).
const WORDS: [(&str, f32); 4] = [
    ("scale", -1.0),
    ("left", 1.0),
    ("center", 2.0),
    ("right", 4.0),
];
/// The buttons of a controller in the order of the pictures that a file chooses from: the number of a button is counted from the
/// first one, and with none in its place the first picture would be another one `[observed]` (C56).
const BUTTONS: [&str; 13] = [
    "xbuttona",
    "xbuttonb",
    "xbuttonx",
    "xbuttony",
    "xbuttonlt",
    "xbuttonrt",
    "xbuttonlb",
    "xbuttonrb",
    "xbuttonls",
    "xbuttonrs",
    "xbuttonback",
    "xbuttonl",
    "xbuttonr",
];
/// The first of them, by the word with which files count.
const FIRST_BUTTON: &str = "default_accept";
/// What all menus share says with this whether the player has a controller `[observed]` (C56).
const HAS_A_PAD: &str = "_Has360Controller";
/// The words for the colour of the display and for its second one, in which it warns: `[observed]` in the files of both games
/// (C51), and `[documented]` for the text about something that belongs to somebody else (C14 of
/// `specs/menus/display-while-playing.md`).
const SHOWS: &str = "hudmain";
const WARNS: &str = "hudalt";
/// How often a menu is worked out until nothing in it changes any more: the size of a text follows the text, and other
/// tiles follow the size.
const ROUNDS: usize = 8;

/// So much room there is between the widest value of a choice and an arrow.
const BESIDE: f32 = 16.0;

/// The words with which the parts begin that are tiles of the file and no parts of ours.
pub const TILE: &str = "tile ";

/// A tile that the player can click and that no part of ours is bound to, such as one that a mod adds.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    /// The name of the button for it in the menu of ours.
    pub node: NodeId,
    /// What is on it.
    pub text: String,
    /// The list whose entries it stands between. It is one of them then, because the way down in a list leads past everything
    /// else.
    pub list: Option<NodeId>,
    tile: TileId,
}

/// The rows of a list.
#[derive(Debug)]
struct Made {
    into: TileId,
    /// The parts that they are for, each with the word for its kind of row in the binding.
    of: Vec<(NodeId, String)>,
    rows: Vec<TileId>,
    /// Whether the template says nothing about where a row stands, so that each goes below the one before.
    stacks: bool,
    /// How far they are up from where they would stand.
    down: f32,
    /// How it follows its rows, when it is the list of the games.
    list_box: Option<ListBox>,
    /// How they stand beside each other.
    beside: Option<Beside>,
    /// How high the rows of it are together that are seen as a whole.
    whole: Option<f32>,
    /// Whether each row says how high it is.
    says_its_height: Vec<bool>,
}

/// A part of ours and its tile.
#[derive(Debug, Clone)]
struct Held<'b> {
    /// Nothing for a tile whose part the menu does not have now. It is not seen then.
    part: Option<usize>,
    tile: TileId,
    sets: &'b Sets,
}

/// A list of ours and what is seen of it.
#[derive(Debug, Clone, Copy)]
struct Area {
    list: usize,
    into: TileId,
}

/// What came of joining the parts with the tiles.
#[derive(Debug, Default)]
pub struct Filled<'b> {
    held: Vec<Held<'b>>,
    areas: Vec<Area>,
    /// The parts of the binding that have no tile in the file although the binding names one, and whether each is needed.
    pub missing: Vec<(String, bool)>,
}

/// Whether a tile was clicked, for as long as the file has to know it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Clicked {
    #[default]
    No,
    /// Nobody has seen yet what follows from it.
    Now,
    Seen,
}

/// The tiles of a menu that is open.
#[derive(Debug)]
pub struct Face {
    tree: TileTree,
    binding: Arc<Binding>,
    /// What the binding gives to the tiles of the file, whatever the file works out.
    given: Vec<(TileId, String, Value)>,
    /// How many values the binding gives to a tile that the file does not have.
    in_vain: usize,
    rows: BTreeMap<NodeId, Made>,
    /// Whether the file says how high a list of the games is, as it was before anything was in it.
    says_its_height: HashMap<TileId, bool>,
    /// How far the arrows of a choice are from the middle of its value in the file.
    aside: HashMap<TileId, f32>,
    /// The tiles whose size this engine gives, because it is that of their letters.
    measured: HashSet<(TileId, &'static str)>,
    /// The tiles that know the size of their picture.
    sized: HashMap<TileId, [u32; 2]>,
    /// The part that has the focus, and whether the file shows that by itself.
    lit: Option<(NodeId, bool)>,
    /// What can be clicked and is no part of ours.
    added: Vec<Added>,
    /// The tile of each part of the last arrangement.
    tiles: BTreeMap<NodeId, TileId>,
    clicked: Clicked,
    /// Whether the player has a controller in the hand, once the file knows it.
    pad: Option<bool>,
    /// The tiles whose place this engine gives, each with the trait for it, and for which screen they have it.
    stands: Vec<(TileId, &'static str, Hangs)>,
    stood_on: Option<[f32; 2]>,
}

/// The screen in the units of a menu file, and how many of them one of the theme is.
pub fn units(screen: [f32; 2]) -> ([f32; 2], f32) {
    let [wide, high] = screen.map(|length| length.max(1.0));
    ([HIGH * wide / high, HIGH], HIGH / high)
}

/// The numbers of the words of the program.
fn words() -> HashMap<String, f32> {
    let buttons = BUTTONS.iter().zip(1_u8..);
    let buttons = buttons.map(|(word, number)| (*word, f32::from(number)));
    let words = WORDS
        .into_iter()
        .chain(buttons)
        .chain([(FIRST_BUTTON, 1.0)])
        .chain(draw::numbers_of_colours());
    words
        .map(|(word, number)| (word.to_owned(), number))
        .collect()
}

impl Face {
    /// The tiles of a menu file, with the values that all menus of the game share. `beside` says what another menu has: it gets
    /// the name of that menu and of the value.
    pub fn new(
        doc: &MenuDoc,
        globals: Option<&MenuDoc>,
        beside: &mut dyn FnMut(&str, &str) -> Option<Value>,
        binding: Arc<Binding>,
    ) -> Result<Self, TreeProblem> {
        let setup = Setup {
            words: words(),
            fonts: (1..=u16::from(u8::MAX)).collect(),
            ..Setup::default()
        };
        let mut tree = TileTree::build_with(doc, globals, &setup)?;
        for (name, value) in OF_THE_SCREEN {
            tree.set_of_the_screen(name, value.into());
        }
        for (menu, name) in tree.reads_beside() {
            if let Some(value) = beside(&menu, &name) {
                tree.set_beside(&menu, &name, value);
            }
        }
        let (mut given, mut in_vain) = (Vec::new(), 0);
        for put in &binding.puts {
            in_vain += usize::from(put_in(&mut tree, put).is_none());
        }
        for to in &binding.given {
            let tile = find::tile(&tree, tree.menu(), &to.tile);
            for (path, value) in &to.sets {
                // A mod can have taken the tile out, and then nothing is there to be shown.
                if let Some((tile, name)) = tile.and_then(|tile| find::of_trait(&tree, tile, path))
                {
                    given.push((tile, name.to_owned(), value_of(value)));
                } else {
                    in_vain += 1;
                }
            }
        }
        // What nobody can say yet is not seen, whatever the file shows of it until the program fills it in.
        for absent in &binding.absent {
            if let Some(tile) = find::tile(&tree, tree.menu(), &absent.tile) {
                given.push((tile, "visible".to_owned(), false.into()));
            }
        }
        for (tile, name, value) in &given {
            tree.set(*tile, name, value.clone());
        }
        let mut stands = Vec::new();
        for stand in &binding.stands {
            let Some(tile) = find::tile(&tree, tree.menu(), &stand.tile) else {
                in_vain += 1;
                continue;
            };
            for (name, hangs) in [("x", stand.across), ("y", stand.down)] {
                // Whoever made the file knows better where it is to stand.
                if tree.value(tile, name).is_none() {
                    stands.push((tile, name, hangs));
                }
            }
        }
        Ok(Self {
            tree,
            binding,
            given,
            in_vain,
            rows: BTreeMap::new(),
            says_its_height: HashMap::new(),
            aside: HashMap::new(),
            measured: HashSet::new(),
            sized: HashMap::new(),
            lit: None,
            added: Vec::new(),
            tiles: BTreeMap::new(),
            clicked: Clicked::No,
            pad: None,
            stands,
            stood_on: None,
        })
    }

    pub const fn tree(&self) -> &TileTree {
        &self.tree
    }

    /// How many values the binding gives to a tile that the file does not have.
    pub const fn in_vain(&self) -> usize {
        self.in_vain
    }

    /// How many rows the lists have.
    pub fn rows(&self) -> usize {
        self.rows.values().map(|made| made.rows.len()).sum()
    }

    /// What can be clicked and is no part of ours, as the last arrangement found it.
    pub fn added(&self) -> &[Added] {
        &self.added
    }

    /// What the menu itself has under this name, for another menu that reads it.
    pub fn of_the_menu(&mut self, name: &str) -> Option<Value> {
        self.tree.value(self.tree.menu(), name)
    }

    /// Gives the tiles the values of the parts, makes the rows of the lists, and works everything out.
    pub fn fill<'b>(
        &mut self,
        binding: &'b Binding,
        asked: &Asked<'_>,
        art: &mut Art<'_>,
    ) -> Filled<'b> {
        let (screen, unit) = units(asked.screen);
        self.tree.set_screen(screen[0], screen[1]);
        self.stand(screen);
        if self.pad.replace(asked.keys.pad) != Some(asked.keys.pad) {
            let is = f32::from(u8::from(asked.keys.pad));
            self.tree.set_shared(HAS_A_PAD, is.into());
            let menu = self.tree.menu();
            for path in &binding.pad {
                find::set(&mut self.tree, menu, path, is.into());
            }
        }
        let mut filled = Filled::default();
        for bound in &binding.parts {
            self.bind(bound, asked, &mut filled);
        }
        for rows in &binding.lists {
            let parts = asked.tree.parts().iter().enumerate();
            let lists = parts.filter(|(_, part)| {
                matches!(part.kind, Kind::List { .. } | Kind::Tabs { .. })
                    && rows.is(part.id.as_str())
            });
            let mut is_there = false;
            for (list, _) in lists.filter(|(list, _)| asked.tree.is_shown(*list)) {
                is_there = true;
                if !self.make((rows, &binding.ours), list, asked, &mut filled) {
                    filled.missing.push((rows.part.clone(), rows.needed));
                }
            }
            if !is_there && rows.into.is_none() {
                filled.missing.push((rows.part.clone(), rows.needed));
            }
        }
        self.number_the_pages(binding, asked);
        // The rows of a page that is not shown any more would be seen beside the others, or behind them.
        let parts = asked.tree.parts();
        let is_shown = |list: &NodeId| {
            let mut areas = filled.areas.iter();
            areas.any(|area| parts[area.list].id == *list)
        };
        let gone: Vec<_> = self
            .rows
            .keys()
            .filter(|list| !is_shown(list))
            .cloned()
            .collect();
        for list in gone {
            self.take_away(&list);
        }
        self.settle(art);
        self.stand_the_rows(asked, unit, &filled);
        self.stand_the_arrows(asked, &filled, art);
        self.settle(art);
        self.point(asked, &filled, art);
        filled
    }

    /// Gives the tiles that have no place of their own the one that the binding says, when the screen is another one than before.
    fn stand(&mut self, screen: [f32; 2]) {
        if self.stood_on.replace(screen) == Some(screen) {
            return;
        }
        for (tile, name, hangs) in &self.stands {
            let length = screen[usize::from(*name == "y")];
            self.tree.set(*tile, name, hangs.on(length).into());
        }
    }

    /// Says which page is shown, for a file that has all of them.
    fn number_the_pages(&mut self, binding: &Binding, asked: &Asked<'_>) {
        for number in &binding.numbers {
            let pages = asked.tree.find(&number.pages.as_str().into());
            let pages = pages.map(|pages| &asked.tree.parts()[pages].kind);
            let Some(Kind::Tabs { shown, .. }) = pages else {
                continue;
            };
            let menu = self.tree.menu();
            let shown = f32::from(u16::try_from(*shown).unwrap_or(u16::MAX));
            find::set(&mut self.tree, menu, &number.into, shown.into());
        }
    }

    fn bind<'b>(&mut self, bound: &'b Bound, asked: &Asked<'_>, filled: &mut Filled<'b>) {
        let part = asked.tree.find(&bound.part.as_str().into());
        let menu = self.tree.menu();
        let tile = bound.tile.as_deref();
        let Some(tile) = tile.and_then(|path| find::tile(&self.tree, menu, path)) else {
            filled.missing.push((bound.part.clone(), bound.needed));
            return;
        };
        if let Some(part) = part {
            self.give(asked, part, tile, &bound.sets);
        }
        if let Some(there) = &bound.sets.there {
            let is_there = f32::from(u8::from(part.is_some()));
            find::set(&mut self.tree, tile, there, is_there.into());
        }
        filled.held.push(Held {
            part,
            tile,
            sets: &bound.sets,
        });
    }

    /// Makes the rows of a list, or takes those that are there. Says whether the file has everything for it. What the engine
    /// draws at a place of its own gets no row.
    fn make<'b>(
        &mut self,
        (rows, ours): (&'b Rows, &[Ours]),
        list: usize,
        asked: &Asked<'_>,
        filled: &mut Filled<'b>,
    ) -> bool {
        let menu = self.tree.menu();
        let into = rows.into.as_deref();
        let Some(into) = into.and_then(|path| find::tile(&self.tree, menu, path)) else {
            return false;
        };
        let parts = asked.tree.parts();
        let id = &parts[list].id;
        let mut of: Vec<(usize, &Row)> = Vec::new();
        let mut names = Vec::new();
        for &child in &parts[list].children {
            let id = parts[child].id.as_str();
            if ours.iter().any(|ours| ours.part == id) {
                continue;
            }
            let word = word_of(&parts[child].kind);
            let Some((word, row)) = [word, "any"]
                .into_iter()
                .find_map(|word| rows.rows.get_key_value(word))
            else {
                return false;
            };
            of.push((child, row));
            names.push((parts[child].id.clone(), word.clone()));
        }
        let is_as_before = self
            .rows
            .get(id)
            .is_some_and(|made| made.into == into && made.of == names);
        if !is_as_before && !self.make_again(id, into, names, rows) {
            return false;
        }
        let Some(made) = self.rows.get(id) else {
            return false;
        };
        for (row, (child, of)) in made.rows.clone().into_iter().zip(of) {
            let Some(tile) = find::tile(&self.tree, row, &of.tile) else {
                return false;
            };
            self.give(asked, child, tile, &of.sets);
            filled.held.push(Held {
                part: Some(child),
                tile,
                sets: &of.sets,
            });
        }
        filled.areas.push(Area { list, into });
        true
    }

    fn take_away(&mut self, list: &NodeId) {
        for row in self
            .rows
            .remove(list)
            .into_iter()
            .flat_map(|made| made.rows)
        {
            self.tree.remove(row);
        }
        self.measured.retain(|(tile, _)| self.tree.is_there(*tile));
        self.sized.retain(|tile, _| self.tree.is_there(*tile));
        self.aside.retain(|tile, _| self.tree.is_there(*tile));
        self.lit = None;
    }

    fn make_again(
        &mut self,
        list: &NodeId,
        into: TileId,
        of: Vec<(NodeId, String)>,
        binding: &Rows,
    ) -> bool {
        self.take_away(list);
        let mut rows = Vec::with_capacity(of.len());
        for (_, word) in &of {
            let kind = binding.rows.get(word);
            let made = kind.and_then(|kind| self.tree.row(&kind.template, into, None).ok());
            let (Some(kind), Some(row)) = (kind, made) else {
                for row in rows {
                    self.tree.remove(row);
                }
                return false;
            };
            gives(&mut self.tree, row, &kind.gives);
            rows.push(row);
        }
        let first = rows.first().copied();
        let stacks = first.is_some_and(|row| self.tree.value(row, "y").is_none());
        let made = Made {
            into,
            of,
            rows,
            stacks,
            down: 0.0,
            list_box: binding.list_box,
            beside: binding.beside.clone(),
            whole: None,
            says_its_height: Vec::new(),
        };
        self.rows.insert(list.clone(), made);
        true
    }

    /// Gives a tile the values of its part.
    fn give(&mut self, asked: &Asked<'_>, at: usize, tile: TileId, sets: &Sets) {
        let part = &asked.tree.parts()[at];
        let tree = &mut self.tree;
        let mut set = |path: &Option<String>, value: Value| {
            if let Some(path) = path {
                find::set(tree, tile, path, value);
            }
        };
        let yes = |is: bool| Value::Number(if is { 1.0 } else { 0.0 });
        set(&sets.text, part.kind.text().into());
        let writing = asked.writing.filter(|_| asked.focus == Some(at));
        set(
            &sets.value,
            said(part, asked.texts, writing).as_str().into(),
        );
        let amount = amount(&part.kind) * sets.most.unwrap_or(1.0);
        let amount = match sets.step {
            Some(step) if step > 0.0 => (amount / step).ceil() * step,
            _ => amount,
        };
        set(&sets.amount, amount.into());
        if let Some(back) = &sets.back {
            set(&Some(back.begins.clone()), (back.ends - amount).into());
        }
        set(&sets.ways, ways(&part.kind).into());
        set(&sets.usable, yes(!part.off && !part.locked));
        set(
            &sets.on,
            yes(matches!(part.kind, Kind::Switch { on: true, .. })),
        );
        set(&sets.off, yes(part.off || part.locked));
        let chosen = part
            .parent
            .is_some_and(|tabs| asked.tree.is_shown_in(tabs, at));
        set(&sets.chosen, yes(chosen));
        let warns = matches!(
            part.kind,
            Kind::Text {
                look: Look::Warning,
                ..
            }
        );
        let tint = if warns { WARNS } else { SHOWS };
        set(&sets.tint, tint.into());
        if let Kind::Picture {
            from: Source::Game(file),
            ..
        } = &part.kind
        {
            set(&sets.picture, file.as_str().into());
        }
        if let Some(pictures) = &sets.pictures {
            let is_there = amount > 0.0;
            let file = if is_there {
                &pictures.some
            } else {
                &pictures.none
            };
            set(&Some(pictures.into.clone()), file.as_str().into());
        }
        if let (Kind::Spot { at, .. }, Some(pulls)) = (&part.kind, &sets.pulls) {
            let to = |axis: usize| {
                let share = f32::from(at[axis]) / f32::from(u16::MAX);
                pulls.middle[axis] - share * pulls.whole[axis]
            };
            set(&Some(pulls.across.clone()), to(0).into());
            set(&Some(pulls.down.clone()), to(1).into());
        }
    }

    /// Works everything out until it comes to rest, and gives the tiles that changed. The letters and the pictures say how
    /// large they are.
    fn settle(&mut self, art: &mut Art<'_>) -> Vec<TileId> {
        let mut all = Vec::new();
        for _ in 0..ROUNDS {
            let Settled {
                changed,
                hidden,
                unfinished,
                ..
            } = self.tree.settle();
            let mut again = unfinished;
            for &tile in &changed {
                again |= self.measure(tile, art);
            }
            for tile in hidden {
                if let Some(words) = self.tree.words(tile) {
                    again |= self.measure_words(tile, &words, art);
                }
            }
            again |= self.give_again();
            all.extend(changed);
            if !again {
                break;
            }
        }
        all
    }

    /// Gives what the binding gives once more where the file worked out a value of its own meanwhile, and says whether it did.
    fn give_again(&mut self) -> bool {
        let mut again = false;
        for (tile, name, value) in &self.given {
            if self.tree.value(*tile, name).as_ref() != Some(value) {
                again |= self.tree.set(*tile, name, value.clone());
            }
        }
        again
    }

    /// Tells a tile how large its text or its picture is, and says whether that is new to it.
    fn measure(&mut self, tile: TileId, art: &mut Art<'_>) -> bool {
        let Some(seen) = self.tree.seen(tile) else {
            return false;
        };
        match &seen.what {
            What::Words(words) => {
                let words = words.clone();
                self.measure_words(tile, &words, art)
            }
            What::Picture(picture) if picture.zoom != Zoom::Fit => {
                let Some(size) = art.size(picture) else {
                    return false;
                };
                if self.sized.insert(tile, size) == Some(size) {
                    return false;
                }
                #[expect(clippy::cast_precision_loss, reason = "no picture is so large")]
                let [wide, high] = size.map(|length| length as f32);
                self.tree.picture_size(tile, wide, high)
            }
            _ => false,
        }
    }

    /// Tells a text how large it is, and says whether that is new to it.
    fn measure_words(&mut self, tile: TileId, words: &Words, art: &mut Art<'_>) -> bool {
        let font = art.font(words.font);
        let [wide, high] = letters::extent(words, font.as_deref());
        let mut again = false;
        for (name, size) in [("width", wide), ("height", high)] {
            let given = self.tree.value(tile, name);
            // The file can say it by itself.
            let is_ours = given.is_none() || self.measured.contains(&(tile, name));
            let is = given.map_or(0.0, |given| given.number());
            if is_ours && (is - size).abs() > 0.01 {
                self.measured.insert((tile, name));
                again |= self.tree.set(tile, name, size.into());
            }
        }
        again
    }

    /// Puts rows that have no place of their own below each other, and moves those of a list that is scrolled.
    fn stand_the_rows(&mut self, asked: &Asked<'_>, unit: f32, filled: &Filled<'_>) {
        let parts = asked.tree.parts();
        let focus = asked.focus.map(|focus| &parts[focus].id);
        let is_in = |made: &Made| {
            let mut rows = made.of.iter();
            focus.and_then(|focus| rows.position(|(row, _)| row == focus))
        };
        let boxes = filled
            .areas
            .iter()
            .filter_map(|area| self.rows.get(&parts[area.list].id));
        let mut boxes = boxes.filter(|made| made.list_box.is_some());
        let is_in_one = boxes.any(|made| is_in(made).is_some());
        for (list, made) in &mut self.rows {
            if let Some(how) = &made.beside {
                stand_beside(&mut self.tree, made, how);
                continue;
            }
            let scroll = asked.scroll.get(list).copied().unwrap_or_default();
            let down = scroll.down * unit;
            if let Some(how) = made.list_box {
                let lit = is_in(made);
                let now = list_box::Now {
                    down,
                    lit,
                    is_aside: is_in_one && lit.is_none(),
                };
                list_box::follow(&mut self.tree, &mut self.says_its_height, made, how, now);
            } else if made.stacks {
                let mut y = -down;
                for &row in &made.rows {
                    let high = high(&self.tree, row);
                    self.tree.set(row, "y", y.into());
                    y += high;
                }
            } else if (made.down - down).abs() > 0.01 {
                // One row can follow the one before it, or say its place by itself.
                let places: Vec<_> = made
                    .rows
                    .iter()
                    .map(|row| self.tree.value(*row, "y").map_or(0.0, |y| y.number()))
                    .collect();
                for (row, y) in made.rows.iter().zip(places) {
                    self.tree.set(*row, "y", (y + made.down - down).into());
                }
            }
            made.down = down;
        }
    }

    /// Puts the arrows of a choice so far from the middle that the widest of its values has room between them. A file has them
    /// where its own values, such as on and off, have room.
    fn stand_the_arrows(&mut self, asked: &Asked<'_>, filled: &Filled<'_>, art: &mut Art<'_>) {
        let parts = asked.tree.parts();
        for held in &filled.held {
            let part = held.part.map(|part| &parts[part].kind);
            let (
                Some(path),
                Some(Kind::Choice {
                    options, chosen, ..
                }),
            ) = (&held.sets.aside, part)
            else {
                continue;
            };
            let Some((tile, name)) = find::of_trait(&self.tree, held.tile, path) else {
                continue;
            };
            let value = options.get(*chosen).cloned().unwrap_or_default();
            let says = self.tile_that_says(held.tile, &value);
            let says = says.and_then(|tile| self.tree.seen(tile));
            let Some(What::Words(words)) = says.map(|seen| &seen.what) else {
                continue;
            };
            let font = art.font(words.font);
            let widths = options.iter().map(|option| {
                let words = Words {
                    text: option.as_str().into(),
                    ..words.clone()
                };
                letters::extent(&words, font.as_deref())[0]
            });
            let widest = widths.fold(0.0, f32::max);
            let in_the_file = || {
                let value = self.tree.value(tile, name);
                value.map_or(0.0, |value| value.number())
            };
            let least = *self.aside.entry(tile).or_insert_with(in_the_file);
            let aside = least.max(widest / 2.0 + BESIDE);
            self.tree.set(tile, name, aside.into());
        }
    }

    /// The first tile in this one that says this.
    fn tile_that_says(&self, from: TileId, text: &str) -> Option<TileId> {
        let mut next = vec![from];
        while let Some(tile) = next.pop() {
            match self.tree.seen(tile).map(|seen| &seen.what) {
                Some(What::Words(words)) if words.text.as_ref() == text => {
                    return Some(tile);
                }
                _ => next.extend(self.tree.children(tile)),
            }
        }
        None
    }

    /// Puts the pointer on the tile of the part with the focus, and finds out whether the file shows that.
    fn point(&mut self, asked: &Asked<'_>, filled: &Filled<'_>, art: &mut Art<'_>) {
        let focus = asked.focus.map(|part| &asked.tree.parts()[part].id);
        if self.lit.as_ref().map(|(part, _)| part) == focus {
            return;
        }
        for held in filled.held.iter().filter(|held| held.part.is_some()) {
            if let Some(path) = &held.sets.focus {
                find::set(&mut self.tree, held.tile, path, 0.0.into());
            }
        }
        self.tree.point(None);
        self.settle(art);
        self.lit = focus.map(|focus| {
            let held = filled.held.iter().find(|held| held.part == asked.focus);
            let tile = if let Some(held) = held {
                if let Some(path) = &held.sets.focus {
                    find::set(&mut self.tree, held.tile, path, 1.0.into());
                }
                Some(held.tile)
            } else {
                let mut added = self.added.iter();
                added
                    .find(|added| added.node == *focus)
                    .map(|added| added.tile)
            };
            // The tile that hears the pointer can lie in the one that is the part.
            let tile = tile.and_then(|tile| hears(&mut self.tree, tile));
            self.tree.point(tile);
            // The list of the games has a frame around its row.
            let is_framed = self
                .rows
                .values()
                .any(|made| made.list_box.is_some() && made.of.iter().any(|(row, _)| row == focus));
            (focus.clone(), !self.settle(art).is_empty() || is_framed)
        });
    }

    /// The player used a part. Its tile knows it until [`tick`](Self::tick), as the file expects.
    pub fn press(&mut self, part: &NodeId) {
        let tile = self.tiles.get(part).copied();
        let tile = tile.and_then(|tile| hears(&mut self.tree, tile));
        if tile.is_some_and(|tile| self.tree.click(tile).is_some()) {
            self.clicked = Clicked::Now;
        }
    }

    /// Begins a frame. Says whether the menu has to be drawn again.
    pub fn tick(&mut self) -> bool {
        match self.clicked {
            Clicked::No => false,
            Clicked::Now => true,
            Clicked::Seen => {
                self.tree.next_frame();
                self.clicked = Clicked::No;
                true
            }
        }
    }
}

/// Makes a tile from a template, as the program of the game does. It keeps its name, because what a mod puts beside it in the
/// template reads it by that. Nothing when the file has not what that needs.
fn put_in(tree: &mut TileTree, put: &Put) -> Option<TileId> {
    let into = find::tile(tree, tree.menu(), &put.into)?;
    let made = tree.row(&put.template, into, None).ok()?;
    for (to, from) in &put.takes {
        let (tile, name) = find::of_trait(tree, made, from)?;
        if let Some(value) = tree.value(tile, name) {
            find::set(tree, made, to, value);
        }
    }
    gives(tree, made, &put.gives);
    Some(made)
}

/// Gives a tile what is the same for as long as the menu is open.
fn gives(tree: &mut TileTree, tile: TileId, sets: &BTreeMap<String, Plain>) {
    for (path, value) in sets {
        find::set(tree, tile, path, value_of(value));
    }
}

fn value_of(plain: &Plain) -> Value {
    match plain {
        Plain::Number(number) => (*number).into(),
        Plain::Text(text) => text.as_str().into(),
    }
}

/// The tile that hears the pointer: this one, or the first one in it that does.
fn hears(tree: &mut TileTree, tile: TileId) -> Option<TileId> {
    if is_target(tree, tile) {
        return Some(tile);
    }
    let inside: Vec<_> = tree.children(tile).collect();
    inside.into_iter().find_map(|tile| hears(tree, tile))
}

fn is_target(tree: &mut TileTree, tile: TileId) -> bool {
    tree.value(tile, "target")
        .is_some_and(|value| value.holds())
}

/// Puts the rows of a list beside each other, with gaps of one width between them and at both ends.
fn stand_beside(tree: &mut TileTree, made: &Made, how: &Beside) {
    let wide = |tree: &TileTree, tile: TileId| tree.seen(tile).map_or(0.0, |seen| seen.rect.width);
    let all: f32 = made.rows.iter().map(|row| wide(tree, *row)).sum();
    let gaps = f32::from(u16::try_from(made.rows.len() + 1).unwrap_or(u16::MAX));
    let gap = ((wide(tree, made.into) - all) / gaps).max(0.0);
    find::set(tree, made.into, &how.gap, gap.into());
    let mut left = gap;
    for (row, number) in made.rows.iter().zip(0_u16..) {
        // The file finds the row of the page that is shown by its number.
        tree.set(*row, "listindex", f32::from(number).into());
        find::set(tree, *row, &how.place, left.into());
        left += wide(tree, *row) + gap;
    }
}

/// How high a row is: as its tile says, or as what is in it.
fn high(tree: &TileTree, row: TileId) -> f32 {
    fn end(tree: &TileTree, tile: TileId) -> f32 {
        let own = tree.seen(tile).map_or(f32::NEG_INFINITY, |seen| {
            if seen.rect.height > 0.0 {
                seen.rect.y + seen.rect.height
            } else {
                f32::NEG_INFINITY
            }
        });
        tree.children(tile)
            .map(|tile| end(tree, tile))
            .fold(own, f32::max)
    }
    let Some(seen) = tree.seen(row) else {
        return 0.0;
    };
    if seen.rect.height > 0.0 {
        seen.rect.height
    } else {
        (end(tree, row) - seen.rect.y).max(0.0)
    }
}

/// The value of a part as the player reads it. The keys for a step have their names in the note of the part, and so has a word its
/// value.
fn said(part: &Part, texts: &Texts, writing: Option<&str>) -> String {
    match &part.kind {
        Kind::Switch { on, .. } => if *on { texts.on } else { texts.off }.to_owned(),
        Kind::Slider { value, .. } => value.to_string(),
        Kind::Choice {
            options, chosen, ..
        } => options.get(*chosen).cloned().unwrap_or_default(),
        Kind::Field { value, .. } => match writing {
            Some(writing) => format!("{writing}|"),
            None if value.is_empty() => texts.empty.to_owned(),
            None => part.note.clone().unwrap_or_else(|| value.clone()),
        },
        Kind::Bar { value, most, .. } => {
            let note = part.note.clone();
            note.unwrap_or_else(|| format!("{value} / {most}"))
        }
        // What stands beside a word is its value.
        _ => part.note.clone().unwrap_or_default(),
    }
}

/// Which ways a value can still go: 0 for only down, 1 for both, 2 for only up.
fn ways(kind: &Kind) -> f32 {
    let (is_first, is_last) = match kind {
        Kind::Switch { on, .. } => (!on, *on),
        Kind::Choice {
            options, chosen, ..
        } => (*chosen == 0, chosen + 1 >= options.len()),
        Kind::Slider {
            value, least, most, ..
        } => (value <= least, value >= most),
        _ => return 1.0,
    };
    match (is_first, is_last) {
        (true, false) => 2.0,
        (false, true) => 0.0,
        _ => 1.0,
    }
}

/// How far a number is on its way, from 0 to 1.
fn amount(kind: &Kind) -> f32 {
    let (value, least, most) = match kind {
        Kind::Slider {
            value, least, most, ..
        } => (*value, *least, *most),
        Kind::Bar { value, most, .. } => (*value, 0, *most),
        _ => return 0.0,
    };
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "it is the length of a line on the screen"
    )]
    let share = ((value - least) as f64 / (most - least).max(1) as f64) as f32;
    share.clamp(0.0, 1.0)
}
