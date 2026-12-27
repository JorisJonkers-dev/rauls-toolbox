// SPDX-License-Identifier: GPL-3.0-only

//! How the files and the parts of files are called that no record names.
//!
//! They are the claims C2, C9 to C11 and C13 of `specs/actors/looks-of-a-person.md`. The names were seen in the files of both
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

/// The folder of the movements, beside the skeleton. What is not in the folder of [`Who`] in it is there for everybody.
const MOVES: &str = "locomotion";

/// Who moves in ways of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Who {
    Man,
    Woman,
    Child,
}

impl Who {
    pub const fn of(is_child: bool, is_female: bool) -> Self {
        match (is_child, is_female) {
            (true, _) => Self::Child,
            (_, true) => Self::Woman,
            _ => Self::Man,
        }
    }

    const fn folder(self) -> &'static str {
        match self {
            Self::Man => "male",
            Self::Woman => "female",
            Self::Child => "child",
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
        let own = format!("{folder}\\{MOVES}\\{}\\{name}.kf", who.folder());
        let own = Some(own).filter(|path| has(path));
        let all = || Some(format!("{folder}\\{MOVES}\\{name}.kf")).filter(|path| has(path));
        own.or_else(all)
    };
    let animations = MOVEMENTS.into_iter();
    MoveFiles {
        skeleton: skeleton.to_owned(),
        animations: animations
            .filter_map(|(does, name)| Some((does, of(name)?)))
            .collect(),
        head: HEAD.to_owned(),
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
