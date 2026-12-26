// SPDX-License-Identifier: GPL-3.0-only

//! What the program tells a menu file, and what it hears from it: the pointer, clicks, the size of a picture, and the
//! traits of the menu itself.

use std::sync::Arc;

use nvdata_menu::Operator;

use crate::names::NameId;
use crate::pattern::{From, Operand, TraitPattern, Wanted, Work};
use crate::tree::{MENU, NONE, TileId, TileTree};
use crate::value::Value;

const TARGET: NameId = NameId::of_format("target");
const CLICK_SOUND: NameId = NameId::of_format("clicksound");
const CLASS: NameId = NameId::of_format("class");
const STACKING: NameId = NameId::of_format("stackingtype");
const FADE: NameId = NameId::of_format("menufade");
const ZOOM: NameId = NameId::of_format("zoom");
const FILE_WIDTH: NameId = NameId::of_format("filewidth");
const FILE_HEIGHT: NameId = NameId::of_format("fileheight");

/// A tile was clicked.
#[derive(Debug, Clone, PartialEq)]
pub struct Click {
    /// The tile.
    pub tile: TileId,
    /// Its id, by which the program knows what the click means (C18).
    pub id: Option<Value>,
    /// The number of the sound that is played. Only a tile with an id has one (C13).
    pub sound: Option<f32>,
}

/// What the program reads from the menu itself `[documented]` (C17).
#[derive(Debug, Clone, PartialEq)]
pub struct MenuTraits {
    /// Which part of the program fills the menu: a number, or a word for it. One that nobody knows is no fault.
    pub class: Value,
    /// Whether the menu keeps the player from other menus and from play, as the file writes it.
    pub stacking: Value,
    /// The seconds that the menu takes to come and to go.
    pub fade: f32,
}

impl TileTree {
    /// The traits of the menu itself.
    #[must_use]
    pub fn menu_traits(&mut self) -> MenuTraits {
        self.work_out();
        MenuTraits {
            class: self.worth(MENU, CLASS),
            stacking: self.worth(MENU, STACKING),
            fade: self.worth(MENU, FADE).number().max(0.0),
        }
    }

    /// The tile that the pointer reaches at a point: of those that react to the player the one that lies above. A tile
    /// that is hidden or cut away there takes no pointer (C10, C11). It answers for the last
    /// [`settle`](Self::settle).
    #[must_use]
    pub fn at(&self, x: f32, y: f32) -> Option<TileId> {
        let tiles = self.tiles.iter().zip(0_u32..);
        tiles
            .filter_map(|(tile, slot)| {
                let seen = tile.seen.as_ref()?;
                let there = seen.rect.holds(x, y) && seen.cut.is_none_or(|cut| cut.holds(x, y));
                (there && self.worth(slot, TARGET).holds())
                    .then_some((seen.depth, tile.order, slot))
            })
            .max_by(|one, two| one.0.total_cmp(&two.0).then(one.1.cmp(&two.1)))
            .map(|(_, _, slot)| self.id(slot))
    }

    /// Puts the pointer on a tile, or on none. The trait `mouseover` is 1 on the tile that has it and 0 on the one that
    /// had it `[documented]` (C13).
    ///
    /// Tiles come, go and move while the mouse rests, so ask [`at`](Self::at) and tell it here in every frame.
    pub fn point(&mut self, tile: Option<TileId>) {
        self.settle_look();
        let tile = tile.filter(|tile| self.reacts(*tile));
        if tile == self.pointed {
            return;
        }
        if let Some(before) = std::mem::replace(&mut self.pointed, tile) {
            self.set(before, "mouseover", 0.0.into());
        }
        if let Some(now) = tile {
            self.set(now, "mouseover", 1.0.into());
        }
    }

    /// The tile that has the pointer. None when that one is hidden, is gone or does not react since the last
    /// [`settle`](Self::settle).
    #[must_use]
    pub fn pointed(&self) -> Option<TileId> {
        self.pointed.filter(|tile| self.reacts(*tile))
    }

    /// Clicks a tile. When it reacts to the player and has an id, its trait `clicked` is 1 until the next
    /// [`next_frame`](Self::next_frame), and there may be a sound `[documented]` (C13).
    ///
    /// Nothing when the tile is hidden, is gone or does not react. One that reacts and has no id is clicked, for the
    /// scripts that listen for it (`specs/script/jip-ui-1.md`), and nothing is set.
    pub fn click(&mut self, tile: TileId) -> Option<Click> {
        self.settle_look();
        if !self.reacts(tile) {
            return None;
        }
        let id = self.value(tile, "id");
        let sound = id.as_ref().and_then(|_| {
            let slot = self.find_trait(tile.slot, CLICK_SOUND)?;
            Some(self.traits[slot as usize].value.number())
        });
        if id.is_some() && !self.clicked.contains(&tile) {
            self.set(tile, "clicked", 1.0.into());
            self.clicked.push(tile);
        }
        Some(Click { tile, id, sound })
    }

    /// Begins a frame: what was clicked in the last one is not clicked any more.
    pub fn next_frame(&mut self) {
        for tile in std::mem::take(&mut self.clicked) {
            self.set(tile, "clicked", 0.0.into());
        }
    }

    /// Says how large the texture of a picture is. The traits `filewidth` and `fileheight` are that size after the zoom,
    /// and 0 when the picture is fitted into its tile `[documented]` (C14); they follow when the zoom changes.
    ///
    /// Returns whether the tile is there.
    pub fn picture_size(&mut self, tile: TileId, width: f32, height: f32) -> bool {
        let Some(slot) = self.slot(tile) else {
            return false;
        };
        for (name, size) in [(FILE_WIDTH, width), (FILE_HEIGHT, height)] {
            let number = |number| Operand::Plain(Value::from(number));
            let fitted = Work {
                start: Operand::Source(0),
                steps: vec![(Operator::Lt, number(0.0))],
            };
            let work = Work {
                start: number(size / 100.0),
                steps: vec![
                    (Operator::Mul, Operand::Source(0)),
                    (Operator::Copy, number(0.0)),
                    (Operator::OnlyIf, Operand::Work(Box::new(fitted))),
                ],
            };
            let old = self
                .find_trait(slot, name)
                .map(|old| &self.traits[old as usize]);
            if old.is_some_and(|old| old.work.as_deref() == Some(&work)) {
                // The same texture again, so no other tile has to be looked at.
                continue;
            }
            self.change_trait(
                slot,
                &TraitPattern {
                    name,
                    value: Value::ZERO,
                    work: Some(Arc::new(work)),
                    sources: Arc::new([Wanted {
                        tile: From::Me,
                        of_trait: ZOOM,
                    }]),
                },
            );
        }
        true
    }

    /// Makes sure that what is seen fits the values, without telling anybody yet.
    fn settle_look(&mut self) {
        self.work_out();
        self.look();
    }

    fn reacts(&self, tile: TileId) -> bool {
        self.seen(tile).is_some() && self.worth(tile.slot, TARGET).holds()
    }

    /// The names that traits looked for in vain at the last [`settle`](Self::settle), each with the tile that has the
    /// trait. A step that reads one is left out.
    pub fn names_without_a_tile(&self) -> impl Iterator<Item = (TileId, &str)> {
        self.traits
            .iter()
            .filter(|found| found.tile != NONE)
            .flat_map(|found| found.links.iter().map(move |link| (found.tile, link)))
            .filter(|(_, link)| link.to == NONE)
            .filter_map(|(tile, link)| {
                let name = link.wanted.tile.name()?;
                Some((self.id(tile), &**self.names.text(name)))
            })
    }
}
