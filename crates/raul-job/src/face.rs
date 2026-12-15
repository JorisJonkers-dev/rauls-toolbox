// SPDX-License-Identifier: GPL-3.0-only

//! The three faces of a job, and the tool set a job belongs to.

use serde::Serialize;

/// A way to reach a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Face {
    /// The command line.
    Cli,
    /// The window.
    Window,
    /// The tool server.
    Mcp,
}

impl Face {
    /// Every face, in a fixed order.
    pub const ALL: [Face; 3] = [Face::Cli, Face::Window, Face::Mcp];

    const fn bit(self) -> u8 {
        match self {
            Self::Cli => 1,
            Self::Window => 2,
            Self::Mcp => 4,
        }
    }

    /// The word for this face in messages.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Window => "window",
            Self::Mcp => "mcp",
        }
    }
}

/// A set of faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Faces(u8);

impl Faces {
    /// Every face.
    pub const ALL: Faces = Faces(7);
    /// No face.
    pub const NONE: Faces = Faces(0);

    /// Just `face`.
    #[must_use]
    pub const fn only(face: Face) -> Self {
        Self(face.bit())
    }

    /// These faces and `face`.
    #[must_use]
    pub const fn with(self, face: Face) -> Self {
        Self(self.0 | face.bit())
    }

    /// These faces without `face`.
    #[must_use]
    pub const fn without(self, face: Face) -> Self {
        Self(self.0 & !face.bit())
    }

    /// Whether `face` is in the set.
    #[must_use]
    pub const fn contains(self, face: Face) -> bool {
        self.0 & face.bit() != 0
    }

    /// Whether every face of `other` is in this set.
    #[must_use]
    pub const fn covers(self, other: Faces) -> bool {
        self.0 & other.0 == other.0
    }

    /// The faces in the set, in the order of [`Face::ALL`].
    #[must_use]
    pub fn list(self) -> Vec<Face> {
        Face::ALL
            .into_iter()
            .filter(|face| self.contains(*face))
            .collect()
    }
}

impl Serialize for Faces {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.list().serialize(serializer)
    }
}

/// Which tool server's tool set a job is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolSet {
    /// The tools of a player. Always built.
    Player,
    /// The tools of the development lab. Only in a build with the feature `lab`.
    Lab,
}

impl ToolSet {
    /// The word for this set on a command line.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Lab => "lab",
        }
    }

    /// The set a word names.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        [Self::Player, Self::Lab]
            .into_iter()
            .find(|set| set.word() == word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_holds_what_was_put_in_and_nothing_else() {
        let set = Faces::NONE.with(Face::Cli).with(Face::Mcp);
        assert!(set.contains(Face::Cli));
        assert!(!set.contains(Face::Window));
        assert!(set.contains(Face::Mcp));
        assert_eq!(set.list(), [Face::Cli, Face::Mcp]);
        assert_eq!(Faces::only(Face::Window).list(), [Face::Window]);
        assert_eq!(Faces::NONE.list(), Vec::<Face>::new());
    }

    #[test]
    fn without_removes_one_face_and_keeps_the_others() {
        let set = Faces::ALL.without(Face::Mcp);
        assert_eq!(set.list(), [Face::Cli, Face::Window]);
        assert_eq!(set.without(Face::Mcp), set);
        assert_eq!(Faces::ALL.list(), Face::ALL);
    }

    #[test]
    fn covers_is_the_subset_test() {
        let two = Faces::ALL.without(Face::Window);
        assert!(Faces::ALL.covers(two));
        assert!(!two.covers(Faces::ALL));
        assert!(two.covers(Faces::NONE));
        assert!(two.covers(two));
    }

    #[test]
    fn faces_and_tool_sets_have_words_and_serialise_as_lists_and_words() {
        assert_eq!(Face::Cli.word(), "cli");
        assert_eq!(Face::Window.word(), "window");
        assert_eq!(Face::Mcp.word(), "mcp");
        assert_eq!(
            serde_json::to_string(&Faces::ALL.without(Face::Cli)).unwrap(),
            r#"["window","mcp"]"#
        );
        assert_eq!(ToolSet::from_word("lab"), Some(ToolSet::Lab));
        assert_eq!(ToolSet::from_word("player"), Some(ToolSet::Player));
        assert_eq!(ToolSet::from_word("x"), None);
        assert_eq!(serde_json::to_string(&ToolSet::Lab).unwrap(), "\"lab\"");
    }
}
