// SPDX-License-Identifier: GPL-3.0-only

//! Which files a creature consists of.
//!
//! Its record names all of them, so nothing is changed in a model as it is for a person. The claims are those of
//! `specs/actors/looks-of-a-creature.md`.

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvengine_render::SkinModel;
use nvsim_actors::forms::looks::CreatureLook;

use super::files::Records;
use super::names::{self, Who};
use crate::pose::PersonFiles;

impl Records<'_> {
    /// The files of the creature with this record. One without a skeleton has none.
    pub fn of_creature(&mut self, base: FormId, luck: u64) -> Option<PersonFiles> {
        let look = CreatureLook::of(self.forms, base, luck)?;
        let skeleton = look.skeleton.filter(|model| names::is_skeleton(model))?;
        let mut models = look.models;
        // Records of New Vegas still name parts that no archive has any more, beside the whole body: claim C7.
        if models.iter().any(|path| (self.has)(path)) {
            models.retain(|path| {
                let is_there = (self.has)(path);
                if !is_there && self.missing.insert(Arc::clone(path)) {
                    tracing::warn!(file = %path, creature = %base, "a creature names a model that is not there");
                }
                is_there
            });
        }
        Some(PersonFiles {
            moves: self.moves_of(skeleton, Who::Creature),
            models: models.into_iter().map(SkinModel::from).collect(),
            size: look.size.unwrap_or(1.0),
        })
    }
}
