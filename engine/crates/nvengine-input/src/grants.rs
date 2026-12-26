// SPDX-License-Identifier: GPL-3.0-only

//! What the player at this machine may do.

use nvsim_core::{CommandSource, Grants};

/// Gives the player at this machine what `give` adds for the source of his commands. Only this crate names that source, so
/// whoever starts a game says here what the player may do in it. What playing alone or in a session means is not known here.
#[must_use]
pub fn grant_here(grants: Grants, give: impl FnOnce(Grants, &CommandSource) -> Grants) -> Grants {
    give(grants, &CommandSource::Input)
}

#[cfg(test)]
mod tests {
    use nvsim_core::{Level, Permission};

    use super::*;

    #[test]
    fn what_is_given_here_is_for_the_player_at_this_machine_alone() {
        let write = Permission::new("made-up", Level::Write);
        let grants = grant_here(Grants::new(), |grants, player| {
            grants.with(player.clone(), write)
        });
        assert!(grants.allow(&CommandSource::Input, write));
        assert!(!grants.allow(&CommandSource::Lab, write));
    }
}
