// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of the bodies that fell.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Place, Sharding, Start, StoreKey, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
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

/// Version 1 is the list of the bodies. Each has its origin, whether it lies still, its parts (place and turn, and the speed and
/// the spin only when it does not lie still), how it begins, and its two counts of ticks. All numbers are `f32`.
impl SaveSection for FallenSection {
    type State = Self;
    const ID: SectionId = SectionId::new("fallen");
    const VERSION: u32 = 1;
    // Without it everybody who lay there stands again.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.bodies, |out, (body, fallen)| {
            out.form(body)?;
            fallen.write(out)
        })
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let mut bodies = BTreeMap::new();
        input.list(|input| {
            let body = input.form()?;
            let fallen = Fallen::read(input)?;
            if bodies.contains_key(&body) {
                return Err(input.wrong(format!("{body} has fallen twice")));
            }
            bodies.insert(body, fallen);
            Ok(())
        })?;
        Ok(Self { bodies })
    }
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
        _: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        fallen.write(out)
    }

    fn read(input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Fallen, SaveError> {
        Fallen::read(input)
    }
}
