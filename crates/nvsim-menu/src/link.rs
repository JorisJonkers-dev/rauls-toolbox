// SPDX-License-Identifier: GPL-3.0-only

//! Which trait each step reads, worked out from the names in the file.
//!
//! It is done again when tiles came or went, for the whole tree: a name can mean another tile then. Only the traits
//! whose links changed are worked out again.

use nvdata_menu::Object;

use crate::names::{NameId, standard};
use crate::pattern::{From, Wanted};
use crate::tree::{HEIGHT, IO, MENU, NONE, SCREEN, TileTree, WIDTH};

/// The tiles by their names in lower case.
struct ByName {
    /// Name, place in the order of the file, tile.
    all: Vec<(NameId, u32, u32)>,
    /// Name, tile around, place, tile. Empty when no trait asks for a tile beside it by name.
    beside: Vec<(NameId, u32, u32, u32)>,
}

impl ByName {
    /// The last tile with this name whose place is in the range.
    fn last_in(&self, name: NameId, range: std::ops::Range<u32>) -> Option<u32> {
        let end = self
            .all
            .partition_point(|(of, order, _)| (*of, *order) < (name, range.end));
        let (of, order, tile) = *self.all.get(end.checked_sub(1)?)?;
        (of == name && order >= range.start).then_some(tile)
    }

    /// The last tile with this name in `parent` that is not `me`.
    fn beside(&self, name: NameId, parent: u32, me: u32) -> Option<u32> {
        let end = self
            .beside
            .partition_point(|(of, around, _, _)| (*of, *around) <= (name, parent));
        self.beside[..end]
            .iter()
            .rev()
            .take(2)
            .find(|(of, around, _, tile)| (*of, *around) == (name, parent) && *tile != me)
            .map(|(_, _, _, tile)| *tile)
    }
}

impl TileTree {
    /// Makes the links anew when tiles came or went.
    pub(crate) fn link(&mut self) {
        if !std::mem::take(&mut self.links_old) {
            return;
        }
        self.settled.order = true;
        self.count_places();
        let linked: Vec<u32> = (0..self.traits.len())
            .filter(|slot| !self.traits[*slot].links.is_empty())
            .map(|slot| u32::try_from(slot).unwrap_or(NONE))
            .collect();
        let names = self.by_name(&linked);
        // Texts whose size is read from now on, so that one that is hidden is measured as well (C68).
        let mut sizes = Vec::new();
        for slot in &linked {
            let tile = self.traits[*slot as usize].tile;
            let mut links = std::mem::take(&mut self.traits[*slot as usize].links);
            let mut other = false;
            for link in &mut links {
                let to = self
                    .find_tile(tile, link.wanted, &names)
                    .map_or(NONE, |from| self.trait_to_read(from, link.wanted.of_trait));
                if link.to != to {
                    other = true;
                    sizes.extend(self.text_of_size(to));
                }
                link.to = to;
            }
            self.traits[*slot as usize].links = links;
            if other {
                self.touch(*slot);
            }
        }
        self.list_users(&linked);
        for tile in sizes {
            self.make_stale(tile);
        }
    }

    /// The text whose width or height this trait is.
    fn text_of_size(&self, slot: u32) -> Option<u32> {
        let size = self.traits.get(slot as usize)?;
        let is_size = [WIDTH, HEIGHT].contains(&self.names.folded(size.name));
        (is_size && self.tile(size.tile).kind == Object::Text).then_some(size.tile)
    }

    /// Counts the tiles in the order of the file.
    fn count_places(&mut self) {
        let mut order = MENU;
        // The tile, and how many of the tiles in it are done.
        let mut open = vec![(MENU, 0_usize)];
        self.tile_mut(MENU).order = order;
        while let Some((slot, done)) = open.last_mut() {
            let slot = *slot;
            if let Some(child) = self.tile(slot).children.get(*done).copied() {
                let place = u32::try_from(*done).unwrap_or(NONE);
                *done += 1;
                order += 1;
                let child_tile = self.tile_mut(child);
                child_tile.order = order;
                child_tile.place = place;
                open.push((child, 0));
            } else {
                self.tile_mut(slot).end = order + 1;
                open.pop();
            }
        }
    }

    fn by_name(&self, linked: &[u32]) -> ByName {
        let named = || {
            self.tiles
                .iter()
                .zip(0..)
                .skip(MENU as usize)
                .filter(|(tile, _)| tile.alive)
                .filter_map(|(tile, slot)| Some((self.names.folded(tile.name?), tile, slot)))
        };
        let mut all: Vec<_> = named()
            .map(|(name, tile, slot)| (name, tile.order, slot))
            .collect();
        all.sort_unstable();
        let asked = linked
            .iter()
            .flat_map(|slot| &self.traits[*slot as usize].links)
            .any(|link| matches!(link.wanted.tile, From::Sibling(_)));
        let mut beside = Vec::new();
        if asked {
            beside.extend(named().map(|(name, tile, slot)| (name, tile.parent, tile.order, slot)));
            beside.sort_unstable();
        }
        ByName { all, beside }
    }

    /// The tile that a source means for a trait of the tile `me`.
    fn find_tile(&self, me: u32, wanted: Wanted, names: &ByName) -> Option<u32> {
        let tile = self.tile(me);
        match wanted.tile {
            From::Me => Some(me),
            // Around the menu there is only the screen [hypothesis].
            From::Parent if me == MENU => Some(SCREEN),
            From::Parent => Some(tile.parent),
            From::Screen => Some(SCREEN),
            // In the menu files of both games nine of ten traits that are read so are written at the menu itself (C45). What
            // the menu does not have is a value of the scripts [hypothesis].
            From::Io => Some(if self.given(MENU, wanted.of_trait).is_some() {
                MENU
            } else {
                IO
            }),
            From::Grandparent if tile.parent == MENU || me == MENU => Some(SCREEN),
            From::Grandparent => Some(self.tile(tile.parent).parent),
            From::Globals => self.globals,
            From::Before if me == MENU => None,
            From::Before => {
                let before = tile.place.checked_sub(1)?;
                Some(self.tile(tile.parent).children[before as usize])
            }
            // The files that write it so have one tile inside, so which of several is meant is a guess [hypothesis] (C66).
            From::Inside => tile.children.first().copied(),
            From::Sibling(name) => names.beside(name, tile.parent, me),
            // Of several the last one in the file [documented] (C20).
            From::Child(name) => names.last_in(name, tile.order + 1..tile.end),
            // The tutorial does not say which one is meant when several have the name. The nearest one is taken: the
            // last one in the smallest tile around this one that holds any. So every row of a list finds its own parts,
            // and where a name is used once nothing depends on it [hypothesis].
            From::Named(name) => self.ancestors(me).find_map(|around| {
                let around = self.tile(around);
                names.last_in(name, around.order..around.end)
            }),
        }
    }

    /// The trait of a tile that a link reads. One that nobody gave is made with its standard value (C6), so that whoever
    /// reads it follows when it is set later.
    fn trait_to_read(&mut self, tile: u32, name: NameId) -> u32 {
        if let Some(slot) = self.find_trait(tile, name) {
            return slot;
        }
        let folded = self.names.folded(name);
        let name = if folded.is_of_format() { folded } else { name };
        self.new_trait(tile, name, standard(name), false)
    }

    /// Lists for each trait those that read it.
    fn list_users(&mut self, linked: &[u32]) {
        let mut from = std::mem::take(&mut self.users_from);
        let mut users = std::mem::take(&mut self.users);
        from.clear();
        from.resize(self.traits.len() + 1, 0);
        let links = || {
            linked.iter().flat_map(|slot| {
                let links = self.traits[*slot as usize].links.iter();
                links
                    .filter(|link| link.to != NONE)
                    .map(|link| (link.to, *slot))
            })
        };
        for (to, _) in links() {
            from[to as usize + 1] += 1;
        }
        for at in 1..from.len() {
            from[at] += from[at - 1];
        }
        users.clear();
        users.resize(from.last().map_or(0, |all| *all as usize), NONE);
        // Each place moves on while its users are written, and is put back by one row afterwards.
        for (to, slot) in links() {
            let place = &mut from[to as usize];
            users[*place as usize] = slot;
            *place += 1;
        }
        from.rotate_right(1);
        from[0] = 0;
        self.users_from = from;
        self.users = users;
    }
}
