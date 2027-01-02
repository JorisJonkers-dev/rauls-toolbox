// SPDX-License-Identifier: GPL-3.0-only
//! How a count is written in a text for people.

/// A count and its noun, with the plural when the count is not one: "1 mod", "2 mods", "2 entries".
/// A noun that ends in a consonant and `y` takes `ies`; any other takes `s`. A count that does not
/// fit a `usize` counts as the largest one.
pub fn plural(count: impl TryInto<usize>, noun: &str) -> String {
    let count = count.try_into().unwrap_or(usize::MAX);
    if count == 1 {
        return format!("{count} {noun}");
    }
    let consonant_and_y = noun.strip_suffix('y').filter(|stem| {
        stem.chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphabetic() && !"aeiou".contains(c))
    });
    match consonant_and_y {
        Some(stem) => format!("{count} {stem}ies"),
        None => format!("{count} {noun}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_and_its_noun_take_the_right_plural() {
        assert_eq!(plural(0, "mod"), "0 mods");
        assert_eq!(plural(1, "mod"), "1 mod");
        assert_eq!(plural(2, "mod"), "2 mods");
        assert_eq!(plural(0, "entry"), "0 entries");
        assert_eq!(plural(1, "entry"), "1 entry");
        assert_eq!(plural(2, "entry"), "2 entries");
        assert_eq!(plural(2, "copy"), "2 copies");
        assert_eq!(plural(2, "library"), "2 libraries");
        assert_eq!(plural(2, "day"), "2 days");
        assert_eq!(plural(2, "mod folder"), "2 mod folders");
    }
}
