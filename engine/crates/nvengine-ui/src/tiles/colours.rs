// SPDX-License-Identifier: GPL-3.0-only

//! The colours of the interface out of the settings files of the game.
//!
//! Two of the five have a public setting, in the section for the interface: `uHUDColor` for the display and `uPipboyColor`
//! for the wrist computer. Each is one whole number, whose bytes are red, green, blue and how solid it is, the first one the
//! highest. `[documented]` for Fallout 3: <https://vandalfsen.me/tweakguides/Fallout3_8.html>; that New Vegas has the same two
//! `[documented]`: <https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/>.
//!
//! The settings file that each game comes with has three numbers for each of the five, such as `iSystemColorTerminalRed`:
//! `[observed]`, observation menu-default-colours. Those of the display and of the wrist computer give way to the two above
//! `[hypothesis]`: in New Vegas they say green, and its display is amber.

use nvdata_ini::Ini;
use nvplay_contract::game::Game;

use crate::contrast::{self, Ground, READABLE};
use crate::looks::GameLook;
use crate::outfit::{LIGHT, THIN};
use crate::theme::{Colour, Palette};

const SECTION: &str = "Interface";

/// The colours of this game with what these settings files say, the weakest file first.
#[must_use]
pub fn palette(game: Game, files: &[&str]) -> Palette {
    let files: Vec<_> = files.iter().map(|text| Ini::parse(text)).collect();
    let find = |key: &str| {
        let mut said = files.iter().rev();
        said.find_map(|ini| colour(ini.get(SECTION, key)?))
    };
    let one = |of: &str, or: Colour| {
        let part = |name: &str| {
            let key = format!("iSystemColor{of}{name}");
            let mut said = files.iter().rev();
            said.find_map(|ini| ini.get(SECTION, &key)?.trim().parse().ok())
        };
        let parts = [part("Red"), part("Green"), part("Blue")];
        match parts {
            [Some(red), Some(green), Some(blue)] => readable([red, green, blue]).unwrap_or(or),
            _ => or,
        }
    };
    let look = GameLook::from(game);
    let own = look.original_palette();
    let main = find("uHUDColor").unwrap_or(own.main);
    Palette {
        main,
        second: one("HUDAlt", own.second),
        computer: one("Terminal", own.computer),
        wrist: find("uPipboyColor").unwrap_or(main),
        first_screen: if look.first_screen_is_as_the_display() {
            main
        } else {
            one("MainMenu", own.first_screen)
        },
    }
}

/// The colour that a number is. How solid the display is, is a setting of its own, and the letters of a menu have to be read.
fn colour(number: &str) -> Option<Colour> {
    let number: u32 = number.trim().parse().ok()?;
    let [red, green, blue, _] = number.to_be_bytes();
    readable([red, green, blue])
}

fn readable([red, green, blue]: [u8; 3]) -> Option<Colour> {
    let colour = Colour([red, green, blue, u8::MAX]);
    // Nothing can be read in black, so it is a slip of the hand. Nor is a colour that is too dark: the menus dim their
    // letters, and a ground is only so dark, so such a colour is not read even at its brightest, not on the ground of
    // `Ground::of` and not as the thin faint letters over the veil. The one of the look stands in.
    let is_black = red < 24 && green < 24 && blue < 24;
    let ground = Ground::of(colour).over_white();
    let is_bright = contrast::between(contrast::light(colour), ground) >= READABLE;
    let is_thin = contrast::on_the_darkest(THIN * contrast::light(colour.dimmed(LIGHT[2])));
    (!is_black && is_bright && is_thin).then_some(colour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_file_that_says_a_colour_counts() {
        let weak = "[Interface]\nuHUDColor=452952319\nuPipboyColor=785383423\n";
        let strong = "[interface]\nuhudcolor = 4290134783\n";
        for game in Game::ALL {
            let both = palette(game, &[weak, "[General]\n", strong]);
            assert_eq!(both.main, Colour::solid(0xFF_B6_42));
            assert_eq!(both.wrist, Colour::solid(0x2E_CF_FF));
            assert_eq!(palette(game, &[weak]).main, Colour::solid(0x1A_FF_80));
        }
    }

    #[test]
    fn the_colours_that_nobody_chooses_are_three_numbers_each() {
        let file = "[Interface]\niSystemColorTerminalRed=10\niSystemColorTerminalGreen=200\niSystemColorTerminalBlue=30\n\
                    iSystemColorHUDAltRed=250\niSystemColorHUDAltGreen=1\n\
                    iSystemColorMainMenuRed=1\niSystemColorMainMenuGreen=2\niSystemColorMainMenuBlue=240\n";
        for game in Game::ALL {
            let own = GameLook::from(game).original_palette();
            let all = palette(game, &[file, "[Interface]\niSystemColorTerminalRed=20\n"]);
            assert_eq!(all.computer, Colour::solid(0x14_C8_1E));
            // One number of three is missing.
            assert_eq!(all.second, own.second);
            assert_eq!(all.main, own.main);
            // The blue of the main menu is too dark to be read as letters, so the one of the look stands in.
            let first = own.first_screen;
            assert_eq!(all.first_screen, first);
        }
    }

    #[test]
    fn what_says_no_colour_leaves_that_of_the_game() {
        let numbers = ["-1", "255", "4294967296", "1.5", "", "green"];
        for game in Game::ALL {
            let own = palette(game, &[]);
            assert_eq!(own, GameLook::from(game).original_palette());
            for number in numbers {
                let file = format!("[Interface]\nuHUDColor={number}");
                assert_eq!(palette(game, &[&file]), own, "{number}");
            }
        }
    }

    #[test]
    fn a_colour_whose_letters_cannot_be_read_is_left_out() {
        // Pure red has 4.46 to 1 over its own ground at its brightest, and the grey of 30 is too dark for the thin faint
        // letters over the veil: neither is read, so the colour of the look stands in.
        for number in [0xFF00_00FFu32, 0x1E1E_1E00u32] {
            let file = format!("[Interface]\nuHUDColor={number}\n");
            for game in Game::ALL {
                let own = GameLook::from(game).original_palette();
                let all = palette(game, &[&file]);
                assert_eq!(all.main, own.main, "{game:?}: {number}");
                assert_eq!(all.wrist, own.main, "{game:?}: {number}");
            }
        }
    }
}
