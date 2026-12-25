// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! Raul's add-ons, checked before a game starts: a Profile with the plugin that an add-on is for gets the add-on's Mod,
//! made on this machine (see [`raul_drivers::addons`]). A failure is a warning line and the game starts anyway.

use std::io::Write;
use std::path::Path;

use nvmod_instance::NvmodInstance;
use raul_drivers::addons::{self, AddonsReport};

/// The lines that tell what an apply changed, for a command that applied the add-ons along the way.
fn change_lines(report: &AddonsReport) -> Vec<String> {
    let mut lines = Vec::new();
    for a in &report.addons {
        for c in &a.changes {
            lines.push(format!("raul add-on {}: {c}", a.name));
        }
        if let Some(e) = &a.error {
            lines.push(format!("raul add-on {}: not applied: {e}", a.name));
        }
    }
    lines
}

/// The add-ons of `profile` of the Instance at `root`, applied before a game starts by a caller that holds the lock of
/// the Instance. What changed is written to `err`, and anything that goes wrong is a warning line there.
pub(crate) fn before_game(root: &Path, profile: &str, err: &mut dyn Write) {
    match NvmodInstance::open(root) {
        Ok(instance) => {
            for line in change_lines(&addons::apply(&instance, profile, false)) {
                let _ = writeln!(err, "{line}");
            }
        }
        Err(why) => {
            let _ = writeln!(
                err,
                "raul-legacy: warning: the add-ons were not checked before the start: {why}"
            );
        }
    }
}
