// SPDX-License-Identifier: GPL-3.0-only

//! Which texture is where: the pages, their layers and who has them. Nothing here knows of a graphics card.

use std::collections::HashMap;

use bevy::asset::AssetId;
use bevy::image::Image;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The most layers of a page.
const LAYERS: u32 = 64;
/// The most bytes of a page with more than one layer. A page is made while somebody plays, so it is small.
const BYTES: u64 = 4 << 20;

/// What the textures of a page have in common.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kind {
    pub width: u32,
    pub height: u32,
    pub levels: u32,
    pub format: TextureFormat,
}

/// One level of a texture, as its bytes are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    /// Its size on the graphics card, which has whole blocks.
    pub size: Extent3d,
    /// The bytes of a row of blocks, and how many rows there are.
    pub row: u32,
    pub rows: u32,
}

impl Level {
    pub fn bytes(self) -> u64 {
        u64::from(self.row) * u64::from(self.rows)
    }
}

impl Kind {
    /// The levels, the largest first.
    pub fn all_levels(self) -> impl Iterator<Item = Level> {
        let (wide, high) = self.format.block_dimensions();
        let block = self.format.block_copy_size(None).unwrap_or(0);
        let whole = Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        (0..self.levels).map(move |level| {
            let size = whole.mip_level_size(level, TextureDimension::D2);
            let size = size.physical_size(self.format);
            Level {
                size,
                row: size.width / wide * block,
                rows: size.height / high,
            }
        })
    }

    /// The bytes of one texture with all its levels.
    pub fn bytes(self) -> u64 {
        self.all_levels().map(Level::bytes).sum()
    }
}

/// Where a texture is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spot {
    pub page: u32,
    pub layer: u32,
}

/// A page that has to be made before the texture has its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct New {
    pub page: u32,
    pub layers: u32,
}

#[derive(Debug)]
struct Page {
    kind: Kind,
    layers: u32,
    /// A bit for each layer that somebody has.
    taken: u64,
}

#[derive(Debug)]
struct Kept {
    now: Spot,
    /// Where it was before it became another kind of texture. A material goes on with that until it is made again, so nobody
    /// else gets the place while the texture is there.
    before: Vec<Spot>,
}

/// All pages.
#[derive(Debug, Default)]
pub struct Table {
    pages: HashMap<u32, Page>,
    /// The pages of a kind, the oldest first.
    kinds: HashMap<Kind, Vec<u32>>,
    kept: HashMap<AssetId<Image>, Kept>,
    next: u32,
}

impl Table {
    /// How many textures have a place.
    pub fn textures(&self) -> usize {
        self.kept.len()
    }

    /// The place of a texture. One that has a place already keeps it while it is of the same kind.
    ///
    /// The first page of a kind has a single layer, and each new one twice as many as the largest that is there. So a kind that
    /// nearly nothing has costs nothing more than its textures, and a town needs few pages. A page is never made larger, because
    /// all that is on it would have to be copied.
    pub fn take(&mut self, texture: AssetId<Image>, kind: Kind) -> (Spot, Option<New>) {
        if let Some(kept) = self.kept.get(&texture)
            && self.pages[&kept.now.page].kind == kind
        {
            return (kept.now, None);
        }
        let (spot, new) = self.free(kind);
        let page = self.pages.get_mut(&spot.page).expect("it was just found");
        page.taken |= 1 << spot.layer;
        match self.kept.entry(texture) {
            std::collections::hash_map::Entry::Occupied(mut kept) => {
                let kept = kept.get_mut();
                kept.before.push(std::mem::replace(&mut kept.now, spot));
            }
            std::collections::hash_map::Entry::Vacant(place) => {
                place.insert(Kept {
                    now: spot,
                    before: Vec::new(),
                });
            }
        }
        (spot, new)
    }

    fn free(&mut self, kind: Kind) -> (Spot, Option<New>) {
        let of_kind = self.kinds.entry(kind).or_default();
        for page in of_kind.iter() {
            let layer = self.pages[page].taken.trailing_ones();
            if layer < self.pages[page].layers {
                return (Spot { page: *page, layer }, None);
            }
        }
        let largest = of_kind.iter().map(|page| self.pages[page].layers).max();
        let fit = u32::try_from(BYTES / kind.bytes().max(1)).unwrap_or(LAYERS);
        let layers = (largest.unwrap_or(0) * 2).min(fit).clamp(1, LAYERS);
        let page = self.next;
        self.next += 1;
        of_kind.push(page);
        let new = Page {
            kind,
            layers,
            taken: 0,
        };
        self.pages.insert(page, new);
        (Spot { page, layer: 0 }, Some(New { page, layers }))
    }

    /// Where a texture is.
    pub fn spot(&self, texture: AssetId<Image>) -> Option<Spot> {
        self.kept.get(&texture).map(|kept| kept.now)
    }

    /// The texture is gone. Gives the pages on which nothing is left, and forgets them.
    pub fn leave(&mut self, texture: AssetId<Image>) -> Vec<u32> {
        let Some(kept) = self.kept.remove(&texture) else {
            return Vec::new();
        };
        let mut empty = Vec::new();
        for spot in kept.before.into_iter().chain([kept.now]) {
            let page = self.pages.get_mut(&spot.page).expect("it has a texture");
            page.taken &= !(1 << spot.layer);
            if page.taken == 0 {
                let kind = page.kind;
                self.pages.remove(&spot.page);
                let of_kind = self.kinds.get_mut(&kind).expect("it had this page");
                of_kind.retain(|page| *page != spot.page);
                if of_kind.is_empty() {
                    self.kinds.remove(&kind);
                }
                empty.push(spot.page);
            }
        }
        empty
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::uuid::Uuid;

    use super::*;

    const NO_PAGE: [u32; 0] = [];

    fn texture(number: u128) -> AssetId<Image> {
        AssetId::Uuid {
            uuid: Uuid::from_u128(number),
        }
    }

    fn kind(side: u32) -> Kind {
        Kind {
            width: side,
            height: side,
            levels: side.ilog2() + 1,
            format: TextureFormat::Bc3RgbaUnormSrgb,
        }
    }

    #[test]
    fn a_level_smaller_than_a_block_still_takes_a_whole_one() {
        let levels: Vec<_> = kind(8).all_levels().collect();
        let sides = levels.iter().map(|level| level.size.width);
        assert_eq!(sides.collect::<Vec<_>>(), [8, 4, 4, 4]);
        assert_eq!(levels[0].bytes(), 4 * 16);
        assert_eq!(kind(8).bytes(), (4 + 1 + 1 + 1) * 16);
    }

    #[test]
    fn each_page_of_a_kind_has_twice_the_layers_until_it_would_be_too_large() {
        let mut table = Table::default();
        let made = (0..300).filter_map(|number| table.take(texture(number), kind(64)).1);
        let layers: Vec<_> = made.map(|new| new.layers).collect();
        assert_eq!(layers, [1, 2, 4, 8, 16, 32, 64, 64, 64, 64]);
        // One of 1024 pixels along a side has 1.4 MB, so no more than two of them are in 4 MiB.
        let made = (300..305).filter_map(|number| table.take(texture(number), kind(1024)).1);
        let layers: Vec<_> = made.map(|new| new.layers).collect();
        assert_eq!(layers, [1, 2, 2]);
        // One that is larger than that by itself has a page of its own.
        let made = (305..308).filter_map(|number| table.take(texture(number), kind(4096)).1);
        assert!(made.map(|new| new.layers).eq([1, 1, 1]));
    }

    #[test]
    fn no_two_textures_have_the_same_place() {
        let mut table = Table::default();
        let sides = [16, 32, 64];
        let spots = (0..100).map(|number: u128| {
            let side = sides[usize::try_from(number).unwrap() % sides.len()];
            table.take(texture(number), kind(side)).0
        });
        let spots: std::collections::HashSet<_> = spots.collect();
        assert_eq!(spots.len(), 100);
    }

    #[test]
    fn a_texture_that_changes_stays_where_it_is() {
        let mut table = Table::default();
        let (first, _) = table.take(texture(1), kind(64));
        assert_eq!(table.take(texture(1), kind(64)), (first, None));
        assert_eq!(table.spot(texture(1)), Some(first));
    }

    #[test]
    fn nobody_gets_the_old_place_of_a_texture_that_became_another_kind_while_it_is_there() {
        let mut table = Table::default();
        let (old, _) = table.take(texture(1), kind(64));
        let (new, _) = table.take(texture(1), kind(32));
        assert_eq!(table.spot(texture(1)), Some(new));
        let (other, _) = table.take(texture(2), kind(64));
        assert_ne!(other, old);
        let mut empty = table.leave(texture(1));
        empty.sort_unstable();
        assert_eq!(empty, [old.page, new.page]);
    }

    #[test]
    fn a_place_that_is_free_again_goes_to_the_next_texture_and_an_empty_page_goes() {
        let mut table = Table::default();
        let spots = [1, 2, 3].map(|number| table.take(texture(number), kind(64)).0);
        assert_eq!(table.leave(texture(2)), NO_PAGE);
        assert_eq!(table.take(texture(4), kind(64)), (spots[1], None));
        assert_eq!(table.leave(texture(1)), [spots[0].page]);
        assert_eq!(table.leave(texture(3)), NO_PAGE);
        assert_eq!(table.leave(texture(4)), [spots[1].page]);
        assert!(table.pages.is_empty() && table.kinds.is_empty() && table.kept.is_empty());
        assert_eq!(table.leave(texture(4)), NO_PAGE);
    }

    #[test]
    fn a_mod_with_six_hundred_odd_sizes_costs_its_textures_and_nothing_more() {
        let mut table = Table::default();
        let odd = |number: u32| Kind {
            width: 4 * (number + 1),
            ..kind(256)
        };
        for number in 0..600 {
            let (_, new) = table.take(texture(number.into()), odd(number));
            assert_eq!(new.map(|new| new.layers), Some(1));
        }
        assert_eq!(table.pages.len(), 600);
    }
}
