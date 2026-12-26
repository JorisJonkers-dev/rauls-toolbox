// SPDX-License-Identifier: GPL-3.0-only

//! What the player allowed a mod, and whether that is enough for the program that is there now.

use std::collections::BTreeSet;

use nvbase_digest::Sha256;
use nvdata_script::Capability;
use nvsim_core::{Level, Permission};

use crate::manifest::Manifest;
use crate::permission::{TEST, parts};

/// What the player granted to one program of a mod.
///
/// It exists for one program and not for the mod, so that nothing new gets in under a grant that
/// was given to something else. Whoever keeps the grants of the player keeps these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantSet {
    /// The digest of the program.
    pub program: Sha256,
    /// What it may do.
    pub permissions: BTreeSet<Permission>,
}

impl GrantSet {
    /// Everything that the mod asks for, which is what a player agrees to.
    #[must_use]
    pub fn of(manifest: &Manifest, program: &[u8]) -> Self {
        Self {
            program: Sha256::of(program),
            permissions: manifest.permissions.clone(),
        }
    }
}

/// How a mod stands with what the player granted it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// This program has everything that it asks for.
    Granted,
    /// This is another program than the granted one, and it asks for nothing new. Nobody is asked,
    /// and this grant takes the place of the one before. It holds only what the mod asks for now, so
    /// what an update gave up is asked for again when a later one wants it back.
    Renewed(GrantSet),
    /// The player has to agree to these first. The mod is not loaded before that.
    Asks(BTreeSet<Permission>),
}

impl Standing {
    /// How the mod stands, when the player granted it `granted` before.
    #[must_use]
    pub fn of(manifest: &Manifest, program: &[u8], granted: Option<&GrantSet>) -> Self {
        let nothing = BTreeSet::new();
        let before = granted.map_or(&nothing, |granted| &granted.permissions);
        let new: BTreeSet<_> = manifest.permissions.difference(before).copied().collect();
        if !new.is_empty() {
            return Self::Asks(new);
        }
        let now = GrantSet::of(manifest, program);
        match granted {
            Some(granted) if granted.program == now.program => Self::Granted,
            _ => Self::Renewed(now),
        }
    }
}

/// Some permissions under one title in plain words, for the question to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionGroup {
    /// What a mod with one of them does, as the end of a sentence that starts with its name.
    pub title: &'static str,
    /// The permissions of the mod that it stands for.
    pub covers: Vec<Permission>,
}

/// Puts permissions into groups, in the order of the first permission of each. Every permission is
/// in exactly one of them.
#[must_use]
pub fn groups(permissions: impl IntoIterator<Item = Permission>) -> Vec<PermissionGroup> {
    let mut groups: Vec<PermissionGroup> = Vec::new();
    for permission in permissions {
        let title = title(permission);
        match groups.iter_mut().find(|group| group.title == title) {
            Some(group) => group.covers.push(permission),
            None => groups.push(PermissionGroup {
                title,
                covers: vec![permission],
            }),
        }
    }
    groups
}

fn title(permission: Permission) -> &'static str {
    if permission == TEST {
        return "is a test of a mod, and only a command for tests can run it";
    }
    let Some((capability, level)) = parts(permission) else {
        return "does something that this version of the engine has no words for";
    };
    let sees = matches!(level, Level::Read | Level::Show);
    match capability {
        Capability::Log => "writes lines for its author into the run log",
        Capability::Ui => "shows windows and messages",
        Capability::Sound => "plays sounds",
        Capability::Actors | Capability::Inventory if sees => "sees characters and what they carry",
        Capability::Actors | Capability::Inventory => "changes characters and what they carry",
        Capability::World | Capability::Forms | Capability::Light | Capability::Time if sees => {
            "sees the world"
        }
        Capability::World | Capability::Forms | Capability::Light | Capability::Time => {
            "changes the world"
        }
        Capability::Weather if sees => "sees the weather",
        Capability::Weather => "changes the weather",
        Capability::Quests if sees => "sees quests",
        Capability::Quests => "changes quests",
        Capability::Input if sees => "sees which keys and buttons you press",
        Capability::Input => "presses keys and buttons for you",
        Capability::Settings if sees => "sees the settings of the game",
        Capability::Settings => "changes the settings of the game",
        Capability::ModData | Capability::Script => "keeps data of its own in your save",
        // No code mod gets one of these.
        Capability::Files if sees => "reads files",
        Capability::Files => "writes files",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use crate::manifest::tests::with;
    use crate::permission::parse_permission;

    fn asking(permissions: &[&str]) -> Manifest {
        parse_manifest(&with(&format!("permissions = {permissions:?}\n"))).unwrap()
    }

    fn permissions(texts: &[&str]) -> BTreeSet<Permission> {
        let all = texts.iter().map(|text| parse_permission(text).unwrap());
        all.collect()
    }

    #[test]
    fn a_new_mod_asks_for_everything_and_one_that_wants_nothing_asks_nobody() {
        let asks = Standing::of(&asking(&["world.read", "ui.show"]), b"one", None);
        assert_eq!(
            asks,
            Standing::Asks(permissions(&["world.read", "ui.show"]))
        );
        let quiet = asking(&[]);
        let grant = GrantSet::of(&quiet, b"one");
        assert_eq!(Standing::of(&quiet, b"one", None), Standing::Renewed(grant));
    }

    #[test]
    fn an_update_that_asks_for_nothing_new_is_renewed_and_one_that_does_names_what_is_new() {
        let old = asking(&["world.read", "ui.show"]);
        let granted = GrantSet::of(&old, b"one");
        let standing =
            |manifest: &Manifest, program: &[u8]| Standing::of(manifest, program, Some(&granted));
        assert_eq!(standing(&old, b"one"), Standing::Granted);

        let renewed = GrantSet::of(&old, b"two");
        assert_eq!(standing(&old, b"two"), Standing::Renewed(renewed));
        // What the update gave up is gone from the grant too.
        let less = asking(&["ui.show"]);
        let Standing::Renewed(grant) = standing(&less, b"two") else {
            panic!("an update that asks for less")
        };
        assert_eq!(grant.permissions, permissions(&["ui.show"]));

        let more = asking(&["world.read", "world.write", "ui.show"]);
        let new = Standing::Asks(permissions(&["world.write"]));
        assert_eq!(standing(&more, b"two"), new);
        // The same program with a manifest that asks for more is no way around the question.
        assert_eq!(standing(&more, b"one"), new);
    }

    #[test]
    fn the_player_is_shown_a_few_plain_groups_that_cover_every_permission() {
        let asked = [
            "actors.write",
            "inventory.write",
            "log.write",
            "ui.show",
            "world.read",
        ];
        let asked = permissions(&asked);
        let groups = groups(asked.iter().copied());
        let titles: Vec<&str> = groups.iter().map(|group| group.title).collect();
        assert_eq!(
            titles,
            [
                "changes characters and what they carry",
                "writes lines for its author into the run log",
                "shows windows and messages",
                "sees the world",
            ]
        );
        assert_eq!(groups[0].covers.len(), 2);
        let covered: BTreeSet<_> = groups
            .iter()
            .flat_map(|group| &group.covers)
            .copied()
            .collect();
        assert_eq!(covered, asked);
    }

    #[test]
    fn a_permission_that_changes_something_never_reads_like_one_that_only_looks() {
        for capability in Capability::ALL {
            let title = |level| title(Permission::new(capability.name(), level));
            let (sees, changes) = (title(Level::Read), title(Level::Write));
            if sees.starts_with("sees") || changes.starts_with("changes") {
                assert_ne!(sees, changes, "{capability}");
            }
            assert_eq!(title(Level::Run), changes, "{capability}");
        }
        let unknown = title(Permission::new("made-up", Level::Read));
        assert!(unknown.contains("no words for"), "{unknown}");
    }
}
