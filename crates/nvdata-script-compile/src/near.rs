// SPDX-License-Identifier: GPL-3.0-only

//! The name that a misspelled one was meant to be.

/// The longest word that is compared.
const LONGEST: usize = 48;

/// The name that is nearest to a word, when it is near enough: one letter is wrong, missing, too much or swapped with
/// the next one, and one more for every six letters of the word. Of two that are as near, the first by the alphabet.
pub(crate) fn near<'n>(word: &str, names: impl IntoIterator<Item = &'n str>) -> Option<String> {
    let word = word.to_ascii_lowercase().into_bytes();
    if word.len() < 2 || word.len() > LONGEST {
        return None;
    }
    let mut most = 1 + word.len() / 6;
    let mut nearest: Option<&str> = None;
    for name in names {
        let Some(distance) = distance(&word, name.as_bytes(), most) else {
            continue;
        };
        if nearest.is_none_or(|before| distance < most || name < before) {
            nearest = Some(name);
        }
        most = distance;
    }
    nearest.map(str::to_owned)
}

/// How many letters are changed, added, left out or swapped with the next one, when that is not more than `most`.
/// `word` is in small letters.
fn distance(word: &[u8], name: &[u8], most: usize) -> Option<usize> {
    if name.len().abs_diff(word.len()) > most || name.len() > LONGEST + most {
        return None;
    }
    // Three rows of the table: the one before last, the last and the one that is filled.
    let mut second_last = [0; 2 * LONGEST];
    let mut last = [0; 2 * LONGEST];
    let mut row = [0; 2 * LONGEST];
    for (column, value) in last.iter_mut().enumerate() {
        *value = column;
    }
    let mut previous = 0;
    for (at, letter) in name.iter().map(u8::to_ascii_lowercase).enumerate() {
        row[0] = at + 1;
        for (column, &other) in word.iter().enumerate() {
            let changed = last[column] + usize::from(other != letter);
            let mut fewest = changed.min(last[column + 1] + 1).min(row[column] + 1);
            if at > 0 && column > 0 && other == previous && word[column - 1] == letter {
                fewest = fewest.min(second_last[column - 1] + 1);
            }
            row[column + 1] = fewest;
        }
        if row[..=word.len()].iter().all(|&value| value > most) {
            return None;
        }
        previous = letter;
        (second_last, last, row) = (last, row, second_last);
    }
    Some(last[word.len()]).filter(|&distance| distance <= most)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 5] = ["GetDistance", "GetDisabled", "SetStage", "GetStage", "If"];

    #[test]
    fn a_misspelled_name_finds_the_one_that_was_meant() {
        for (word, meant) in [
            ("getdistence", "GetDistance"),
            ("GetDisatnce", "GetDistance"),
            ("GetDistanc", "GetDistance"),
            ("SetStagee", "SetStage"),
            ("Fi", "If"),
        ] {
            assert_eq!(near(word, NAMES).as_deref(), Some(meant), "{word}");
        }
    }

    #[test]
    fn a_word_that_is_like_nothing_finds_nothing() {
        for word in ["", "x", "Teleport", "GetPosition", &"a".repeat(4000)] {
            assert_eq!(near(word, NAMES), None, "{word}");
        }
    }

    #[test]
    fn of_two_names_that_are_as_near_the_first_by_the_alphabet_is_taken() {
        assert_eq!(near("betstage", NAMES).as_deref(), Some("GetStage"));
        let turned = NAMES.into_iter().rev();
        assert_eq!(near("betstage", turned).as_deref(), Some("GetStage"));
    }
}
