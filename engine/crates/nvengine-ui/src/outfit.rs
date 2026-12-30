// SPDX-License-Identifier: GPL-3.0-only

//! What a menu of ours wears of the game whose files the player has.
//!
//! The settings of this project have an arrangement of their own, with a preview and more options than the game has. With an
//! [`Outfit`] they look as if they were of that game: in its letters and its colour, with its bars, its arrows and its lines.
//! All of that is read out of the files of the player while the engine runs ([`tiles`](crate::tiles)). For a picture that is not
//! there whoever draws has one of the same shape.

use std::sync::Arc;

use serde::Deserialize;

use crate::arrange::{Arrangement, Asked, Paint, Picture};
use crate::contrast;
use crate::looks::drawn;
use crate::stand_in::modern::ours;
use crate::theme::{Colour, Theme};
use crate::tiles::GameFonts;
use crate::{Font, Tint};

/// A picture of the game, and how wide and how high it is there.
#[derive(Debug, Clone, PartialEq)]
pub struct Worn {
    /// It has the colour of what it is used for.
    pub picture: Picture,
    /// Its size in the units of a menu file.
    pub size: [f32; 2],
}

/// The numbers of the fonts of the game that an [`Outfit`] has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// The one of the title.
    pub title: u8,
    /// The one of names and of values.
    pub names: u8,
    /// The one of sentences.
    pub text: u8,
    /// The one of what stands on a ground that is full of the colour, and of what cannot be used. It is best without the light
    /// around its letters.
    pub filled: u8,
}

/// The letters and the pictures of a game for a menu of ours.
#[derive(Debug, Clone, PartialEq)]
pub struct Outfit {
    /// Which fonts it has.
    pub numbers: Numbers,
    /// Those fonts.
    pub fonts: GameFonts,
    /// One notch of a bar, which is there again and again.
    pub notch: Option<Worn>,
    /// The arrow to the value before and the one to the next.
    pub arrows: [Option<Worn>; 2],
    /// A dot of the lines around something.
    pub line: Option<Picture>,
}

/// How bright the letters are without the focus, beside the point, and of what cannot be used: in percent of the colour of the
/// game. A game goes down further. The brighter the dimmest of them is, the more of what is behind the page is seen, so what cannot
/// be used has letters without a glow in place of darker ones.
pub(crate) const LIGHT: [u8; 3] = [94, 90, 89];
/// How light the thin letters without a glow are in the middle of a stroke, as a part of how light their colour is `[observed]`:
/// from the pixels of drawn menus of both looks, 1080 lines high.
pub(crate) const THIN: f32 = 0.94;
/// So much of white is seen through the [veil](Outfit::veil) at most, whichever colour the letters have. A light colour would bear
/// more of it, but then a bright picture stands out behind the letters, and a dark one of another look does not.
const SEEN: f32 = 0.05;

impl Outfit {
    /// How much higher a line of a font of the game is than the letters of ours that look as large.
    const LETTER: f32 = 31.0 / 24.0;

    /// The modern look in this outfit. Its colours are those of the menu files, and so the ones that the player chose.
    #[must_use]
    pub fn dress(&self, theme: &Theme) -> Theme {
        let letters = theme.of_files.colour(Tint::FirstScreen);
        let main = theme.of_files.colour(Tint::Main);
        let black = Colour::solid(0);
        let [rest, quiet, faint] = LIGHT;
        let Numbers {
            title,
            names,
            text,
            filled,
        } = self.numbers;
        Theme {
            worn: true,
            letter: Self::LETTER,
            title: theme.title * Self::LETTER,
            heading: drawn(26.0),
            plain: theme.plain * Self::LETTER,
            quiet: theme.quiet * Self::LETTER,
            round: 0.0,
            font: Font::Game(text),
            strong: Font::Game(names),
            title_font: Font::Game(title),
            filled: Font::Game(filled),
            letters: letters.dimmed(rest),
            quiet_letters: letters.dimmed(quiet),
            faint: letters.dimmed(faint),
            bright: letters.lighter(Theme::BRIGHTER),
            accent: main,
            on_accent: black,
            line: main.dimmed(60),
            track: main.at(62),
            focus: main.at(26),
            ground: black.at(120),
            ink: black,
            palette: theme.of_files,
            ..*theme
        }
    }

    /// A menu of ours in this outfit. Where its parts stand says `arranges`, which gets the menu with the theme that is dressed.
    pub(crate) fn on(
        self: &Arc<Self>,
        menu: &Asked<'_>,
        arranges: impl FnOnce(&Asked<'_>) -> Option<Arrangement>,
    ) -> Option<Arrangement> {
        let theme = self.dress(menu.theme);
        let all = arranges(&Asked {
            theme: &theme,
            ..*menu
        })?;
        Some(Arrangement {
            fonts: self.fonts.clone(),
            outfit: Some(Arc::clone(self)),
            ..all
        })
    }

    /// How many of the four fonts, the bar, the two arrows and the line are not there, where these fonts were asked for.
    #[must_use]
    pub fn missing(outfit: Option<&Self>, asked: Numbers) -> usize {
        let Some(outfit) = outfit else {
            return 8;
        };
        let fonts = |of: Numbers| [of.title, of.names, of.text, of.filled];
        let fonts = fonts(outfit.numbers).into_iter().zip(fonts(asked));
        let [before, next] = outfit.arrows.each_ref().map(Option::is_none);
        let pictures = [outfit.notch.is_none(), before, next, outfit.line.is_none()];
        fonts.filter(|(is, asked)| is != asked).count()
            + pictures.into_iter().filter(|missing| *missing).count()
    }

    /// What lies between the menu and what is behind it, evenly over the whole screen: at least as dark as every text needs that has
    /// the colours of [`dress`](Self::dress), also the thin ones and over white. The lightest that is behind it is as light in every
    /// look.
    #[must_use]
    pub fn veil(theme: &Theme) -> Paint {
        let [_, _, faint] = LIGHT;
        let faint = theme.of_files.colour(Tint::FirstScreen).dimmed(faint);
        let seen = contrast::behind(THIN * contrast::light(faint)).min(SEEN);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 255"
        )]
        let solid = (255.0 * (1.0 - seen)).ceil() as u8;
        Paint {
            solid,
            ..ours(Colour::solid(0))
        }
    }
}
