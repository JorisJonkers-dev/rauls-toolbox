// SPDX-License-Identifier: GPL-3.0-only

//! The permissions of a code mod: which words there are, and what they mean.
//!
//! The type is that of the simulation, [`Permission`]. The capabilities are those that the rows of
//! the function table name, so there is one list of them.

use nvdata_script::{Capability, Effect, Function};
use nvsim_core::{Level, Permission};

/// The levels with the word that a manifest has for each.
const LEVELS: [(&str, Level); 4] = [
    ("read", Level::Read),
    ("write", Level::Write),
    ("show", Level::Show),
    ("run", Level::Run),
];

/// To write a line into the run log.
pub const LOG: Permission = Permission::new("log", Level::Write);

/// To test another mod. A program that asks for it is a test and no mod: only a command that runs tests has functions
/// for it ([`Offer::tests`](crate::Offer::tests)), and every other engine refuses the program.
///
/// It is no capability of the function table, because no script and no mod can ever call what it is for.
pub const TEST: Permission = Permission::new("test", Level::Run);

/// The capabilities that a code mod may ask for. It gets no files, whatever it asks for (D24).
fn for_mods() -> impl Iterator<Item = Capability> {
    let all = Capability::ALL.iter().copied();
    all.filter(|capability| *capability != Capability::Files)
}

/// Reads a permission as a manifest writes it, such as `world.read`. `None` when there is no such
/// permission for a code mod.
#[must_use]
pub fn parse_permission(text: &str) -> Option<Permission> {
    let (word, level) = text.split_once('.')?;
    if (word, level) == ("test", "run") {
        return Some(TEST);
    }
    let capability = for_mods().find(|capability| capability.name() == word)?;
    let (_, level) = LEVELS.into_iter().find(|(word, _)| *word == level)?;
    Some(Permission::new(capability.name(), level))
}

/// The capability and the level of a permission. `None` when the word is not one of the function
/// table.
pub(crate) fn parts(permission: Permission) -> Option<(Capability, Level)> {
    let mut all = Capability::ALL.iter().flat_map(|capability| {
        let levels = LEVELS.into_iter();
        levels.map(|(_, level)| (*capability, level))
    });
    all.find(|(capability, level)| Permission::new(capability.name(), *level) == permission)
}

/// The permissions that a mod needs to call this row of the engine: one for each capability that the
/// row names in `needs`.
pub(crate) fn needed(row: &Function) -> Vec<Permission> {
    let needs = row.needs.iter().map(|capability| {
        let level = match (row.effect, capability) {
            (Effect::Reads, _) => Level::Read,
            (_, Capability::Ui) => Level::Show,
            (_, Capability::Sound) => Level::Run,
            _ => Level::Write,
        };
        Permission::new(capability.name(), level)
    });
    needs.collect()
}

/// Whether this is a permission to read something.
pub(crate) fn reads(permission: Permission) -> bool {
    matches!(parts(permission), Some((_, Level::Read)))
}

/// Whether this is a permission for the data that a mod keeps.
pub(crate) fn about_data(permission: Permission) -> bool {
    matches!(parts(permission), Some((Capability::ModData, _)))
}

/// Whether somebody with this permission can change the game. Reading, showing and logging cannot.
pub(crate) fn changes_the_game(permission: Permission) -> bool {
    !matches!(
        parts(permission),
        Some((Capability::Log, _) | (_, Level::Read | Level::Show))
    )
}

#[cfg(test)]
mod tests {
    use nvdata_script::parse_group;

    use super::*;
    use crate::text::list;

    #[test]
    fn every_permission_reads_back_as_it_is_written() {
        for capability in for_mods() {
            for (_, level) in LEVELS {
                let permission = Permission::new(capability.name(), level);
                assert_eq!(parse_permission(&permission.to_string()), Some(permission));
            }
        }
        assert_eq!(LOG.to_string(), "log.write");
        assert_eq!(parse_permission(&TEST.to_string()), Some(TEST));
    }

    #[test]
    fn a_word_that_is_none_and_files_are_no_permission_of_a_mod() {
        for text in [
            "log",
            "network.read",
            "world.all",
            "World.read",
            "files.read",
            "test.read",
            "test",
            "world.",
            "",
        ] {
            assert_eq!(parse_permission(text), None, "{text}");
        }
    }

    #[test]
    fn reading_showing_and_logging_change_nothing_in_the_game() {
        for text in ["world.read", "ui.show", "log.write"] {
            assert!(!changes_the_game(parse_permission(text).unwrap()), "{text}");
        }
        for text in ["world.write", "sound.run", "mod_data.write"] {
            assert!(changes_the_game(parse_permission(text).unwrap()), "{text}");
        }
        assert!(changes_the_game(Permission::new("made-up", Level::Read)));
    }

    #[test]
    fn a_row_needs_a_permission_for_every_capability_it_names() {
        let group = parse_group(
            "made_up",
            r#"
origin = "example"
[[function]]
name = "MadeUpLook"
returns = "int"
source = "synthetic"
summary = ""
needs = ["actors", "world"]
effect = "reads"
[[function]]
name = "MadeUpAct"
returns = "nothing"
source = "synthetic"
summary = ""
needs = ["actors", "ui", "sound"]
effect = "writes"
"#,
        )
        .unwrap();
        let [look, act] = &group.functions[..] else {
            panic!("two rows")
        };
        assert_eq!(list(needed(look)), "actors.read and world.read");
        assert_eq!(list(needed(act)), "actors.write, ui.show and sound.run");
    }
}
