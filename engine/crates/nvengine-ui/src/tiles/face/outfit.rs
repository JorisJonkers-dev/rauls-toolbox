// SPDX-License-Identifier: GPL-3.0-only

//! What a menu in our arrangement wears of a menu file: the pictures of its bars, its arrows and its lines, and its fonts.
//!
//! They are not looked for on the page that the player sees, because that one need not have a bar or an arrow. The file gets a page
//! of its own with one option of each kind instead, and nobody sees it.

use std::collections::BTreeMap;

use nvsim_menu::TileId;

use super::{Face, draw, find};
use crate::arrange::{Asked, Cut, Drawn, Picture};
use crate::bindings::{Binding, Wears};
use crate::model::{UiAction, UiModel};
use crate::outfit::{Outfit, Worn};
use crate::parts::{button, choice, column, list, page, slider, tabs};
use crate::tiles::GameFonts;
use crate::tiles::art::Art;
use crate::tree::{Limits, UiTree};

/// The option with a bar and the one with arrows.
const OPTIONS: [&str; 2] = ["bar", "arrows"];

/// A page with a bar that is full, and with a choice that can go both ways.
fn page_of_all() -> Option<UiTree> {
    let [bar, arrows] = OPTIONS;
    let words = ["a", "b", "c"].map(str::to_owned);
    let options = [
        slider(bar, "a", 1, [0, 1, 1]),
        choice(arrows, "a", &words, "b"),
    ];
    let pages = [page("page all", "a", [list("list all", options)])];
    let all = [
        tabs("pages", pages),
        button("back", "a", UiAction::new("back")),
    ];
    let model = UiModel::new("settings", column("all", all));
    UiTree::check(&model, &Limits::OF_THE_ENGINE).ok()
}

impl Face {
    /// What a menu wears of this file. Nothing when the player has not the font in which its options are: then it has our letters,
    /// and all the rest of our look with them.
    pub fn outfit(
        &mut self,
        binding: &Binding,
        wears: &Wears,
        asked: &Asked<'_>,
        art: &mut Art<'_>,
    ) -> Option<Outfit> {
        let mut numbers = wears.fonts;
        let names = art.font(numbers.names.into())?;
        let mut fonts = GameFonts::default();
        fonts.put(&names);
        // A font that is not there gives way to the one of the options.
        for number in [&mut numbers.title, &mut numbers.text, &mut numbers.filled] {
            match art.font((*number).into()) {
                Some(font) => fonts.put(&font),
                None => *number = numbers.names,
            }
        }
        let mut outfit = Outfit {
            numbers,
            fonts,
            notch: None,
            arrows: [None, None],
            line: None,
        };
        let Some(tree) = page_of_all() else {
            return Some(outfit);
        };
        let [bar, arrows] = OPTIONS.map(|option| tree.find(&option.into()));
        let page = Asked {
            tree: &tree,
            focus: arrows,
            writing: None,
            scroll: &BTreeMap::new(),
            ..*asked
        };
        let filled = self.fill(binding, &page, art);
        let row = |part: Option<usize>| {
            let mut held = filled.held.iter();
            held.find(|held| held.part.is_some() && held.part == part)
                .map(|held| held.tile)
        };
        let [bar, arrows] = [bar, arrows].map(row);
        let menu = Some(self.tree.menu());
        outfit.notch = self
            .worn(bar, &wears.notch, art)
            .filter(|notch| notch.picture.cut == Cut::Repeat);
        outfit.arrows = [0, 1].map(|at| self.worn(arrows, &wears.arrows[at], art));
        let line = self.worn(menu, &wears.line, art);
        outfit.line = line.map(|line| dot(line.picture));
        Some(outfit)
    }

    /// The picture of a tile. What repeats itself is as large as its file is, and everything else as large as its tile.
    fn worn(&self, from: Option<TileId>, path: &str, art: &mut Art<'_>) -> Option<Worn> {
        let tile = find::tile(&self.tree, from?, path)?;
        let seen = self.tree.seen(tile)?;
        let (Drawn::Picture(picture), place, _) = draw::drawn(seen, u8::MAX, art)? else {
            return None;
        };
        let size = match (&seen.what, picture.cut) {
            (nvsim_menu::What::Picture(tile), Cut::Repeat) => art.size(tile)?.map(|length| {
                #[expect(clippy::cast_precision_loss, reason = "no picture is so large")]
                let length = length as f32;
                length
            }),
            _ => [place.width, place.height],
        };
        let is_there = size.iter().all(|length| *length > 0.0);
        is_there.then_some(Worn {
            picture: Picture {
                tint: None,
                solid: u8::MAX,
                ..picture
            },
            size,
        })
    }
}

/// The middle of a picture of a line, which can be as long and as wide as one needs.
fn dot(picture: Picture) -> Picture {
    /// So much of it is the middle.
    const MIDDLE: f32 = 0.2;
    let [left, top, wide, high] = match picture.cut {
        Cut::Share(part, _) => part,
        _ => [0.0, 0.0, 1.0, 1.0],
    };
    let middle = [
        left + (0.5 - MIDDLE / 2.0) * wide,
        top + (0.5 - MIDDLE / 2.0) * high,
        MIDDLE * wide,
        MIDDLE * high,
    ];
    Picture {
        cut: Cut::Share(middle, crate::arrange::Within::Whole),
        ..picture
    }
}
