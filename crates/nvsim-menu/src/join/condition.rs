// SPDX-License-Identifier: GPL-3.0-only

//! The line under a piece, which says when the piece goes into its menu (C70, C71).

use super::{Installed, PREFABS, path_in};

/// The words that ask for another mod, each with the folder that it has among the pieces of menus. No public page says how
/// the words are worked out; the folders are those that the lists themselves name files in `[hypothesis]` (C71).
const MODS: [(&str, &str); 3] = [("vui+", "vui+"), ("darn", "darn"), ("darnui", "darn")];

/// Whether a condition holds, or the part of it that nobody knows. A step with `&&` counts before one with `||`, as in most
/// languages: no list that was read has both in one line `[hypothesis]` (C71).
pub(super) fn holds<'t>(text: &'t str, installed: &dyn Installed) -> Result<bool, &'t str> {
    let mut any = false;
    for one_of in text.split("||") {
        let mut all = true;
        for part in one_of.split("&&") {
            all &= part_holds(part.trim(), installed)?;
        }
        any |= all;
    }
    Ok(any)
}

fn part_holds<'t>(part: &'t str, installed: &dyn Installed) -> Result<bool, &'t str> {
    let positive = part.trim_start_matches(['!', ' ', '\t']);
    let is_not = part.matches('!').count() - positive.matches('!').count();
    let is = if let Some(file) = positive.strip_prefix('#') {
        installed.has_file(&path_in(PREFABS, file))
    } else if let Some(plugin) = positive.strip_prefix('?') {
        installed.has_plugin(&plugin.trim().to_lowercase())
    } else if positive.eq_ignore_ascii_case("true") {
        true
    } else if positive.eq_ignore_ascii_case("false") {
        false
    } else {
        let mut mods = MODS.iter();
        let known = mods.find(|(word, _)| positive.eq_ignore_ascii_case(word));
        let (_, folder) = known.ok_or(part)?;
        installed.has_folder(&format!("{PREFABS}{folder}/"))
    };
    Ok(is == is_not.is_multiple_of(2))
}
