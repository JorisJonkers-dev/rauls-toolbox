// SPDX-License-Identifier: GPL-3.0-only

//! The systems of a tick, in one order on every machine.

use std::collections::BTreeSet;
use std::fmt;

use crate::change::Change;
use crate::event::{EventLog, Origin};
use crate::ids::{StoreId, SystemId, Tick};
use crate::store::StoreKey;
use crate::stores::Stores;

/// What a system touches, and what it has to run after.
///
/// It exists so that the order of the systems follows from what they say about themselves, and never from the order
/// in which someone listed them. A system gets only the stores that it states here.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Access {
    reads: BTreeSet<StoreId>,
    writes: BTreeSet<StoreId>,
    after: BTreeSet<SystemId>,
    scripts: bool,
}

impl Access {
    /// Nothing is touched and nothing comes first.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The system reads this store. It then runs after the systems that write to it, unless it says otherwise with
    /// [`Access::after`] on either side.
    #[must_use]
    pub fn reads<T>(mut self, key: StoreKey<T>) -> Self {
        self.reads.insert(key.id());
        self
    }

    /// The system writes to this store, and may read it.
    #[must_use]
    pub fn writes<T>(mut self, key: StoreKey<T>) -> Self {
        self.writes.insert(key.id());
        self
    }

    /// The system runs after this one, in the same tick.
    #[must_use]
    pub fn after(mut self, system: SystemId) -> Self {
        self.after.insert(system);
        self
    }

    /// The system may run a script or a hook. Nobody can say beforehand what those touch, so it may touch every
    /// store, and it runs alone.
    #[must_use]
    pub fn runs_scripts(mut self) -> Self {
        self.scripts = true;
        self
    }

    /// Whether the system may read this store.
    #[must_use]
    pub fn may_read(&self, store: StoreId) -> bool {
        self.scripts || self.reads.contains(&store) || self.writes.contains(&store)
    }

    /// Whether the system may write to this store.
    #[must_use]
    pub fn may_write(&self, store: StoreId) -> bool {
        self.scripts || self.writes.contains(&store)
    }

    /// Whether the system may run a script or a hook.
    #[must_use]
    pub const fn may_run_scripts(&self) -> bool {
        self.scripts
    }

    /// A store that both write to, when one can be named. Two systems that run scripts share every store, and
    /// none is named for them.
    fn written_by_both(&self, other: &Self) -> Option<StoreId> {
        match (self.scripts, other.scripts) {
            (true, true) => None,
            (true, false) => other.writes.first().copied(),
            (false, true) => self.writes.first().copied(),
            (false, false) => self.writes.intersection(&other.writes).next().copied(),
        }
    }

    /// Whether both write to some store.
    fn both_write(&self, other: &Self) -> bool {
        self.scripts && other.scripts || self.written_by_both(other).is_some()
    }

    /// Whether this one writes something that the other reads.
    fn feeds(&self, other: &Self) -> bool {
        if self.scripts {
            !other.reads.is_empty()
        } else {
            !self.writes.is_disjoint(&other.reads)
        }
    }

    /// Whether the two could not run at the same time.
    fn meets(&self, other: &Self) -> bool {
        self.scripts
            || other.scripts
            || !self.writes.is_disjoint(&other.writes)
            || !self.writes.is_disjoint(&other.reads)
            || !other.writes.is_disjoint(&self.reads)
    }
}

/// A part of the simulation that runs once in every tick, after the commands.
///
/// It exists so that a rule of the game is one piece with a name, which the [`Schedule`] can put in its place. A
/// system keeps nothing itself: what it knows is in the stores, where it is saved and hashed.
pub trait SimSystem<E>: Send + Sync {
    /// Its name, fixed in the code.
    fn id(&self) -> SystemId;

    /// What it touches. The answer never changes.
    fn access(&self) -> Access;

    /// Does the work of one tick. What it changes carries [`Origin::System`] with its name.
    fn run(&self, change: &mut Change<'_, E>);
}

/// Why systems cannot be put in an order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoOrder {
    /// Two systems have this name.
    SameName(SystemId),
    /// A system runs after one that is not there.
    Unknown {
        /// The system that says so.
        system: SystemId,
        /// The one it names.
        after: SystemId,
    },
    /// Two systems write to one store, and nothing puts one after the other, also not by way of other systems.
    TwoWriters {
        /// The store, or nothing when both run scripts and so may write to every store.
        store: Option<StoreId>,
        /// The one whose name comes first.
        first: SystemId,
        /// The other.
        second: SystemId,
    },
    /// These systems wait for each other, by what they say or because each reads what another writes.
    Circle(Vec<SystemId>),
}

impl fmt::Display for NoOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SameName(id) => write!(f, "two systems are called `{id}`"),
            Self::Unknown { system, after } => {
                write!(
                    f,
                    "the system `{system}` runs after `{after}`, which is not there"
                )
            }
            Self::TwoWriters {
                store,
                first,
                second,
            } => {
                write!(f, "the systems `{first}` and `{second}` both ")?;
                match store {
                    Some(store) => write!(f, "write to the store `{store}`")?,
                    None => f.write_str("run scripts")?,
                }
                f.write_str(", and nothing says which of them runs first")
            }
            Self::Circle(ids) => {
                f.write_str("these systems wait for each other:")?;
                for (index, id) in ids.iter().enumerate() {
                    write!(f, "{} `{id}`", if index == 0 { "" } else { "," })?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for NoOrder {}

struct Placed<E> {
    id: SystemId,
    access: Access,
    system: Box<dyn SimSystem<E>>,
}

/// The systems of a world in the order in which they run.
///
/// It exists so that the order is worked out once, from the names and from what each system states, and is the same
/// on every machine however the systems were handed in:
///
/// 1. A system runs after those it names with [`Access::after`].
/// 2. A system that reads a store runs after the systems that write to it, unless an order between the two is stated.
/// 3. Two systems that write to one store need an order between them: a stated one, or one by way of other systems.
///    What one of the two reads does not settle it. A system that runs scripts writes to every store.
/// 4. Where all that leaves a choice, the name decides.
pub struct Schedule<E> {
    /// In the order in which they run.
    placed: Vec<Placed<E>>,
    /// How many systems each stage holds. The systems of one stage do not touch what another of them writes.
    stages: Vec<usize>,
}

impl<E> Default for Schedule<E> {
    fn default() -> Self {
        Self {
            placed: Vec::new(),
            stages: Vec::new(),
        }
    }
}

impl<E> fmt::Debug for Schedule<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.stages()).finish()
    }
}

impl<E> Schedule<E> {
    /// Puts the systems in their order.
    ///
    /// # Errors
    ///
    /// Returns [`NoOrder`] when the rules above give none.
    pub fn new(systems: impl IntoIterator<Item = Box<dyn SimSystem<E>>>) -> Result<Self, NoOrder> {
        let mut placed: Vec<Placed<E>> = systems
            .into_iter()
            .map(|system| Placed {
                id: system.id(),
                access: system.access(),
                system,
            })
            .collect();
        // From here on a system is its place in the order of the names, so nothing depends on how they came in.
        placed.sort_by_key(|system| system.id);
        if let Some(pair) = placed.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(NoOrder::SameName(pair[0].id));
        }
        let count = placed.len();

        // before[a][b]: a runs before b.
        let mut before = vec![vec![false; count]; count];
        for (later, system) in placed.iter().enumerate() {
            for after in &system.access.after {
                let earlier = placed
                    .binary_search_by_key(after, |other| other.id)
                    .map_err(|_| NoOrder::Unknown {
                        system: system.id,
                        after: *after,
                    })?;
                before[earlier][later] = true;
            }
        }
        let stated = reach(&before);
        let pairs =
            || (0..count).flat_map(|first| (first + 1..count).map(move |second| (first, second)));
        for (first, second) in pairs() {
            let (one, other) = (&placed[first].access, &placed[second].access);
            // Two writers of one store get no order from what they read: that order has to be stated.
            if !stated[first][second] && !stated[second][first] && !one.both_write(other) {
                before[first][second] |= one.feeds(other);
                before[second][first] |= other.feeds(one);
            }
        }
        let ordered = reach(&before);
        for (first, second) in pairs() {
            let (one, other) = (&placed[first].access, &placed[second].access);
            if one.both_write(other) && !ordered[first][second] && !ordered[second][first] {
                return Err(NoOrder::TwoWriters {
                    store: one.written_by_both(other),
                    first: placed[first].id,
                    second: placed[second].id,
                });
            }
        }

        let order = in_order(&before).map_err(|stuck| {
            NoOrder::Circle(stuck.into_iter().map(|index| placed[index].id).collect())
        })?;

        let mut stages: Vec<usize> = Vec::new();
        let mut stage: Vec<usize> = Vec::new();
        for &next in &order {
            let fits = stage.iter().all(|&other| {
                !ordered[other][next] && !placed[other].access.meets(&placed[next].access)
            });
            if !fits {
                stages.push(stage.len());
                stage.clear();
            }
            stage.push(next);
        }
        if !stage.is_empty() {
            stages.push(stage.len());
        }

        let mut slots: Vec<Option<Placed<E>>> = placed.into_iter().map(Some).collect();
        let placed = order
            .iter()
            .filter_map(|&index| slots[index].take())
            .collect();
        Ok(Self { placed, stages })
    }

    /// The names of the systems in the order in which they run.
    pub fn order(&self) -> impl ExactSizeIterator<Item = SystemId> {
        self.placed.iter().map(|system| system.id)
    }

    /// The same order, cut into stages. No system of a stage touches what another system of that stage writes, and
    /// none has to run after another, so a later version may run the systems of one stage at the same time.
    /// A system that runs scripts is a stage of its own.
    #[must_use]
    pub fn stages(&self) -> Vec<Vec<SystemId>> {
        let mut ids = self.order();
        self.stages
            .iter()
            .map(|size| ids.by_ref().take(*size).collect())
            .collect()
    }

    /// Every store that a system states, with the system.
    pub(crate) fn stated_stores(&self) -> impl Iterator<Item = (SystemId, StoreId)> {
        self.placed.iter().flat_map(|system| {
            let access = &system.access;
            access
                .reads
                .iter()
                .chain(&access.writes)
                .map(|store| (system.id, *store))
        })
    }

    /// Runs every system once, for `tick`, on state that the caller owns. A world does this in every step; the tests
    /// of a domain do it to try a system by itself.
    pub fn run(&self, stores: &mut Stores, events: &mut EventLog<E>, tick: Tick) {
        for system in &self.placed {
            let origin = Origin::System(system.id);
            let mut change = Change::new(stores, events, tick, origin).of_system(&system.access);
            system.system.run(&mut change);
        }
    }
}

/// Everything that follows from `before`, also by way of others.
fn reach(before: &[Vec<bool>]) -> Vec<Vec<bool>> {
    let count = before.len();
    let mut reach = before.to_vec();
    for by in 0..count {
        for from in 0..count {
            if reach[from][by] {
                for to in 0..count {
                    reach[from][to] |= reach[by][to];
                }
            }
        }
    }
    reach
}

/// An order that keeps every `before`, with the lowest number first wherever there is a choice.
///
/// # Errors
///
/// Returns the numbers that wait for each other in a circle.
fn in_order(before: &[Vec<bool>]) -> Result<Vec<usize>, Vec<usize>> {
    let count = before.len();
    let mut left: BTreeSet<usize> = (0..count).collect();
    let mut order = Vec::with_capacity(count);
    while !left.is_empty() {
        let free = left
            .iter()
            .copied()
            .find(|&next| left.iter().all(|&other| !before[other][next]));
        let Some(next) = free else {
            // What nothing in the rest waits for is only held up by the circle, and is no part of it.
            while let Some(last) = left
                .iter()
                .copied()
                .find(|&last| left.iter().all(|&other| !before[last][other]))
            {
                left.remove(&last);
            }
            return Err(left.into_iter().collect());
        };
        left.remove(&next);
        order.push(next);
    }
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::EventSeq;
    use nvdata_resolve::FormId;
    use proptest::prelude::*;

    const HEAT: StoreKey<u32> = StoreKey::new("test.heat");
    const LIGHT: StoreKey<u32> = StoreKey::new("test.light");
    const SOUND: StoreKey<u32> = StoreKey::new("test.sound");

    /// A made-up system that says its name when it runs.
    struct Named(&'static str, Access);

    impl SimSystem<&'static str> for Named {
        fn id(&self) -> SystemId {
            SystemId(self.0)
        }

        fn access(&self) -> Access {
            self.1.clone()
        }

        fn run(&self, change: &mut Change<'_, &'static str>) {
            change.emit(self.0);
        }
    }

    type Parts = Vec<(&'static str, Access)>;

    fn schedule(parts: Parts) -> Result<Schedule<&'static str>, NoOrder> {
        Schedule::new(
            parts
                .into_iter()
                .map(|(name, access)| Box::new(Named(name, access)) as Box<dyn SimSystem<_>>),
        )
    }

    fn names(schedule: &Schedule<&'static str>) -> Vec<&'static str> {
        schedule.order().map(|id| id.0).collect()
    }

    fn after(name: &'static str) -> Access {
        Access::new().after(SystemId(name))
    }

    /// Seven systems whose order needs every rule.
    fn seven() -> Parts {
        vec![
            ("weather", Access::new().writes(HEAT)),
            (
                "fire",
                Access::new().writes(HEAT).after(SystemId("weather")),
            ),
            ("glow", Access::new().reads(HEAT).writes(LIGHT)),
            ("eyes", Access::new().reads(LIGHT)),
            ("ears", Access::new().reads(SOUND)),
            (
                "scripts",
                Access::new().runs_scripts().after(SystemId("glow")),
            ),
            ("alarm", after("scripts").writes(SOUND)),
        ]
    }

    #[test]
    fn the_order_follows_from_what_systems_state_and_from_their_names() {
        let schedule = schedule(seven()).unwrap();
        assert_eq!(
            names(&schedule),
            [
                "weather", "fire", "glow", "scripts", "alarm", "ears", "eyes"
            ]
        );
    }

    proptest! {
        #[test]
        fn systems_added_in_any_order_run_in_the_same_order(parts in Just(seven()).prop_shuffle()) {
            let straight = schedule(seven()).unwrap();
            let shuffled = schedule(parts).unwrap();
            prop_assert_eq!(names(&shuffled), names(&straight));
            prop_assert_eq!(shuffled.stages(), straight.stages());

            let ran = |schedule: &Schedule<&'static str>| {
                let mut stores = Stores::new();
                let mut events = EventLog::new(0, EventSeq(0));
                schedule.run(&mut stores, &mut events, Tick(1));
                events.since(EventSeq(0)).unwrap().map(|record| record.event).collect::<Vec<_>>()
            };
            prop_assert_eq!(ran(&shuffled), names(&straight));
        }
    }

    #[test]
    fn a_system_that_runs_scripts_runs_alone() {
        let schedule = schedule(seven()).unwrap();
        let stages: Vec<Vec<&str>> = schedule
            .stages()
            .into_iter()
            .map(|stage| stage.into_iter().map(|id| id.0).collect())
            .collect();
        assert_eq!(
            stages,
            [
                vec!["weather"],
                vec!["fire"],
                vec!["glow"],
                vec!["scripts"],
                vec!["alarm"],
                vec!["ears", "eyes"],
            ]
        );
        // Also next to a system that touches nothing.
        let idle = schedule_of(vec![
            ("idle", Access::new()),
            ("scripts", Access::new().runs_scripts()),
        ]);
        assert_eq!(idle.stages().len(), 2);
        assert_eq!(
            format!("{idle:?}"),
            r#"[[SystemId("idle")], [SystemId("scripts")]]"#
        );
    }

    fn schedule_of(parts: Parts) -> Schedule<&'static str> {
        schedule(parts).unwrap()
    }

    #[test]
    fn systems_that_share_nothing_are_one_stage_unless_an_order_is_stated() {
        let free = schedule_of(vec![
            ("b", Access::new().writes(HEAT)),
            ("a", Access::new().writes(LIGHT)),
            ("c", Access::new().reads(SOUND)),
        ]);
        assert_eq!(free.stages().len(), 1);
        assert_eq!(names(&free), ["a", "b", "c"]);
        let stated = schedule_of(vec![
            ("b", Access::new()),
            ("a", after("b")),
            ("c", Access::new()),
        ]);
        assert_eq!(names(&stated), ["b", "a", "c"]);
        assert_eq!(stated.stages().len(), 2);
        assert_eq!(
            Schedule::<u8>::default().stages(),
            Vec::<Vec<SystemId>>::new()
        );
    }

    #[test]
    fn two_writers_without_an_order_are_refused() {
        let refused = schedule(vec![
            ("weather", Access::new().writes(HEAT).writes(LIGHT)),
            ("fire", Access::new().writes(SOUND).writes(HEAT)),
        ])
        .unwrap_err();
        assert_eq!(
            refused,
            NoOrder::TwoWriters {
                store: Some(HEAT.id()),
                first: SystemId("fire"),
                second: SystemId("weather"),
            }
        );
        assert_eq!(
            refused.to_string(),
            "the systems `fire` and `weather` both write to the store `test.heat`, and nothing says which of them \
             runs first"
        );
        // What one of them reads from the other does not settle who writes first.
        let also_reads = schedule(vec![
            ("weather", Access::new().writes(HEAT).writes(LIGHT)),
            ("fire", Access::new().reads(LIGHT).writes(HEAT)),
        ]);
        assert_eq!(also_reads.unwrap_err(), refused);
        // An order makes it work, whoever states it, and also by way of a third system.
        for parts in [
            vec![
                ("weather", Access::new().writes(HEAT)),
                ("fire", after("weather").writes(HEAT)),
            ],
            vec![
                ("weather", after("fire").writes(HEAT)),
                ("fire", Access::new().writes(HEAT)),
            ],
            vec![
                ("weather", Access::new().writes(HEAT)),
                ("between", after("weather")),
                ("fire", after("between").writes(HEAT)),
            ],
        ] {
            let schedule = schedule_of(parts);
            let order = names(&schedule);
            assert_ne!(order.first(), order.last());
        }
    }

    #[test]
    fn a_system_that_runs_scripts_counts_as_a_writer_of_every_store() {
        let next_to_a_writer = schedule(vec![
            ("scripts", Access::new().runs_scripts()),
            ("fire", Access::new().writes(HEAT)),
        ]);
        assert_eq!(
            next_to_a_writer.unwrap_err(),
            NoOrder::TwoWriters {
                store: Some(HEAT.id()),
                first: SystemId("fire"),
                second: SystemId("scripts"),
            }
        );
        let two = schedule(vec![
            ("scripts", Access::new().runs_scripts()),
            ("hooks", Access::new().runs_scripts()),
        ])
        .unwrap_err();
        assert_eq!(
            two.to_string(),
            "the systems `hooks` and `scripts` both run scripts, and nothing says which of them runs first"
        );
        // Who only reads comes after it, and who touches no store is not in its way.
        let readers = schedule_of(vec![
            ("scripts", Access::new().runs_scripts()),
            ("eyes", Access::new().reads(LIGHT)),
            ("idle", Access::new()),
        ]);
        assert_eq!(names(&readers), ["idle", "scripts", "eyes"]);
        let stated = schedule_of(vec![
            ("scripts", after("eyes").runs_scripts()),
            ("eyes", Access::new().reads(LIGHT)),
        ]);
        assert_eq!(names(&stated), ["eyes", "scripts"]);
    }

    #[test]
    fn a_reader_runs_after_the_writer_unless_it_says_otherwise() {
        let by_access = schedule_of(vec![
            ("eyes", Access::new().reads(LIGHT)),
            ("glow", Access::new().writes(LIGHT)),
        ]);
        assert_eq!(names(&by_access), ["glow", "eyes"]);
        let stated = schedule_of(vec![
            ("eyes", Access::new().reads(LIGHT)),
            ("glow", after("eyes").writes(LIGHT)),
        ]);
        assert_eq!(names(&stated), ["eyes", "glow"]);
    }

    #[test]
    fn systems_that_wait_for_each_other_are_refused() {
        let stated = schedule(vec![
            ("a", after("c")),
            ("b", after("a")),
            ("c", after("b")),
            ("d", after("c")),
            ("e", Access::new()),
        ])
        .unwrap_err();
        let circle =
            |names: &[&'static str]| NoOrder::Circle(names.iter().copied().map(SystemId).collect());
        assert_eq!(stated, circle(&["a", "b", "c"]));
        assert_eq!(
            stated.to_string(),
            "these systems wait for each other: `a`, `b`, `c`"
        );
        assert_eq!(
            schedule(vec![("a", after("a"))]).unwrap_err(),
            circle(&["a"])
        );
        // Each reads what the other writes, so neither can come first.
        let by_access = schedule(vec![
            ("glow", Access::new().reads(HEAT).writes(LIGHT)),
            ("warm", Access::new().reads(LIGHT).writes(HEAT)),
        ]);
        assert_eq!(by_access.unwrap_err(), circle(&["glow", "warm"]));
    }

    #[test]
    fn a_name_is_used_once_and_an_order_names_a_system_that_is_there() {
        let twice = schedule(vec![
            ("a", Access::new()),
            ("b", Access::new()),
            ("a", Access::new()),
        ]);
        assert_eq!(
            twice.as_ref().unwrap_err(),
            &NoOrder::SameName(SystemId("a"))
        );
        assert_eq!(twice.unwrap_err().to_string(), "two systems are called `a`");
        let unknown = schedule(vec![("a", after("z"))]).unwrap_err();
        assert_eq!(
            unknown,
            NoOrder::Unknown {
                system: SystemId("a"),
                after: SystemId("z"),
            }
        );
        assert_eq!(
            unknown.to_string(),
            "the system `a` runs after `z`, which is not there"
        );
    }

    /// Doubles every heat.
    struct Double;

    impl SimSystem<&'static str> for Double {
        fn id(&self) -> SystemId {
            SystemId("double")
        }

        fn access(&self) -> Access {
            Access::new().writes(HEAT)
        }

        fn run(&self, change: &mut Change<'_, &'static str>) {
            let ids: Vec<FormId> = change.read(HEAT).iter().map(|(id, _)| id).collect();
            for id in ids {
                if let Some(heat) = change.write(HEAT).get_mut(id) {
                    *heat *= 2;
                }
            }
        }
    }

    /// Makes the light of everything equal to its heat.
    struct Copy;

    impl SimSystem<&'static str> for Copy {
        fn id(&self) -> SystemId {
            SystemId("copy")
        }

        fn access(&self) -> Access {
            Access::new().reads(HEAT).writes(LIGHT)
        }

        fn run(&self, change: &mut Change<'_, &'static str>) {
            let heat: Vec<(FormId, u32)> = change
                .read(HEAT)
                .iter()
                .map(|(id, heat)| (id, *heat))
                .collect();
            for (id, heat) in heat {
                change.write(LIGHT).insert(id, heat);
            }
        }
    }

    #[test]
    fn a_system_writes_as_itself_and_sees_what_earlier_ones_wrote() {
        let schedule: Schedule<&'static str> =
            Schedule::new([Box::new(Copy) as Box<dyn SimSystem<_>>, Box::new(Double)]).unwrap();
        let thing = FormId::from_parts(1, 1).unwrap();
        let mut stores = Stores::new();
        stores.add(HEAT).unwrap();
        stores.add(LIGHT).unwrap();
        let loader = Origin::System(SystemId("loader"));
        stores.get_mut(HEAT).at(Tick(0), &loader).insert(thing, 21);
        let mut events = EventLog::new(0, EventSeq(0));
        schedule.run(&mut stores, &mut events, Tick(1));
        assert_eq!(stores.get(LIGHT).get(thing), Some(&42));
        let mark = stores.get(LIGHT).mark(thing).unwrap();
        assert_eq!(
            (mark.tick, &mark.origin),
            (Tick(1), &Origin::System(SystemId("copy")))
        );
        assert_eq!(
            stores.get(HEAT).mark(thing).unwrap().origin,
            Origin::System(SystemId("double"))
        );
    }
}
