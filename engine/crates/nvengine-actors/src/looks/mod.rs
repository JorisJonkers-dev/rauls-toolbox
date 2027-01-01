// SPDX-License-Identifier: GPL-3.0-only

//! From the records of a person or a creature to the files that show them.
//!
//! What the records say is worked out in [`nvsim_actors::forms::looks`]. Here it becomes [`PersonFiles`](crate::PersonFiles): which models go
//! together, and what is changed in each of them. [`names`] has the names of the files that no record says, and is the one
//! place to correct them. The claims are those of `specs/actors/looks-of-a-person.md` and
//! `specs/actors/looks-of-a-creature.md`.

mod creatures;
mod files;
mod names;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

#[cfg(any(test, feature = "testkit"))]
use std::any::TypeId;
#[cfg(any(test, feature = "testkit"))]
use std::collections::{HashSet, VecDeque};

use bevy::app::{App, Plugin, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
#[cfg(any(test, feature = "testkit"))]
use bevy::ecs::schedule::{NodeId, Schedule, SystemKey, SystemSet};
#[cfg(any(test, feature = "testkit"))]
use bevy::ecs::system::{IntoSystem, System};
use bevy::ecs::system::{Query, Res, ResMut, SystemParam};
use nvdata_resolve::FormId;
use nvengine_assets::{AssetSource, GameFiles};
use nvengine_loop::{Deltas, RunningGame, Stage, follow};
#[cfg(any(test, feature = "testkit"))]
use nvengine_mirror::ApplySystems;
use nvengine_mirror::RowHistory;
use nvengine_world::ReferenceMirror;
use nvsim_core::Forms;
use nvsim_world::rows::reference::ReferenceRow;

use crate::bystander::stand;
use crate::person::Person;
use crate::pose::{FilesOfPeople, MoveFiles, PersonFiles, ask};

use files::Records;
use names::Who;

/// Whose records were read already.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Known {
    /// The object that each person was then, because a script can make another one of them.
    people: BTreeMap<FormId, FormId>,
    /// By the skeleton and by who moves it.
    moves: HashMap<(Arc<str>, Who), Arc<MoveFiles>>,
    /// See [`Records::missing`].
    missing: BTreeSet<Arc<str>>,
}

/// The game and its files.
#[derive(SystemParam)]
struct Game<'w> {
    running: Option<Res<'w, RunningGame>>,
    files: Option<Res<'w, GameFiles>>,
    deltas: Res<'w, Deltas<ReferenceRow>>,
    references: Res<'w, RowHistory<ReferenceMirror>>,
}

/// Reads the records of everybody who is new.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn look_up(
    game: Game<'_>,
    people: Query<'_, '_, &Person>,
    known: ResMut<'_, Known>,
    mut files: ResMut<'_, FilesOfPeople>,
) {
    let known = known.into_inner();
    if game.deltas.start.is_some() {
        // Another game can have other plugins.
        *known = Known::default();
        files.of_records.clear();
    }
    let (Some(running), Some(source)) = (&game.running, &game.files) else {
        return;
    };
    let mut there = BTreeSet::new();
    for Person(person) in &people {
        there.insert(*person);
        let Some(base) = game.references.current(*person).map(|row| row.base) else {
            continue;
        };
        if known.people.insert(*person, base) == Some(base) {
            continue;
        }
        let mut records = Records {
            forms: running.world().stores().forms(),
            has: &|path: &str| source.0.provider(path).is_some(),
            moves: &mut known.moves,
            missing: &mut known.missing,
        };
        let new = records.files(base, person.as_u64());
        files.of_records.remove(person);
        if let Some(new) = new {
            // Who looks like somebody else has the same files in memory, so a backend makes them once.
            let same = files.of_records.values().find(|files| ***files == new);
            let new = same.map_or_else(|| Arc::new(new), Arc::clone);
            files.of_records.insert(*person, new);
        }
    }
    if known.people.len() > there.len() {
        known.people.retain(|person, _| there.contains(person));
        files.of_records.retain(|person, _| there.contains(person));
    }
}

/// The files of a person or a creature with this record, or nothing when it says too little to show somebody. `luck` says
/// what the lists of the record give: whoever asks takes a number of the one who stands there.
#[must_use]
pub fn files_of(
    forms: Forms<'_>,
    source: &AssetSource,
    base: FormId,
    luck: u64,
) -> Option<PersonFiles> {
    let mut records = Records {
        forms,
        has: &|path: &str| source.provider(path).is_some(),
        moves: &mut HashMap::new(),
        missing: &mut BTreeSet::new(),
    };
    records.files(base, luck)
}

/// Gives everybody who is near the files that their records name. Whoever has some already, by hand, keeps them.
#[derive(Debug, Clone, Copy, Default)]
pub struct LooksPlugin;

impl Plugin for LooksPlugin {
    fn build(&self, app: &mut App) {
        follow::<ReferenceRow>(app);
        app.init_resource::<Known>()
            .init_resource::<FilesOfPeople>()
            // The bystanders of a game that is gone have left then, so nobody is looked up who is not there.
            .add_systems(
                Update,
                look_up.after(Stage::Mirror).after(stand).before(ask),
            );
    }
}

/// The type of the system that a function becomes, to find that system again in a schedule.
#[cfg(any(test, feature = "testkit"))]
fn system_type_of<M>(system: impl IntoSystem<(), (), M>) -> TypeId {
    IntoSystem::into_system(system).system_type()
}

/// The systems that are members of this set, also through the sets inside it.
#[cfg(any(test, feature = "testkit"))]
fn members_of(schedule: &Schedule, set: &impl SystemSet) -> Vec<SystemKey> {
    let Some(key) = schedule.graph().system_sets.get_key(set.intern()) else {
        return Vec::new();
    };
    let hierarchy = schedule.graph().hierarchy();
    let mut members = Vec::new();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([NodeId::Set(key)]);
    while let Some(node) = queue.pop_front() {
        if !seen.insert(node) {
            continue;
        }
        for child in hierarchy.neighbors(node) {
            if let Some(system) = child.as_system() {
                members.push(system);
            }
            queue.push_back(child);
        }
    }
    members
}

impl LooksPlugin {
    /// The steps that make or take away people in this schedule, by the name the list gives them.
    ///
    /// Bevy orders steps by what they say they read and write, and making or taking away an entity goes
    /// through `Commands`, which say nothing. Bevy therefore cannot know who makes people, so the list is
    /// written by hand here, with the reason for each entry.
    ///
    /// - `stand` of `bystander` spawns the entity of everybody who comes near, and despawns it when they
    ///   go away or a new game begins. It is found by the type of its function, which no other step has.
    /// - `apply` of `nvengine-mirror` makes and takes away the entities of every mirror, among them those
    ///   of `PersonMirror`, which shows the people who have a row. It takes the whole world, so Bevy sees
    ///   what it touches, but no edge orders it with a reader. It is found as the member of
    ///   [`ApplySystems`].
    ///
    /// The names are for the messages of a test. Unlike the names Bevy gives, they are there also without
    /// the feature `systems`.
    #[must_use]
    #[cfg(any(test, feature = "testkit"))]
    pub fn makers_of_people_in(schedule: &Schedule) -> Vec<(&'static str, SystemKey)> {
        let mut makers: Vec<(&'static str, SystemKey)> = members_of(schedule, &ApplySystems)
            .into_iter()
            .map(|member| ("apply of nvengine-mirror", member))
            .collect();
        let of_stand = system_type_of(stand);
        if let Ok(steps) = schedule.systems() {
            for (key, step) in steps {
                if step.system_type() == of_stand {
                    makers.push(("stand of bystander", key));
                }
            }
        }
        makers
    }

    /// The steps that make or take away things in this schedule, by the name the list gives them.
    ///
    /// - `apply` of `nvengine-mirror` makes and takes away the entities of `ReferenceMirror`, which shows
    ///   the placed references. No other step spawns or despawns one: `stand` of `bystander` makes only
    ///   people. See [`LooksPlugin::makers_of_people_in`] for why the list is written by hand.
    #[must_use]
    #[cfg(any(test, feature = "testkit"))]
    pub fn makers_of_things_in(schedule: &Schedule) -> Vec<(&'static str, SystemKey)> {
        members_of(schedule, &ApplySystems)
            .into_iter()
            .map(|member| ("apply of nvengine-mirror", member))
            .collect()
    }
}
