// SPDX-License-Identifier: GPL-3.0-only

//! [`Ground`]: what holds a body in every cell, and who is where.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nvdata_resolve::FormId;
use nvsim_ai::Seat;
use nvsim_ai::forms::placed;
use nvsim_ai::stores::seats::SEATS;
use nvsim_core::{Access, Change, FormKind, Forms, Projection as _, SimSystem, SystemId, Tick};
use nvsim_items::CARRIED;
use nvsim_physics::limp::{Limbs, On};
use nvsim_physics::{CellKey, Contents, Rules, Solids, SolidsCache, Thing};
use nvsim_script::runs_in_a_tick;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::forms::land::LandForm;
use nvsim_world::forms::reference::find;
use nvsim_world::forms::size::size_of;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::stores::attended::Near;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::stores::turns::{TURNS, turn_of};
use nvsim_world::{CellPlace, Position, Space};

use crate::Event;
use crate::domains::script::References;
use crate::models::Models;
use crate::reads::Reads;
use crate::skeletons::{Bodies, Falls};

/// What is solid in the cells of a game, for everybody who moves a body: the mover, and whoever works out beforehand how a
/// body will move. All of them share one, so they have the same solids.
///
/// Nothing here is state. The land and the models follow from the files. Which things are in which cell follows from the
/// stores: it is worked out once and then kept up with what they say has changed.
#[derive(Debug)]
pub struct Ground {
    lands: BTreeMap<CellKey, Contents>,
    models: Arc<Models>,
    cache: Arc<SolidsCache>,
    bodies: Arc<Bodies>,
    rules: Rules,
    index: Mutex<Index>,
}

/// Looks at the end of every tick, also while the world rests and none of the others looks.
///
/// The stores remember their changes for a second. Whoever looks later goes through everything that is placed, which takes
/// hundreds of milliseconds in a large game, and a pause or a conversation is longer than a second. While the world rests
/// next to nothing changes, so a look costs nothing.
#[derive(Debug)]
pub struct Looks(pub Arc<Ground>);

impl Looks {
    /// Its name.
    pub const ID: SystemId = SystemId("world.who-is-where");
}

impl SimSystem<Event> for Looks {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        Ground::reads(Access::new())
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        self.0.look(change);
    }
}

/// Which things, which people and which scripts are in which cell.
#[derive(Debug, Default)]
pub struct Index {
    /// Up to the end of this tick everything is known. Nothing before the first look.
    seen: Option<Tick>,
    at: HashMap<FormId, CellKey>,
    cells: HashMap<CellKey, Residents>,
    /// For whom all is made that their fall needs of the files, and with which pose. It is asked after every tick, and to find
    /// out who somebody is takes much longer than this.
    ready: HashMap<FormId, Option<FormId>>,
}

#[derive(Debug, Default)]
struct Residents {
    /// What could be solid.
    things: BTreeSet<FormId>,
    people: BTreeSet<FormId>,
    /// Those of any kind whose script has something to run in a tick.
    scripted: BTreeSet<FormId>,
    /// The solid things as the mover wants them, until one of them is different. It is cheap to compare a list with
    /// itself, so the mover gets the same one every tick.
    list: Option<Arc<[Thing]>>,
    /// The doors that hold nobody. As long as none of the things is different it is the same one.
    doors: Option<Arc<Solids>>,
}

/// In which lists of a cell a reference is. It follows from the forms, so it never changes.
#[derive(Debug, Clone, Copy)]
struct Lists {
    kind: Option<Kind>,
    has_script: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Thing,
    Person,
}

impl Ground {
    /// That of these plugins. No thing is solid before the [`Models`] know where the files are.
    pub fn of(forms: Forms<'_>) -> Self {
        let models = Arc::<Models>::default();
        Self {
            lands: lands(forms),
            bodies: Arc::new(Bodies::new(Arc::clone(&models))),
            models,
            cache: Arc::default(),
            rules: Rules::default(),
            index: Mutex::default(),
        }
    }

    /// The solid shapes of the models.
    pub const fn models(&self) -> &Arc<Models> {
        &self.models
    }

    /// The solids that were made already.
    pub const fn cache(&self) -> &Arc<SolidsCache> {
        &self.cache
    }

    /// What the files say of whoever falls down.
    pub const fn bodies(&self) -> &Arc<Bodies> {
        &self.bodies
    }

    /// What the body of somebody consists of when they fall down.
    pub fn limbs(&self, forms: Forms<'_>, id: FormId) -> Option<Arc<Limbs>> {
        self.bodies.limbs(&Falls::of(forms, id, None)?)
    }

    /// What somebody has fallen off who had this seat, and how they were bent there.
    pub fn fell_off(&self, forms: Forms<'_>, id: FormId, seat: &Seat) -> On {
        let falls = Falls::of(forms, id, Some(seat));
        On {
            thing: seat.furniture,
            posture: falls.and_then(|falls| self.bodies.posture(falls)),
        }
    }

    /// How a body moves.
    pub const fn rules(&self) -> &Rules {
        &self.rules
    }

    /// Adds what a system reads that asks here.
    pub fn reads(access: Access) -> Access {
        let access = access.reads(POSITIONS).reads(SPACES);
        access.reads(TURNS).reads(DISABLED)
    }

    /// Takes in what has changed since the last look. Whoever asks one of the next questions does it first.
    pub fn look(&self, now: &impl Reads) {
        self.index().look(now);
    }

    /// Forgets what the models were asked for: every list of what is solid, and for whom all is there to fall. The models
    /// are readable now, and nothing before says so. Who is where stays, because that is not in the files.
    pub fn forget_solids(&self) {
        let mut index = self.index();
        for cell in index.cells.values_mut() {
            (cell.list, cell.doors) = (None, None);
        }
        index.ready.clear();
    }

    /// Goes on with who is where in stores that are others now, and gives back what it knew of those before. It is called
    /// between two ticks.
    pub fn begin_again(&self, index: Index) -> Index {
        std::mem::replace(&mut *self.index(), index)
    }

    /// The people and the creatures in a cell who are switched on, players too, in the order of the ids.
    pub fn people(&self, now: &impl Reads, cell: CellKey) -> Vec<FormId> {
        let index = self.index();
        let there = index.cells.get(&cell).into_iter();
        let there = there.flat_map(|cell| cell.people.iter().copied());
        let disabled = now.store(DISABLED);
        there.filter(|id| is_enabled(disabled, *id)).collect()
    }

    /// Everything near a player whose script runs in a tick, in the order of the ids. What is switched off is there too, and
    /// so are the players themselves. How long this takes does not depend on how many there are elsewhere.
    pub fn scripted(&self, near: &Near) -> Vec<FormId> {
        let index = self.index();
        let cells = near.places().filter_map(|it| index.cells.get(&key_of(it)));
        // A reference is in one cell.
        let mut there: Vec<_> = cells
            .flat_map(|cell| cell.scripted.iter().copied())
            .collect();
        there.sort_unstable();
        there
    }

    /// The solids of a cell and of those around it.
    pub fn around(&self, now: &impl Reads, cell: CellKey) -> Vec<Arc<Solids>> {
        self.cache.around(cell, |cell| self.contents(now, cell))
    }

    /// What is solid in a cell.
    pub fn contents(&self, now: &impl Reads, cell: CellKey) -> Contents {
        let mut index = self.index();
        let things = index.cells.get_mut(&cell).map(|residents| {
            let Residents { things, list, .. } = residents;
            let list = list.get_or_insert_with(|| {
                let things = things.iter().filter_map(|id| self.thing(now, *id));
                things.collect()
            });
            Arc::clone(list)
        });
        let land = self.lands.get(&cell).cloned().unwrap_or_default();
        Contents {
            things: things.unwrap_or_default(),
            ..land
        }
    }

    /// The doors in a cell that hold nobody, because they are only a way through a wall. They are drawn all the same. Nothing where
    /// no thing is.
    pub fn doors(&self, now: &impl Reads, cell: CellKey) -> Option<Arc<Solids>> {
        let mut index = self.index();
        let Residents { things, doors, .. } = index.cells.get_mut(&cell)?;
        let doors = doors.get_or_insert_with(|| {
            let ways = things.iter().filter(|id| is_way(now.forms(), **id));
            let contents = Contents {
                things: ways.filter_map(|id| self.any_thing(now, *id)).collect(),
                land: None,
            };
            Arc::new(Solids::of(cell, contents))
        });
        Some(Arc::clone(doors))
    }

    /// The models that the things of this cell have and nobody has read yet. The doors that hold nobody count too.
    pub fn unread(&self, now: &impl Reads, cell: CellKey) -> BTreeSet<Arc<str>> {
        let index = self.index();
        // With both lists all of them were read.
        let is_known = |cell: &&Residents| cell.list.is_some() && cell.doors.is_some();
        let residents = index.cells.get(&cell).filter(|cell| !is_known(cell));
        let things = residents.into_iter().flat_map(|cell| &cell.things);
        let models = things.filter_map(|id| Some(modelled(now, *id)?.1));
        models.filter(|model| self.models.lacks(model)).collect()
    }

    /// The thing for a body to bump into. Nothing for one that holds nobody.
    fn thing(&self, now: &impl Reads, id: FormId) -> Option<Thing> {
        let holds = !is_way(now.forms(), id);
        holds.then(|| self.any_thing(now, id)).flatten()
    }

    /// What is solid of a thing that is switched on.
    fn any_thing(&self, now: &impl Reads, id: FormId) -> Option<Thing> {
        let forms = now.forms();
        let (position, model) = modelled(now, id)?;
        let solid = self.models.solid(&model)?;
        Some(Thing {
            id,
            at: position.xyz(),
            turn: quaternion(turn_of(forms, now.store(TURNS), id).axes()),
            size: size_of(forms, id).times(),
            low: solid.low,
            high: solid.high,
            shapes: solid.shapes,
        })
    }

    /// What the people of this cell need of the files to fall down, each on the place where they are now, and nobody has made
    /// yet. That counts for those who are switched off too: a script can switch somebody on who dies in the next moment.
    pub fn unmade(&self, now: &impl Reads, cell: CellKey) -> Vec<Falls> {
        let mut index = self.index();
        let Index { cells, ready, .. } = &mut *index;
        let people = cells.get(&cell).into_iter().flat_map(|cell| &cell.people);
        let mut unmade = BTreeSet::new();
        for id in people {
            let seat = now.store(SEATS).get(*id);
            let pose = seat.and_then(|seat| seat.pose);
            if ready.get(id) == Some(&pose) {
                continue;
            }
            match Falls::of(now.forms(), *id, seat) {
                Some(falls) if self.bodies.lacks(&falls) => {
                    unmade.insert(falls);
                }
                _ => {
                    ready.insert(*id, pose);
                }
            }
        }
        unmade.into_iter().collect()
    }

    /// The cells into which the doors of this cell lead.
    pub fn behind_doors(&self, now: &impl Reads, cell: CellKey) -> Vec<CellKey> {
        let index = self.index();
        let things = index.cells.get(&cell).into_iter();
        let things = things.flat_map(|cell| &cell.things);
        let doors = things.filter_map(|id| find(now.forms(), *id)?.door.as_ref());
        doors.filter_map(|door| cell_of(now, door.to)).collect()
    }

    fn index(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Index {
    /// Finds out who is where, which goes through everything that is placed. That is for a game that starts and for stores that
    /// are others now, because they do not say what is different. No tick has to do it then.
    pub fn of(now: &impl Reads) -> Self {
        let mut index = Self::default();
        index.look(now);
        // Nothing more changes in the last tick, and after a load the stores remember nothing before its end.
        index.seen = Some(now.now());
        index
    }

    fn look(&mut self, now: &impl Reads) {
        let changes = self.seen.map(|seen| {
            [
                now.store(POSITIONS).changed_since(seen),
                now.store(SPACES).changed_since(seen),
                now.store(TURNS).changed_since(seen),
                now.store(DISABLED).changed_since(seen),
            ]
        });
        let known = changes.filter(|changes| changes.iter().all(|store| !store.full));
        if let Some(changes) = known {
            for store in changes {
                let ids = [store.added, store.changed, store.removed];
                for id in ids.into_iter().flatten() {
                    self.put(now, id);
                }
            }
        } else {
            *self = Self::default();
            for (id, _) in now.store(POSITIONS).iter() {
                self.put(now, id);
            }
        }
        // More can still change in this tick, so the next look sees all of it again.
        self.seen = Some(Tick(now.now().0.saturating_sub(1)));
    }

    /// Something is different about a reference: where it is, how it is turned, or whether it is on.
    fn put(&mut self, now: &impl Reads, id: FormId) {
        let cell = cell_of(now, id);
        let before = self.at.get(&id).copied();
        if cell.is_none() && before.is_none() {
            return;
        }
        let lists = Lists::of(now.forms(), id);
        if lists.are_none() {
            return;
        }
        if let Some(before) = before.filter(|before| cell != Some(*before)) {
            self.at.remove(&id);
            if let Some(cell) = self.cells.get_mut(&before) {
                cell.leaves(lists, id);
            }
        }
        let Some(cell) = cell else {
            return;
        };
        self.at.insert(id, cell);
        self.cells.entry(cell).or_default().comes(lists, id);
    }
}

impl Lists {
    fn of(forms: Forms<'_>, id: FormId) -> Self {
        Self {
            kind: kind_of(forms, id),
            has_script: runs_in_a_tick::<References>(forms, id),
        }
    }

    const fn are_none(self) -> bool {
        self.kind.is_none() && !self.has_script
    }
}

impl Residents {
    /// It is here, and may have been before.
    fn comes(&mut self, lists: Lists, id: FormId) {
        match lists.kind {
            Some(Kind::Person) => {
                self.people.insert(id);
            }
            Some(Kind::Thing) => {
                self.things.insert(id);
                (self.list, self.doors) = (None, None);
            }
            None => {}
        }
        if lists.has_script {
            self.scripted.insert(id);
        }
    }

    fn leaves(&mut self, lists: Lists, id: FormId) {
        match lists.kind {
            Some(Kind::Person) => {
                self.people.remove(&id);
            }
            Some(Kind::Thing) => {
                self.things.remove(&id);
                (self.list, self.doors) = (None, None);
            }
            None => {}
        }
        if lists.has_script {
            self.scripted.remove(&id);
        }
    }
}

/// Whether these are the same ones, and not only equal ones. Then nothing was put there, taken away or moved between them.
pub fn are_same(one: &[Arc<Solids>], other: &[Arc<Solids>]) -> bool {
    let mut pairs = one.iter().zip(other);
    one.len() == other.len() && pairs.all(|(one, other)| Arc::ptr_eq(one, other))
}

/// The cell in which a reference is. One that is not in the world, or that is in no space, is in none.
fn cell_of(now: &impl Reads, id: FormId) -> Option<CellKey> {
    let position = now.store(POSITIONS).get(id)?;
    let space = space_of(now.forms(), now.store(SPACES), id)?;
    cell_at(space, *position)
}

/// Where a thing is, and its model. Nothing for one that is switched off or has no model. A way through counts too,
/// for whoever asks where light ends: what holds nobody is sorted out by whoever asks.
fn modelled(now: &impl Reads, id: FormId) -> Option<(Position, Arc<str>)> {
    let position = now.store(POSITIONS).get(id)?;
    if !is_enabled(now.store(DISABLED), id) {
        return None;
    }
    let model = ReferenceRow::row(id, position, now.forms()).model?;
    Some((*position, model))
}

/// The cell in which a place is.
pub fn cell_at(space: Space, position: Position) -> Option<CellKey> {
    let (space, room) = room_of(space);
    CellKey::at(space, room, position.xyz())
}

/// A space as the mover knows it: what places count in, and whether that is a room of its own.
pub const fn room_of(space: Space) -> (FormId, bool) {
    match space {
        Space::World(space) => (space, false),
        Space::Inside(cell) => (cell, true),
    }
}

/// Where a body stands that a tick can move. Nothing for one that is switched off, that is far from every player, or that is
/// in no space, where nothing could hold it.
pub fn moves_at(now: &impl Reads, near: &Near, body: FormId) -> Option<(Space, Position)> {
    let at = *now.store(POSITIONS).get(body)?;
    let space = space_of(now.forms(), now.store(SPACES), body)?;
    let moves = near.holds(space, at) && is_enabled(now.store(DISABLED), body);
    moves.then_some((space, at))
}

/// The cell at a place that is near a player.
pub const fn key_of(place: CellPlace) -> CellKey {
    let (space, grid) = match place {
        CellPlace::Grid(world, grid) => (world, Some(grid)),
        CellPlace::Room(cell) => (cell, None),
    };
    CellKey { space, grid }
}

/// What a reference is here. Things that can be carried are no solids: in the game they give way to whoever walks into
/// them, and nothing here moves them yet.
fn kind_of(forms: Forms<'_>, id: FormId) -> Option<Kind> {
    let base = find(forms, id)?.base;
    let kind = forms.record_kind(base)?;
    let is_one_of = |kinds: &[[u8; 4]]| kinds.iter().any(|one| FormKind::new(*one) == kind);
    if is_one_of(&[*b"NPC_", *b"CREA"]) {
        Some(Kind::Person)
    } else {
        (!is_one_of(&CARRIED)).then_some(Kind::Thing)
    }
}

/// Whether this is a door that is only a way through a wall: it leads to no other cell and has no lock.
///
/// Nothing opens such a door yet, so it would shut everybody out for ever. A door with a lock holds like any other thing,
/// and so does one that leads to another cell, because whoever uses that one is on the other side and never walks through.
fn is_way(forms: Forms<'_>, id: FormId) -> bool {
    let Some(form) = find(forms, id) else {
        return false;
    };
    let is_door = forms.record_kind(form.base) == Some(FormKind::new(*b"DOOR"));
    let is_locked = forms
        .get::<placed::Thing>(id)
        .is_some_and(|thing| thing.lock.is_some());
    is_door && form.door.is_none() && !is_locked
}

/// The ground of every cell that has some. Of two lands of one cell the one with the highest id counts, as in the rows.
fn lands(forms: Forms<'_>) -> BTreeMap<CellKey, Contents> {
    let lands = forms.ids_of::<LandForm>().filter_map(|id| {
        let land = forms.get::<LandForm>(id)?;
        let CellForm { space, grid } = *forms.get(land.cell?)?;
        let Space::World(space) = space else {
            return None;
        };
        let cell = CellKey {
            space,
            grid: Some(grid?),
        };
        let contents = Contents {
            land: Some(Arc::clone(land.ground.heights())),
            things: Arc::default(),
        };
        Some((cell, contents))
    });
    lands.collect()
}

/// The quaternion X, Y, Z, W of a turn that brings the three axes there. It is made of `+`, `-`, `×`, `÷` and `√`, which every
/// system rounds in the same way.
fn quaternion(axes: [[f32; 3]; 3]) -> [f32; 4] {
    let at = |row: usize, column: usize| f64::from(axes[column][row]);
    let [x, y, z] = [at(0, 0), at(1, 1), at(2, 2)];
    // Four times the square of each part. The largest one is never near zero, and the others follow from it.
    let squares = [
        1.0 + x - y - z,
        1.0 - x + y - z,
        1.0 - x - y + z,
        1.0 + x + y + z,
    ];
    let largest = (1..4).fold(0, |best, part| {
        if squares[part] > squares[best] {
            part
        } else {
            best
        }
    });
    let four = squares[largest].sqrt() * 2.0;
    let sum = |a, b| (at(a, b) + at(b, a)) / four;
    let difference = |a, b| (at(a, b) - at(b, a)) / four;
    let own = four / 4.0;
    let parts = match largest {
        0 => [own, sum(0, 1), sum(0, 2), difference(2, 1)],
        1 => [sum(0, 1), own, sum(1, 2), difference(0, 2)],
        2 => [sum(0, 2), sum(1, 2), own, difference(1, 0)],
        _ => [difference(2, 1), difference(0, 2), difference(1, 0), own],
    };
    #[allow(clippy::cast_possible_truncation, reason = "the nearest is wanted")]
    parts.map(|part| part as f32)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvdata_testkit::rng::Rng;
    use nvsim_physics::{Body, Motion, Wish, seconds_per_tick, step_body};
    use nvsim_testkit::{CellSpec, Plugins, id, inner_cells, placed};
    use nvsim_world::commands::{enable, turn};
    use nvsim_world::{Turn, WorldCommand};

    use super::*;
    use crate::made_models::{STATIC, blocks, file};
    use crate::testing::{lab, room, simulation};
    use crate::{Command, Simulation};

    /// Where this quaternion brings a point `v`: `v + 2w (q × v) + 2 q × (q × v)`.
    fn turned([x, y, z, w]: [f32; 4], point: [f32; 3]) -> [f32; 3] {
        let cross = |a: [f32; 3], b: [f32; 3]| {
            [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ]
        };
        let once = cross([x, y, z], point);
        let twice = cross([x, y, z], once);
        [0, 1, 2].map(|axis| point[axis] + 2.0 * (w * once[axis] + twice[axis]))
    }

    #[test]
    fn a_thing_is_turned_for_the_mover_as_the_world_turns_it() {
        let quarters = [0.0, 1.5, 3.1, -1.6, -3.0];
        let some = quarters.iter().flat_map(|x| quarters.map(|y| (*x, y)));
        for angles in some.flat_map(|(x, y)| quarters.map(|z| [x, y, z])) {
            let axes = Turn::new(angles).unwrap().axes();
            let turn = quaternion(axes);
            for (axis, there) in axes.into_iter().enumerate() {
                let mut own = [0.0; 3];
                own[axis] = 1.0;
                let far = |(a, b): (&f32, f32)| (a - b).abs();
                let off = there.iter().zip(turned(turn, own)).map(far);
                assert!(off.fold(0.0, f32::max) < 1e-6, "{angles:?}: {turn:?}");
            }
        }
        assert_eq!(quaternion(Turn::NONE.axes()), [0.0, 0.0, 0.0, 1.0]);
    }

    const CRATE: u32 = 7;
    const PERSON: u32 = 8;
    /// Something that can be carried.
    const COIN: u32 = 9;
    const THINGS: u32 = 12;

    fn game() -> Simulation {
        let kinds = [(b"STAT", CRATE), (b"NPC_", PERSON), (b"MISC", COIN)];
        let model = |record: RecordSpec| record.sub(b"MODL", b"crate.nif\0");
        let objects = kinds.map(|(kind, local)| model(RecordSpec::new(kind, local)));
        let things = (0..THINGS).map(|number| placed(0x10 + number, CRATE + number % 3, [0.0; 3]));
        let records: Vec<_> = objects.into_iter().chain(things).chain([room()]).collect();
        let crate_ = file(&blocks(&[([-5.0; 3], [5.0; 3])], STATIC), None);
        let game = simulation(&Plugins::new(&[("Base.esm", &[], &records)]));
        game.with_models(move |_| Ok(crate_.clone()))
    }

    #[test]
    fn a_thing_holds_a_body_as_high_as_its_size_says() {
        let crate_ = RecordSpec::new(b"STAT", CRATE).sub(b"MODL", b"crate.nif\0");
        let straight = |local: u32, east: f32, size: f32| {
            let data = [east, 0.0, 0.0, 0.0, 0.0, 0.0].map(f32::to_le_bytes);
            RecordSpec::new(b"REFR", local)
                .sub(b"NAME", &CRATE.to_le_bytes())
                .sub(b"XSCL", &size.to_le_bytes())
                .sub(b"DATA", &data.concat())
        };
        let things = vec![straight(0x10, 0.0, 1.0), straight(0x11, 100.0, 3.0)];
        let plugin = PluginFile::new()
            .group(GroupSpec::top(b"STAT").record(crate_))
            .group(inner_cells(vec![CellSpec::new(room(), things)]));
        let model = file(&blocks(&[([-5.0; 3], [5.0; 3])], STATIC), None);
        let game = simulation(&Plugins::from_files(&[("Base.esm", plugin)]));
        let game = game.with_models(move |_| Ok(model.clone()));
        let world = game.sim().world();
        game.ground.look(world);
        let cell = cell_at(Space::Inside(id(0, 0x80)), Position::new([0.0; 3]).unwrap()).unwrap();
        let solids = game.ground.around(world, cell);
        for (east, height) in [(0.0, 5.0), (100.0, 15.0)] {
            let mut body = Body {
                at: [east, 0.0, 40.0],
                motion: Motion::default(),
            };
            for _ in 0..60 {
                body = step_body(
                    body,
                    Wish::default(),
                    &Rules::default(),
                    seconds_per_tick(),
                    &solids,
                );
            }
            // The mover keeps a small gap to what is solid.
            assert!((body.at[2] - height).abs() < 0.2, "{east}: {body:?}");
        }
    }

    /// A solid thing: which one, where it stands and how it is turned.
    type Solid = (FormId, [f32; 3], [f32; 4]);

    /// What this ground says about the room: the solid things, and the people.
    fn there(ground: &Ground, game: &Simulation) -> (Vec<Solid>, Vec<FormId>) {
        let world = game.sim().world();
        ground.look(world);
        let cell = cell_at(Space::Inside(id(0, 0x80)), Position::new([0.0; 3]).unwrap()).unwrap();
        let things = ground.contents(world, cell).things;
        let things = things.iter().map(|it| (it.id, it.at, it.turn));
        (things.collect(), ground.people(world, cell))
    }

    #[test]
    fn who_is_where_is_kept_up_with_every_change_and_after_a_load() {
        let mut game = game();
        let mut rng = Rng::new(7);
        let mut any = |below: u32| rng.below(below);
        let (mut seq, mut sizes) = (0, BTreeSet::new());
        let save = game.save().unwrap();
        for round in 0..300 {
            for _ in 0..any(4) {
                let reference = id(0, 0x10 + any(THINGS));
                let number = f32::from(u8::try_from(any(200)).unwrap());
                let command: Command = match any(8) {
                    0..=2 => lab::made(id(0, CRATE + any(3)), [number, 0.0, 1.0]),
                    3 | 4 => {
                        let on = any(2) == 0;
                        WorldCommand::from(enable::Command { reference, on }).into()
                    }
                    5 => lab::moved(reference, [number; 3]),
                    _ => {
                        let to = [0.0, 0.0, number];
                        WorldCommand::from(turn::Command { reference, to }).into()
                    }
                };
                seq += 1;
                lab::send(&mut game, seq, command);
            }
            // Sometimes nobody looks for longer than the changes are remembered.
            let ticks = if any(50) == 0 { 90 } else { any(3) };
            game.sim_mut().run(ticks, |_| ());
            if round == 200 {
                game.load(save.clone()).unwrap();
                seq = 0;
            }
            let fresh = Ground {
                models: Arc::clone(game.ground.models()),
                ..Ground::of(game.sim().world().stores().forms())
            };
            let expected = there(&fresh, &game);
            assert_eq!(there(&game.ground, &game), expected, "round {round}");
            sizes.insert((expected.0.len() > 2, expected.1.len() > 2));
        }
        assert!(sizes.contains(&(true, true)) && sizes.contains(&(false, false)));
    }

    #[test]
    fn a_cell_in_which_nothing_changes_keeps_its_list() {
        let mut game = game();
        lab::send(&mut game, 1, lab::made(id(0, CRATE), [1.0; 3]));
        game.sim_mut().run(1, |_| ());
        let cell = cell_at(Space::Inside(id(0, 0x80)), Position::new([0.0; 3]).unwrap()).unwrap();
        let list = |game: &Simulation| {
            let world = game.sim().world();
            game.ground.look(world);
            game.ground.contents(world, cell).things
        };
        // Everything of the last tick is looked at once more.
        list(&game);
        game.sim_mut().run(1, |_| ());
        let first = list(&game);
        assert_eq!(first.len(), 1);
        game.sim_mut().run(1, |_| ());
        assert!(Arc::ptr_eq(&first, &list(&game)));
    }
}
