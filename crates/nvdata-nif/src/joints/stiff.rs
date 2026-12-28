// SPDX-License-Identifier: GPL-3.0-only
//! One body for a skeleton whose file has none.

use super::{BoneBody, JointedBones};
use crate::figure::Figure;
use crate::model::Transform;
use crate::solid::{Filter, Form, Material, SolidShape};

/// What such a body weighs, in kilograms.
const WEIGHS: f32 = 60.0;
/// The least that it reaches to each side of its middle, in units of the file. The bones alone are thinner than what is drawn on
/// them.
const REACHES: f32 = 5.0;
/// A bone that is further away than this, a kilometre and a half, is a mistake.
const FARTHEST: f32 = 1e5;

impl JointedBones {
    /// The same bodies, or one in their place when the file has none: a box around all bones, which hangs from the first of
    /// them. Without it, somebody whose skeleton has no bodies would stand or hover there for ever when they are dead. With it
    /// they fall over in one stiff piece.
    ///
    /// The box and its numbers are a choice of this project and say nothing about the game. A figure without bones, or with a
    /// place that is no number, gets none.
    #[must_use]
    pub fn or_one_for_all(mut self, figure: &Figure) -> Self {
        if self.bones.is_empty() {
            self.bones.extend(around(figure));
        }
        self
    }
}

fn around(figure: &Figure) -> Option<BoneBody> {
    let places = figure.places(|_, node| node.transform);
    let first = figure.nodes.first()?;
    let place = *places.first()?;
    let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
    for at in places.iter().map(|place| place.translation) {
        low = [0, 1, 2].map(|axis| low[axis].min(at[axis]));
        high = [0, 1, 2].map(|axis| high[axis].max(at[axis]));
    }
    let middle = [0, 1, 2].map(|axis| f32::midpoint(low[axis], high[axis]));
    let half = [0, 1, 2].map(|axis| ((high[axis] - low[axis]) / 2.0).max(REACHES));
    let mut numbers = places.iter().flat_map(|place| place.translation);
    let is_sound = numbers.all(|n| n.abs() < FARTHEST);
    let shape = SolidShape {
        place: Transform {
            translation: middle,
            ..Transform::default()
        },
        material: Material::default(),
        filter: None,
        form: Form::Box { half, shell: 0.0 },
    };
    is_sound.then(|| BoneBody {
        bone: first.name.clone(),
        place,
        filter: Filter::default(),
        mass: WEIGHS,
        middle,
        slows: [0.1, 0.05],
        friction: 0.5,
        bounce: 0.0,
        shapes: vec![shape],
    })
}
