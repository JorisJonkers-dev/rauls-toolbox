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

use bevy::app::{App, Plugin, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Query, Res, ResMut, SystemParam};
use nvdata_resolve::FormId;
use nvengine_assets::{AssetSource, GameFiles};
use nvengine_loop::{Deltas, RunningGame, Stage, follow};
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
