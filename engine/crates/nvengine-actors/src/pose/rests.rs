// SPDX-License-Identifier: GPL-3.0-only

//! Who sits, lies or leans, and the one animation that moves them while they do.
//!
//! The simulation says who is on a piece of furniture and in which file he rests there ([`SeatRow`]). That file is an
//! animation for the same skeleton as every other one, so such a person has a [`Rig`](super::Rig) with only that.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use nvdata_resolve::FormId;
use nvengine_loop::Deltas;
use nvsim_game::SeatRow;

use super::does::Does;
use super::files::{FilesOfPeople, MoveFiles};

/// Everybody who rests in a pose of his own.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Rests(BTreeMap<FormId, Rest>);

#[derive(Debug)]
struct Rest {
    /// The animation in which he rests.
    file: Arc<str>,
    /// What moves him while he is on his feet, and what moves him now.
    files: Option<[Arc<MoveFiles>; 2]>,
}

impl Rests {
    /// What moves somebody while he rests. Nothing for who is on his feet.
    pub fn of(&self, person: FormId) -> Option<&Arc<MoveFiles>> {
        let files = self.0.get(&person)?.files.as_ref();
        files.map(|[_, rests]| rests)
    }

    fn row(&mut self, person: FormId, row: &SeatRow) {
        // The mark and how far he is say nothing here, and the same file is the same pose.
        let Some(file) = &row.file else {
            self.0.remove(&person);
            return;
        };
        if self.0.get(&person).is_none_or(|rest| rest.file != *file) {
            let file = Arc::clone(file);
            self.0.insert(person, Rest { file, files: None });
        }
    }
}

/// Learns who sits down and who gets up in this frame, and finds what moves each of them.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn sit(
    deltas: Res<'_, Deltas<SeatRow>>,
    files: Res<'_, FilesOfPeople>,
    mut rests: ResMut<'_, Rests>,
) {
    for delta in deltas.start.iter().chain(&deltas.ticks) {
        if delta.full {
            rests.0.clear();
        }
        for person in &delta.removed {
            rests.0.remove(person);
        }
        for (person, row) in delta.added.iter().chain(&delta.changed) {
            rests.row(*person, row);
        }
    }
    let mut known: Vec<_> = Vec::new();
    for (person, rest) in &mut rests.0 {
        let Some(usual) = files.of(*person).map(|files| &files.moves) else {
            rest.files = None;
            continue;
        };
        let is_other = |[of, _]: &[Arc<MoveFiles>; 2]| !Arc::ptr_eq(of, usual);
        if rest.files.as_ref().is_none_or(is_other) {
            rest.files = Some([Arc::clone(usual), resting(usual, &rest.file, &known)]);
        }
        let now = rest.files.as_ref().map(|[_, now]| now);
        known.extend(
            now.filter(|now| !known.iter().any(|one| Arc::ptr_eq(one, now)))
                .cloned(),
        );
    }
}

/// The files of somebody who rests in the animation `file`. People who rest alike have the same ones.
fn resting(usual: &MoveFiles, file: &str, known: &[Arc<MoveFiles>]) -> Arc<MoveFiles> {
    let new = MoveFiles {
        skeleton: usual.skeleton.clone(),
        animations: [(Does::Stands, file.to_owned())].into(),
        head: usual.head.clone(),
    };
    let same = known.iter().find(|known| ***known == new);
    same.map_or_else(|| Arc::new(new), Arc::clone)
}
