// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul detect`: the game copies on this machine, or the one in a folder the person picks.

use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use raul_core::context::Context;
use raul_core::detect::{Game, GameCopy, detect, inspect};

/// The game copies `raul detect` reports: the one in `folder`, or every copy on this machine. The window's direct
/// job calls the same function.
#[must_use]
pub fn copies_in(folder: Option<&std::path::Path>, ctx: &Context) -> Vec<GameCopy> {
    match folder {
        Some(dir) => inspect(dir).into_iter().collect(),
        None => detect(&ctx.search_roots()),
    }
}

/// [`copies_in`] with the person's own folders.
#[must_use]
pub fn copies(folder: Option<&std::path::Path>) -> Vec<GameCopy> {
    copies_in(folder, &Context::default())
}

pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let mut json = false;
    let mut folder = None;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        match a.as_str() {
            "--json" => json = true,
            "--folder" => match rest.next() {
                Some(dir) => folder = Some(PathBuf::from(dir)),
                None => return crate::usage(err, "--folder needs a folder"),
            },
            other => return crate::usage(err, &format!("unknown option {other}")),
        }
    }
    let copies = copies_in(folder.as_deref(), ctx);
    let code = if copies.is_empty() {
        crate::FOUND
    } else {
        crate::OK
    };
    if json {
        let text = serde_json::to_string(&copies).unwrap_or_else(|_| "[]".into());
        crate::write_or_fail(out, err, &format!("{text}\n"));
        return code;
    }
    if copies.is_empty() {
        let _ = writeln!(
            err,
            "no game copy found{}",
            folder.map_or_else(String::new, |f| format!(" in {}", f.display()))
        );
        return code;
    }
    let mut text = String::new();
    for c in &copies {
        let game = match c.game {
            Game::NewVegas => "Fallout: New Vegas",
            Game::Fallout3 => "Fallout 3",
        };
        let version = c.version.as_deref().unwrap_or("unknown version");
        let support = if c.supported_version == Some(false) {
            " (unsupported version)"
        } else {
            ""
        };
        let _ = writeln!(
            text,
            "{game} {version}{support}, {}: {}",
            c.storefront,
            c.path.display()
        );
        if !c.missing_dlc.is_empty() {
            let _ = writeln!(text, "  missing DLC: {}", c.missing_dlc.join(", "));
        }
    }
    crate::write_or_fail(out, err, &text);
    code
}

#[cfg(test)]
mod tests {
    use raul_testkit::{covers, ids};
    #[test]
    fn a_folder_without_a_game_has_no_copies() {
        covers(&[ids::detect::games::NOT_A_COPY]);
        let dir = std::env::temp_dir().join(format!("raul-detect-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(super::copies(Some(&dir)), Vec::new());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_search_with_no_folder_finds_no_copy_in_an_empty_home() {
        let home = std::env::temp_dir().join(format!("raul-cli-detect-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let ctx = raul_core::context::Context::new().with_search_home(&home);
        assert_eq!(super::copies_in(None, &ctx).len(), 0);
        let _ = std::fs::remove_dir_all(&home);
    }
}
