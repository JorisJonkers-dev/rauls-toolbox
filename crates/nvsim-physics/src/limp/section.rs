// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of the bodies that fell.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Place, Sharding, Start, StoreKey, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
    Upgrade,
};

use super::fallen::Fallen;
use crate::stores::fallen::FALLEN;

/// The section `fallen`: where every part of a limp body is, bit for bit. So a body that falls goes on falling the same way
/// after a save was loaded, and one that lies is not a hair elsewhere.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FallenSection {
    bodies: BTreeMap<StableKey, Fallen>,
}

impl DomainSection for FallenSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let mut section = asleep;
        for (body, fallen) in stores.get(FALLEN).iter() {
            section.bodies.insert(keys.to_stable(body)?, fallen.clone());
        }
        Ok(section)
    }

    /// A body whose plugin is gone sleeps.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        let mut store = stores.get_mut(FALLEN).at(Tick(0), &Start::ORIGIN);
        self.bodies.retain(|key, fallen| {
            let body = keys.from_stable(key);
            body.map(|body| store.insert(body, fallen.clone()))
                .is_none()
        });
        self
    }
}

/// Version 2 is the list of the bodies. Each has its origin, whether it lies still, its parts (place and turn, and the speed and
/// the spin only when it does not lie still), how it begins, its two counts of ticks, and whether it fell off something, and then
/// that thing. All other numbers are `f32`.
///
/// Version 1 did not have what a body falls off.
impl SaveSection for FallenSection {
    type State = Self;
    const ID: SectionId = SectionId::new("fallen");
    const VERSION: u32 = 2;
    const UPGRADES: &'static [Upgrade] = &[off_nothing];
    // Without it everybody who lay there stands again.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.bodies, |out, (body, fallen)| {
            out.form(body)?;
            fallen.write(*keys, out)
        })
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut bodies = BTreeMap::new();
        input.list(|input| {
            let body = input.form()?;
            let fallen = Fallen::read(input, *keys)?;
            if bodies.contains_key(&body) {
                return Err(input.wrong(format!("{body} has fallen twice")));
            }
            bodies.insert(body, fallen);
            Ok(())
        })?;
        Ok(Self { bodies })
    }
}

/// From version 1 to 2. Until then nobody knew any more what somebody had fallen off.
fn off_nothing(
    input: &mut SectionReader<'_>,
    keys: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    input.list_into(out, |input, out| {
        out.form(&input.form()?)?;
        Fallen::read_first(input)?.write(keys, out)
    })
}

/// How the fallen bodies are cut, so that two machines of a session find and repair what differs. It is one shard, as for
/// [`Motions`](crate::Motions).
#[derive(Debug)]
pub struct FallenBodies;

impl Sharding for FallenBodies {
    type Value = Fallen;
    const STORE: StoreKey<Fallen> = FALLEN;
    const SECTION: SectionId = SectionId::new("fallen");

    fn place(_: FormId, _: &Fallen) -> Place {
        Place::Whole
    }

    fn write(
        fallen: &Fallen,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        fallen.write(*keys, out)
    }

    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Fallen, SaveError> {
        Fallen::read(input, *keys)
    }
}
