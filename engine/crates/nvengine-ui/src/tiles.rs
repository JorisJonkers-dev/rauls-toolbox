// SPDX-License-Identifier: GPL-3.0-only

//! The menus of the engine out of the menu files of a game, as the game or a mod made them.
//!
//! A menu of the engine has two faces: our own, and that of its file. [`WhichFace`] says which one is shown: by itself the
//! file only when a mod brings it, because then somebody wanted the menu to look and work like that.
//!
//! [`FileMenus`] is a [`Faces`] that knows both. For a menu that has a [binding](crate::bindings) it reads the menu file
//! that wins, makes its tiles, gives them the values of the parts of ours, and says where everything stands. Each bound tile
//! is the place of its part, and every other tile that is seen is decoration. So the ways of a controller, what a screen
//! reader says and what follows from a press are those of every menu.
//!
//! What a mod adds is a tile that can be clicked and that no part is bound to. [`FileMenus::with_added`] makes a button of the
//! menu for each, and [`FileMenus::press`] tells the tile that it was clicked.
//!
//! Mods also add pieces to a file of somebody else, and say in lists which piece goes where. The pieces are put in while the
//! file is read, and [`FileMenus::of_mods`] says of each that is not there why.
//!
//! When the file is not there, is damaged, or lacks what the menu needs, the menu has our own face, and [`FileMenus::notes`]
//! says so once.

mod art;
mod atlas;
mod colours;
mod face;
mod find;
mod fonts;
mod joined;
mod letters;
mod read;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nvdata_menu::{MenuDoc, Source};
use nvplay_contract::game::Game;
use nvsim_menu::Value;
use nvsim_menu::join::Joined;

use crate::arrange::{Arrangement, Asked, Faces, Placed};
use crate::bindings::{Binding, Bindings};
use crate::model::{MenuId, NodeId, Owner, UiAction, UiModel};
use crate::outfit::Outfit;
use crate::parts::button;
use crate::places::Rect;
use crate::screens::{load, loading, pause, settings, start};

use face::{Face, TILE};

pub(crate) use art::{Art, Known};
pub(crate) use face::{Face as FaceOfMenu, Placing, units};
pub(crate) use joined::plan as joined_by;
pub(crate) use read::{menu as read_menu, pieces, shared as read_shared};

pub use atlas::{Atlas, InAtlas};
pub use colours::palette;
pub use fonts::{FontFiles, GameFont, GameFonts, Read as FontsRead, StandsIn};
pub use joined::{LIST_OF_THE_ORGANIZER, OfMods};
pub use read::{MenuFiles, NoFile, Refused};

/// Which face the menus of the engine have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WhichFace {
    /// Our own, and that of the file for a menu that a mod brings or adds something to.
    #[default]
    Auto,
    /// Our own, whatever a mod brings.
    Ours,
    /// That of the file, also when it is the one of the game itself.
    Files,
}

/// Why a menu does not have the face of its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// So many of the parts that it needs have no tile in the binding, because nobody knows yet which they are.
    NotBuilt(usize),
    /// The menu file gives no menu.
    File(Refused),
    /// The file has more than a menu can have, or it holds no menu.
    Tiles(&'static str),
    /// The file has no tile for this part, although the binding names one. A mod can have taken it out.
    Lacks(String),
    /// The menu reads values that all menus share, and their file gives none. Without them it has no colours.
    Shared(Refused),
    /// There is no room for what the file does not have.
    NoRoom,
}

impl Why {
    /// Whether the player simply has no such file.
    #[must_use]
    pub const fn is_no_file(&self) -> bool {
        matches!(self, Self::File(Refused::NoFile(NoFile::Missing)))
    }
}

impl fmt::Display for Why {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotBuilt(parts) => write!(
                f,
                "not built yet: nobody knows which tiles {parts} of its parts are"
            ),
            Self::File(why) => why.fmt(f),
            Self::Shared(why) => {
                write!(f, "the values that all menus share are not there: {why}")
            }
            Self::Tiles(kind) => write!(f, "the file cannot be used: {kind}"),
            Self::Lacks(part) => write!(f, "the file has no tile for the part `{part}`"),
            Self::NoRoom => f.write_str("the file leaves no room for the parts that it lacks"),
        }
    }
}

/// A line for the run log. It says nothing that a file says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The menu.
    pub menu: MenuId,
    /// Its file, in the data folder.
    pub file: String,
    /// Why it has our own face, or nothing when it has that of the file.
    pub why: Option<Why>,
    /// Whether it has only the look of the file, in our own arrangement.
    pub is_dressed: bool,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            menu,
            file,
            why,
            is_dressed,
        } = self;
        match why {
            Some(why) => write!(f, "the menu `{menu}` is our own and not {file}: {why}"),
            None if *is_dressed => {
                write!(
                    f,
                    "the menu `{menu}` is arranged by us in the look of {file}"
                )
            }
            None => write!(f, "the menu `{menu}` comes from {file}"),
        }
    }
}

/// Whether there is a tile at this path, as a binding writes it.
pub(crate) fn has_tile(tree: &nvsim_menu::TileTree, from: nvsim_menu::TileId, path: &str) -> bool {
    find::tile(tree, from, path).is_some()
}

/// The problem that a tree of tiles has, as a fixed word.
pub(crate) const fn tree_problem(problem: nvsim_menu::TreeProblem) -> &'static str {
    match problem {
        nvsim_menu::TreeProblem::NoMenu => "it holds no menu",
        nvsim_menu::TreeProblem::TooDeep => "its tiles lie too deep in each other",
        _ => "it has too many tiles",
    }
}

/// The values that all menus share, when this one reads any.
pub(crate) fn shared_by<T, E>(doc: &MenuDoc, shared: Result<T, E>) -> Result<Option<T>, E> {
    let mut elements = doc.elements();
    if elements.any(|element| element.source() == Some(Source::Globals)) {
        shared.map(Some)
    } else {
        Ok(None)
    }
}

/// Whether a menu of ours looks as if it were of the game: the settings, the saved games, every question, and the loading screen.
fn wears(menu: &MenuId) -> bool {
    let all = [
        settings::id(),
        settings::id_of_the_preview(),
        settings::id_of_question(),
        load::id(),
        load::id_of_saves(),
        load::id_of_save(),
        load::id_of_question(),
        load::id_of_name(),
        load::id_of_new(),
        start::id_of_question(),
        pause::id_of_question(),
        loading::id(),
    ];
    all.contains(menu)
}

/// What is known of the menus.
#[derive(Debug, Default)]
struct State {
    which: WhichFace,
    /// What mods add to the menus, once the first one was read.
    joined: Option<Arc<Joined>>,
    /// The pieces that went into a menu or were tried there, by their numbers.
    went_in: BTreeSet<usize>,
    /// What is to be said of it and was not yet.
    of_mods: Vec<OfMods>,
    /// What was said of it. A file that several menus put in is said once.
    said_of_mods: Vec<OfMods>,
    /// The menu files that were read, by their path. A menu that opens again is not read again.
    read: BTreeMap<String, read::Read>,
    /// The values that they share.
    shared: Option<read::Read>,
    /// What a menu reads of another one that was not open, by the names of the menu and the value.
    beside: BTreeMap<(String, String), Option<Value>>,
    known: Known,
    /// The menus that are open or were.
    faces: BTreeMap<MenuId, Face>,
    /// What a menu in our arrangement wears of the file with this name. Nothing: the player has not what it needs for that.
    outfits: BTreeMap<String, Option<Arc<Outfit>>>,
    /// Why the file of a menu that is open is not used, and on which screen that was.
    refused: BTreeMap<MenuId, (Why, [f32; 2])>,
    /// The last line for each menu.
    said: BTreeMap<MenuId, (Option<Why>, bool)>,
    notes: Vec<Note>,
    /// The menus whose added buttons are others than those that they have.
    other_buttons: BTreeSet<MenuId>,
}

impl State {
    /// Keeps why a menu does not come from its file, and says it once.
    fn say(&mut self, asked: &Asked<'_>, file: &str, why: Option<&Why>) {
        if let Some(why) = why {
            let refused = (why.clone(), asked.screen);
            self.refused.insert(asked.menu.clone(), refused);
        }
        self.note(asked.menu, file, why.cloned(), false);
    }

    /// Keeps what is to be said of what mods bring, each thing once.
    fn say_of_mods(&mut self, all: &[OfMods]) {
        for what in all {
            if !self.said_of_mods.contains(what) {
                self.said_of_mods.push(what.clone());
                self.of_mods.push(what.clone());
            }
        }
    }

    fn note(&mut self, menu: &MenuId, file: &str, why: Option<Why>, is_dressed: bool) {
        let now = (why, is_dressed);
        if self.said.get(menu) != Some(&now) {
            self.said.insert(menu.clone(), now.clone());
            self.notes.push(Note {
                menu: menu.clone(),
                file: file.to_owned(),
                why: now.0,
                is_dressed,
            });
        }
    }
}

/// The file of a menu, and the one that it shares with others.
type FilesOfMenu = (Arc<MenuDoc>, Option<Arc<MenuDoc>>);

/// The menus of the engine out of the menu files of a game, beside our own.
///
/// It keeps what it read for as long as it is there. Whoever mounts the files of another game makes a new one.
#[derive(Debug)]
pub struct FileMenus {
    game: Game,
    files: Arc<dyn MenuFiles>,
    bindings: Bindings,
    /// Our own face of every menu.
    ours: Arc<dyn Faces>,
    state: Mutex<State>,
}

impl FileMenus {
    /// The menus of this game out of these files, and those of `ours` where no file is shown.
    #[must_use]
    pub fn new(
        game: Game,
        files: Arc<dyn MenuFiles>,
        bindings: Bindings,
        ours: Arc<dyn Faces>,
    ) -> Self {
        Self {
            game,
            files,
            bindings,
            ours,
            state: Mutex::default(),
        }
    }

    /// The same menus with these files for the fonts of the game, and with the widths of the free letters that stand in for
    /// what those lack.
    #[must_use]
    pub fn with_fonts(self, files: FontFiles, stands_in: StandsIn) -> Self {
        self.state().known.fonts = fonts::Read::new(files, stands_in);
        self
    }

    /// The fonts that were refused since the last call: the file, and why.
    #[must_use]
    pub fn refused_fonts(&self) -> Vec<(String, String)> {
        std::mem::take(&mut self.state().known.fonts.refused)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        // What a panic left is still a state: each menu can be made anew from its file.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The game that they are of.
    #[must_use]
    pub const fn game(&self) -> Game {
        self.game
    }

    /// Says which face the menus have from now on, and whether that is another one than before. The host has to ask anew then.
    pub fn choose(&self, which: WhichFace) -> bool {
        let mut state = self.state();
        let is_other = std::mem::replace(&mut state.which, which) != which;
        if is_other {
            state.refused.clear();
        }
        is_other
    }

    /// A menu opens. Its tiles begin as its file has them.
    pub fn opens(&self, menu: &MenuId) {
        let mut state = self.state();
        state.faces.remove(menu);
        state.refused.remove(menu);
    }

    /// The menu with a button for each tile that can be clicked and that no part of ours is bound to. They are known once
    /// the menu was shown.
    #[must_use]
    pub fn with_added(&self, mut menu: UiModel) -> UiModel {
        let mut state = self.state();
        state.other_buttons.remove(&menu.id);
        let added = state.faces.get(&menu.id).map(Face::added);
        for added in added.unwrap_or_default() {
            let button = button(added.node.as_str(), &added.text, UiAction::new(TILE.trim()));
            menu.put_in(added.list.as_ref(), button);
        }
        menu
    }

    /// The menus whose buttons for added tiles are others now. Give each [`with_added`](Self::with_added) to the host.
    #[must_use]
    pub fn has_other_buttons(&self, menu: &MenuId) -> bool {
        self.state().other_buttons.contains(menu)
    }

    /// The player used a part of a menu: its tile hears that it was clicked. Says whether that is all that follows, because
    /// the part is a tile of the file and none of ours.
    pub fn press(&self, menu: &MenuId, part: &NodeId) -> bool {
        if let Some(face) = self.state().faces.get_mut(menu) {
            face.press(part);
        }
        part.as_str().starts_with(TILE)
    }

    /// Begins a frame, and says whether a menu has to be arranged again without anything of ours having changed. A tile knows
    /// that it was clicked for one frame.
    pub fn tick(&self) -> bool {
        let mut again = false;
        for face in self.state().faces.values_mut() {
            again |= face.tick();
        }
        again
    }

    /// The lines for the run log since the last call.
    #[must_use]
    pub fn notes(&self) -> Vec<Note> {
        std::mem::take(&mut self.state().notes)
    }

    /// What mods bring to the menus that were read since the last call, and that is not there as its author meant it.
    #[must_use]
    pub fn of_mods(&self) -> Vec<OfMods> {
        std::mem::take(&mut self.state().of_mods)
    }

    /// Whether this menu is to have the face of its file.
    fn wants_the_file(&self, binding: &Binding, state: &mut State) -> bool {
        match state.which {
            WhichFace::Ours => false,
            WhichFace::Files => true,
            WhichFace::Auto => {
                // What a file puts in is only known when it was read. One whose tiles nobody knows is read too: whoever
                // wonders where the mod is finds the reason in the log.
                self.read(&binding.file, state).is_of_a_mod
            }
        }
    }

    fn read<'s>(&self, file: &str, state: &'s mut State) -> &'s read::Read {
        if !state.read.contains_key(file) {
            let joined = self.joined(state);
            let read = read::menu(self.files.as_ref(), file, &joined);
            state.say_of_mods(&read.of_mods);
            let added = read.doc.iter().flat_map(|doc| doc.added());
            state.went_in.extend(added.map(|added| added.number));
            state.read.insert(file.to_owned(), read);
            if self
                .bindings
                .files()
                .all(|file| state.read.contains_key(file))
            {
                let files = self.files.as_ref();
                state.say_of_mods(&joined::of_all_menus(&joined, files, &state.went_in));
            }
        }
        &state.read[file]
    }

    /// What mods add to the menus. It is worked out once.
    fn joined(&self, state: &mut State) -> Arc<Joined> {
        if let Some(joined) = &state.joined {
            return Arc::clone(joined);
        }
        let files = self.files.as_ref();
        let joined = Arc::new(joined::plan(files));
        let drawn: Vec<_> = self.bindings.files().collect();
        state.say_of_mods(&joined::of_the_plan(&joined, files, &drawn));
        state.joined = Some(Arc::clone(&joined));
        joined
    }

    /// A menu in our arrangement and in the look of the file with the settings, as long as the player has the modern look. Nothing
    /// for a menu that does not wear it, where the player has not the letters for it, and for the settings themselves when a mod
    /// brings their file.
    fn in_its_look(&self, asked: &Asked<'_>, state: &mut State) -> Option<Arrangement> {
        if !asked.theme.modern || !wears(asked.menu) || state.which != WhichFace::Files {
            return None;
        }
        let binding = self.bindings.get(&settings::id())?;
        let wears = binding.outfit.as_ref()?;
        let read = self.read(&binding.file, state);
        if read.is_of_a_mod && *asked.menu == settings::id() {
            return None;
        }
        if !state.outfits.contains_key(&binding.file) {
            let face = self.new_face(binding, state).ok();
            let mut art = Art {
                files: self.files.as_ref(),
                known: &mut state.known,
            };
            let outfit = face.and_then(|mut face| face.outfit(binding, wears, asked, &mut art));
            let outfit = outfit.map(Arc::new);
            state.outfits.insert(binding.file.clone(), outfit);
        }
        let outfit = Arc::clone(state.outfits.get(&binding.file)?.as_ref()?);
        state.note(asked.menu, &binding.file, None, true);
        outfit.on(asked, |asked| {
            if *asked.menu == settings::id() {
                Some(settings::dressed(asked, &outfit))
            } else {
                self.ours.arrange(asked)
            }
        })
    }

    /// The tiles of a menu file as they are when its menu opens.
    fn new_face(&self, binding: &Arc<Binding>, state: &mut State) -> Result<Face, Why> {
        let mut others = BTreeMap::new();
        let (doc, shared) = self.files_of(binding, state)?;
        let mut beside =
            |menu: &str, name: &str| self.of_another_menu(menu, name, &mut others, state);
        let face = Face::new(&doc, shared.as_deref(), &mut beside, Arc::clone(binding));
        face.map_err(|problem| Why::Tiles(tree_problem(problem)))
    }

    /// The file of a menu, and the one that it shares with all others when it reads something of it.
    fn files_of(&self, binding: &Binding, state: &mut State) -> Result<FilesOfMenu, Why> {
        let read = self.read(&binding.file, state);
        let doc = Arc::clone(read.doc.as_ref().map_err(|why| Why::File(*why))?);
        if state.shared.is_none() {
            let joined = self.joined(state);
            let shared = read::shared(self.files.as_ref(), &joined);
            state.say_of_mods(&shared.of_mods);
            state.shared = Some(shared);
        }
        let missing = Err(&Refused::NoFile(NoFile::Missing));
        let shared = state.shared.as_ref();
        let shared = shared.map_or(missing, |shared| shared.doc.as_ref());
        let shared = shared_by(&doc, shared).map_err(|why| Why::Shared(*why))?;
        let shared = shared.map(Arc::clone);
        Ok((doc, shared))
    }

    /// What another menu of the game has under this name (C73 of `specs/menus/menu-files.md`): as it is there when that menu was
    /// open, and otherwise as its file says. `built` has the tiles of such files while a menu is made.
    fn of_another_menu(
        &self,
        menu: &str,
        name: &str,
        built: &mut BTreeMap<String, Option<Face>>,
        state: &mut State,
    ) -> Option<Value> {
        let key = (menu.to_owned(), name.to_owned());
        let is_it =
            |(_, binding): &(&MenuId, &Arc<Binding>)| joined::menu_of(&binding.file) == menu;
        let (id, binding) = self.bindings.iter().find(is_it)?;
        if let Some(face) = state.faces.get_mut(id) {
            return face.of_the_menu(name);
        }
        // What was kept of the file counts only while the menu has no face of its own.
        if let Some(value) = state.beside.get(&key) {
            return value.clone();
        }
        let face = built.entry(menu.to_owned()).or_insert_with(|| {
            let (doc, shared) = self.files_of(binding, state).ok()?;
            let none = &mut |_: &str, _: &str| None;
            Face::new(&doc, shared.as_deref(), none, Arc::clone(binding)).ok()
        });
        let value = face.as_mut().and_then(|face| face.of_the_menu(name));
        state.beside.insert(key, value.clone());
        value
    }

    /// The arrangement out of the file.
    fn out_of_the_file(&self, asked: &Asked<'_>, state: &mut State) -> Result<Arrangement, Why> {
        let binding = self.bindings.get(asked.menu).ok_or(Why::NotBuilt(0))?;
        let unknown = binding.unknown();
        if unknown > 0 {
            return Err(Why::NotBuilt(unknown));
        }
        if !state.faces.contains_key(asked.menu) {
            let face = self.new_face(binding, state)?;
            state.faces.insert(asked.menu.clone(), face);
        }
        let face = state.faces.get_mut(asked.menu).ok_or(Why::NotBuilt(0))?;
        let mut art = Art {
            files: self.files.as_ref(),
            known: &mut state.known,
        };
        let filled = face.fill(binding, asked, &mut art);
        if let Some((part, _)) = filled.missing.iter().find(|(_, needed)| *needed) {
            return Err(Why::Lacks(part.clone()));
        }
        let (arrangement, _) = face.draw(asked, &filled, &mut art);
        let parts = asked.tree.parts().iter().map(|part| &part.id);
        let has: BTreeSet<_> = parts
            .filter(|part| part.as_str().starts_with(TILE))
            .collect();
        let is_the_same = has == face.added().iter().map(|added| &added.node).collect();
        if !is_the_same {
            state.other_buttons.insert(asked.menu.clone());
        }
        arrangement.ok_or(Why::NoRoom)
    }
}

impl Faces for FileMenus {
    fn arrange(&self, asked: &Asked<'_>) -> Option<Arrangement> {
        let is_ours = *asked.owner == Owner::Engine;
        let dressed = is_ours.then(|| self.in_its_look(asked, &mut self.state()));
        let dressed = dressed.flatten();
        let binding = self.bindings.get(asked.menu).filter(|_| is_ours);
        if let Some(binding) = binding {
            let mut state = self.state();
            if dressed.is_none() && self.wants_the_file(binding, &mut state) {
                // It would be refused again, until it opens again. But on another screen there can be room.
                let refused = state.refused.get(asked.menu);
                let refused = refused.filter(|(why, screen)| {
                    *why != Why::NoRoom
                        || screen.map(f32::to_bits) == asked.screen.map(f32::to_bits)
                });
                let from_the_file = match refused {
                    Some((why, _)) => Err(why.clone()),
                    None => self.out_of_the_file(asked, &mut state),
                };
                state.say(asked, &binding.file, from_the_file.as_ref().err());
                if let Ok(arrangement) = from_the_file {
                    return Some(arrangement);
                }
            }
            // What can be clicked in the file is not seen in our own face, so nothing of it is a button any more.
            state.faces.remove(asked.menu);
            let is_added = |part: &crate::Part| part.id.as_str().starts_with(TILE);
            if asked.tree.parts().iter().any(is_added) {
                state.other_buttons.insert(asked.menu.clone());
            }
        }
        let mut ours = match dressed {
            Some(dressed) => dressed,
            None => self.ours.arrange(asked)?,
        };
        // Those buttons are nowhere until the menu has them no more.
        let gone: Vec<_> = ours.lacks(asked.tree).cloned().collect();
        for part in gone
            .into_iter()
            .filter(|part| part.as_str().starts_with(TILE))
        {
            ours.placed
                .insert(part, Placed::shown_by_decor(Rect::default()));
        }
        Some(ours)
    }
}

#[cfg(test)]
pub(crate) mod tests;
