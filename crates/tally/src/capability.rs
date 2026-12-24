// SPDX-License-Identifier: GPL-3.0-only
//! Which capability a feature belongs to. This is the only place that decides it, and it changes no id.
//!
//! The first segment of the feature's id is the capability. `[progress.capabilities]` in `tally.toml` overrides that
//! by id prefix, of any length up to the full id; the longest prefix that fits wins.

use std::collections::BTreeMap;

/// The overrides of one catalogue: id prefix to capability id.
pub type Overrides = BTreeMap<String, String>;

/// The capability of the feature with this full id.
#[must_use]
pub fn of<'a>(id: &'a str, overrides: &'a Overrides) -> &'a str {
    let mut prefix = id;
    loop {
        if let Some(capability) = overrides.get(prefix) {
            return capability;
        }
        match prefix.rsplit_once('.') {
            Some((shorter, _)) => prefix = shorter,
            None => return prefix,
        }
    }
}

/// True when `prefix` is the whole id or ends at one of its dots.
#[must_use]
pub fn fits(prefix: &str, id: &str) -> bool {
    id.strip_prefix(prefix)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    fn overrides(rows: &[(&str, &str)]) -> Overrides {
        rows.iter()
            .map(|(p, c)| ((*p).to_string(), (*c).to_string()))
            .collect()
    }

    #[test]
    fn the_first_segment_is_the_capability_when_nothing_overrides_it() {
        covers(&[ids::progress::model::CAPABILITY]);
        assert_eq!(of("saves.files.read", &Overrides::new()), "saves");
    }

    #[test]
    fn the_longest_prefix_that_fits_wins() {
        covers(&[ids::progress::model::CAPABILITY]);
        let o = overrides(&[
            ("cli", "manage_mods"),
            ("cli.game", "find_game"),
            ("cli.game.run", "play"),
        ]);
        assert_eq!(of("cli.mods.add", &o), "manage_mods");
        assert_eq!(of("cli.game.detect", &o), "find_game");
        assert_eq!(of("cli.game.run", &o), "play");
    }

    #[test]
    fn a_prefix_fits_whole_segments_only() {
        covers(&[ids::progress::model::CAPABILITY]);
        let o = overrides(&[("cli.game", "find_game")]);
        assert_eq!(of("cli.games.list", &o), "cli");
        assert!(fits("cli.game", "cli.game.detect"));
        assert!(fits("cli.game", "cli.game"));
        assert!(!fits("cli.game", "cli.games.list"));
    }
}
