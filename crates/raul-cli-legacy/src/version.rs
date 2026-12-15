// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul version`: the Toolbox version of this build.

use std::io::Write;

pub(crate) fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let json = match args {
        [] => false,
        [flag] if flag == "--json" => true,
        _ => return crate::usage(err, "version takes only --json"),
    };
    if json {
        let v = document();
        return crate::write_or_fail(out, err, &format!("{v}\n"));
    }
    crate::write_or_fail(
        out,
        err,
        &format!("raul {}\n", raul_core::build_info::label()),
    )
}

/// The document `raul version --json` prints; the window's direct job prints the same one. `raul` is the plain
/// version, `development` says whether this is a local development build, and `commit` is the commit it was built
/// from (ADR-0026, decision 6).
#[must_use]
pub fn document() -> serde_json::Value {
    document_for(
        env!("CARGO_PKG_VERSION"),
        raul_core::build_info::development(),
        raul_core::build_info::commit(),
    )
}

fn document_for(version: &str, development: bool, commit: &str) -> serde_json::Value {
    serde_json::json!({ "raul": version, "development": development, "commit": commit })
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_document_names_this_build() {
        let doc = super::document();
        assert_eq!(doc["raul"], env!("CARGO_PKG_VERSION"));
        assert_eq!(doc["development"], raul_core::build_info::development());
        assert_eq!(doc["commit"], raul_core::build_info::commit());
    }

    #[test]
    fn a_release_and_a_development_build_say_which_they_are() {
        assert_eq!(
            super::document_for("0.2.0", false, "abc"),
            serde_json::json!({ "raul": "0.2.0", "development": false, "commit": "abc" })
        );
        assert_eq!(
            super::document_for("0.0.0", true, "abc")["development"],
            true
        );
    }
}
