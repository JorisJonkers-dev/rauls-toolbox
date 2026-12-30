// SPDX-License-Identifier: GPL-3.0-only

//! [`Postures`]: how somebody is bent who falls off a chair or out of a bed.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use nvdata_nif::figure::Figure;
use nvdata_nif::model::Transform;
use nvdata_nif::motion::{Movement, Pose, Sequence};
use nvsim_physics::limp::{Limbs, Posture};

use super::begins_in;
use crate::models::Models;

/// Where an animation has the nodes that it moves, in its first moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Begins {
    /// The node that carries the way of the body.
    root: String,
    nodes: Vec<(String, Pose)>,
}

/// The postures in which people sat or lay who have fallen since, each made once for a skeleton, a size and an animation.
///
/// It is no state, for the same reasons as [`Models`].
#[derive(Debug, Default)]
pub struct Postures(Mutex<Held>);

#[derive(Debug, Default)]
struct Held {
    /// By the path in small letters. Nothing for one that cannot be read.
    skeletons: BTreeMap<String, Option<Arc<Figure>>>,
    /// By the skeleton, the bits of the size, and the animation.
    postures: BTreeMap<(String, u32, String), Option<Arc<Posture>>>,
}

impl Begins {
    pub(super) fn of(sequence: &Sequence) -> Self {
        let mut nodes: Vec<(String, Pose)> = Vec::new();
        for track in &sequence.tracks {
            let Some(Movement::Transform(movement)) = &track.movement else {
                continue;
            };
            // Of two tracks for one node the first one counts, as in the picture.
            let name = &track.target.node;
            if !nodes
                .iter()
                .any(|(known, _)| known.eq_ignore_ascii_case(name))
            {
                nodes.push((name.clone(), movement.at(sequence.start)));
            }
        }
        Self {
            root: sequence.accumulation_root.clone(),
            nodes,
        }
    }

    /// Where each node of a skeleton is then, in the space of the file. What the animation does not move is at rest beside the
    /// node above it. The picture does the same: `Moves::play` in `nvengine-assets`, which also says why the root is at the
    /// origin when it has no track of its own and one below it has (claim C39 of `specs/nif/skins-and-animations.md`).
    fn places(&self, skeleton: &Figure) -> Vec<Transform> {
        let mut said: Vec<Option<&Pose>> = vec![None; skeleton.nodes.len()];
        for (name, pose) in &self.nodes {
            if let Some(number) = find(skeleton, name) {
                said[number].get_or_insert(pose);
            }
        }
        let root = find(skeleton, &self.root).filter(|root| {
            let mut nodes = skeleton.nodes.iter().zip(&said);
            said[*root].is_none()
                && nodes.any(|(node, said)| node.parent == Some(*root) && said.is_some())
        });
        skeleton.places(|number, node| match said[number] {
            Some(pose) => pose.over(&node.transform),
            None if root == Some(number) => Transform {
                scale: node.transform.scale,
                ..Transform::default()
            },
            None => node.transform,
        })
    }
}

/// The node with this name, by the rule of the picture: as it is written, or else in another case of its letters.
fn find(skeleton: &Figure, name: &str) -> Option<usize> {
    let nodes = &skeleton.nodes;
    let as_written = || nodes.iter().position(|node| node.name == name);
    let in_any_case = || {
        let mut nodes = nodes.iter();
        nodes.position(|node| node.name.eq_ignore_ascii_case(name))
    };
    if name.is_empty() {
        return None;
    }
    as_written().or_else(in_any_case)
}

impl Postures {
    /// How somebody with this skeleton, this size and these limbs is bent when the animation `file` begins. Nothing when the
    /// files do not say it: then a line in [`Models::left_out`] says why.
    pub fn of(
        &self,
        models: &Models,
        (skeleton, size): (&str, f32),
        limbs: &Limbs,
        file: &str,
    ) -> Option<Arc<Posture>> {
        let skeleton = skeleton.to_ascii_lowercase();
        let key = (skeleton, size.to_bits(), file.to_ascii_lowercase());
        // Whoever panicked with it in his hands left whole entries behind, so it goes on.
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Held {
            skeletons,
            postures,
        } = &mut *held;
        if let Some(known) = postures.get(&key) {
            return known.clone();
        }
        let read = || super::read(models, &key.0, true, "its bones", Figure::read).map(Arc::new);
        let bones = skeletons.entry(key.0.clone()).or_insert_with(read).clone();
        let begins = begins_in(models, &key.2);
        let posture = bones.zip(begins).and_then(|(bones, begins)| {
            let rest = bones.places(|_, node| node.transform);
            let now = begins.places(&bones);
            let place = |name: &str| find(&bones, name).map(|number| [rest[number], now[number]]);
            Posture::of(limbs, size, place)
        });
        postures.entry(key).or_insert(posture.map(Arc::new)).clone()
    }
}
