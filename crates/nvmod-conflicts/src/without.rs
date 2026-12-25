// SPDX-License-Identifier: GPL-3.0-only

//! The virtual Data folder as it would be without some of the enabled Mods, and what that changes.

use std::collections::BTreeMap;

use nvmod_instance::NvmodInstance;

use crate::{ConflictError, Kind, Tree, inside, scan, stored_order, tree_of_with};

/// A file of the tree that comes from somewhere else, or from nowhere, without the Mods.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Change {
    /// The path below `Data`, as the tree has it.
    pub path: String,
    /// The Mod that provides it now.
    pub from: String,
    /// What provides it then: another Mod or the base copy. None when the file is gone.
    pub to: Option<String>,
}

/// The tree without some of the enabled Mods.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Without {
    /// The Mods that are left out, as `modlist.txt` spells them.
    pub left_out: Vec<String>,
    /// The tree that is left.
    pub tree: Tree,
    /// What differs from the tree with every enabled Mod, in path order.
    pub changes: Vec<Change>,
}

impl Without {
    /// Keep what is at or under `prefix`, as [`Tree::under`] does.
    #[must_use]
    pub fn under(mut self, prefix: &str) -> Without {
        let inside = inside(prefix);
        self.changes.retain(|change| inside(&change.path));
        self.tree = self.tree.under(prefix);
        self
    }
}

/// The virtual Data folder of `profile` without the enabled Mods `without` (in any case), read from disk. Nothing is
/// written: `nvmod_deploy::stage_without` builds the same tree.
///
/// # Errors
/// As for [`crate::tree`], and `Refused` when `without` names a Mod that the profile does not enable.
pub fn tree_without(
    instance: &NvmodInstance,
    profile: &str,
    without: &[String],
) -> Result<Without, ConflictError> {
    let layers = scan(instance, profile, true)?;
    let mut left_out = Vec::new();
    for name in without {
        let found = layers
            .iter()
            .find(|layer| layer.kind == Kind::Mod && layer.name.eq_ignore_ascii_case(name));
        let Some(layer) = found else {
            return Err(ConflictError::Refused(format!(
                "profile `{profile}` does not enable a Mod `{name}`"
            )));
        };
        if !left_out.contains(&layer.name) {
            left_out.push(layer.name.clone());
        }
    }
    let (order, _) = stored_order(instance, profile, &layers)?;
    let whole = tree_of_with(profile, layers.clone(), &order);
    let kept: Vec<_> = layers
        .into_iter()
        .filter(|layer| layer.kind != Kind::Mod || !left_out.contains(&layer.name))
        .collect();
    let (order, _) = stored_order(instance, profile, &kept)?;
    let tree = tree_of_with(profile, kept, &order);
    let then: BTreeMap<&str, &str> = tree
        .entries
        .iter()
        .map(|entry| (entry.path.as_str(), entry.provider.as_str()))
        .collect();
    let changes = whole
        .entries
        .into_iter()
        .filter_map(|entry| {
            let to = then.get(entry.path.as_str()).map(|to| (*to).to_owned());
            (to.as_deref() != Some(&entry.provider)).then_some(Change {
                path: entry.path,
                from: entry.provider,
                to,
            })
        })
        .collect();
    Ok(Without {
        left_out,
        tree,
        changes,
    })
}
