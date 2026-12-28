// SPDX-License-Identifier: GPL-3.0-only

//! [`Skeletons`]: what the bodies of people and creatures consist of when they fall down limp.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use nvdata_nif::joints::JointedBones;
use nvdata_resolve::FormId;
use nvsim_actors::forms::looks::{CreatureLook, Look, RaceLook};
use nvsim_core::Forms;
use nvsim_physics::limp::Limbs;
use nvsim_world::forms::reference::find;

use crate::models::Models;

/// The skeleton of a person whose record has none: claim C2 of `specs/actors/looks-of-a-person.md`.
const USUAL: &str = r"meshes\characters\_male\skeleton.nif";
/// The model of a record that stands for no creature. Whoever has it has the usual skeleton: the same claim.
const NOBODY: &str = "marker_creature.nif";

/// The limbs of everybody who has fallen, each made once for a skeleton and a size.
///
/// It is no state, for the same reasons as [`Models`]: it follows from the files, and a tick that needs a skeleton which nobody
/// has read yet reads it then.
#[derive(Debug, Default)]
pub struct Skeletons {
    files: Known<String, JointedBones>,
    /// By the path and by the bits of the size.
    limbs: Known<(String, u32), Limbs>,
}

/// What was made once. Nothing stands for a file that has none.
type Known<K, V> = Mutex<BTreeMap<K, Option<Arc<V>>>>;

impl Skeletons {
    /// The limbs of somebody. Nothing when their skeleton has no bodies, or cannot be read: then a line in
    /// [`Models::left_out`] says why.
    pub fn of(&self, models: &Models, forms: Forms<'_>, id: FormId) -> Option<Arc<Limbs>> {
        let (path, size) = body_of(forms, id)?;
        let key = (path.to_ascii_lowercase(), size.to_bits());
        if let Some(known) = lock(&self.limbs).get(&key) {
            return known.clone();
        }
        let bones = {
            let mut files = lock(&self.files);
            let read = || models.bones(&key.0).map(Arc::new);
            files.entry(key.0.clone()).or_insert_with(read).clone()
        };
        let limbs = bones.and_then(|bones| Limbs::of(&bones, size));
        let limbs = limbs.map(Arc::new);
        lock(&self.limbs).entry(key).or_insert(limbs).clone()
    }
}

/// Whoever panicked with it in his hands left whole entries behind, so it goes on.
fn lock<T>(held: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The skeleton of somebody, by its path, and how large they are beside it. The picture has the same ones: `LooksPlugin` of
/// `nvengine-actors`. Nothing for a creature without a skeleton.
pub fn body_of(forms: Forms<'_>, id: FormId) -> Option<(String, f32)> {
    let base = find(forms, id)?.base;
    let is_skeleton = |path: &&Arc<str>| {
        let name = path.rsplit(['\\', '/']).next();
        !name.is_some_and(|name| name.eq_ignore_ascii_case(NOBODY))
    };
    if let Some(look) = CreatureLook::of(forms, base, id.as_u64()) {
        let path = look.skeleton.as_ref().filter(is_skeleton)?;
        return Some((path.to_string(), look.size.unwrap_or(1.0)));
    }
    let look = Look::of(forms, base, id.as_u64())?;
    let path = look.skeleton.filter(is_skeleton);
    let path = path.map_or(USUAL, |path| path);
    let race = look
        .person
        .race
        .and_then(|race| forms.get::<RaceLook>(race));
    let of_race = race.map_or(1.0, |race| race.of(look.person.is_female).height);
    Some((path.to_owned(), look.person.height.unwrap_or(1.0) * of_race))
}
