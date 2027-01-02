// SPDX-License-Identifier: GPL-3.0-only

//! What the plugins place in the world, which cells are near a player, which places are found, and what is behind a
//! door.

pub use nvsim_world::{WorldCommand as Command, WorldEvent as Event};

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::stores::players::PLAYERS;
use nvsim_actors::stores::wishes::{WISHES, ask};
use nvsim_actors::{ActorValue, Look, People, Used, Wish};
use nvsim_actors::forms::person::opens_doors;
use nvsim_ai::forms::placed::Thing;
use nvsim_ai::turned;
use nvsim_core::{Access, Change, Refusal, SimSystem, SystemId};
use nvsim_items::count_of;
use nvsim_physics::CellKey;
use nvsim_world::forms::reference;
use nvsim_world::stores::attended::ATTENDED;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::doors::{
    DOORS, DoorsSection, IN_THE_WAY, InTheWay, Leaf, State, close, set_open,
};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, behind, send_reference, space_of};
use nvsim_world::{Around, Attend, Body, Discover, WorldSection};

use crate::Parts;
use crate::ground::{Ground, Looks, is_open, key_of};
use crate::parts::{Kept, Phase};
use crate::reads::Reads;

/// Where the players are, which `nvsim-world` does not know itself.
struct Players;

impl Around<crate::Event> for Players {
    fn access(&self, access: Access) -> Access {
        access.reads(PLAYERS).reads(POSITIONS).reads(SPACES)
    }

    fn players(&self, change: &Change<'_, crate::Event>) -> Vec<Body> {
        let (forms, spaces) = (change.forms(), change.read(SPACES));
        let positions = change.read(POSITIONS);
        let characters = change.read(PLAYERS).iter();
        let played = characters.filter(|(_, character)| character.player().is_some());
        let bodies = played.filter_map(|(id, _)| {
            let space = space_of(forms, spaces, id)?;
            let at = *positions.get(id)?;
            Some(Body { id, space, at })
        });
        bodies.collect()
    }
}

/// Whether somebody lives, as the domains of this crate ask it: a rule says who is dead when the last of their health
/// goes. Who has no health that anybody can read is nobody who holds a door, as [`nvsim_ai`] takes them too.
fn lives(change: &Change<'_, crate::Event>, id: FormId) -> bool {
    People::during(change)
        .now(id, ActorValue::HEALTH)
        .is_ok_and(|health| health > 0.0)
}

/// Whether the record of somebody says that they open doors: a creature whose base record has the mark 0x400000 cannot,
/// `[documented]` as claim C8 of `specs/world/doors-in-place.md`. Who is a person opens them, and so does a creature
/// whose record is not there, for want of a page that says the other thing of such a one.
fn opens_their_doors(forms: nvsim_core::Forms<'_>, person: FormId) -> bool {
    reference::find(forms, person).is_some_and(|form| opens_doors(forms, form.base))
}

/// A player uses a door. One that leads to another cell works as it did: in this moment they are on the other side,
/// turned as the door says, and stand there. One that only closes a wall opens and closes again instead.
///
/// The lock is asked first, but only of a door that is shut: opening it asks for the key or the ownership, and shutting
/// it asks for nothing. Who has the key passes, and so does the owner, and the door stays locked behind them: nobody
/// reads yet whether a lock of the original is open after that.
fn pass(change: &mut Change<'_, crate::Event>, used: Used) -> Result<(), Refusal> {
    let Used { body, thing, .. } = used;
    let forms = change.forms();
    let lock = forms.get::<Thing>(thing).and_then(|it| it.lock.as_deref());
    let base = reference::find(forms, body).map(|body| body.base);
    let opens = lock.is_none_or(|lock| {
        let has = |key| count_of(change, body, key).is_some_and(|count| count > 0);
        base.is_some_and(|base| lock.opens_for(base, has))
    });
    // A door that is open — one that play or its plugin has open — is shut by whoever uses it, without a key.
    if !is_open(change, thing) && !opens {
        let reason = format!("{thing} is locked");
        return Err(Refusal::Impossible { reason });
    }
    if reference::find(forms, thing).is_some_and(|form| form.door.is_some()) {
        let way = behind(change, thing).ok_or_else(|| used.useless())?;
        send_reference(change, body, way.space, way.at)?;
        // The look of a body is with its wish. No turn of a door is up or down.
        let around = way.at.turn.map_or(0, |[_, _, z]| turned(z));
        return ask(change, body, Wish::stand(Look::level(around)));
    }
    // A door that only closes a wall turns over: open when it is closed, and closed when it is open. It closes when
    // `world.doors` finds nobody in its way, in this tick when there is nobody. That a player opens and closes it by hand is a `[hypothesis]`: claim C3 of
    // `specs/world/doors-in-place.md`.
    let open = !is_open(change, thing);
    set_open(change, thing, open).map(|_| ())
}

/// Closes the doors that wait for a free way, and opens the ones that a person may open who walks at them. It runs after
/// the mover, so it sees where everybody is now, and it rests with the world.
///
/// A person opens a door that only closes a wall when it is closed, has no lock, he is near it, and he walks towards it.
/// That he may open one with a key or as its owner is not read yet: claim C4 of `specs/world/doors-in-place.md`. Players
/// open their doors by hand, in [`pass`], and nobody closes a door behind himself, for want of a page that says so. That
/// people open the doors on their route at all is a `[hypothesis]`: claim C6 there.
#[derive(Debug)]
pub(crate) struct Doors {
    pub(crate) ground: Arc<Ground>,
}

impl Doors {
    const ID: SystemId = SystemId("world.doors");
}

impl SimSystem<crate::Event> for Doors {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        // After the mover and the fall, which read the doors and write the positions too: what they read of a door is
        // the state of the tick before, and what this system puts into it holds from the next one.
        People::reads(
            Ground::reads(Access::new())
                .reads(ATTENDED)
                .reads(PLAYERS)
                .reads(WISHES),
        )
        .writes(DOORS)
            .after(SystemId("physics.move"))
            .after(SystemId("physics.fall"))
    }

    fn run(&self, change: &mut Change<'_, crate::Event>) {
        // The leaves that this step has worked out, so that it works out each one once.
        let mut leaves = Leaves::new();
        self.closes_what_waits(change, &mut leaves);
        self.opens_for_people(change, &mut leaves);
    }
}

/// The leaf of every door that has been asked for in one step.
type Leaves = BTreeMap<FormId, Option<Leaf>>;

impl Doors {
    /// The leaf of a door: from `leaves`, or worked out and put there.
    fn leaf(
        &self,
        change: &Change<'_, crate::Event>,
        door: FormId,
        leaves: &mut Leaves,
    ) -> Option<Leaf> {
        *leaves
            .entry(door)
            .or_insert_with(|| self.ground.leaf(change, door))
    }

    /// Closes every door that waits for a free way and whose way is free now, with one event for each. It asks only the
    /// people of the cells around the door, and only those who live: who is dead or switched off does not hold a door,
    /// so a corpse in a doorway holds it no longer than one tick.
    fn closes_what_waits(&self, change: &mut Change<'_, crate::Event>, leaves: &mut Leaves) {
        self.ground.look(change);
        let waiting: Vec<FormId> = change
            .read(DOORS)
            .iter()
            .filter(|(_, state)| **state == State::Closing)
            .map(|(id, _)| id)
            .collect();
        for door in waiting {
            let Some(cell) = self.ground.cell_of(door) else {
                continue;
            };
            let people: Vec<FormId> = self
                .ground
                .people_around(change, cell)
                .into_iter()
                .filter(|id| lives(change, *id))
                .collect();
            let leaf = self.leaf(change, door, leaves);
            let who = InTheWay {
                people: &people,
                leaf,
            };
            let _ = close(change, door, &who);
        }
    }

    /// Opens every door in place that a person who lives may open and walks at, with one event for each that changed.
    ///
    /// First it finds who walks, which copies and computes nothing for a cell in which nobody does. The doors come from
    /// the cells around the walker, so one that stands just across the border of a cell opens too, and the index of the
    /// ground keeps them as a small set of each cell: a question costs as much as there are doors near, not as much as
    /// there are things.
    fn opens_for_people(&self, change: &mut Change<'_, crate::Event>, leaves: &mut Leaves) {
        self.ground.look(change);
        let mut walkers = Vec::new();
        for (_, place) in change.read(ATTENDED).iter() {
            let cell = key_of(*place);
            self.ground.for_people(change, cell, |person| {
                walkers.extend(walker(change, person).map(|walker| (cell, walker)));
            });
        }
        let mut near: Option<(CellKey, Vec<FormId>)> = None;
        for (cell, walker) in walkers {
            if near.as_ref().is_none_or(|(of, _)| *of != cell) {
                near = Some((cell, self.ground.ways_around(cell)));
            }
            let doors = near.iter().flat_map(|(_, ways)| ways.iter().copied());
            let opens: Vec<FormId> = doors
                .filter(|door| self.walks_at(change, walker, *door, leaves))
                .collect();
            for door in opens {
                let _ = set_open(change, door, true);
            }
        }
    }

    /// Whether this walker is near a door that he may open and that is closed, and walks towards it. The cheap questions
    /// come first: the leaf of a door is asked only when where it stands is not too far away.
    fn walks_at(
        &self,
        change: &Change<'_, crate::Event>,
        walker: Walker,
        door: FormId,
        leaves: &mut Leaves,
    ) -> bool {
        // One comparison of this walker with this door, counted for a test.
        self.ground.compared();
        let Walker { at, towards } = walker;
        let Some(door_at) = change.read(POSITIONS).get(door).map(|at| at.xyz()) else {
            return false;
        };
        // How far the leaf reaches follows from the model and the size of this door, so that a walker at the far end
        // of a large one opens it, as one who stands there holds it open. Without a model the leaf is the place
        // itself, which reaches no farther across the ground.
        let far = IN_THE_WAY + self.ground.leaf_reaches(change, door).unwrap_or(0.0);
        if (door_at[0] - at[0]).abs() > far || (door_at[1] - at[1]).abs() > far {
            return false;
        }
        if is_open(change, door) {
            return false;
        }
        // A locked one stays an obstacle: who has a key is not read yet.
        let unlocked = change
            .forms()
            .get::<Thing>(door)
            .is_some_and(|thing| thing.lock.is_none());
        if !unlocked || !is_enabled(change.read(DISABLED), door) {
            return false;
        }
        let leaf = self.leaf(change, door, leaves);
        is_walked_at(at, towards, leaf.unwrap_or_else(|| Leaf::of_place(door_at)))
    }
}

/// Somebody who walks and who opens doors: where he is, and the way he goes over the ground.
#[derive(Debug, Clone, Copy)]
struct Walker {
    at: [f32; 3],
    towards: [f32; 2],
}

/// This person as one who walks at doors. Nothing for a player, who opens his doors by hand, for who stands, for who
/// is dead or whose health nobody can read, and for a creature whose base record has the mark that it cannot open
/// doors: claim C8 of `specs/world/doors-in-place.md`.
fn walker(change: &Change<'_, crate::Event>, person: FormId) -> Option<Walker> {
    if change.read(PLAYERS).get(person).is_some() {
        return None;
    }
    let wish = change.read(WISHES).get(person)?.in_tick(change.now());
    if wish.walk.share == 0 {
        return None;
    }
    let at = change.read(POSITIONS).get(person)?.xyz();
    let towards = wish.over_ground();
    // Who is dead, or whose health nobody can read, keeps his wish to walk, but he opens no door, as
    // `closes_what_waits` holds no door for him.
    if !lives(change, person) {
        return None;
    }
    opens_their_doors(change.forms(), person).then_some(Walker { at, towards })
}

/// Whether somebody at `at` who goes `towards` is near this leaf, as [`Leaf::near`] says, and walks at it: towards its
/// nearest point and not towards where the door stands.
fn is_walked_at(at: [f32; 3], towards: [f32; 2], leaf: Leaf) -> bool {
    let Some(on) = leaf.near(at) else {
        return false;
    };
    let mut to = [on[0] - at[0], on[1] - at[1]];
    // Inside the box around a door that stands aslant there is no nearest point to walk to: its middle counts then.
    if to == [0.0, 0.0] {
        to = [0, 1].map(|axis| leaf.low[axis] + (leaf.high[axis] - leaf.low[axis]) * 0.5 - at[axis]);
    }
    to[0] * towards[0] + to[1] * towards[1] > 0.0
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_world::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_world::stores::register);
    parts.systems_from.push((Phase::Near, |given| {
        Some(Box::new(Attend::new(Players, given.forms)))
    }));
    parts.systems_from.push((Phase::Near, |given| {
        Some(Box::new(Discover::new(Players, given.forms)))
    }));
    parts.systems_from.push((Phase::End, |given| {
        Some(Box::new(Looks(Arc::clone(given.ground))))
    }));
    // After the mover, which `physics` hands over before this domain does.
    parts.systems_from.push((Phase::Moves, |given| {
        Some(Box::new(Doors {
            ground: Arc::clone(given.ground),
        }))
    }));
    parts.used_as([*b"DOOR"], pass);
    parts.sections.push(Kept::of::<WorldSection>());
    parts.sections.push(Kept::of::<DoorsSection>());
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
    use nvsim_actors::stores::values::{ValueChange, change_value};
    use nvsim_actors::stores::wishes::Asked;
    use nvsim_actors::{Walk, Wish};
    use nvsim_core::{EventLog, EventSeq, Origin, Overrides, Start, Tick};
    use nvsim_testkit::records::healthy;
    use nvsim_testkit::{CellSpec, Plugins, cell, inner_cells, placed};
    use nvsim_world::CellPlace;

    use crate::made_models::{Corners, STATIC, blocks, drawn, file};
    use crate::simulation::first_stores;

    use crate::Simulation;
    use crate::testing::{setup, simulation};

    /// Several domains read a placed record, so each of them has to refuse the same ones in the same words.
    #[test]
    fn a_placed_record_that_is_wrong_is_told_once() {
        let bare = |kind: &[u8; 4], local| RecordSpec::new(kind, local);
        let named =
            |kind: &[u8; 4], local, base: u8| bare(kind, local).sub(b"NAME", &[base, 0, 0, 0]);
        let odd = |kind: &[u8; 4], local| {
            let mut record = placed(local, 7, [f32::NAN, 0.0, 0.0]);
            record.sig = *kind;
            record
        };
        let records = [
            bare(b"REFR", 0x10),
            named(b"REFR", 0x11, 0),
            named(b"REFR", 0x12, 7),
            named(b"REFR", 0x13, 7).sub(b"DATA", &[0; 5]),
            odd(b"REFR", 0x14),
            bare(b"ACHR", 0x20),
            named(b"ACHR", 0x21, 0),
            // Whoever is nowhere is no fault.
            named(b"ACHR", 0x22, 7),
            named(b"ACRE", 0x23, 7).sub(b"DATA", &[0; 5]),
            odd(b"ACRE", 0x24),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let started = Simulation::start(setup(&plugins), |plugin| plugins.open(plugin));
        let (_, problems) = started.unwrap();
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        let told = |local: u32, how: &str| {
            let named = format!(" Base.esm:{local:06X} is left out{how}: ");
            problems.iter().filter(|line| line.contains(&named)).count()
        };
        let whole = [0x10, 0x11, 0x12, 0x13, 0x14, 0x20, 0x21].map(|local| told(local, ""));
        // Who somebody is can still be read when the place is wrong.
        let in_part = [0x23, 0x24].map(|local| told(local, " in part"));
        assert_eq!((whole, in_part), ([1; 7], [1; 2]), "{problems:#?}");
        assert_eq!(problems.len(), 9, "{problems:#?}");
    }

    /// A creature or a person in the world, placed on this base record.
    fn somebody(kind: [u8; 4], local: u32, base: u32) -> RecordSpec {
        let place = [[0.0; 3], [0.0; 3]]
            .concat()
            .into_iter()
            .map(f32::to_le_bytes)
            .collect::<Vec<_>>()
            .concat();
        RecordSpec::new(&kind, local)
            .sub(b"NAME", &base.to_le_bytes())
            .sub(b"DATA", &place)
    }

    /// The record of a creature with these marks of its configuration.
    fn creature(local: u32, marks: u32) -> RecordSpec {
        let mut bytes = marks.to_le_bytes().to_vec();
        bytes.extend([0; 20]);
        RecordSpec::new(b"CREA", local).sub(b"ACBS", &bytes)
    }

    #[test]
    fn a_creature_with_the_mark_that_it_cannot_open_doors_opens_none() {
        let records = [
            somebody(*b"ACRE", 0x30, 7),
            somebody(*b"ACRE", 0x31, 8),
            somebody(*b"ACHR", 0x32, 9),
            creature(7, 0x0040_0000),
            creature(8, 0),
            RecordSpec::new(b"NPC_", 9),
        ];
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
        let game = simulation(&plugins);
        let forms = game.sim().world().stores().forms();
        // The creature with the mark opens no door, claim C8 of `specs/world/doors-in-place.md`.
        assert!(!opens_their_doors(forms, nvsim_testkit::id(0, 0x30)));
        assert!(opens_their_doors(forms, nvsim_testkit::id(0, 0x31)));
        assert!(opens_their_doors(forms, nvsim_testkit::id(0, 0x32)));
    }

    const WIDE: Leaf = Leaf {
        low: [-128.0, -3.0, 0.0],
        high: [128.0, 3.0, 130.0],
    };

    #[test]
    fn who_walks_at_a_door_walks_towards_the_nearest_point_of_its_leaf() {
        // Beyond where the door stands, going on away from it along the leaf, and towards the leaf.
        let (at, towards) = ([100.0, -40.0, 0.0], [0.7, 0.7]);
        assert!(is_walked_at(at, towards, WIDE));
        // Without a model the door is where it stands, and that is too far.
        assert!(!is_walked_at(at, towards, Leaf::of_place([0.0; 3])));
        // Away from the leaf is not towards it.
        assert!(!is_walked_at(at, [0.7, -0.7], WIDE));
        // Nobody of the floor above or below, with a model and without one.
        for leaf in [WIDE, Leaf::of_place([0.0; 3])] {
            for up in [200.0, -200.0] {
                assert!(!is_walked_at([0.0, -40.0, up], [0.0, 1.0], leaf));
            }
        }
        // Inside the box around a door that stands aslant, its middle counts.
        let aslant = Leaf {
            low: [-90.0, -90.0, 0.0],
            high: [90.0, 90.0, 130.0],
        };
        assert!(is_walked_at([30.0, -30.0, 0.0], [-0.7, 0.7], aslant));
    }

    /// One tick of the system of the doors, with so many people at `at` who stand or walk, and so many closed doors at
    /// the origin. Gives how many doors and people it looked at, how often it asked for a leaf, and how many doors are
    /// open then.
    fn one_tick(at: [f32; 3], walks: Option<u16>, people: u32, doors: u32) -> (u64, u64, usize) {
        let place = [at, [0.0; 3]]
            .concat()
            .into_iter()
            .map(f32::to_le_bytes)
            .collect::<Vec<_>>()
            .concat();
        let mut records: Vec<_> = (0..doors)
            .map(|door| placed(0x100 + door, 7, [0.0; 3]))
            .collect();
        records.extend((0..people).map(|person| {
            RecordSpec::new(b"ACHR", 0x200 + person)
                .sub(b"NAME", &8u32.to_le_bytes())
                .sub(b"DATA", &place)
        }));
        let room = CellSpec::new(cell(0x10, None), records);
        let mut file = PluginFile::new().group(inner_cells(vec![room]));
        for object in [
            RecordSpec::new(b"DOOR", 7),
            healthy(RecordSpec::new(b"NPC_", 8), 50),
        ] {
            file = file.record(object);
        }
        let plugins = Plugins::from_files(&[("Base.esm", file)]);
        let game = simulation(&plugins);
        let domains: [fn(&mut Start<'_>); 3] = [
            nvsim_time::stores::register,
            nvsim_world::stores::register,
            nvsim_actors::stores::register,
        ];
        let mut stores = first_stores(game.plugins(), &Overrides::default(), &domains).unwrap();
        let mut events = EventLog::<crate::Event>::new(64, EventSeq(0));
        let origin = Origin::System(SystemId("a test"));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), origin);
        let doors: Vec<_> = (0..doors)
            .map(|door| nvsim_testkit::id(0, 0x100 + door))
            .collect();
        for door in &doors {
            change.write(DOORS).insert(*door, State::Closed);
        }
        for person in (0..people).map(|person| nvsim_testkit::id(0, 0x200 + person)) {
            let space = space_of(change.forms(), change.read(SPACES), person).unwrap();
            let position = *change.read(POSITIONS).get(person).unwrap();
            let place = CellPlace::at(space, position).unwrap();
            change.write(ATTENDED).insert(FormId::MAX, place);
            change.write(WISHES).insert(person, Asked::default());
            let walk = Walk {
                direction: 0,
                share: walks.map_or(0, |_| 255),
            };
            let wish = Wish {
                walk,
                look: Look::level(walks.unwrap_or(0)),
                jump: false,
            };
            ask(&mut change, person, wish).unwrap();
        }
        // Everybody stands in one room, which is one cell.
        let ground = Arc::clone(&game.ground);
        ground.forget_door_looks();
        Doors {
            ground: Arc::clone(&ground),
        }
        .run(&mut change);
        let open = doors.iter().filter(|door| is_open(&change, **door)).count();
        (ground.door_looks(), ground.leaf_looks(), open)
    }

    const NORTH: Option<u16> = Some(0);
    const SOUTH: Option<u16> = Some(32_768);

    #[test]
    fn where_nobody_walks_no_door_is_looked_at_and_a_far_door_has_no_leaf_asked() {
        assert_eq!(one_tick([0.0, -40.0, 0.0], None, 3, 4), (0, 0, 0));
        assert_eq!(one_tick([0.0, -3000.0, 0.0], NORTH, 1, 1), (1, 0, 0));
        assert_eq!(one_tick([0.0, -40.0, 0.0], NORTH, 1, 1), (1, 1, 1));
    }

    #[test]
    fn the_leaf_of_a_door_is_worked_out_once_in_a_step_however_many_walk_past() {
        // They walk away, so nobody opens a door and every one of them is asked about every door.
        for (people, doors) in [(1, 1), (5, 1), (1, 4), (5, 4)] {
            let (looked, leaves, open) = one_tick([0.0, -40.0, 0.0], SOUTH, people, doors);
            assert_eq!(
                (looked, leaves, open),
                (u64::from(doors), u64::from(doors), 0),
                "{people} people, {doors} doors"
            );
        }
    }

    /// The tick of the system of the doors in which the one person who walks at the one door dies. The door starts in
    /// `state` and is told to close in the tick when `shall_close` says so. Gives the state of the door after the tick
    /// and how many events of the world the two ticks said.
    fn one_dies_in_his_tick(state: State, shall_close: bool) -> (State, usize) {
        let place = [[0.0, -40.0, 0.0], [0.0; 3]]
            .concat()
            .into_iter()
            .map(f32::to_le_bytes)
            .collect::<Vec<_>>()
            .concat();
        let records = vec![
            placed(0x100, 7, [0.0; 3]),
            RecordSpec::new(b"ACHR", 0x200)
                .sub(b"NAME", &8u32.to_le_bytes())
                .sub(b"DATA", &place),
        ];
        let room = CellSpec::new(cell(0x10, None), records);
        let mut plugin = PluginFile::new().group(inner_cells(vec![room]));
        for object in [
            RecordSpec::new(b"DOOR", 7),
            healthy(RecordSpec::new(b"NPC_", 8), 50),
        ] {
            plugin = plugin.record(object);
        }
        let plugins = Plugins::from_files(&[("Base.esm", plugin)]);
        let game = simulation(&plugins);
        let domains: [fn(&mut Start<'_>); 3] = [
            nvsim_time::stores::register,
            nvsim_world::stores::register,
            nvsim_actors::stores::register,
        ];
        let mut stores = first_stores(game.plugins(), &Overrides::default(), &domains).unwrap();
        let mut events = EventLog::<crate::Event>::new(64, EventSeq(0));
        let (door, person) = (nvsim_testkit::id(0, 0x100), nvsim_testkit::id(0, 0x200));
        // The first tick: the door is put into its state, and he is asked to walk north at it.
        {
            let origin = Origin::System(SystemId("a test"));
            let mut change = Change::new(&mut stores, &mut events, Tick(1), origin);
            change.write(DOORS).insert(door, state);
            let space = space_of(change.forms(), change.read(SPACES), person).unwrap();
            let position = *change.read(POSITIONS).get(person).unwrap();
            let place = CellPlace::at(space, position).unwrap();
            change.write(ATTENDED).insert(FormId::MAX, place);
            change.write(WISHES).insert(person, Asked::default());
            let wish = Wish {
                walk: Walk {
                    direction: 0,
                    share: 255,
                },
                look: Look::level(0),
                jump: false,
            };
            ask(&mut change, person, wish).unwrap();
        }
        // The second tick: he dies in it, the door is told to close when it shall, and the system runs. His wish from
        // the first tick still holds, for a wish holds for thirty ticks.
        let origin = Origin::System(SystemId("a test"));
        let mut change = Change::new(&mut stores, &mut events, Tick(2), origin);
        change_value(
            &mut change,
            person,
            ActorValue::HEALTH,
            ValueChange::Force(0.0),
            None,
        )
        .unwrap();
        if shall_close {
            set_open(&mut change, door, false).unwrap();
        }
        Doors {
            ground: Arc::clone(&game.ground),
        }
        .run(&mut change);
        let state = change.read(DOORS).get(door).copied().unwrap();
        let said = events
            .since(EventSeq(0))
            .unwrap()
            .filter(|said| said.event.name() == "world")
            .count();
        (state, said)
    }

    #[test]
    fn one_who_dies_in_the_tick_he_walks_at_a_door_opens_it_not_and_holds_it_not() {
        // A closed door stays closed, and says nothing.
        assert_eq!(
            one_dies_in_his_tick(State::Closed, false),
            (State::Closed, 0)
        );
        // An open one that is told to close closes with exactly one event and stays closed.
        assert_eq!(
            one_dies_in_his_tick(State::Open, true),
            (State::Closed, 1)
        );
    }

    /// One tick of the system of the doors with one large door and one person at the far end of its leaf, 1650 from
    /// where the door stands. The door starts in `state` and is told to close in the tick when `shall_close` says so;
    /// the person walks west towards the leaf when `walks` says so. Gives the state of the door after the tick and how
    /// many events of the world it said.
    fn at_the_far_end(state: State, shall_close: bool, walks: bool) -> (State, usize) {
        // The model is 200 wide and the size is 16, so the leaf reaches 1600 to each side of where the door stands.
        let box_: Corners = ([-100.0, -3.0, 0.0], [100.0, 3.0, 130.0]);
        let made = file(&blocks(&[box_], STATIC), Some(&drawn(box_)));
        let place = [[1650.0, 0.0, 0.0], [0.0; 3]]
            .concat()
            .into_iter()
            .map(f32::to_le_bytes)
            .collect::<Vec<_>>()
            .concat();
        // The door stands upright and is not turned, so that its leaf reaches along the axes.
        let upright = [[0.0; 3], [0.0; 3]]
            .concat()
            .into_iter()
            .map(f32::to_le_bytes)
            .collect::<Vec<_>>()
            .concat();
        let records = vec![
            RecordSpec::new(b"REFR", 0x100)
                .sub(b"NAME", &7u32.to_le_bytes())
                .sub(b"XSCL", &16.0f32.to_le_bytes())
                .sub(b"DATA", &upright),
            RecordSpec::new(b"ACHR", 0x200)
                .sub(b"NAME", &8u32.to_le_bytes())
                .sub(b"DATA", &place),
        ];
        let room = CellSpec::new(cell(0x10, None), records);
        let mut plugin = PluginFile::new().group(inner_cells(vec![room]));
        for object in [
            RecordSpec::new(b"DOOR", 7).sub(b"MODL", b"wide.nif\0"),
            healthy(RecordSpec::new(b"NPC_", 8), 50),
        ] {
            plugin = plugin.record(object);
        }
        let plugins = Plugins::from_files(&[("Base.esm", plugin)]);
        let game = simulation(&plugins).with_models(move |_| Ok(made.clone()));
        let domains: [fn(&mut Start<'_>); 3] = [
            nvsim_time::stores::register,
            nvsim_world::stores::register,
            nvsim_actors::stores::register,
        ];
        let mut stores = first_stores(game.plugins(), &Overrides::default(), &domains).unwrap();
        let mut events = EventLog::<crate::Event>::new(64, EventSeq(0));
        let origin = Origin::System(SystemId("a test"));
        let mut change = Change::new(&mut stores, &mut events, Tick(1), origin);
        let (door, person) = (nvsim_testkit::id(0, 0x100), nvsim_testkit::id(0, 0x200));
        change.write(DOORS).insert(door, state);
        let space = space_of(change.forms(), change.read(SPACES), person).unwrap();
        let position = *change.read(POSITIONS).get(person).unwrap();
        let place = CellPlace::at(space, position).unwrap();
        change.write(ATTENDED).insert(FormId::MAX, place);
        if walks {
            change.write(WISHES).insert(person, Asked::default());
            let wish = Wish {
                walk: Walk {
                    direction: 0,
                    share: 255,
                },
                look: Look::level(49_152),
                jump: false,
            };
            ask(&mut change, person, wish).unwrap();
        }
        if shall_close {
            set_open(&mut change, door, false).unwrap();
        }
        Doors {
            ground: Arc::clone(&game.ground),
        }
        .run(&mut change);
        let state = change.read(DOORS).get(door).copied().unwrap();
        let said = events
            .since(EventSeq(0))
            .unwrap()
            .filter(|said| said.event.name() == "world")
            .count();
        (state, said)
    }

    #[test]
    fn one_at_the_far_end_of_a_large_door_holds_it_and_one_who_walks_there_opens_it() {
        // One who stands at the far end holds the door that is told to close, and it says nothing.
        assert_eq!(
            at_the_far_end(State::Open, true, false),
            (State::Closing, 0)
        );
        // One who walks at the far end opens the closed door, with one event.
        assert_eq!(at_the_far_end(State::Closed, false, true), (State::Open, 1));
    }
}
