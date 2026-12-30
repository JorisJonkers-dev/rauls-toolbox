// SPDX-License-Identifier: GPL-3.0-only

//! How a binding names a tile: by its id, or by the names on the way to it.
//!
//! `#12` is the tile whose id is 12, because the program finds its tiles by their id: `[documented]`, claim C18 of
//! `specs/menus/menu-files.md`. `#12/label` is the tile `label` in it. `list/label` is the tile `label` in the tile `list`,
//! counted from the menu, or in a row from the row. `label:2` is the third one of that name, and an empty path is the tile
//! itself. A path that begins with `/` is counted from the menu wherever it stands. Upper and lower case do not matter.
//!
//! Mods put a tile of the game into one of their own to move it, and the program finds it there `[observed]` (C45 of
//! `specs/menus/display-while-playing.md`). So what does not stand in the menu itself is looked for one step deeper.

use nvsim_menu::{TileId, TileTree, Value};

/// The tile that a path names, counted from this one.
pub fn tile(tree: &TileTree, from: TileId, path: &str) -> Option<TileId> {
    let path = path.trim();
    if path.is_empty() {
        return Some(from);
    }
    if let Some(path) = path.strip_prefix('/') {
        return tile(tree, tree.menu(), path);
    }
    if let Some(path) = path.strip_prefix('#') {
        let (number, rest) = path.split_once('/').unwrap_or((path, ""));
        return tile(tree, tree.by_id(number.trim().parse().ok()?)?, rest);
    }
    in_it(tree, from, path).or_else(|| {
        let groups = (from == tree.menu()).then(|| tree.children(from));
        let mut groups = groups.into_iter().flatten();
        groups.find_map(|group| in_it(tree, group, path))
    })
}

/// The tile to which these names lead from this one.
fn in_it(tree: &TileTree, from: TileId, path: &str) -> Option<TileId> {
    let (first, rest) = path.split_once('/').unwrap_or((path, ""));
    let (name, number) = first
        .rsplit_once(':')
        .and_then(|(name, number)| Some((name, number.trim().parse().ok()?)))
        .unwrap_or((first, 0_usize));
    let is_it = |tile: &TileId| {
        let found = tree.name(*tile).unwrap_or_default();
        found.eq_ignore_ascii_case(name.trim())
    };
    let mut fitting = tree.children(from).filter(is_it).skip(number);
    // Where no number says which one is meant, it is the first one from which the rest of the path leads on.
    if first == name {
        fitting.find_map(|next| tile(tree, next, rest))
    } else {
        tile(tree, fitting.next()?, rest)
    }
}

/// The tile and the name of the trait that a path names.
pub fn of_trait<'p>(tree: &TileTree, from: TileId, path: &'p str) -> Option<(TileId, &'p str)> {
    let (way, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = name.trim();
    let is_of_the_menu = way.is_empty() && path.starts_with('/');
    let from = if is_of_the_menu { tree.menu() } else { from };
    (!name.is_empty()).then_some((tile(tree, from, way)?, name))
}

/// Gives a trait that a binding names this value, and says whether the tile is there.
pub fn set(tree: &mut TileTree, from: TileId, path: &str, value: Value) -> bool {
    of_trait(tree, from, path).is_some_and(|(tile, name)| tree.set(tile, name, value))
}
