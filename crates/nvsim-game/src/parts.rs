// SPDX-License-Identifier: GPL-3.0-only

//! What a domain hands over.

use std::collections::BTreeSet;

use nvdata_resolve::{FormKey, LocalId};
use nvsim_core::{DomainSection, FormKinds, Forms, SimSystem, Start, Stores};
use nvsim_save::{SaveError, SaveFile, SectionId, SessionKeys};
use nvsim_script::FunctionTable;

use crate::Event;

/// Makes a system from what the plugins say. One that would have nothing to do is none.
pub type SystemFrom = fn(Forms<'_>) -> Option<Box<dyn SimSystem<Event>>>;

/// What the domains bring to a simulation. The file of each adds its own with a function `register`.
pub struct Parts {
    /// The functions that scripts can call. It has those of the scripts themselves already.
    pub functions: FunctionTable,
    /// The kinds of form.
    pub kinds: FormKinds,
    /// For every domain the function that adds its stores.
    pub stores: Vec<fn(&mut Start<'_>)>,
    /// The systems, in any order.
    pub systems: Vec<Box<dyn SimSystem<Event>>>,
    /// The systems that are made when the forms are there.
    pub systems_from: Vec<SystemFrom>,
    /// What every domain keeps in a save.
    pub sections: Vec<Kept>,
}

impl Parts {
    /// The parts of every domain.
    pub fn of_every_domain() -> Self {
        let mut parts = Self {
            functions: nvsim_script::built_in(),
            kinds: FormKinds::default(),
            stores: Vec::new(),
            systems: Vec::new(),
            systems_from: Vec::new(),
            sections: Vec::new(),
        };
        crate::domains::register(&mut parts);
        parts
    }
}

/// The forms that a load came upon.
#[derive(Debug, Default)]
pub struct Met {
    /// The numbers of the forms made in play that something in the save names.
    pub named: BTreeSet<LocalId>,
    /// The forms of plugins that something names which has no place now.
    pub asleep: BTreeSet<FormKey>,
}

/// The section of one domain, whose type is not known here.
#[derive(Debug)]
pub struct Kept {
    /// Its name.
    pub id: SectionId,
    /// The version that this program writes.
    pub version: u32,
    /// Whether a load can go on without it when it is damaged.
    pub can_start_empty: bool,
    /// Puts the state into a save. The section that is there holds what sleeps.
    pub save: fn(&mut SaveFile, &Stores, &SessionKeys<'_>) -> Result<(), SaveError>,
    /// Puts the state of a save into stores that were just filled. In the save stays what has no place now.
    pub load: fn(&mut SaveFile, &mut Stores, &SessionKeys<'_>, &mut Met) -> Result<(), SaveError>,
    /// Whether it asks for the forms of another domain when it loads. Such a section comes after all others.
    pub comes_last: bool,
    /// What a load of the player changes besides. A machine that joins a session does not do it, because it goes on
    /// where the others are.
    pub on_load: Option<fn(&mut Stores)>,
}

impl Kept {
    /// The section `S`.
    pub fn of<S: DomainSection>() -> Self {
        Self {
            id: S::ID,
            version: S::VERSION,
            can_start_empty: S::CAN_START_EMPTY,
            save: |file, stores, keys| {
                let asleep = file.get::<S>(keys)?.unwrap_or_default();
                file.put::<S>(&S::of(stores, keys, asleep)?, keys)
            },
            load: |file, stores, keys, met| match file.get_noting::<S>(keys, &mut met.named)? {
                Some(section) => {
                    let asleep = section.restore(stores, keys);
                    file.put_noting::<S>(&asleep, keys, &mut met.asleep)
                }
                // The game was saved without this domain, so it starts from the plugins.
                None => Ok(()),
            },
            comes_last: false,
            on_load: None,
        }
    }
}
