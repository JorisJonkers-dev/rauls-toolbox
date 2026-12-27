// SPDX-License-Identifier: GPL-3.0-only

//! Words in the names of a model and of its parts.
//!
//! Many files say nothing of cloth or of a joint, and their authors gave them plain names. So a few common English words count
//! as the last sign, when the shape fits. `[hypothesis]`: the list is ours and made up. No name of a file of a game is in it.

use super::Moves;

/// A word and what a thing with that name does.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Word {
    pub text: &'static str,
    pub moves: Moves,
    /// It counts at the end of a longer word too. Not for a word that others end with: a clamp is no lamp.
    ends: bool,
}

const fn word(text: &'static str, moves: Moves, ends: bool) -> Word {
    Word { text, moves, ends }
}

/// The words. When a name has several, the first of this list counts.
pub(super) const WORDS: [Word; 18] = [
    word("flag", Moves::Cloth, true),
    word("banner", Moves::Cloth, true),
    word("pennant", Moves::Cloth, true),
    word("curtain", Moves::Cloth, true),
    word("drape", Moves::Cloth, true),
    word("tarp", Moves::Cloth, true),
    word("tent", Moves::Cloth, false),
    word("laundry", Moves::Cloth, true),
    word("windsock", Moves::Cloth, true),
    word("chandelier", Moves::Hanging, true),
    word("chime", Moves::Hanging, true),
    word("pendulum", Moves::Hanging, true),
    word("hanging", Moves::Hanging, false),
    word("clothesline", Moves::Line, true),
    word("powerline", Moves::Line, true),
    word("rope", Moves::Line, false),
    word("cable", Moves::Line, false),
    word("wire", Moves::Line, false),
];

/// The words for a plant, each with whether it counts at the end of a longer word too. `[hypothesis]` like the others.
///
/// They say only that a surface with holes is one of leaves, so a word with a second meaning does no harm: a power plant has no
/// leaves.
const PLANTS: [(&str, bool); 17] = [
    ("tree", true),
    ("palm", false),
    ("bush", true),
    ("shrub", true),
    ("hedge", true),
    ("grass", true),
    ("weed", true),
    ("reed", false),
    ("fern", true),
    ("ivy", false),
    ("vine", false),
    ("flower", true),
    ("plant", false),
    ("leaf", true),
    ("leaves", true),
    ("frond", true),
    ("branch", true),
];

/// The first of our words that is in a name.
pub(super) fn find(name: &str) -> Option<&'static Word> {
    let pieces = pieces(name);
    WORDS
        .iter()
        .find(|word| pieces.iter().any(|piece| has(piece, word.text, word.ends)))
}

/// The first word for a plant that is in one of these names. In that of a file the folders count too.
pub(super) fn plant<'a>(names: impl Iterator<Item = &'a str>) -> Option<&'static str> {
    let pieces: Vec<String> = names.flat_map(pieces).collect();
    let mut words = PLANTS.iter();
    let found = words.find(|(word, ends)| pieces.iter().any(|piece| has(piece, word, *ends)));
    found.map(|(word, _)| *word)
}

/// Whether a piece of a name is a word, one or several of it, or ends with it when that counts.
fn has(piece: &str, word: &str, ends: bool) -> bool {
    let forms = ["", "s", "es"].map(|more| piece.strip_suffix(more));
    let mut forms = forms.iter().flatten();
    forms.any(|form| *form == word || ends && form.ends_with(word))
}

/// The words of a name in lower case. A new one begins behind everything that is no letter, and at a capital letter behind a
/// small one.
fn pieces(name: &str) -> Vec<String> {
    let mut pieces = vec![String::new()];
    let mut small = false;
    for letter in name.chars() {
        if !letter.is_alphabetic() || small && letter.is_uppercase() {
            pieces.push(String::new());
        }
        small = letter.is_lowercase();
        if let Some(piece) = pieces.last_mut()
            && letter.is_alphabetic()
        {
            piece.extend(letter.to_lowercase());
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_counts_wherever_a_name_has_it() {
        let found = |name| find(name).map(|word| word.text);
        for name in [
            "flag",
            "Flags01",
            "Made_Flag",
            "madeUpFlag02",
            "XYZFLAG",
            "ropeAndFlag",
        ] {
            assert_eq!(found(name), Some("flag"), "{name}");
        }
        assert_eq!(found("Tent-03"), Some("tent"));
        assert_eq!(found("two ropes"), Some("rope"));
        // Longer words that only contain one, or that others end with.
        for name in [
            "flagpole",
            "FlagshipStore",
            "content",
            "Europe",
            "wirework",
            "",
            "42",
            "Größe",
        ] {
            assert_eq!(found(name), None, "{name}");
        }
    }

    #[test]
    fn a_plant_is_known_by_its_file_its_folders_and_its_parts() {
        let of = |names: &[&str]| plant(names.iter().copied());
        for (names, word) in [
            (&["made/up.nif", "Made Leaves"][..], "leaves"),
            (&["made/bushes/up.nif"], "bush"),
            (&["made/MadeTree01.nif"], "tree"),
            (&["made/branches.nif"], "branch"),
            // The first word of the list, not of the name.
            (&["made/grass-and-palms.nif"], "palm"),
        ] {
            assert_eq!(of(names), Some(word), "{names:?}");
        }
        // Words that others end with, and one that begins a longer one.
        assert_eq!(
            of(&["napalm", "divine", "implant", "treetop", "up.nif"]),
            None
        );
        assert_eq!(of(&[]), None);
    }
}
