// SPDX-License-Identifier: GPL-3.0-only

//! A part of a model whose shape changes, as the engine holds it: the movement of its corners with the places of
//! the part as it stands still. `nvdata-nif` reads the file; nothing is drawn here, and nothing calls [`Moving`]
//! yet: the picture of package N4 will.

use nvdata_nif::model::ModelPart;
use nvdata_nif::shapes::{Morph, Mover};

/// One part of a model whose shape changes, as the engine holds it. The numbers are those of the file: whoever draws
/// works the place of the part into them, as they do for a part that stands still. Nothing calls it yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Moving {
    /// The places of the corners of the part as it stands still, as the part has them.
    pub rest: Vec<[f32; 3]>,
    /// What changes them, with the shapes that it can take.
    pub mover: Mover,
}

impl Moving {
    /// A mover with the part that it moves. Nothing when the mover has no morph, or its morphs do not name the same
    /// number of corners as the part.
    ///
    /// A mover tells itself from another of the same file by the number of the block of its shape
    /// ([`Mover::block`]), not by order: a name can be empty or the same twice, and `Model::of` leaves out hidden,
    /// skinned and empty shapes, so the parts that it keeps are not one for one with the movers. Whoever pairs them
    /// walks the tree of the file once, notes the block of the shape of each part that `Model::of` keeps, and gives
    /// each mover the part of its own block.
    #[must_use]
    pub fn of(mover: &Mover, part: &ModelPart) -> Option<Self> {
        let corners = mover
            .morphs
            .first()
            .map_or(0, |morph: &Morph| morph.vectors.len());
        (corners > 0
            && mover
                .morphs
                .iter()
                .all(|morph| morph.vectors.len() == corners)
            && corners == part.positions.len())
        .then(|| Self {
            rest: part.positions.clone(),
            mover: mover.clone(),
        })
    }

    /// The places of the corners of the part after this many seconds of the game. The timing of the controller
    /// gives the time of its curve, as [`Timing::at`](nvdata_nif::surface::Timing::at) works it out: speed, offset
    /// and looping are its business, and this is the one place that applies them. Nothing is drawn here: who draws
    /// asks this at the time of the game, and stands still when the part is out of sight. Nothing when the mover
    /// does not fit the part.
    #[must_use]
    pub fn at(&self, seconds: f32) -> Option<Vec<[f32; 3]>> {
        self.mover.at(&self.rest, self.mover.timing.at(seconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_nif::motion::{Channel, Curve, Key};
    use nvdata_nif::surface::Timing;

    /// A morph whose keys are a line from 0 to 1 in one second.
    fn morph(vectors: Vec<[f32; 3]>) -> Morph {
        Morph {
            name: "wave".to_owned(),
            keys: Some(Channel {
                rest: None,
                curve: Some(Curve::Linear(vec![
                    Key {
                        time: 0.0,
                        value: [0.0],
                    },
                    Key {
                        time: 1.0,
                        value: [1.0],
                    },
                ])),
            }),
            vectors,
            ..Morph::default()
        }
    }

    /// A part with as many corners, at one unit apart.
    fn part(corners: usize) -> ModelPart {
        ModelPart {
            positions: (0..corners)
                .map(|at| [f32::from(u16::try_from(at).unwrap_or(u16::MAX)), 0.0, 0.0])
                .collect(),
            ..ModelPart::default()
        }
    }

    #[test]
    fn a_mover_with_the_part_that_it_moves_gives_the_shape_at_a_time() {
        let mover = Mover {
            shape: "MadeFlag".to_owned(),
            relative: true,
            morphs: vec![morph(vec![[0.0, 10.0, 0.0], [0.0, 0.0, 20.0]])],
            ..Mover::default()
        };
        let moving = Moving::of(&mover, &part(2)).expect("the mover fits the part");
        // At the times below the morph counts nothing, one half and all of it, and the corners go its way.
        assert_eq!(moving.at(0.0), Some(vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]));
        assert_eq!(
            moving.at(0.5),
            Some(vec![[0.0, 5.0, 0.0], [1.0, 0.0, 10.0]])
        );
        assert_eq!(
            moving.at(1.0),
            Some(vec![[0.0, 10.0, 0.0], [1.0, 0.0, 20.0]])
        );
    }

    #[test]
    fn a_mover_whose_morphs_do_not_fit_the_part_gives_nothing() {
        let long = Mover {
            shape: "MadeFlag".to_owned(),
            morphs: vec![morph(vec![[0.0; 3], [1.0; 3], [2.0; 3]])],
            ..Mover::default()
        };
        assert!(Moving::of(&long, &part(3)).is_some(), "they fit");
        assert!(Moving::of(&long, &part(2)).is_none(), "the part is short");
        let none = Mover {
            shape: "MadeFlag".to_owned(),
            morphs: Vec::new(),
            ..Mover::default()
        };
        assert!(Moving::of(&none, &part(0)).is_none(), "no morph at all");
    }

    /// The timing of the controller gives the time of its curve: this one runs twice as fast and starts half a
    /// second late, so nothing moves before a quarter of a second of the game, and all of it moves at three
    /// quarters of one.
    #[test]
    fn the_timing_of_the_controller_runs_the_shape_at_its_own_time() {
        let mover = Mover {
            shape: "MadeFlag".to_owned(),
            timing: Timing {
                frequency: 2.0,
                phase: -0.5,
                ..Timing::default()
            },
            relative: true,
            morphs: vec![morph(vec![[0.0, 10.0, 0.0]])],
            ..Mover::default()
        };
        let moving = Moving::of(&mover, &part(1)).expect("the mover fits the part");
        assert_eq!(moving.at(0.0), Some(vec![[0.0, 0.0, 0.0]]));
        assert_eq!(moving.at(0.25), Some(vec![[0.0, 0.0, 0.0]]));
        assert_eq!(moving.at(0.5), Some(vec![[0.0, 5.0, 0.0]]));
        assert_eq!(moving.at(0.75), Some(vec![[0.0, 10.0, 0.0]]));
    }
}
