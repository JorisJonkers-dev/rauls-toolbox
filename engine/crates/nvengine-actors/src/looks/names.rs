// SPDX-License-Identifier: GPL-3.0-only

//! How the files and the parts of files are called that no record names.
//!
//! They are the claims C2, C9 to C11 and C13 of `specs/actors/looks-of-a-person.md`, and the claim C5 of
//! `specs/actors/looks-of-a-creature.md` for the movements of a creature. The names were seen in the files of both
//! games, and what they are for is a `[hypothesis]`. A name that is wrong costs what it stands for and nothing else, because
//! only a file that is there is asked for.

use crate::pose::Does::{self, Runs, Stands, Walks};
use crate::pose::MoveFiles;
use crate::pose::Way::{Ahead, Back, Left, Right};

/// The skeleton of a person whose record has none.
pub const SKELETON: &str = r"meshes\characters\_male\skeleton.nif";

/// What stands for a creature where none is chosen. It has no bones. Many people name it whose looks come from a template,
/// and they have the usual skeleton: claim C2.
const NOBODY: &str = "marker_creature.nif";

/// Whether a model is the skeleton of somebody, by its name.
pub fn is_skeleton(model: &str) -> bool {
    let name = model.rsplit(['\\', '/']).next();
    !name.is_some_and(|name| name.eq_ignore_ascii_case(NOBODY))
}

/// The bone of the head.
pub const HEAD: &str = "Bip01 Head";

/// What the shapes of a hair are called that is under a hat, and of one that is not. The files with the shapes of a face have
/// the same at the end of their names.
pub const HAT: [&str; 2] = ["hat", "nohat"];

/// The endings of the files with the shapes and with the colours of faces.
pub const SHAPES: &str = "egm";
/// See [`SHAPES`].
pub const COLOURS: &str = "egt";

/// Who moves in ways of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    Man,
    Woman,
    Child,
    Creature,
}

impl Who {
    pub const fn of(is_child: bool, is_female: bool) -> Self {
        match (is_child, is_female) {
            (true, _) => Self::Child,
            (_, true) => Self::Woman,
            _ => Self::Man,
        }
    }

    /// Where the movements are, below the folder of the skeleton. The first place that has one counts.
    ///
    /// For people the last is there for everybody. A creature stands by a file beside its skeleton, and walks by one there
    /// or by one in the folder of the movements. No creature of either game has the same movement in both. One has the
    /// skeleton of a person, and goes like a man.
    const fn folders(self) -> &'static [&'static str] {
        match self {
            Self::Man => &[r"locomotion\male\", r"locomotion\"],
            Self::Woman => &[r"locomotion\female\", r"locomotion\"],
            Self::Child => &[r"locomotion\child\", r"locomotion\"],
            Self::Creature => &["", r"locomotion\", r"locomotion\male\"],
        }
    }

    /// The bone that turns to where they look. The movements of a creature have its head too, and where it looks is not
    /// known: many have no bone for a head, and some have several.
    const fn head(self) -> &'static str {
        match self {
            Self::Creature => "",
            _ => HEAD,
        }
    }
}

const MOVEMENTS: [(Does, &str); 9] = [
    (Stands, "mtidle"),
    (Walks(Ahead), "mtforward"),
    (Walks(Back), "mtbackward"),
    (Walks(Left), "mtleft"),
    (Walks(Right), "mtright"),
    (Runs(Ahead), "mtfastforward"),
    (Runs(Back), "mtfastbackward"),
    (Runs(Left), "mtfastleft"),
    (Runs(Right), "mtfastright"),
];

/// What moves somebody with this skeleton.
pub fn moves(skeleton: &str, who: Who, has: &dyn Fn(&str) -> bool) -> MoveFiles {
    let (folder, _) = skeleton.rsplit_once(['\\', '/']).unwrap_or_default();
    let of = |name: &str| {
        let places = who.folders().iter();
        let mut paths = places.map(|place| format!("{folder}\\{place}{name}.kf"));
        paths.find(|path| has(path))
    };
    let animations = MOVEMENTS.into_iter();
    MoveFiles {
        skeleton: skeleton.to_owned(),
        animations: animations
            .filter_map(|(does, name)| Some((does, of(name)?)))
            .collect(),
        head: who.head().to_owned(),
    }
}

/// The file with another ending beside a model, with something more at the end of its name.
pub fn beside(model: &str, more: &str, ending: &str) -> String {
    let stem = match model.rsplit_once('.') {
        Some((stem, last)) if !last.contains(['\\', '/']) => stem,
        _ => model,
    };
    format!("{stem}{more}.{ending}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_their_own_movements_where_there_are_some() {
        let there = [
            r"meshes\made\locomotion\mtidle.kf",
            r"meshes\made\locomotion\female\mtidle.kf",
            r"meshes\made\locomotion\mtfastforward.kf",
            r"meshes\made\locomotion\male\mtforward.kf",
            r"meshes\made\locomotion\child\mtfastforward.kf",
        ];
        let has = |path: &str| there.contains(&path);
        let of = |is_child, is_female| {
            moves(r"meshes\made\bones.nif", Who::of(is_child, is_female), &has)
        };
        let all = |moves: &[(Does, usize)]| {
            let moves = moves
                .iter()
                .map(|(does, at)| (*does, there[*at].to_owned()));
            moves.collect()
        };
        let (man, woman) = (of(false, false), of(false, true));
        let his = [(Stands, 0), (Walks(Ahead), 3), (Runs(Ahead), 2)];
        assert_eq!(man.animations, all(&his));
        assert_eq!(woman.animations, all(&[(Stands, 1), (Runs(Ahead), 2)]));
        assert_eq!(
            of(true, true).animations,
            all(&[(Stands, 0), (Runs(Ahead), 4)])
        );
        assert_eq!(
            (man.skeleton.as_str(), man.head.as_str()),
            (r"meshes\made\bones.nif", HEAD)
        );
    }

    #[test]
    fn a_creature_moves_by_the_files_beside_its_skeleton_and_in_the_folder_of_movements() {
        let there = [
            r"meshes\made\mtidle.kf",
            r"meshes\made\locomotion\mtforward.kf",
            r"meshes\made\mtleft.kf",
            r"meshes\made\locomotion\female\mtbackward.kf",
            r"meshes\made\locomotion\hurt\mtright.kf",
        ];
        let has = |path: &str| there.contains(&path);
        let of = moves(r"meshes\made\bones.nif", Who::Creature, &has);
        let expected = [(Stands, 0), (Walks(Ahead), 1), (Walks(Left), 2)];
        let expected = expected.map(|(does, at)| (does, there[at].to_owned()));
        assert_eq!(of.animations, expected.into());
        assert_eq!(of.head, "");
    }

    #[test]
    fn what_stands_for_no_creature_is_no_skeleton() {
        assert!(!is_skeleton(r"meshes\Marker_Creature.nif") && !is_skeleton("marker_creature.nif"));
        assert!(is_skeleton(SKELETON) && is_skeleton(r"meshes\marker_creature.nif\bones.nif"));
    }

    #[test]
    fn a_file_beside_another_has_its_name() {
        assert_eq!(
            beside(r"meshes\a.b\hair.nif", "hat", SHAPES),
            r"meshes\a.b\hairhat.egm"
        );
        assert_eq!(
            beside(r"meshes\a.b\hair", "", COLOURS),
            r"meshes\a.b\hair.egt"
        );
    }
}
