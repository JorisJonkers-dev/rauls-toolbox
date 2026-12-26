// SPDX-License-Identifier: GPL-3.0-only

//! The colours of the interface out of the settings files of the game.
//!
//! Two of the five have a public setting, in the section for the interface: `uHUDColor` for the display and `uPipboyColor`
//! for the wrist computer. Each is one whole number, whose bytes are red, green, blue and how solid it is, the first one the
//! highest. `[documented]` for Fallout 3: <https://vandalfsen.me/tweakguides/Fallout3_8.html>; that New Vegas has the same two
//! `[documented]`: <https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/>.
//! No public page has a setting for the other three, so they follow the one of the display `[hypothesis]`.

use nvdata_ini::Ini;

use crate::theme::{Colour, Palette};

const SECTION: &str = "Interface";

/// The colours that these settings files say, the weakest file first, or nothing when none says that of the display.
#[must_use]
pub fn palette(files: &[&str]) -> Option<Palette> {
    let files: Vec<_> = files.iter().map(|text| Ini::parse(text)).collect();
    let find = |key: &str| {
        let mut said = files.iter().rev();
        said.find_map(|ini| colour(ini.get(SECTION, key)?))
    };
    let main = find("uHUDColor")?;
    Some(Palette {
        wrist: find("uPipboyColor").unwrap_or(main),
        ..Palette::of_one(main)
    })
}

/// The colour that a number is. How solid the display is, is a setting of its own, and the letters of a menu have to be read.
fn colour(number: &str) -> Option<Colour> {
    let number: u32 = number.trim().parse().ok()?;
    let [red, green, blue, _] = number.to_be_bytes();
    // Nothing can be read in black, so it is a slip of the hand.
    let is_black = red < 24 && green < 24 && blue < 24;
    (!is_black).then_some(Colour([red, green, blue, u8::MAX]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strongest_file_that_says_a_colour_counts() {
        let weak = "[Interface]\nuHUDColor=452952319\nuPipboyColor=785383423\n";
        let strong = "[interface]\nuhudcolor = 4290134783\n";
        let both = palette(&[weak, "[General]\n", strong]).unwrap();
        assert_eq!(both.main, Colour::solid(0xFF_B6_42));
        assert_eq!(both.first_screen, both.main);
        assert_eq!(both.wrist, Colour::solid(0x2E_CF_FF));
        assert_eq!(palette(&[weak]).unwrap().main, Colour::solid(0x1A_FF_80));
    }

    #[test]
    fn what_says_no_colour_leaves_that_of_the_look() {
        for text in [
            "",
            "[Interface]\nuPipboyColor=1",
            "[Interface]\nuHUDColor=green",
        ] {
            assert_eq!(palette(&[text]), None);
        }
        for number in ["-1", "255", "4294967296", "1.5", ""] {
            assert_eq!(
                palette(&[&format!("[Interface]\nuHUDColor={number}")]),
                None
            );
        }
    }
}
