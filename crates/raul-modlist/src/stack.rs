// SPDX-License-Identifier: GPL-3.0-only
//! The whole list that a list and those that it builds on make together ([`resolve`]). Nothing here reads a disk.
//!
//! The rules, from the lowest list up. Of several lists in `based_on`, the Mods that only a later one has go behind those
//! that only an earlier one has at the same place, so the later one wins a file conflict. A Mod that both have is there
//! once: with what the list says that changed it, and when both say something of their own, with what the later one says.
//! To take a Mod out and to give it another place are words of that kind, too. Then the list itself takes out, changes and
//! adds, and has the last word.
//!
//! A Mod that a list changes, takes out or goes behind may be gone from the lists below, because Raul comes with a newer
//! one. That breaks nothing: the rest counts, and [`Stack::notes`] says what does nothing any more.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::Error;
use crate::graphics::Graphics;
use crate::layer::{Layer, Placed};
use crate::model::{Game, Group, ListPick, ModEntry, ModList, PluginOrder, Target};

mod join;

/// A whole list, and what each list below it brought.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The whole list, under the name of the list on top.
    pub list: ModList,
    /// The settings of the engine of this project that the list is made for. Empty when none of its lists says any.
    pub graphics: Graphics,
    /// Every list that it is made of, the lowest first and the list itself last.
    pub layers: Vec<LayerInfo>,
    /// The lists that each Mod is from, by its id.
    pub from: BTreeMap<String, Trail>,
    /// What a list says of a Mod that the lists below do not have any more, and where two of them differ. One sentence each.
    pub notes: Vec<String>,
}

/// What one list of a stack does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerInfo {
    /// Its id.
    pub id: String,
    /// What a person reads.
    pub name: String,
    /// The ids of the lists that it builds on.
    pub based_on: Vec<String>,
    /// How many Mods it adds.
    pub adds: usize,
    /// The Mods that it says something else about, by their ids.
    pub changes: Vec<String>,
    /// How many Mods it only gives another place.
    pub moves: usize,
    /// The Mods that it takes out.
    pub removes: Vec<TakenOut>,
}

/// A Mod that a list takes out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenOut {
    /// Its id.
    pub id: String,
    /// The name of its folder.
    pub name: String,
    /// Why it is out.
    pub why: String,
}

/// The lists that an entry is from, by their ids: the one that brings the Mod, then those that change what it says.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Trail(Vec<String>);

impl Trail {
    /// The list that brings the Mod.
    #[must_use]
    pub fn brought_by(&self) -> &str {
        &self.0[0]
    }

    /// The lists that say something else of it, the lowest first.
    #[must_use]
    pub fn changed_by(&self) -> &[String] {
        &self.0[1..]
    }

    /// The last list that says something of it.
    fn last(&self) -> &str {
        self.0.last().map_or("", String::as_str)
    }

    /// Whether what `later` says goes on from here, or is the same.
    fn leads_to(&self, later: &Self) -> bool {
        later.0.starts_with(&self.0)
    }
}

impl Stack {
    /// Whether the list builds on another one.
    #[must_use]
    pub fn is_layered(&self) -> bool {
        self.layers.len() > 1
    }

    /// The name of the list that brings the Mod `id`, when that is another one than the list itself.
    #[must_use]
    pub fn from_below(&self, id: &str) -> Option<&str> {
        let from = self.from.get(id)?.brought_by();
        (from != self.list.id).then_some(from)
    }
}

/// A Mod on the way up.
#[derive(Debug, Clone)]
struct Row {
    entry: ModEntry,
    trail: Trail,
    /// The lists that gave it another place, the lowest first.
    places: Vec<String>,
    names: Names,
}

/// The names of a Mod or a heading that stay when its id changes: each list that brings it, and its id there. More than one
/// when several lists bring the same.
type Names = BTreeSet<(String, String)>;

/// A heading on the way up.
#[derive(Debug, Clone)]
struct Head {
    group: Group,
    trail: Trail,
    names: Names,
}

/// A Mod that a list took out, as it was then.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Gone {
    names: Names,
    trail: Trail,
    places: Vec<String>,
    /// The list that took it out.
    by: String,
}

impl Gone {
    /// Whether it is `row` that is out. A Mod that another list brings as well is not out by that.
    fn is(&self, row: &Row) -> bool {
        row.names.is_subset(&self.names)
    }

    /// Whether the list that took it out knew all that `row` says.
    fn knew(&self, row: &Row) -> bool {
        row.trail.leads_to(&self.trail) && self.places.starts_with(&row.places)
    }
}

impl Row {
    /// What stays of it when the list `by` takes it out.
    fn gone(self, by: &str) -> Gone {
        Gone {
            names: self.names,
            trail: self.trail,
            places: self.places,
            by: by.to_owned(),
        }
    }
}

/// The lists up to one of them, put together.
#[derive(Debug, Clone, Default)]
struct Whole {
    game: Option<Game>,
    target: Option<Target>,
    plugins: Option<PluginOrder>,
    requires: Vec<String>,
    graphics: Graphics,
    heads: Vec<Head>,
    rows: Vec<Row>,
    picks: Vec<ListPick>,
    /// What was taken out.
    gone: BTreeSet<Gone>,
}

/// Something with an id.
trait Known {
    fn id(&self) -> &str;
}

impl Known for Head {
    fn id(&self) -> &str {
        &self.group.id
    }
}

impl Known for Row {
    fn id(&self) -> &str {
        &self.entry.id
    }
}

fn find<T: Known>(all: &[T], id: &str) -> Option<usize> {
    all.iter().position(|one| one.id() == id)
}

/// Where `after` is among `all`: behind the one with that id, or before all with an empty one.
fn behind<T: Known>(all: &[T], after: &str) -> Option<usize> {
    if after.is_empty() {
        return Some(0);
    }
    find(all, after).map(|at| at + 1)
}

/// The names of the lists that wait for this one, to find a circle.
type Path<'a> = Vec<&'a str>;

/// Puts lists together.
struct Builder<'a> {
    lists: &'a BTreeMap<String, Layer>,
    /// What was put together before: a list that two others build on is there once.
    done: BTreeMap<&'a str, Whole>,
    layers: Vec<LayerInfo>,
    notes: Vec<String>,
}

/// The lists that `top` builds on, and those that they build on, by their ids. `find` has a list by its id; one that it does
/// not have is left out, and [`resolve`] says so.
///
/// # Errors
/// What `find` says of a list that is there and cannot be read.
pub fn below<E>(
    top: &Layer,
    find: impl Fn(&str) -> Result<Option<Layer>, E>,
) -> Result<BTreeMap<String, Layer>, E> {
    let mut lists = BTreeMap::new();
    let mut wanted = top.based_on.clone();
    while let Some(id) = wanted.pop() {
        if lists.contains_key(&id) {
            continue;
        }
        if let Some(layer) = find(&id)? {
            wanted.extend(layer.based_on.iter().cloned());
            lists.insert(id, layer);
        }
    }
    Ok(lists)
}

/// The whole list that `top` makes with the lists that it builds on, which are in `lists` by their ids.
///
/// # Errors
/// [`Error::Stack`] when a list that one builds on is not there, lists build on each other in a circle, or they are for
/// different games. [`Error::Invalid`] when the whole list breaks a rule of the format.
pub fn resolve(top: &Layer, lists: &BTreeMap<String, Layer>) -> Result<Stack, Error> {
    // A list goes by the name that others know it by, also when its file says another one.
    let named = lists.iter().map(|(id, layer)| {
        let layer = Layer {
            id: id.clone(),
            ..layer.clone()
        };
        (id.clone(), layer)
    });
    let lists = named.collect();
    let mut builder = Builder {
        lists: &lists,
        done: BTreeMap::new(),
        layers: Vec::new(),
        notes: Vec::new(),
    };
    let whole = builder.whole(top, &mut Vec::new())?;
    let (mods, from) = whole
        .rows
        .into_iter()
        .map(|row| (row.entry.clone(), (row.entry.id, row.trail)))
        .unzip();
    let list = ModList {
        schema: top.schema.clone(),
        id: top.id.clone(),
        name: top.name.clone(),
        description: top.description.clone(),
        game: whole.game.unwrap_or_default(),
        target: whole.target.unwrap_or(Target::Vanilla),
        plugins: whole.plugins.unwrap_or(PluginOrder::Loot),
        requires: whole.requires,
        groups: whole.heads.into_iter().map(|head| head.group).collect(),
        mods,
        picks: whole.picks,
    };
    let problems = list.problems();
    if !problems.is_empty() {
        return Err(Error::Invalid(problems));
    }
    Ok(Stack {
        list,
        graphics: whole.graphics,
        layers: builder.layers,
        from,
        notes: builder.notes,
    })
}

impl<'a> Builder<'a> {
    fn whole(&mut self, layer: &'a Layer, path: &mut Path<'a>) -> Result<Whole, Error> {
        if let Some(done) = self.done.get(layer.id.as_str()) {
            return Ok(done.clone());
        }
        path.push(&layer.id);
        let mut whole = Whole::default();
        for (at, id) in layer.based_on.iter().enumerate() {
            if path.contains(&id.as_str()) {
                let circle: Vec<&str> = path.iter().copied().chain([id.as_str()]).collect();
                return Err(Error::Stack(format!(
                    "these Mod lists are based on each other in a circle: {}",
                    circle.join(" -> ")
                )));
            }
            let below = self.lists.get(id).ok_or_else(|| {
                Error::Stack(format!(
                    "the Mod list `{}` is based on `{id}`, and there is no list of that name here; `raul modlist import` brings \
                     one in from a file",
                    layer.id
                ))
            })?;
            let below = self.whole(below, path)?;
            whole = if at == 0 {
                below
            } else {
                self.join(whole, below, &layer.based_on[..=at])?
            };
        }
        path.pop();
        let whole = self.lay(whole, layer)?;
        self.done.insert(&layer.id, whole.clone());
        Ok(whole)
    }

    /// `layer` on top of `whole`.
    fn lay(&mut self, mut whole: Whole, layer: &Layer) -> Result<Whole, Error> {
        if let (Some(below), Some(own)) = (whole.game, layer.game)
            && below != own
        {
            return Err(Error::Stack(format!(
                "the Mod list `{}` is for {}, and what it is based on is for {}",
                layer.id,
                own.values().name,
                below.values().name
            )));
        }
        whole.game = layer.game.or(whole.game).or(Some(Game::default()));
        whole.target = layer.target.or(whole.target);
        whole.plugins = layer.plugins.or(whole.plugins);
        whole.graphics = layer.graphics.unwrap_or_default().over(whole.graphics);
        if !layer.requires.is_empty() {
            whole.requires.clone_from(&layer.requires);
        }
        let mut info = LayerInfo {
            id: layer.id.clone(),
            name: layer.name.clone(),
            based_on: layer.based_on.clone(),
            adds: 0,
            changes: Vec::new(),
            moves: 0,
            removes: Vec::new(),
        };
        self.take_out(&mut whole, layer, &mut info);
        self.change(&mut whole, layer, &mut info)?;
        self.add(&mut whole, layer, &mut info);
        self.head(&mut whole, layer);
        self.pick(&mut whole, layer);
        self.layers.push(info);
        Ok(whole)
    }

    fn take_out(&mut self, whole: &mut Whole, layer: &Layer, info: &mut LayerInfo) {
        for out in &layer.removes {
            let Some(at) = find(&whole.rows, &out.mod_id) else {
                self.not_below(layer, "takes out", &out.mod_id);
                continue;
            };
            let row = whole.rows.remove(at);
            info.removes.push(TakenOut {
                id: out.mod_id.clone(),
                name: row.entry.name.clone(),
                why: out.why.clone(),
            });
            whole.gone.insert(row.gone(&layer.id));
        }
    }

    fn change(
        &mut self,
        whole: &mut Whole,
        layer: &Layer,
        info: &mut LayerInfo,
    ) -> Result<(), Error> {
        for own in &layer.overrides {
            let Some(at) = find(&whole.rows, &own.mod_id) else {
                self.not_below(layer, "changes", &own.mod_id);
                continue;
            };
            let row = &mut whole.rows[at];
            if own.fields.is_empty() {
                info.moves += 1;
            } else {
                row.entry = own.applied(&row.entry).map_err(Error::Syntax)?;
                row.trail.0.push(layer.id.clone());
                info.changes.push(own.mod_id.clone());
            }
            if let Some(after) = &own.after {
                let row = whole.rows.remove(at);
                self.put(whole, layer, row, at, after);
            }
            self.one_folder(whole, layer, &own.mod_id);
        }
        Ok(())
    }

    fn add(&mut self, whole: &mut Whole, layer: &Layer, info: &mut LayerInfo) {
        // A list on no other one is taken as it is, so that a rule that it breaks is found in the whole list.
        if layer.based_on.is_empty() {
            whole.rows = layer.mods.iter().map(|one| new(&one.item, layer)).collect();
            info.adds = whole.rows.len();
            return;
        }
        let mut next = None;
        for Placed { after, item } in &layer.mods {
            let there = find(&whole.rows, &item.id).or_else(|| whole.named(&item.name));
            let mut row = new(item, layer);
            if let Some(at) = there {
                let was = whole.rows.remove(at);
                if was.entry.id != item.id {
                    self.in_place_of(layer, &item.id, &was.entry.id);
                }
                row.trail.0.clone_from(&was.trail.0);
                row.trail.0.push(layer.id.clone());
                row.places = was.places;
                row.names = was.names;
                info.changes.push(item.id.clone());
                match after {
                    Some(after) => self.put(whole, layer, row, at, after),
                    None => whole.rows.insert(at, row),
                }
                self.one_folder(whole, layer, &item.id);
                continue;
            }
            let at = self.place(&whole.rows, layer, after.as_deref(), next.as_deref());
            whole.rows.insert(at, row);
            next = Some(item.id.clone());
            info.adds += 1;
        }
    }

    /// Puts `row`, which stood at `at`, behind `after`.
    fn put(&mut self, whole: &mut Whole, layer: &Layer, mut row: Row, at: usize, after: &str) {
        let to = behind(&whole.rows, after);
        if to.is_some() {
            row.places.push(layer.id.clone());
        } else {
            self.not_below(layer, "puts a Mod behind", after);
        }
        whole.rows.insert(to.unwrap_or(at), row);
    }

    /// A folder is of one Mod. The Mod `id`, of which `layer` said something, takes the place of another one with its folder.
    fn one_folder(&mut self, whole: &mut Whole, layer: &Layer, id: &str) {
        let Some(own) = find(&whole.rows, id) else {
            return;
        };
        let name = whole.rows[own].entry.name.clone();
        let is_other = |row: &Row| row.entry.id != id && row.entry.name.eq_ignore_ascii_case(&name);
        while let Some(at) = whole.rows.iter().position(is_other) {
            let was = whole.rows.remove(at);
            self.in_place_of(layer, id, &was.entry.id);
            whole.gone.insert(was.gone(&layer.id));
        }
    }

    fn in_place_of(&mut self, layer: &Layer, id: &str, was: &str) {
        self.notes.push(format!(
            "the list `{}` has the Mod `{id}` in the place of `{was}`, which has the same folder name",
            layer.id
        ));
    }

    /// The headings of `layer`.
    fn head(&mut self, whole: &mut Whole, layer: &Layer) {
        let head = |group: &Group| Head {
            group: group.clone(),
            trail: Trail(vec![layer.id.clone()]),
            names: names(&group.id, layer),
        };
        if layer.based_on.is_empty() {
            whole.heads = layer.groups.iter().map(|one| head(&one.item)).collect();
            return;
        }
        let mut next = None;
        for Placed { after, item } in &layer.groups {
            let mut own = head(item);
            let there = find(&whole.heads, &item.id);
            if let Some(at) = there {
                let mut was = whole.heads.remove(at);
                was.trail.0.append(&mut own.trail.0);
                own.trail = was.trail;
                own.names = was.names;
            }
            let at = match (there, after) {
                (Some(at), None) => at,
                _ => self.place(&whole.heads, layer, after.as_deref(), next.as_deref()),
            };
            whole.heads.insert(at, own);
            if there.is_none() {
                next = Some(item.id.clone());
            }
        }
    }

    /// The picks of `layer`, and what it says of a group that is gone.
    fn pick(&mut self, whole: &mut Whole, layer: &Layer) {
        let mut own = layer.picks.clone();
        if !layer.based_on.is_empty() {
            own.retain(|pick| {
                let is_there = find(&whole.rows, &pick.mod_id).is_some();
                if !is_there {
                    self.not_below(layer, "picks", &pick.mod_id);
                }
                is_there
            });
            let heads = &whole.heads;
            for row in &mut whole.rows {
                let is_gone = |id: &mut String| find(heads, id).is_none();
                if let Some(id) = row.entry.group.take_if(is_gone) {
                    self.not_below(layer, "puts a Mod under the heading", &id);
                }
            }
        }
        whole.pick(own);
    }

    /// Where something new goes among `all`: behind `after`, or behind `next`, which `layer` added before it, or at the end.
    fn place<T: Known>(
        &mut self,
        all: &[T],
        layer: &Layer,
        after: Option<&str>,
        next: Option<&str>,
    ) -> usize {
        if let Some(after) = after {
            if let Some(at) = behind(all, after) {
                return at;
            }
            self.not_below(layer, "puts something behind", after);
        }
        next.and_then(|next| behind(all, next)).unwrap_or(all.len())
    }

    fn not_below(&mut self, layer: &Layer, does: &str, id: &str) {
        self.notes.push(format!(
            "the list `{}` {does} `{id}`, which the lists below it do not have; that does nothing",
            layer.id
        ));
    }
}

fn new(entry: &ModEntry, layer: &Layer) -> Row {
    Row {
        entry: entry.clone(),
        trail: Trail(vec![layer.id.clone()]),
        places: Vec::new(),
        names: names(&entry.id, layer),
    }
}

/// The name of what `layer` brings with the id `id`.
fn names(id: &str, layer: &Layer) -> Names {
    Names::from([(layer.id.clone(), id.to_owned())])
}

fn quoted(names: &[String]) -> String {
    let marked: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    marked.join(" and ")
}

impl Whole {
    /// The Mod whose folder has the name `name`.
    fn named(&self, name: &str) -> Option<usize> {
        self.rows
            .iter()
            .position(|row| row.entry.name.eq_ignore_ascii_case(name))
    }

    /// Puts `own` before the picks that are there, and drops those of a Mod that is not there any more.
    fn pick(&mut self, mut own: Vec<ListPick>) {
        let below = std::mem::take(&mut self.picks);
        for pick in below {
            if !own.contains(&pick) && find(&self.rows, &pick.mod_id).is_some() {
                own.push(pick);
            }
        }
        self.picks = own;
    }
}
