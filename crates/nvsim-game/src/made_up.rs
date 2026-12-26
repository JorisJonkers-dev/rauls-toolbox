// SPDX-License-Identifier: GPL-3.0-only

//! Two made-up parts of a simulation for the tests of this crate. Each counts the ticks for one form of a plugin and
//! keeps that in a section of its own. A game can go on without the hints, and not without the tasks. The section is in
//! its third version.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Change, DomainSection, SimSystem, Start, StoreKey, Stores, SystemId, Tick,
};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
    Upgrade,
};
use nvsim_testkit::{Plugins, id};

use crate::parts::{Kept, Parts, Phase};
use crate::testing::setup;
use crate::{Event, Simulation};

/// The part whose section can be left out.
pub const HINTS: bool = true;
/// The part whose section cannot.
pub const TASKS: bool = false;

/// The section of one part, and its state: a count by form.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counts<const EMPTY: bool>(pub BTreeMap<StableKey, u32>);

impl<const EMPTY: bool> Counts<EMPTY> {
    pub const STORE: StoreKey<u32> = StoreKey::new(if EMPTY { "test.hints" } else { "test.tasks" });
}

impl<const EMPTY: bool> DomainSection for Counts<EMPTY> {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, mut asleep: Self) -> Result<Self, SaveError> {
        for (id, count) in stores.get(Self::STORE).iter() {
            asleep.0.insert(keys.to_stable(id)?, *count);
        }
        Ok(asleep)
    }

    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let mut store = stores.get_mut(Self::STORE).at(Tick(0), &Start::ORIGIN);
        self.0.retain(|key, count| match keys.from_stable(key) {
            Some(id) => {
                store.insert(id, *count);
                false
            }
            None => true,
        });
        self
    }
}

/// From version 1 to version 2: a count had one byte.
fn longer_counts(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        out.u32(input.u8()?.into());
        Ok(())
    })
}

/// From version 2 to version 3: the count comes before its form. Nothing is counted zero times.
fn counts_first(
    input: &mut SectionReader<'_>,
    _: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        let (form, count) = (input.form()?, input.u32()?);
        if count == 0 {
            return Err(input.wrong(format!("{form} is counted zero times")));
        }
        out.u32(count);
        out.form(&form)
    })
}

/// A count of each form, each of another plugin, in the bytes of version 1 or 2.
pub fn older(version: u32, counts: &[(&str, u32, u8)]) -> Vec<u8> {
    let mut bytes = number(counts.len());
    for (at, (plugin, local, count)) in counts.iter().enumerate() {
        bytes.extend(number(at + 1));
        bytes.extend(number(plugin.len()));
        bytes.extend(plugin.bytes());
        bytes.extend(local.to_le_bytes());
        bytes.extend([*count]);
        if version == 2 {
            bytes.extend([0; 3]);
        }
    }
    bytes
}

fn number(value: usize) -> Vec<u8> {
    u32::try_from(value).unwrap().to_le_bytes().to_vec()
}

impl<const EMPTY: bool> SaveSection for Counts<EMPTY> {
    type State = Self;
    const ID: SectionId = SectionId::new(if EMPTY { "hints" } else { "tasks" });
    const VERSION: u32 = 3;
    const UPGRADES: &'static [Upgrade] = &[longer_counts, counts_first];
    const CAN_START_EMPTY: bool = EMPTY;

    fn write(state: &Self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.list(&state.0, |out, (form, count)| {
            out.u32(*count);
            out.form(form)
        })
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let counts = input.list(|input| {
            let count = input.u32()?;
            Ok((input.form()?, count))
        })?;
        Ok(Self(counts.into_iter().collect()))
    }
}

/// Counts the ticks for one form.
struct Count<const EMPTY: bool>;

impl<const EMPTY: bool> SimSystem<Event> for Count<EMPTY> {
    fn id(&self) -> SystemId {
        SystemId(Counts::<EMPTY>::STORE.id().0)
    }

    fn access(&self) -> Access {
        Access::new().writes(Counts::<EMPTY>::STORE)
    }

    fn run(&self, change: &mut Change<'_, Event>) {
        let form = counted_form();
        let mut counts = change.write(Counts::<EMPTY>::STORE);
        let count = counts.get(form).copied().unwrap_or_default();
        counts.insert(form, count + 1);
    }
}

/// The form that both parts count for.
pub fn counted_form() -> FormId {
    id(0, 0x10)
}

fn add<const EMPTY: bool>(parts: &mut Parts) {
    parts
        .stores
        .push(|start| start.store(Counts::<EMPTY>::STORE, []));
    let count = Box::new(Count::<EMPTY>);
    parts.systems.push((Phase::End, count));
    parts.sections.push(Kept::of::<Counts<EMPTY>>());
}

/// The simulation of these plugins with both parts, after this many ticks.
pub fn counting(plugins: &Plugins, ticks: u32) -> Simulation {
    let mut parts = Parts::of_every_domain();
    add::<HINTS>(&mut parts);
    add::<TASKS>(&mut parts);
    let started = Simulation::of(parts, setup(plugins), |plugin| plugins.open(plugin));
    let mut simulation = started.unwrap().0;
    simulation.sim_mut().run(ticks, |_| ());
    simulation
}

/// What the hints and the tasks have counted.
pub fn counted(simulation: &Simulation) -> (Option<u32>, Option<u32>) {
    let stores = simulation.sim().world().stores();
    let hints = stores.get(Counts::<HINTS>::STORE).get(counted_form());
    let tasks = stores.get(Counts::<TASKS>::STORE).get(counted_form());
    (hints.copied(), tasks.copied())
}
