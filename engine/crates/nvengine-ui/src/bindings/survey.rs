// SPDX-License-Identifier: GPL-3.0-only

//! How far a menu of a game comes from its menu file, in numbers and in words of ours.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvplay_contract::game::Game;
use nvsim_menu::{TileId, TileTree, What};

use super::{Binding, Bindings};
use crate::arrange::Asked;
use crate::looks::GameLook;
use crate::model::{MenuId, NodeId, Owner, UiAction, UiModel};
use crate::moment::When;
use crate::outfit::Outfit;
use crate::places::Rect;
use crate::screens::display::{self, Display};
use crate::screens::pause::May;
use crate::screens::wrist::{self, Figure, Known, List, Section, Sort, Thing};
use crate::screens::{pause, settings, start};
use crate::texts::{ENGLISH, Texts};
use crate::tiles::{self, Art, FaceOfMenu, MenuFiles, OfMods, Placing, Refused, Why};
use crate::tree::{Limits, UiTree};

/// What the menu file of one menu of ours has. It holds only numbers and fixed words, so whoever gets it can write it down.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Survey {
    /// Whether a file was read.
    pub read: bool,
    /// The files that it puts in.
    pub pieces: usize,
    /// Those that it names and that are not there, or were left out for another reason.
    pub pieces_missing: usize,
    /// The pieces that mods add to it and that its own files do not name.
    pub added_by_mods: usize,
    /// Those that mods name for this menu and that are not in it.
    pub left_out_of_mods: usize,
    /// How often the pieces of several mods set the same thing of one tile.
    pub set_by_two_mods: usize,
    /// The files of the menu that several mods bring whole.
    pub brought_by_two_mods: usize,
    /// Its elements, those of the pieces included.
    pub elements: usize,
    /// Its tiles.
    pub tiles: usize,
    /// The tiles that hear a click.
    pub targets: usize,
    /// The tiles that have an id, by which the program of the game finds them.
    pub with_an_id: usize,
    /// The templates from which rows are made are not tiles. This is how many rows the lists of ours made.
    pub rows: usize,
    /// The parts of ours that a tile is known for.
    pub parts_known: usize,
    /// The parts of ours whose tile nobody knows yet.
    pub parts_unknown: usize,
    /// The parts whose tile is known and not in the file.
    pub parts_without_a_tile: usize,
    /// Those of them without which the menu is not shown.
    pub needed_without_a_tile: usize,
    /// The values that are given to a tile that is not in the file.
    pub given_in_vain: usize,
    /// The parts whose tile stands outside of the screen.
    pub parts_outside: usize,
    /// The parts whose tile is hidden or has no size.
    pub parts_without_a_size: usize,
    /// How often two parts lie over each other.
    pub parts_over_each_other: usize,
    /// The tiles that hear a click and that no part is bound to. Each becomes a button.
    pub added: usize,
    /// The pictures that are seen.
    pub pictures: usize,
    /// The models that would be seen, which this engine does not draw in a menu yet.
    pub models: usize,
    /// The fonts that were asked for.
    pub fonts: usize,
    /// Those of them that are not there or cannot be read.
    pub fonts_missing: usize,
    /// The textures that they name.
    pub textures: usize,
    /// Those of them that are not there.
    pub textures_missing: usize,
    /// The files with several pictures that they name.
    pub atlases: usize,
    /// Those of them that are not there.
    pub atlases_missing: usize,
    /// The traits that depend on themselves.
    pub circles: usize,
    /// The fonts, the pictures of bars and arrows, and the lines that our arrangement wears and that are not there.
    pub outfit_missing: usize,
    /// What the file shows and this engine cannot say yet, in the words of the binding.
    pub absent: Vec<String>,
    /// Why the menu cannot be shown out of the file, or nothing when it can.
    pub refused: Option<&'static str>,
}

impl Survey {
    /// Every number with its name, for a table.
    #[must_use]
    pub const fn numbers(&self) -> [(&'static str, usize); 29] {
        [
            ("pieces", self.pieces),
            ("pieces missing", self.pieces_missing),
            ("pieces added by mods", self.added_by_mods),
            ("pieces of mods left out", self.left_out_of_mods),
            ("values set by several mods", self.set_by_two_mods),
            ("files of several mods", self.brought_by_two_mods),
            ("elements", self.elements),
            ("tiles", self.tiles),
            ("tiles that hear a click", self.targets),
            ("tiles with an id", self.with_an_id),
            ("rows made", self.rows),
            ("parts with a known tile", self.parts_known),
            ("parts whose tile nobody knows", self.parts_unknown),
            ("parts without a tile", self.parts_without_a_tile),
            ("needed parts without a tile", self.needed_without_a_tile),
            ("values for a tile that is not there", self.given_in_vain),
            ("parts outside the screen", self.parts_outside),
            ("parts without a size", self.parts_without_a_size),
            ("parts over each other", self.parts_over_each_other),
            ("tiles that become a button", self.added),
            ("pictures", self.pictures),
            ("models not drawn", self.models),
            ("fonts", self.fonts),
            ("fonts missing", self.fonts_missing),
            ("textures", self.textures),
            ("textures missing", self.textures_missing),
            ("atlases missing", self.atlases_missing),
            ("circles", self.circles),
            ("pieces of the outfit missing", self.outfit_missing),
        ]
    }
}

/// The reason in one fixed word, without a line or a name.
const fn word_for(why: &Why) -> &'static str {
    match why {
        Why::NotBuilt(_) => "not built yet",
        Why::File(Refused::NoFile(tiles::NoFile::Missing)) => "file missing",
        Why::File(Refused::NoFile(tiles::NoFile::Unreadable)) => "file cannot be read",
        Why::File(Refused::Damaged(kind, _)) | Why::Tiles(kind) => kind,
        Why::Lacks(_) => "a part has no tile",
        Why::Shared(_) => "no shared values",
        Why::NoRoom => "no room",
    }
}

/// What the file of this menu has in a game, by the binding that this engine has for it. The files are those of a player.
/// Nothing when the engine has no binding for a menu of this name.
#[must_use]
pub fn survey(game: Game, menu: &MenuId, files: &dyn MenuFiles) -> Option<Survey> {
    let bindings = Bindings::of(game);
    let binding = bindings.get(menu)?;
    let model = as_at_first(game, menu)?;
    Some(survey_of(game, &model, binding, files))
}

/// A menu of ours as it is before anything was played.
pub(super) fn as_at_first(game: Game, menu: &MenuId) -> Option<UiModel> {
    let texts = &ENGLISH;
    // A file has a tile for each entry that there can be.
    let start = start::Start {
        can: start::Can {
            added_content: May::Yes,
            ..start::Can::default()
        },
        ..start::Start::default()
    };
    let pause = pause::Pause {
        can: pause::Can {
            together: May::Yes,
            added_content: May::Yes,
            ..pause::Can::default()
        },
        ..pause::Pause::default()
    };
    let display = Display {
        health: Some([1, 1]),
        action_points: Some([1, 1]),
        has_compass: true,
        has_crosshair: true,
        line: Some(display::Line {
            key: "E".to_owned(),
            does: texts.use_it.to_owned(),
            name: texts.somebody.to_owned(),
            is_owned: false,
        }),
        messages: vec![texts.all_is_saved.to_owned()],
    };
    let known = somebody(texts);
    let focus = NodeId::from("thing 1");
    let wrist = |section| {
        let focus = (section == Section::Items).then_some(&focus);
        let wrist = wrist::Wrist {
            section,
            page: None,
            focus,
            quest: None,
            sort: Sort::Name,
            said: Some(texts.wrist.cannot_use),
            known: &known,
        };
        wrist::menu(texts, &wrist)
    };
    let all = [
        wrist(Section::Stats),
        wrist(Section::Items),
        wrist(Section::Data),
        display::menu(texts, &display),
        start::menu(texts, &start),
        pause::menu(texts, &pause),
        settings::menu(
            texts,
            game,
            Vec::new(),
            (UiAction::new, UiAction::new("back")),
        ),
    ];
    all.into_iter().find(|model| model.id == *menu)
}

/// Somebody of whom everything is known that the wrist computer can show, except for a map, which is a picture of a game.
fn somebody(texts: &Texts) -> Known {
    let name = || texts.somebody.to_owned();
    let figure = |key: &str| Figure {
        key: key.to_owned(),
        name: name(),
        value: 1,
        about: name(),
        picture: None,
    };
    let thing = Thing {
        key: "1".to_owned(),
        list: List::Weapons,
        name: name(),
        many: 1,
        weight: Some(1.0),
        value: Some(1),
        condition: Some(100),
        picture: None,
    };
    let quest = wrist::Quest {
        key: "1".to_owned(),
        name: name(),
        is_bright: true,
        is_followed: true,
        objectives: vec![wrist::Objective {
            text: name(),
            is_done: false,
        }],
    };
    Known {
        name: Some(name()),
        place: Some(name()),
        when: Some(When {
            year: 2000,
            month: 1,
            day: 1,
            weekday: None,
            hour: 8,
            minute: 0,
        }),
        health: Some([1, 1]),
        action_points: Some([1, 1]),
        weight: Some([1, 1]),
        caps: Some(1),
        resistance: Some(1),
        threshold: Some(1),
        limbs: Some([100; 6]),
        radiation: Some(1),
        radiation_resistance: Some(1),
        // Two figures never have one key, also when one is an attribute and the other a skill.
        attributes: vec![figure("1")],
        skills: vec![figure("2")],
        things: vec![thing],
        quests: vec![quest],
        map: None,
    }
}

/// What the file of this menu has, by this binding.
#[must_use]
pub fn survey_of(game: Game, model: &UiModel, binding: &Binding, files: &dyn MenuFiles) -> Survey {
    let mut survey = Survey {
        parts_unknown: count(binding, false),
        parts_known: count(binding, true),
        ..Survey::default()
    };
    let mut why = (binding.unknown() > 0).then(|| Why::NotBuilt(binding.unknown()));
    if let Err(other) = look(game, model, binding, files, &mut survey) {
        // That nobody knows the tiles says less than that there is no file.
        why = Some(other);
    }
    survey.refused = why.as_ref().map(word_for);
    survey
}

fn count(binding: &Binding, known: bool) -> usize {
    let parts = binding.parts.iter().map(|bound| bound.tile.is_some());
    let lists = binding.lists.iter();
    let lists = lists.map(|list| list.into.is_some() && !list.rows.is_empty());
    parts.chain(lists).filter(|is| *is == known).count()
}

/// Every tile, each before those in it.
fn all_tiles(tree: &TileTree) -> Vec<TileId> {
    let mut all = vec![tree.menu()];
    let mut at = 0;
    while let Some(tile) = all.get(at).copied() {
        all.extend(tree.children(tile));
        at += 1;
    }
    all
}

fn look(
    game: Game,
    model: &UiModel,
    binding: &Binding,
    files: &dyn MenuFiles,
    survey: &mut Survey,
) -> Result<(), Why> {
    let joined = tiles::joined_by(files);
    let read = tiles::read_menu(files, &binding.file, &joined);
    let doc = read.doc.map_err(Why::File)?;
    survey.added_by_mods = doc
        .added()
        .iter()
        .filter(|added| added.why.is_none())
        .count();
    for what in &read.of_mods {
        *match what {
            OfMods::LeftOut(_) | OfMods::NotHere { .. } => &mut survey.left_out_of_mods,
            OfMods::Both(_) => &mut survey.set_by_two_mods,
            OfMods::SameFile { .. } => &mut survey.brought_by_two_mods,
            // They are among the pieces that are missing.
            OfMods::Lacks { .. } => continue,
        } += 1;
    }
    survey.read = true;
    [survey.pieces, survey.pieces_missing] = tiles::pieces(&doc);
    survey.elements = doc.len();
    let shared = tiles::read_shared(files, &joined).doc;
    let shared = shared.as_deref().map_err(|why| Why::Shared(*why));
    let shared = tiles::shared_by(&doc, shared)?;
    let face = FaceOfMenu::new(&doc, shared, &mut |_, _| None, Arc::new(binding.clone()));
    let mut face = face.map_err(|problem| Why::Tiles(tiles::tree_problem(problem)))?;
    survey.given_in_vain = face.in_vain();
    let menu = face.tree().menu();
    let absent = binding.absent.iter();
    let absent = absent.filter(|absent| tiles::has_tile(face.tree(), menu, &absent.tile));
    survey.absent = absent.map(|absent| absent.name.clone()).collect();
    let mut own = face.tree().clone();
    survey.circles = own.settle().circles.len();
    let all = all_tiles(&own);
    survey.tiles = all.len();
    let is_target = |tree: &mut TileTree, tile| {
        tree.value(tile, "target")
            .is_some_and(|value| value.holds())
    };
    survey.targets = all
        .iter()
        .filter(|tile| is_target(&mut own, **tile))
        .count();
    survey.with_an_id = all
        .iter()
        .filter(|tile| own.value(**tile, "id").is_some())
        .count();

    let tree = UiTree::check(model, &Limits::OF_THE_ENGINE);
    let tree = tree.map_err(|_| Why::Tiles("the menu of ours is none"))?;
    let theme = GameLook::from(game).theme(crate::DisplayColour::OfTheLook, false);
    let asked = Asked {
        owner: &Owner::Engine,
        menu: &model.id,
        tree: &tree,
        theme: &theme,
        // The shape of most screens of today.
        screen: [1600.0, 900.0],
        focus: None,
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
        keys: &crate::Keys::new(),
    };
    let mut known = tiles::Known::default();
    let mut art = Art {
        files,
        known: &mut known,
    };
    let filled = face.fill(binding, &asked, &mut art);
    // A part that nobody knows is counted before.
    let has_a_tile = |part: &str| {
        let mut parts = binding.parts.iter();
        let mut lists = binding.lists.iter();
        parts.any(|bound| bound.part == part && bound.tile.is_some())
            || lists.any(|list| list.part == part && list.into.is_some())
    };
    let missing = filled.missing.iter().filter(|(part, _)| has_a_tile(part));
    survey.parts_without_a_tile = missing.clone().count();
    let mut needed = missing.filter(|(_, needed)| *needed);
    survey.needed_without_a_tile = needed.clone().count();
    survey.rows = face.rows();
    let (arrangement, placing) = face.draw(&asked, &filled, &mut art);
    survey.added = face.added().len();
    of_the_places(&placing, survey);
    survey.pictures = placing.pictures;
    survey.models = placing.models;
    [survey.fonts, survey.fonts_missing] = art.known.fonts.count();
    [
        survey.textures,
        survey.textures_missing,
        survey.atlases,
        survey.atlases_missing,
    ] = of_the_pictures(face.tree(), &mut art);
    if let Some(wears) = &binding.outfit {
        let outfit = face.outfit(binding, wears, &asked, &mut art);
        survey.outfit_missing = Outfit::missing(outfit.as_ref(), wears.fonts);
    }
    if let Some((part, _)) = needed.next() {
        return Err(Why::Lacks(part.clone()));
    }
    arrangement.map(|_| ()).ok_or(Why::NoRoom)
}

fn of_the_places(placing: &Placing, survey: &mut Survey) {
    let [wide, high] = tiles::units([1600.0, 900.0]).0;
    let common = |one: &Rect, other: &Rect| {
        let wide = one.right().min(other.right()) - one.left.max(other.left);
        let high = one.bottom().min(other.bottom()) - one.top.max(other.top);
        // Two that touch each other do not lie over each other.
        wide > 1.0 && high > 1.0
    };
    let screen = Rect {
        width: wide,
        height: high,
        ..Rect::default()
    };
    let places = &placing.places;
    survey.parts_without_a_size = placing.without_a_size;
    survey.parts_outside = places
        .iter()
        .filter(|place| !common(place, &screen))
        .count();
    let pairs = places.iter().enumerate();
    let pairs = pairs.flat_map(|(at, one)| places[at + 1..].iter().map(move |other| (one, other)));
    survey.parts_over_each_other = pairs.filter(|(one, other)| common(one, other)).count();
}

/// How many textures the pictures name and how many of those are not there, and the same for files with several pictures.
fn of_the_pictures(tree: &TileTree, art: &mut Art<'_>) -> [usize; 4] {
    let mut textures = BTreeMap::new();
    for tile in all_tiles(tree) {
        let Some(What::Picture(picture)) = tree.seen(tile).map(|seen| &seen.what) else {
            continue;
        };
        if let Some(texture) = art.texture(picture) {
            let files = art.files;
            let is_there = |path: &str| files.open(path).is_ok();
            let known = textures.contains_key(&texture.path);
            if !known {
                let is_there = is_there(&texture.path);
                textures.insert(texture.path, is_there);
            }
        }
    }
    let atlases = art.known.atlases();
    [
        textures.len(),
        textures.values().filter(|is_there| !**is_there).count(),
        atlases[0],
        atlases[1],
    ]
}
