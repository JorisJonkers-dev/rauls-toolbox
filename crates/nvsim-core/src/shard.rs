// SPDX-License-Identifier: GPL-3.0-only

//! The state in pieces that two machines can compare and hand over one at a time.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_save::{
    Damage, Part, SaveError, SaveFile, SaveHeader, SaveSection, SectionId, SectionReader,
    SectionWriter, SessionKeys,
};

use crate::event::Origin;
use crate::hash::{HashState, Precision, StateHash};
use crate::ids::{PeerId, StoreId, SystemId, Tick};
use crate::store::StoreKey;
use crate::stores::Stores;

/// Where a part of a store belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// Nowhere: the store is one piece.
    Whole,
    /// A square of the ground, by its place in both directions.
    Cell {
        /// Along the first axis.
        x: i32,
        /// Along the second axis.
        y: i32,
    },
    /// A player, whose things these are.
    Player(PeerId),
}

/// The name of a shard: a store, and which part of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShardId {
    /// The store.
    pub store: StoreId,
    /// The part.
    pub place: Place,
}

impl ShardId {
    /// The forms that were made in play, the numbers that are left for more, and the forms that play changed. They are
    /// in no store. They are compared like a shard, and only a copy of the whole state repairs them.
    pub const FORMS: Self = Self::whole(StoreId("core.forms"));

    /// A store as one piece.
    #[must_use]
    pub const fn whole(store: StoreId) -> Self {
        let place = Place::Whole;
        Self { store, place }
    }
}

impl fmt::Display for ShardId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.store.fmt(f)?;
        match self.place {
            Place::Whole => Ok(()),
            Place::Cell { x, y } => write!(f, " in the cell {x}, {y}"),
            Place::Player(peer) => write!(f, " of player {}", peer.0),
        }
    }
}

/// How a store is cut into shards, and how one of its values is written for another machine.
///
/// Whoever joins machines implements it on a type of its own and hands that to [`ShardMap::with`], so a domain does not
/// know that its state is compared. A store without it is one shard, which is compared and cannot be taken alone.
pub trait Sharding: 'static {
    /// The values of the store.
    type Value: HashState + Clone + PartialEq + Send + Sync + 'static;
    /// The store.
    const STORE: StoreKey<Self::Value>;
    /// The name of the store in a [`ShardSnapshot`].
    const SECTION: SectionId;

    /// Where a value belongs. It follows from the form and the value alone, so that both machines say the same.
    fn place(id: FormId, value: &Self::Value) -> Place;

    /// Writes a value, bit for bit.
    ///
    /// # Errors
    ///
    /// Returns the first error of `out`.
    fn write(
        value: &Self::Value,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError>;

    /// Reads what [`Sharding::write`] wrote.
    ///
    /// # Errors
    ///
    /// Returns the first error of `input`, and [`SectionReader::wrong`] for a value that cannot be.
    fn read(
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self::Value, SaveError>;
}

/// The hash of every shard after one tick, with [`Precision::Rounded`]: a difference in the last bit is none.
///
/// A shard without a value has no hash. Two machines that agree have the same shards.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShardHashes(BTreeMap<ShardId, Sha256>);

impl ShardHashes {
    /// Every shard with its hash, in order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (ShardId, &Sha256)> {
        self.0.iter().map(|(id, hash)| (*id, hash))
    }

    /// The shards that only one of the two has, or that differ.
    #[must_use]
    pub fn differing(&self, other: &Self) -> BTreeSet<ShardId> {
        let all = self.0.keys().chain(other.0.keys()).copied();
        all.filter(|id| self.0.get(id) != other.0.get(id)).collect()
    }

    /// One digest of them all.
    #[must_use]
    pub fn digest(&self) -> Sha256 {
        let mut hash = StateHash::new(Precision::Exact);
        hash.len(self.0.len());
        for (id, digest) in &self.0 {
            hash.put(id.store.0);
            put_place(id.place, &mut hash);
            hash.put(digest.as_bytes().as_slice());
        }
        hash.finish()
    }
}

impl FromIterator<(ShardId, Sha256)> for ShardHashes {
    fn from_iter<I: IntoIterator<Item = (ShardId, Sha256)>>(shards: I) -> Self {
        Self(shards.into_iter().collect())
    }
}

fn put_place(place: Place, hash: &mut StateHash) {
    match place {
        Place::Whole => hash.put(&0_u8),
        Place::Cell { x, y } => {
            hash.put(&1_u8);
            hash.put(&x);
            hash.put(&y);
        }
        Place::Player(peer) => {
            hash.put(&2_u8);
            hash.put(&peer.0);
        }
    }
}

/// Some shards as they were at the end of one tick, for another machine.
///
/// It has the form of a save with a section for each store, so its bytes are checked in the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardSnapshot(SaveFile);

impl ShardSnapshot {
    /// The tick.
    #[must_use]
    pub const fn tick(&self) -> Tick {
        Tick(self.0.header.tick)
    }

    /// Its bytes.
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::to_bytes`].
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        self.0.to_bytes()
    }

    /// Reads what [`ShardSnapshot::to_bytes`] gave. The values are looked at in [`SimLoop::repair`](crate::SimLoop::repair).
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::read`].
    pub fn read(bytes: &[u8]) -> Result<Self, SaveError> {
        SaveFile::read(bytes).map(Self)
    }
}

/// What a repair wrote.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RepairReport {
    /// How many values were not as they should be, or were missing.
    pub written: usize,
    /// How many values had to go.
    pub removed: usize,
}

/// How the stores of a world are cut into shards.
///
/// It exists so that one machine can find out what differs from another and put just that right. Every store counts, also
/// one that nobody has cut.
#[derive(Debug, Default)]
pub struct ShardMap {
    cuts: BTreeMap<StoreId, Cut>,
}

/// Writes the values that were read from a snapshot into their store, as changes of a tick.
type Set = Box<dyn FnOnce(&mut Stores, Tick) -> RepairReport>;

/// What is done with a store that is cut, without knowing its type.
#[derive(Debug)]
struct Cut {
    section: SectionId,
    hashes: fn(&Stores, &mut ShardHashes),
    take: fn(&Stores, &BTreeSet<Place>, &SessionKeys<'_>, &mut SaveFile) -> Result<(), SaveError>,
    read: fn(&SaveFile, &SessionKeys<'_>) -> Result<Option<Set>, SaveError>,
}

impl ShardMap {
    /// No store is cut.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Cuts the store of `S`.
    ///
    /// # Panics
    ///
    /// Panics when that store or its section is cut already, which is a fault in the code.
    #[must_use]
    pub fn with<S: Sharding>(mut self) -> Self {
        let store = S::STORE.id();
        let taken = self
            .cuts
            .iter()
            .any(|(id, cut)| *id == store || cut.section == S::SECTION);
        assert!(!taken, "the store `{store}` or its section is cut twice");
        self.cuts.insert(store, Cut::of::<S>());
        self
    }

    /// The hash of every shard, and of what is in no store ([`ShardId::FORMS`]).
    #[must_use]
    pub fn hashes(&self, stores: &Stores) -> ShardHashes {
        let mut hashes = ShardHashes::default();
        for store in stores.ids() {
            if let Some(cut) = self.cuts.get(&store) {
                (cut.hashes)(stores, &mut hashes);
            } else if let Some(digest) = stores.digest_of(store, Precision::Rounded) {
                hashes.0.insert(ShardId::whole(store), digest);
            }
        }
        let forms = stores.digest_of_forms(Precision::Rounded);
        hashes.0.insert(ShardId::FORMS, forms);
        hashes
    }

    /// Whether the shard can be taken alone. What cannot is repaired with a copy of the whole state.
    #[must_use]
    pub fn can_take(&self, shard: ShardId) -> bool {
        self.cuts.contains_key(&shard.store)
    }

    /// These shards as they are at the end of the tick `tick`, which is the last one that was made. A shard that has no
    /// value is in it too, so that the other machine empties its own.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::TooLarge`] when it does not fit into a save, and [`SaveError::UnknownForm`] when a store has
    /// a form of no plugin, which is a fault in the code.
    ///
    /// # Panics
    ///
    /// Panics for a shard that cannot be taken alone ([`ShardMap::can_take`]).
    pub fn take(
        &self,
        stores: &Stores,
        tick: Tick,
        shards: &BTreeSet<ShardId>,
        keys: &SessionKeys<'_>,
    ) -> Result<ShardSnapshot, SaveError> {
        let mut file = SaveFile::new(SaveHeader {
            plan_digest: [0; nvbase_digest::LEN].into(),
            plugins: Vec::new(),
            tick: tick.0,
        });
        let mut by_store: BTreeMap<StoreId, BTreeSet<Place>> = BTreeMap::new();
        for shard in shards {
            by_store.entry(shard.store).or_default().insert(shard.place);
        }
        for (store, places) in by_store {
            let cut = self.cuts.get(&store);
            let cut = cut.unwrap_or_else(|| panic!("`{store}` cannot be taken alone"));
            (cut.take)(stores, &places, keys, &mut file)?;
        }
        Ok(ShardSnapshot(file))
    }

    /// Puts the shards of a snapshot in the place of those in `stores`, as changes of the tick `tick`. All of them are
    /// read before anything is written, and a value that is as it should be is not touched.
    pub(crate) fn set(
        &self,
        stores: &mut Stores,
        tick: Tick,
        snapshot: &ShardSnapshot,
        keys: SessionKeys<'_>,
    ) -> Result<RepairReport, SaveError> {
        let mut sections = snapshot.0.sections().map(nvsim_save::Section::owner);
        let known = |owner: &&SectionId| self.cuts.values().any(|cut| cut.section == **owner);
        if let Some(unknown) = sections.find(|owner| !known(owner)) {
            let (part, at) = (Part::Section(unknown.clone()), 0);
            let problem = "no store is repaired from it".to_owned();
            let damage = Damage::Value { at, problem };
            return Err(SaveError::Damaged { part, damage });
        }
        let mut sets = Vec::new();
        for cut in self.cuts.values() {
            sets.extend((cut.read)(&snapshot.0, &keys)?);
        }
        let mut report = RepairReport::default();
        for set in sets {
            let RepairReport { written, removed } = set(stores, tick);
            report.written += written;
            report.removed += removed;
        }
        Ok(report)
    }
}

impl Cut {
    fn of<S: Sharding>() -> Self {
        Self {
            section: S::SECTION,
            hashes: |stores, hashes| {
                for (place, values) in of_places::<S>(stores, |_| true) {
                    let mut hash = StateHash::new(Precision::Rounded);
                    hash.len(values.len());
                    for (id, value) in values {
                        hash.put(&id);
                        hash.put(value);
                    }
                    let store = S::STORE.id();
                    hashes.0.insert(ShardId { store, place }, hash.finish());
                }
            },
            take: |stores, places, keys, file| {
                let mut state: Pieces<S::Value> =
                    places.iter().map(|place| (*place, Vec::new())).collect();
                for (place, values) in of_places::<S>(stores, |place| places.contains(&place)) {
                    let owned = values.into_iter().map(|(id, value)| (id, value.clone()));
                    state.insert(place, owned.collect());
                }
                file.put::<CutSection<S>>(&state, keys)
            },
            read: |file, keys| {
                let pieces = file.get::<CutSection<S>>(keys)?;
                Ok(pieces.map(|pieces| -> Set {
                    Box::new(|stores, tick| set::<S>(stores, tick, pieces))
                }))
            },
        }
    }
}

/// The values of a store by where they belong, for the places that `wanted` picks.
fn of_places<S: Sharding>(
    stores: &Stores,
    wanted: impl Fn(Place) -> bool,
) -> BTreeMap<Place, Vec<(FormId, &S::Value)>> {
    let mut places: BTreeMap<Place, Vec<_>> = BTreeMap::new();
    for (id, value) in stores.get(S::STORE).iter() {
        let place = S::place(id, value);
        if wanted(place) {
            places.entry(place).or_default().push((id, value));
        }
    }
    places
}

fn set<S: Sharding>(stores: &mut Stores, tick: Tick, pieces: Pieces<S::Value>) -> RepairReport {
    const REPAIR: Origin = Origin::System(SystemId("repair"));
    let stays: BTreeSet<FormId> = pieces.values().flatten().map(|(id, _)| *id).collect();
    let here = of_places::<S>(stores, |place| pieces.contains_key(&place));
    let here = here.into_values().flatten().map(|(id, _)| id);
    let gone: Vec<FormId> = here.filter(|id| !stays.contains(id)).collect();

    let mut store = stores.get_mut(S::STORE).at(tick, &REPAIR);
    let mut report = RepairReport::default();
    for id in gone {
        store.remove(id);
        report.removed += 1;
    }
    for (id, value) in pieces.into_values().flatten() {
        if store.get(id) != Some(&value) {
            store.insert(id, value);
            report.written += 1;
        }
    }
    report
}

/// The values of some shards of one store, by where they belong and in the order of the ids.
type Pieces<T> = BTreeMap<Place, Vec<(FormId, T)>>;

/// The section of a snapshot for the store of `S`.
struct CutSection<S>(PhantomData<S>);

/// A list with an item for every shard: its place, and a list of forms with their values. A place is 0 for the whole
/// store, 1 with two `i32` for a cell, or 2 with a `u16` for a player.
impl<S: Sharding> SaveSection for CutSection<S> {
    type State = Pieces<S::Value>;
    const ID: SectionId = S::SECTION;
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = false;

    fn write(
        state: &Self::State,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(state, |out, (place, values)| {
            match *place {
                Place::Whole => out.u8(0),
                Place::Cell { x, y } => {
                    out.u8(1);
                    out.i32(x);
                    out.i32(y);
                }
                Place::Player(peer) => {
                    out.u8(2);
                    out.u16(peer.0);
                }
            }
            out.list(values, |out, (id, value)| {
                out.form(&keys.to_stable(*id)?)?;
                S::write(value, keys, out)
            })
        })
    }

    fn read(
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self::State, SaveError> {
        let mut pieces = Pieces::new();
        let mut met = BTreeSet::new();
        input.list(|input| {
            let place = match input.u8()? {
                0 => Place::Whole,
                1 => Place::Cell {
                    x: input.i32()?,
                    y: input.i32()?,
                },
                2 => Place::Player(PeerId(input.u16()?)),
                _ => return Err(input.wrong("there is no such kind of place")),
            };
            let values = input.list(|input| {
                let form = input.form()?;
                let value = S::read(input, keys)?;
                let id = keys.from_stable(&form);
                let id =
                    id.ok_or_else(|| input.wrong(format!("the plugin of {form} is not there")))?;
                if S::place(id, &value) != place || !met.insert(id) {
                    return Err(input.wrong(format!("{form} does not belong here")));
                }
                Ok((id, value))
            })?;
            if pieces.insert(place, values).is_some() {
                return Err(input.wrong("a shard is there twice"));
            }
            Ok(())
        })?;
        Ok(pieces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::TickClock;
    use crate::command::CommandSource;
    use crate::form::Forms;
    use crate::project::Projection;
    use crate::sim_loop::SimLoop;
    use crate::testing::{COUNTS, Happened, Order, TOTALS, form, from, world};
    use nvdata_resolve::LoadOrder;
    use proptest::prelude::*;

    type Sim = SimLoop<Order, Happened>;

    /// The counts, cut like the ground: ten numbers to a cell.
    struct Counts;

    impl Sharding for Counts {
        type Value = u64;
        const STORE: StoreKey<u64> = COUNTS;
        const SECTION: SectionId = SectionId::new("counts");

        fn place(_: FormId, count: &u64) -> Place {
            let x = i32::try_from(count / 10).unwrap_or(i32::MAX);
            Place::Cell { x, y: 0 }
        }

        fn write(
            count: &u64,
            _: &SessionKeys<'_>,
            out: &mut SectionWriter,
        ) -> Result<(), SaveError> {
            out.u64(*count);
            Ok(())
        }

        fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<u64, SaveError> {
            input.u64()
        }
    }

    impl Projection for Counts {
        type Value = u64;
        type Row = u64;
        const STORE: StoreKey<u64> = COUNTS;

        fn row(_: FormId, count: &u64, _: Forms<'_>) -> u64 {
            *count
        }
    }

    fn map() -> ShardMap {
        ShardMap::new().with::<Counts>()
    }

    fn cells(numbers: impl IntoIterator<Item = i32>) -> BTreeSet<ShardId> {
        let store = COUNTS.id();
        let cell = |x| ShardId {
            store,
            place: Place::Cell { x, y: 0 },
        };
        numbers.into_iter().map(cell).collect()
    }

    /// The plugins of the made-up game. Its forms are of the second one.
    fn order() -> LoadOrder {
        LoadOrder::from_names(["Base.esm", "Counts.esp"]).unwrap()
    }

    /// A game after its first tick, in which the forms from 1 on have these counts.
    fn sim(counts: &[u64]) -> Sim {
        let mut sim = SimLoop::new(world(0), TickClock::default(), Vec::new());
        for (local, count) in (1_u32..).zip(counts) {
            let set = Order::Set(local, *count);
            sim.queue(from(CommandSource::Lab, local.into(), 1, set))
                .unwrap();
        }
        sim.run(1, |_| ());
        sim
    }

    fn counts(sim: &Sim) -> Vec<(FormId, u64)> {
        let counts = sim.world().stores().get(COUNTS).iter();
        counts.map(|(id, count)| (id, *count)).collect()
    }

    fn hashes(sim: &Sim) -> ShardHashes {
        map().hashes(sim.world().stores())
    }

    /// These shards after the last tick, as another machine reads them.
    fn taken(sim: &Sim, shards: &BTreeSet<ShardId>) -> ShardSnapshot {
        let order = order();
        let (world, keys) = (sim.world(), SessionKeys::new(&order));
        let taken = map().take(world.stores(), world.tick(), shards, &keys);
        ShardSnapshot::read(&taken.unwrap().to_bytes().unwrap()).unwrap()
    }

    fn repair(sim: &mut Sim, snapshot: &ShardSnapshot) -> Result<RepairReport, SaveError> {
        sim.repair(&map(), snapshot, &SessionKeys::new(&order()))
    }

    #[test]
    fn a_shard_of_one_machine_takes_the_place_of_that_of_another() {
        let good = sim(&[1, 2, 15, 16, 25]);
        // Form 2 has another count, form 4 stands in the next cell, and form 6 is not in the other game.
        let mut bad = sim(&[1, 7, 15, 26, 25, 3]);
        let differing = hashes(&good).differing(&hashes(&bad));
        let mut expected = cells([0, 1, 2]);
        expected.insert(ShardId::whole(TOTALS.id()));
        assert_eq!(differing, expected);

        let snapshot = taken(&good, &cells([0, 1, 2]));
        assert_eq!(snapshot.tick(), Tick(1));
        let report = repair(&mut bad, &snapshot).unwrap();
        let (written, removed) = (2, 1);
        assert_eq!(report, RepairReport { written, removed });
        assert_eq!(counts(&bad), counts(&good));
        let left = hashes(&good).differing(&hashes(&bad));
        assert_eq!(left, [ShardId::whole(TOTALS.id())].into());
        // What follows from the repaired shards is right from the next tick on.
        bad.run(1, |_| ());
        assert_eq!(hashes(&bad), hashes(&good));
    }

    #[test]
    fn a_repair_sends_no_event_touches_nothing_else_and_every_reader_learns_of_it() {
        let good = sim(&[1, 2, 15, 25]);
        let mut bad = sim(&[1, 7, 16, 25]);
        let (mut reader, _) = bad.world().subscribe::<Counts>();
        let events = bad.world().events().end();
        repair(&mut bad, &taken(&good, &cells([0]))).unwrap();

        let of = |local, count| (form(local), count);
        assert_eq!(counts(&bad), [of(1, 1), of(2, 2), of(3, 16), of(4, 25)]);
        assert_eq!(
            (bad.world().events().end(), bad.world().tick()),
            (events, Tick(1))
        );
        // The reader was told of tick 1 before the repair. It is told of the repair whether it asks now or later.
        let changed = bad.world().project(&mut reader).changed;
        assert_eq!(changed, [of(2, 2)]);
        bad.run(1, |_| ());
        let delta = bad.world().project(&mut reader);
        assert_eq!((delta.full, delta.changed), (false, vec![of(2, 2)]));
        bad.run(1, |_| ());
        assert_eq!(bad.world().project(&mut reader).changed, []);
        // A repair of what is right already writes nothing.
        let good = sim(&[1, 2, 15, 25]);
        let mut same = sim(&[1, 2, 15, 25]);
        let report = repair(&mut same, &taken(&good, &cells([0, 1, 2, 9]))).unwrap();
        assert_eq!(report, RepairReport::default());
        assert_eq!(
            same.world().stores().get(COUNTS).changed_since(Tick(1)),
            crate::Changes::default()
        );
    }

    #[test]
    fn a_snapshot_that_cannot_be_right_changes_nothing() {
        let good = sim(&[1, 2, 15]);
        let mut bad = sim(&[1, 7, 15]);
        let before = counts(&bad);
        let mut refused = |snapshot: &ShardSnapshot, told: &str| {
            let error = repair(&mut bad, snapshot).unwrap_err().to_string();
            assert!(error.contains(told), "{error}");
            assert_eq!(counts(&bad), before);
        };
        let mut later = sim(&[1, 2, 15]);
        later.run(1, |_| ());
        refused(
            &taken(&later, &cells([0])),
            "it is of tick 2, and this is 1",
        );

        // The same bytes in a section that no store has.
        let ShardSnapshot(file) = taken(&good, &cells([0]));
        let body = file.section(&Counts::SECTION).unwrap().body();
        let with = |id, body: Vec<u8>| {
            let mut file = SaveFile::new(file.header.clone());
            file.insert(nvsim_save::Section::new(id, 1, body));
            ShardSnapshot(file)
        };
        let elsewhere = with(SectionId::new("others"), body.to_vec());
        refused(&elsewhere, "no store is repaired from it");
        refused(
            &with(Counts::SECTION, body[..body.len() - 1].to_vec()),
            "too early",
        );

        // One shard: its kind of place, X and Y, two forms, and for the first one the number and the name of its plugin.
        assert_eq!(body[..13], [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let changed = |at: usize, byte| {
            let mut body = body.to_vec();
            body[at] = byte;
            with(Counts::SECTION, body)
        };
        refused(&changed(4, 3), "there is no such kind of place");
        refused(&changed(5, 1), "Counts.esp:000001 does not belong here");
        let name = body.windows(4).position(|part| part == b"Coun").unwrap();
        refused(
            &changed(name, b'M'),
            "the plugin of Mounts.esp:000001 is not there",
        );
        let second = name + "Counts.esp".len() + 4 + 8 + 4;
        assert_eq!(body[second], 2);
        refused(
            &changed(second, 1),
            "Counts.esp:000001 does not belong here",
        );
        let twice = [
            &[2, 0, 0, 0],
            &body[4..],
            &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ]
        .concat();
        refused(&with(Counts::SECTION, twice), "a shard is there twice");
    }

    #[test]
    fn what_is_in_no_store_is_compared_too() {
        let (one, mut other) = (sim(&[1]), sim(&[1]));
        assert_eq!(hashes(&one), hashes(&other));
        assert_eq!(hashes(&one).digest(), hashes(&other).digest());
        // A number that is spent is state, also when nothing else differs.
        other
            .queue(from(CommandSource::Lab, 9, 2, Order::Make(3)))
            .unwrap();
        other.run(1, |_| ());
        let differing = hashes(&one).differing(&hashes(&other));
        assert!(differing.contains(&ShardId::FORMS));
        assert_ne!(hashes(&one).digest(), hashes(&other).digest());
        assert!(map().can_take(cells([4]).pop_first().unwrap()));
        for shard in [ShardId::FORMS, ShardId::whole(TOTALS.id())] {
            assert!(!map().can_take(shard));
        }
    }

    #[test]
    #[should_panic(expected = "`test.totals` cannot be taken alone")]
    fn a_store_that_is_not_cut_cannot_be_taken() {
        let _ = taken(&sim(&[1]), &[ShardId::whole(TOTALS.id())].into());
    }

    #[test]
    #[should_panic(expected = "the store `test.counts` or its section is cut twice")]
    fn a_store_is_cut_once() {
        let _ = map().with::<Counts>();
    }

    #[test]
    fn a_shard_has_a_name_and_a_kind_of_place_of_its_own() {
        let store = StoreId("test.things");
        let places = [
            (Place::Whole, "test.things"),
            (Place::Cell { x: -2, y: 7 }, "test.things in the cell -2, 7"),
            (Place::Player(PeerId(3)), "test.things of player 3"),
        ];
        let mut digests = BTreeSet::new();
        for (place, name) in places {
            let id = ShardId { store, place };
            assert_eq!(id.to_string(), name);
            let hashes = ShardHashes::from_iter([(id, Sha256::of(b"same"))]);
            digests.insert(*hashes.digest().as_bytes());
            // Its place is written and read.
            let state: Pieces<u64> = [(place, Vec::new())].into();
            let mut out = SaveFile::new(SaveHeader {
                plan_digest: [0; 32].into(),
                plugins: Vec::new(),
                tick: 0,
            });
            let order = order();
            let keys = SessionKeys::new(&order);
            out.put::<CutSection<Counts>>(&state, &keys).unwrap();
            assert_eq!(out.get::<CutSection<Counts>>(&keys), Ok(Some(state)));
        }
        assert_eq!(digests.len(), 3);
    }

    /// A number that two machines round, as they do a position.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Height(f32);

    impl HashState for Height {
        fn hash_state(&self, hash: &mut StateHash) {
            hash.rounded(self.0, 0.5);
        }
    }

    #[test]
    fn a_difference_in_the_last_bit_is_none_and_a_repair_sets_every_bit() {
        const HEIGHTS: StoreKey<Height> = StoreKey::new("test.heights");
        struct Heights;
        impl Sharding for Heights {
            type Value = Height;
            const STORE: StoreKey<Height> = HEIGHTS;
            const SECTION: SectionId = SectionId::new("heights");

            fn place(id: FormId, _: &Height) -> Place {
                let odd = id.local().get() % 2 == 1;
                Place::Player(PeerId(odd.into()))
            }

            fn write(
                height: &Height,
                _: &SessionKeys<'_>,
                out: &mut SectionWriter,
            ) -> Result<(), SaveError> {
                out.f32(height.0);
                Ok(())
            }

            fn read(
                input: &mut SectionReader<'_>,
                _: &SessionKeys<'_>,
            ) -> Result<Height, SaveError> {
                input.f32().map(Height)
            }
        }
        let filled = |heights: [f32; 3]| {
            let mut stores = Stores::new();
            stores.add(HEIGHTS).unwrap();
            let origin = Origin::System(SystemId("test"));
            let mut store = stores.get_mut(HEIGHTS).at(Tick(3), &origin);
            for (local, height) in (1..).zip(heights) {
                store.insert(form(local), Height(height));
            }
            stores
        };
        let map = ShardMap::new().with::<Heights>();
        let good = filled([1.0, 2.0, 3.0]);
        let mut near = filled([1.0, 2.0, 3.000_000_2]);
        assert_eq!(map.hashes(&good), map.hashes(&near));
        let far = filled([1.0, 9.0, 3.0]);
        let second = ShardId {
            store: HEIGHTS.id(),
            place: Place::Player(PeerId(0)),
        };
        let differing = map.hashes(&good).differing(&map.hashes(&far));
        assert_eq!(differing, [second].into());

        let order = order();
        let keys = SessionKeys::new(&order);
        let first = ShardId {
            place: Place::Player(PeerId(1)),
            ..second
        };
        let snapshot = map.take(&good, Tick(3), &[first].into(), &keys).unwrap();
        let report = map.set(&mut near, Tick(4), &snapshot, keys).unwrap();
        assert_eq!(report.written, 1);
        assert_eq!(near.digest(Precision::Exact), good.digest(Precision::Exact));
    }

    proptest! {
        /// Whatever two machines have, the shards that differ are enough to make them equal, and nothing else is needed.
        #[test]
        fn the_shards_that_differ_make_two_machines_equal(
            good in prop::collection::vec(0..60_u64, 0..12),
            bad in prop::collection::vec(0..60_u64, 0..12),
        ) {
            let (good, mut bad) = (sim(&good), sim(&bad));
            let mut differing = hashes(&good).differing(&hashes(&bad));
            differing.retain(|shard| map().can_take(*shard));
            repair(&mut bad, &taken(&good, &differing)).unwrap();
            prop_assert_eq!(counts(&bad), counts(&good));
        }

        /// The bytes of a stranger, behind a head that is right.
        #[test]
        fn random_bytes_are_refused_or_set(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4),
        ) {
            let ShardSnapshot(mut file) = taken(&sim(&[1, 2, 15, 16, 25]), &cells(0..4));
            let mut body = file.section(&Counts::SECTION).unwrap().body().to_vec();
            for (at, byte) in changes {
                let at = at.index(body.len());
                body[at] = byte;
            }
            file.insert(nvsim_save::Section::new(Counts::SECTION, 1, body));
            let mut bad = sim(&[1, 7, 15, 26, 25]);
            let before = counts(&bad);
            if repair(&mut bad, &ShardSnapshot(file)).is_err() {
                prop_assert_eq!(counts(&bad), before);
            }
        }
    }
}
