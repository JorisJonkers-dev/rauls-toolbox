// SPDX-License-Identifier: GPL-3.0-only

//! What a domain hands over.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use nvdata_resolve::{FormKey, LocalId};
use nvsim_actors::Used;
use nvsim_ai::Grounds;
use nvsim_conditions::{Question, Unanswered};
use nvsim_core::{
    Change, DomainSection, FormKind, FormKinds, Forms, Refusal, SimSystem, Start, Stores,
};
use nvsim_save::{SaveError, SaveFile, SectionId, SessionKeys};
use nvsim_script::FunctionTable;

use crate::Event;
use crate::ground::Ground;

/// Makes a system from what is there when the plugins were read. One that would have nothing to do is none.
pub type SystemFrom = fn(Given<'_>) -> Option<Box<dyn SimSystem<Event>>>;

/// What a system can be made from.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    /// The forms of the plugins.
    pub forms: Forms<'a>,
    /// The answers of every domain.
    pub answers: &'a Arc<Answers>,
    /// The functions that a script can call.
    pub functions: &'a Arc<FunctionTable>,
    /// What holds a body, and who is where.
    pub ground: &'a Arc<Ground>,
    /// Where people can walk.
    pub paths: &'a Arc<Grounds>,
}

/// When in a tick a system runs. The commands come before all of them.
///
/// This is the one place that says the order: that of the table "One tick" in `docs/design/first-playable.md`. A system
/// runs after every system of an earlier phase, and within a phase the stores that it reads and writes decide. A script
/// can write to every store, so nothing else could say when it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    /// Who plays, as the commands of this tick have left it. That can begin or end the rest of the world.
    Players,
    /// The clock goes on.
    Time,
    /// Which cells are near a player, and what follows from that. Whoever joined in this tick counts.
    Near,
    /// The people decide what to do, and go through doors. A script can still change what they want in this tick.
    People,
    /// The scripts of the world. They see who came in this tick.
    Scripts,
    /// Bodies move, after everything that says where to or puts something elsewhere.
    Moves,
    /// Quests and conversations. They run scripts of their own.
    Quests,
    /// What the time does to the world besides, such as filling a container again.
    Refill,
    /// What shows the state after all others, or keeps two parts of it the same.
    End,
}

impl Phase {
    /// Whether nothing of this phase happens while the world rests: P21 in `docs/design/README.md`. It is a question about
    /// the whole phase, so no system asks it, and one that joins later cannot forget to.
    pub const fn rests(self) -> bool {
        // A cell is reset by `Near`, which rests. When a script brings the world to rest later in that tick, `Refill` still
        // has to finish it, because nothing says it a second time.
        !matches!(
            self,
            Self::Players | Self::Quests | Self::Refill | Self::End
        )
    }
}

/// The answer of a domain to a question of a condition.
pub type Answer = fn(&Change<'_, Event>, &Question) -> Result<f32, Unanswered>;

/// The functions that a condition can ask, by their number in a plugin.
pub type Answers = BTreeMap<u16, Answer>;

/// What a player does with a thing in reach.
pub type Use = fn(&mut Change<'_, Event>, Used) -> Result<(), Refusal>;

/// What a player can do with things, by the kind of the object.
pub type Uses = BTreeMap<FormKind, Use>;

/// What the domains bring to a simulation. The file of each adds its own with a function `register`.
pub struct Parts {
    /// The functions that scripts can call. It has those of the scripts themselves already.
    pub functions: FunctionTable,
    /// The kinds of form.
    pub kinds: FormKinds,
    /// For every domain the function that adds its stores.
    pub stores: Vec<fn(&mut Start<'_>)>,
    /// The systems of each phase, in any order.
    pub systems: Vec<(Phase, Box<dyn SimSystem<Event>>)>,
    /// The systems that are made when the forms are there.
    pub systems_from: Vec<(Phase, SystemFrom)>,
    /// The answers for conditions. Each domain adds those about itself.
    pub answers: Answers,
    /// What a player can do with things. Each domain adds the kinds that it knows.
    pub uses: Uses,
    /// What every domain keeps in a save.
    pub sections: Vec<Kept>,
}

impl Parts {
    /// Adds the answers of a domain, each with the name and the number of its function.
    ///
    /// Names and numbers are `[documented]`: the table of the functions on the page about conditions (`CTDA`) of the
    /// fopdoc wiki, <https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html>, read on 2026-12-25. The page
    /// does not say what a function gives, so each answer here is a `[hypothesis]` from the name.
    ///
    /// # Panics
    ///
    /// Panics when a function has an answer already, which is a fault in the code.
    pub fn answer<const N: usize>(&mut self, answers: [(&'static str, u16, Answer); N]) {
        for (name, function, answer) in answers {
            let other = self.answers.insert(function, answer);
            assert!(other.is_none(), "{name} has two answers");
        }
    }

    /// Adds what a player does with things of these kinds.
    ///
    /// # Panics
    ///
    /// Panics when a player does something with such a thing already, which is a fault in the code.
    pub fn used_as(&mut self, kinds: impl IntoIterator<Item = [u8; 4]>, does: Use) {
        for kind in kinds.into_iter().map(FormKind::new) {
            let other = self.uses.insert(kind, does);
            assert!(other.is_none(), "{kind} is used in two ways");
        }
    }

    /// The parts of every domain.
    pub fn of_every_domain() -> Self {
        let mut parts = Self {
            functions: nvsim_script::built_in(),
            kinds: FormKinds::default(),
            stores: Vec::new(),
            systems: Vec::new(),
            systems_from: Vec::new(),
            answers: Answers::new(),
            uses: Uses::new(),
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
