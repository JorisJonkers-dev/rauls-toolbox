// SPDX-License-Identifier: GPL-3.0-only

//! What a domain hands over.

use std::collections::BTreeSet;

use nvdata_resolve::LocalId;
use nvsim_core::{DomainSection, FormKinds, SimSystem, Start, Stores};
use nvsim_save::{SaveError, SaveFile, SectionId, SessionKeys};

use crate::Event;

/// What the domains bring to a simulation. The file of each adds its own with a function `register`.
#[derive(Default)]
pub struct Parts {
    /// The kinds of form.
    pub kinds: FormKinds,
    /// For every domain the function that adds its stores.
    pub stores: Vec<fn(&mut Start<'_>)>,
    /// The systems, in any order.
    pub systems: Vec<Box<dyn SimSystem<Event>>>,
    /// What every domain keeps in a save.
    pub sections: Vec<Kept>,
}

impl Parts {
    /// The parts of every domain.
    pub fn of_every_domain() -> Self {
        let mut parts = Self::default();
        crate::domains::register(&mut parts);
        parts
    }
}

/// The section of one domain, whose type is not known here.
#[derive(Debug)]
pub struct Kept {
    /// Its name.
    pub id: SectionId,
    /// Puts the state into a save. The section that is there holds what sleeps.
    pub save: fn(&mut SaveFile, &Stores, &SessionKeys<'_>) -> Result<(), SaveError>,
    /// Puts the state of a save into stores that were just filled. In the save stays what has no place now. The set
    /// gets the forms made in play that the section names.
    pub load: fn(
        &mut SaveFile,
        &mut Stores,
        &SessionKeys<'_>,
        &mut BTreeSet<LocalId>,
    ) -> Result<(), SaveError>,
}

impl Kept {
    /// The section `S`.
    pub fn of<S: DomainSection>() -> Self {
        Self {
            id: S::ID,
            save: |file, stores, keys| {
                let asleep = file.get::<S>(keys)?.unwrap_or_default();
                file.put::<S>(&S::of(stores, keys, asleep)?, keys)
            },
            load: |file, stores, keys, named| match file.get_noting::<S>(keys, named)? {
                Some(section) => file.put::<S>(&section.restore(stores, keys), keys),
                // The game was saved without this domain, so it starts from the plugins.
                None => Ok(()),
            },
        }
    }
}
