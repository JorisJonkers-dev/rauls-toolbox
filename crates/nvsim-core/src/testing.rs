// SPDX-License-Identifier: GPL-3.0-only

//! A made-up game for the tests of this crate: forms that hold a count, and one system that adds the counts up.

use nvdata_resolve::FormId;
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::change::Change;
use crate::command::{CommandEnvelope, CommandSource, Gate, Refusal};
use crate::event::Origin;
use crate::form::testing::Chest;
use crate::ids::{SystemId, Tick};
use crate::permission::{Guarded, Level, Permission};
use crate::save::SaveCommand;
use crate::schedule::{Access, Schedule, SimSystem};
use crate::store::StoreKey;
use crate::stores::Stores;
use crate::world::SimWorld;

/// The count of every form.
pub(crate) const COUNTS: StoreKey<u64> = StoreKey::new("test.counts");
/// The sum of all counts, under [`SUM`].
pub(crate) const TOTALS: StoreKey<u64> = StoreKey::new("test.totals");

pub(crate) fn form(local: u32) -> FormId {
    FormId::from_parts(1, local).unwrap()
}

/// The form that holds the sum.
pub(crate) fn sum() -> FormId {
    form(0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Order {
    /// Gives a form a count, and makes the form when it has none.
    Set(u32, u64),
    /// Adds to the count of a form that has one.
    Add(u32, u64),
    /// Takes the count of a form away.
    Remove(u32),
    /// A fault on purpose: changes a count and then refuses.
    WriteThenRefuse(u32),
    /// Makes a chest with this count, which gets the same count in the store.
    Make(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Happened {
    Counted(FormId, u64),
    Removed(FormId),
    Summed(u64),
}

/// What every order needs.
pub(crate) const COUNTS_WRITE: Permission = Permission::new("counts", Level::Write);

impl Guarded for Order {
    fn permission(&self) -> Permission {
        COUNTS_WRITE
    }
}

/// The place of the kind among those of [`Order`], then its numbers.
impl SaveCommand for Order {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        let (kind, local, count) = match *self {
            Self::Set(local, count) => (0, local, Some(count)),
            Self::Add(local, more) => (1, local, Some(more)),
            Self::Remove(local) => (2, local, None),
            Self::WriteThenRefuse(local) => (3, local, None),
            Self::Make(count) => (4, count, None),
        };
        out.u8(kind);
        out.u32(local);
        if let Some(count) = count {
            out.u64(count);
        }
        Ok(())
    }

    fn read(_: u32, input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let (kind, local) = (input.u8()?, input.u32()?);
        Ok(match kind {
            0 => Self::Set(local, input.u64()?),
            1 => Self::Add(local, input.u64()?),
            2 => Self::Remove(local),
            3 => Self::WriteThenRefuse(local),
            4 => Self::Make(local),
            _ => return Err(input.wrong("there is no such order")),
        })
    }
}

fn no_such(id: FormId) -> Refusal {
    Refusal::Impossible {
        reason: format!("{id:?} has no count"),
    }
}

pub(crate) fn apply(
    order: &Order,
    change: &mut Change<'_, Happened>,
) -> Result<Option<FormId>, Refusal> {
    match *order {
        Order::Set(local, count) => {
            let id = form(local);
            let made = change.write(COUNTS).insert(id, count).is_none();
            change.emit(Happened::Counted(id, count));
            Ok(made.then_some(id))
        }
        Order::Add(local, more) => {
            let id = form(local);
            let mut counts = change.write(COUNTS);
            let count = counts.get_mut(id).ok_or_else(|| no_such(id))?;
            *count = count.wrapping_add(more);
            let count = *count;
            change.emit(Happened::Counted(id, count));
            Ok(None)
        }
        Order::Remove(local) => {
            let id = form(local);
            change.write(COUNTS).remove(id).ok_or_else(|| no_such(id))?;
            change.emit(Happened::Removed(id));
            Ok(None)
        }
        Order::WriteThenRefuse(local) => {
            change.write(COUNTS).insert(form(local), 0);
            Err(no_such(form(local)))
        }
        Order::Make(count) => {
            let id = change.make(Chest { count, lid: None })?;
            change.write(COUNTS).insert(id, count.into());
            change.emit(Happened::Counted(id, count.into()));
            Ok(Some(id))
        }
    }
}

/// Adds all counts up, once per tick.
pub(crate) struct Total;

impl SimSystem<Happened> for Total {
    fn id(&self) -> SystemId {
        SystemId("total")
    }

    fn access(&self) -> Access {
        Access::new().reads(COUNTS).writes(TOTALS)
    }

    fn run(&self, change: &mut Change<'_, Happened>) {
        let total = change
            .read(COUNTS)
            .iter()
            .fold(0_u64, |total, (_, count)| total.wrapping_add(*count));
        if change.read(TOTALS).get(sum()) != Some(&total) {
            change.write(TOTALS).insert(sum(), total);
            change.emit(Happened::Summed(total));
        }
    }
}

/// Lets players do everything and mods nothing, and looks at no more than three commands of the console in a tick.
pub(crate) struct Door;

impl Gate<Order> for Door {
    fn check(&self, envelope: &CommandEnvelope<Order>) -> Result<(), Refusal> {
        match envelope.source {
            CommandSource::CodeMod(_) => Err(Refusal::NotAllowed {
                permission: COUNTS_WRITE,
            }),
            _ => Ok(()),
        }
    }

    fn most_in_a_tick(&self, source: &CommandSource) -> u32 {
        match source {
            CommandSource::Console => 3,
            _ => u32::MAX,
        }
    }
}

/// The stores of a world in which the forms 1 to `forms` start with the count 10.
pub(crate) fn stores(forms: u32) -> Stores {
    let mut stores = Stores::new();
    stores.add(COUNTS).unwrap();
    stores.add(TOTALS).unwrap();
    let loader = Origin::System(SystemId("loader"));
    let mut counts = stores.get_mut(COUNTS).at(Tick(0), &loader);
    for local in 1..=forms {
        counts.insert(form(local), 10);
    }
    stores
}

/// A world with these [`stores`]. It remembers 4 ticks.
pub(crate) fn world(forms: u32) -> SimWorld<Order, Happened> {
    world_behind(forms, Door)
}

/// The same with another gate.
pub(crate) fn world_behind(
    forms: u32,
    gate: impl Gate<Order> + 'static,
) -> SimWorld<Order, Happened> {
    let schedule = Schedule::new([Box::new(Total) as Box<dyn SimSystem<_>>]).unwrap();
    SimWorld::new(stores(forms), schedule, apply, gate, 4).unwrap()
}

pub(crate) fn from(
    source: CommandSource,
    seq: u64,
    tick: u64,
    order: Order,
) -> CommandEnvelope<Order> {
    CommandEnvelope {
        source,
        seq,
        tick: Tick(tick),
        command: order,
    }
}
