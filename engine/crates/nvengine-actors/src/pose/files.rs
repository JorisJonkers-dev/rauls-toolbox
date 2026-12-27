// SPDX-License-Identifier: GPL-3.0-only

//! Which files a person has, and what is played when one of them is missing.
//!
//! Nothing here knows how the files of the game are called. [`LooksPlugin`](crate::LooksPlugin) reads the records of a person
//! and fills [`FilesOfPeople`]. Whoever has none is a plain [`Figure`](crate::Figure).

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use nvdata_resolve::FormId;
use nvengine_render::SkinModel;

use super::does::Does::{self, InAir, Jumps, Lands, Runs, Stands, Walks};
use super::does::Way::{self, Ahead, Back, Left, Right};

/// The files that move a person. Every path is one of the game, such as [`AssetLoader`](nvengine_assets::AssetLoader)
/// takes it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MoveFiles {
    /// The skeleton, a `.nif`.
    pub skeleton: String,
    /// The animation for each movement, a `.kf`. One that is not here has something else in its place.
    pub animations: BTreeMap<Does, String>,
    /// The name of the bone that turns to where the person looks. When it is empty, or the skeleton has no such bone, the
    /// head stays as the animations have it.
    pub head: String,
}

/// The files of a person.
#[derive(Debug, Clone, PartialEq)]
pub struct PersonFiles {
    /// What moves them. People who move alike have the same one, whatever they wear.
    pub moves: Arc<MoveFiles>,
    /// The models with a skin that they consist of, each a `.nif`: the body, the head and the clothes.
    pub models: Arc<[SkinModel]>,
    /// How large they are, where 1 is as large as the skeleton.
    pub size: f32,
}

impl Default for PersonFiles {
    fn default() -> Self {
        Self {
            moves: Arc::default(),
            models: Arc::new([]),
            size: 1.0,
        }
    }
}

/// Which files everybody has.
///
/// Whoever wants somebody to look otherwise than their records say writes it here, before
/// [`Stage::Present`](nvengine_loop::Stage::Present).
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct FilesOfPeople {
    /// The files of everybody who has none of the other two. Without them they are a plain figure.
    pub others: Option<Arc<PersonFiles>>,
    /// The files of single people. They come before what the records say.
    pub own: BTreeMap<FormId, Arc<PersonFiles>>,
    /// What the records say of everybody who is near. [`LooksPlugin`](crate::LooksPlugin) writes it.
    pub of_records: BTreeMap<FormId, Arc<PersonFiles>>,
}

impl FilesOfPeople {
    /// The files of a person, or nothing.
    #[must_use]
    pub fn of(&self, person: FormId) -> Option<&Arc<PersonFiles>> {
        let own = self.own.get(&person);
        own.or_else(|| self.of_records.get(&person))
            .or(self.others.as_ref())
    }
}

/// Every movement that can have an animation.
pub const ALL: [Does; 12] = [
    Stands,
    Walks(Ahead),
    Walks(Back),
    Walks(Left),
    Walks(Right),
    Runs(Ahead),
    Runs(Back),
    Runs(Left),
    Runs(Right),
    Jumps,
    InAir,
    Lands,
];

/// Whose animation is played for a movement, the best one first, and whether it is played backwards. When there is none of
/// them, the person is at rest.
///
/// A walk goes on by the way of the body, so the animation of a run is right for a walk and the other way round. One for the
/// opposite way is right when it goes backwards. One for ahead is at least something that walks.
pub fn instead(does: Does) -> Vec<(Does, bool)> {
    type Goes = fn(Way) -> Does;
    let goes = |way: Way, [one, other]: [Goes; 2]| {
        let back = match way {
            Ahead => Back,
            Back => Ahead,
            Left => Right,
            Right => Left,
        };
        let mut all = vec![
            (one(way), false),
            (other(way), false),
            (one(back), true),
            (other(back), true),
        ];
        if matches!(way, Left | Right) {
            all.extend([(one(Ahead), false), (other(Ahead), false)]);
        }
        all.push((Stands, false));
        all
    };
    match does {
        Stands => vec![(Stands, false)],
        Walks(way) => goes(way, [Walks, Runs]),
        Runs(way) => goes(way, [Runs, Walks]),
        // It stays at its end.
        InAir => vec![(InAir, false), (Jumps, false), (Stands, false)],
        Jumps => vec![(Jumps, false), (InAir, false), (Stands, false)],
        Lands => vec![(Lands, false), (Stands, false)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_has_their_own_files_or_those_of_the_others() {
        let files = |skeleton: &str| {
            let moves = Arc::new(MoveFiles {
                skeleton: skeleton.to_owned(),
                ..MoveFiles::default()
            });
            Arc::new(PersonFiles {
                moves,
                ..PersonFiles::default()
            })
        };
        let [anna, ben, cleo] = [1, 2, 3].map(|local| FormId::from_parts(0, local).unwrap());
        let mut people = FilesOfPeople::default();
        people.own.insert(anna, files("anna"));
        people.of_records.insert(anna, files("record"));
        people.of_records.insert(cleo, files("record"));
        assert_eq!(people.of(ben), None);
        people.others = Some(files("others"));
        let skeleton = |person| people.of(person).unwrap().moves.skeleton.as_str();
        let all = [anna, ben, cleo].map(skeleton);
        assert_eq!(all, ["anna", "others", "record"]);
    }

    #[test]
    fn every_movement_has_itself_first_and_standing_last() {
        for does in ALL {
            let list = instead(does);
            assert_eq!(list[0], (does, false));
            assert_eq!(list.last(), Some(&(Stands, false)));
            for (instead, backwards) in list {
                assert!(ALL.contains(&instead));
                // What goes the opposite way goes backwards.
                let ways = [does.way(), instead.way()];
                let opposite =
                    matches!(ways, [Some(Ahead), Some(Back)] | [Some(Back), Some(Ahead)]);
                let opposite = opposite
                    || matches!(ways, [Some(Left), Some(Right)] | [Some(Right), Some(Left)]);
                assert_eq!(backwards, opposite, "{does:?} {instead:?}");
            }
        }
    }
}
