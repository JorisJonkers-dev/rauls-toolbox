// SPDX-License-Identifier: GPL-3.0-only

//! Which garments there are, in which colours, and the twelve outfits. No two people wear the same.

use super::garments::{self, Dress, Sheet};
use crate::kit::{Covers, Material, State};

/// What a garment hides of the body below it, so that nothing of the skin is drawn there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hides {
    /// How far down the arms it goes: 0 at the shoulder and 1 at the wrist.
    pub arms: f32,
    /// The trunk, up to so many metres below the neck at the front.
    pub trunk: Option<f32>,
    /// The legs from the waist down to so many metres above the ground.
    pub legs: Option<f32>,
    /// The feet up to that height.
    pub feet: f32,
    /// Both hands.
    pub hands: bool,
}

const NOTHING: Hides = Hides {
    arms: 0.0,
    trunk: None,
    legs: None,
    feet: 0.0,
    hands: false,
};

/// A garment in one colour.
pub(super) struct Garment {
    /// Its name without who wears it.
    pub(super) word: &'static str,
    pub(super) covers: Covers,
    pub(super) layer: u8,
    pub(super) hides: Hides,
    /// How many triangles it may have.
    pub(super) most: usize,
    pub(super) make: fn(&Dress) -> Vec<Sheet>,
}

const LEGS: Hides = Hides {
    legs: Some(0.06),
    ..NOTHING
};
const SHIRT: Hides = Hides {
    arms: 0.90,
    trunk: Some(0.028),
    ..NOTHING
};
const JACKET: Hides = Hides {
    arms: 0.92,
    trunk: Some(0.055),
    ..NOTHING
};
const HANDS: Covers = Covers::LEFT_HAND.and(Covers::RIGHT_HAND);

const fn garment(
    word: &'static str,
    covers: Covers,
    layer: u8,
    hides: Hides,
    most: usize,
    make: fn(&Dress) -> Vec<Sheet>,
) -> Garment {
    Garment {
        word,
        covers,
        layer,
        hides,
        most,
        make,
    }
}

/// A shirt with long sleeves hides the whole body, because the format has one word for all of it from the neck to the feet. So
/// trousers and shoes have to be worn with it. What leaves arms bare does not take that word, and the body stays below it.
#[rustfmt::skip]
pub(super) const GARMENTS: [Garment; 34] = [
    garment("shirt_blue", Covers::UPPER_BODY, 2, SHIRT, 2_900, |d| garments::work_shirt(d, [116, 134, 150], false)),
    garment("shirt_cream", Covers::UPPER_BODY, 2, SHIRT, 2_900, |d| garments::work_shirt(d, [196, 184, 156], false)),
    garment("shirt_tan", Covers::UPPER_BODY, 2, SHIRT, 2_900, |d| garments::work_shirt(d, [158, 132, 98], false)),
    garment("shirt_sage", Covers::MASK, 2, Hides { arms: 0.42, ..SHIRT }, 2_900, |d| garments::work_shirt(d, [122, 128, 100], true)),
    garment("shirt_ochre", Covers::MASK, 2, Hides { arms: 0.42, ..SHIRT }, 2_900, |d| garments::work_shirt(d, [172, 130, 66], true)),
    garment("undershirt_white", Covers::MASK, 1, Hides { arms: 0.30, trunk: Some(0.055), ..NOTHING }, 2_000, |d| garments::undershirt(d, [204, 196, 176])),
    garment("undershirt_rust", Covers::MASK, 1, Hides { arms: 0.30, trunk: Some(0.055), ..NOTHING }, 2_000, |d| garments::undershirt(d, [150, 86, 60])),
    garment("jeans_blue", Covers::OVER_1, 2, LEGS, 3_100, |d| garments::jeans(d, [78, 96, 122])),
    garment("jeans_dark", Covers::OVER_1, 2, LEGS, 3_100, |d| garments::jeans(d, [50, 60, 82])),
    garment("jeans_black", Covers::OVER_1, 2, LEGS, 3_100, |d| garments::jeans(d, [58, 56, 56])),
    garment("trousers_brown", Covers::OVER_1, 3, LEGS, 3_300, |d| garments::work_trousers(d, [112, 90, 66], Some([92, 62, 44]))),
    garment("trousers_grey", Covers::OVER_1, 3, LEGS, 3_300, |d| garments::work_trousers(d, [96, 94, 88], Some([70, 58, 50]))),
    garment("trousers_olive", Covers::OVER_1, 2, LEGS, 3_000, |d| garments::work_trousers(d, [100, 98, 70], None)),
    garment("trousers_sand", Covers::OVER_1, 2, LEGS, 3_000, |d| garments::work_trousers(d, [156, 134, 100], None)),
    garment("overall_denim", Covers::OVER_1, 3, Hides { legs: Some(0.06), ..NOTHING }, 3_800, |d| garments::overall(d, Material::Denim, [66, 82, 104])),
    garment("overall_canvas", Covers::OVER_1, 3, Hides { legs: Some(0.06), ..NOTHING }, 3_800, |d| garments::overall(d, Material::Canvas, [132, 104, 72])),
    garment("dress_green", Covers::OVER_1, 2, DRESS, 4_600, |d| garments::dress(d, [104, 122, 100], Some([196, 186, 162]))),
    garment("dress_plum", Covers::OVER_1, 2, DRESS, 3_400, |d| garments::dress(d, [108, 72, 78], None)),
    garment("coat_dust", Covers::UPPER_BODY, 3, SHIRT, 4_300, |d| garments::long_coat(d, [136, 116, 88], [134, 72, 56])),
    garment("jacket_brown", Covers::UPPER_BODY, 3, JACKET, 3_500, |d| garments::leather_jacket(d, [96, 66, 46], [142, 140, 132])),
    garment("jacket_black", Covers::UPPER_BODY, 3, JACKET, 3_500, |d| garments::leather_jacket(d, [62, 54, 50], [168, 160, 142])),
    garment("boots_brown", Covers::OVER_3, 1, Hides { feet: 0.19, ..NOTHING }, 1_800, |d| garments::boots(d, [104, 72, 48])),
    garment("boots_black", Covers::OVER_3, 1, Hides { feet: 0.19, ..NOTHING }, 1_800, |d| garments::boots(d, [62, 54, 48])),
    garment("shoes_brown", Covers::OVER_3, 1, Hides { feet: 0.07, ..NOTHING }, 1_700, |d| garments::shoes(d, [98, 66, 46], None)),
    garment("shoes_socks", Covers::OVER_3, 1, Hides { feet: 0.18, ..NOTHING }, 2_100, |d| garments::shoes(d, [78, 58, 46], Some([170, 160, 138]))),
    garment("hat_brown", Covers::HAT, 4, NOTHING, 1_500, |d| garments::hat(d, [116, 92, 68])),
    garment("hat_grey", Covers::HAT, 4, NOTHING, 1_500, |d| garments::hat(d, [98, 94, 86])),
    garment("cap_grey", Covers::HAT, 4, NOTHING, 1_300, |d| garments::cap(d, [112, 108, 98])),
    garment("cap_blue", Covers::HAT, 4, NOTHING, 1_300, |d| garments::cap(d, [80, 92, 104])),
    garment("scarf_red", Covers::NECKLACE, 4, NOTHING, 1_200, |d| garments::scarf(d, [138, 62, 50])),
    garment("scarf_grey", Covers::NECKLACE, 4, NOTHING, 1_200, |d| garments::scarf(d, [140, 136, 126])),
    garment("goggles", Covers::HEADBAND, 4, NOTHING, 1_100, garments::goggles),
    garment("pouches", Covers::BACK, 3, NOTHING, 1_500, garments::pouches),
    garment("gloves_tan", HANDS, 4, Hides { hands: true, ..NOTHING }, 2_300, |d| garments::gloves(d, [170, 136, 92])),
];

const DRESS: Hides = Hides {
    arms: 0.375,
    trunk: Some(0.055),
    legs: Some(0.44),
    ..NOTHING
};

/// The three weights of a body that clothes are cut for, with their words.
pub const WEIGHTS: [(&str, f32); 3] = [("light", 0.15), ("middle", 0.5), ("heavy", 0.85)];

/// What each of the twelve wears, from the skin outwards: the garment, who it is cut for, and its state.
#[rustfmt::skip]
pub const OUTFITS: [&[&str]; 12] = [
    // A shirt that was blue, braces and a hat: he was always outside.
    &["boots_brown_man_light_worn", "shirt_blue_man_light_worn", "trousers_brown_man_light_worn", "hat_brown_man_light_worn"],
    // She cooks.
    &["shoes_socks_woman_heavy_kept", "dress_green_woman_heavy_kept"],
    // He repairs what still drives.
    &["boots_black_man_middle_worn", "undershirt_white_man_middle_worn", "overall_denim_man_middle_worn", "goggles_man_middle_worn"],
    // She builds, and has her tools with her.
    &["boots_brown_woman_middle_worn", "shirt_ochre_woman_middle_worn", "jeans_dark_woman_middle_worn", "pouches_woman_middle_worn"],
    // He keeps his things in order, though he only sits.
    &["shoes_brown_man_heavy_kept", "shirt_cream_man_heavy_kept", "trousers_grey_man_heavy_kept", "cap_grey_man_heavy_kept"],
    // She came on the road.
    &["boots_black_woman_light_worn", "jeans_black_woman_light_worn", "jacket_brown_woman_light_worn", "scarf_red_woman_light_worn"],
    // He carries and digs.
    &["boots_brown_man_middle_ruined", "shirt_tan_man_middle_ruined", "trousers_olive_man_middle_ruined", "gloves_tan_man_middle_worn"],
    // The dress of better years, and a scarf for the wind.
    &["shoes_socks_woman_light_worn", "dress_plum_woman_light_worn", "scarf_grey_woman_light_kept"],
    // He owns what there is to own here.
    &["boots_black_man_heavy_kept", "jeans_dark_man_heavy_kept", "coat_dust_man_heavy_worn", "hat_grey_man_heavy_kept"],
    // The overall is her brother's.
    &["shoes_brown_woman_middle_worn", "undershirt_rust_woman_middle_worn", "overall_canvas_woman_middle_worn"],
    // He sleeps in the open.
    &["boots_brown_man_light_ruined", "jeans_blue_man_light_ruined", "jacket_black_man_light_ruined", "scarf_grey_man_light_ruined"],
    // She walks to the station each morning.
    &["boots_brown_woman_heavy_worn", "shirt_sage_woman_heavy_worn", "trousers_sand_woman_heavy_worn", "cap_blue_woman_heavy_worn"],
];

/// A garment that somebody has: what it is, for whom it was cut, and how old it is.
#[derive(Clone, Copy)]
pub(super) struct Cut {
    pub(super) garment: &'static Garment,
    pub(super) female: bool,
    /// The number in [`WEIGHTS`].
    pub(super) weight: usize,
    pub(super) state: State,
}

/// Every garment in every colour.
static ALL: [Garment; GARMENTS.len()] = GARMENTS;

impl Cut {
    /// Reads `shirt_blue_man_light_worn`.
    pub(super) fn named(name: &str) -> Option<Self> {
        let mut words = name.rsplitn(4, '_');
        let [state, weight, sex, word] = [(); 4].map(|()| words.next());
        Some(Self {
            garment: ALL.iter().find(|garment| Some(garment.word) == word)?,
            female: match sex? {
                "man" => false,
                "woman" => true,
                _ => return None,
            },
            weight: WEIGHTS.iter().position(|(name, _)| Some(*name) == weight)?,
            state: State::ALL
                .into_iter()
                .find(|one| Some(one.word()) == state)?,
        })
    }

    /// The name of the piece, without its state.
    pub(super) fn piece(&self) -> String {
        let sex = if self.female { "woman" } else { "man" };
        format!("{}_{sex}_{}", self.garment.word, WEIGHTS[self.weight].0)
    }
}

/// All that these clothes hide together.
#[must_use]
pub fn hidden(wears: &[&str]) -> Hides {
    let deeper = |a: Option<f32>, b: Option<f32>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        _ => a.or(b),
    };
    wears
        .iter()
        .filter_map(|name| Cut::named(name))
        .fold(NOTHING, |all, cut| {
            let one = cut.garment.hides;
            Hides {
                arms: all.arms.max(one.arms),
                trunk: deeper(all.trunk, one.trunk),
                legs: deeper(all.legs, one.legs),
                feet: all.feet.max(one.feet),
                hands: all.hands || one.hands,
            }
        })
}

/// Whether one of these clothes is on the head, so that hair has to lie below it.
#[must_use]
pub fn under_a_hat(wears: &[&str]) -> bool {
    wears
        .iter()
        .filter_map(|name| Cut::named(name))
        .any(|cut| cut.garment.covers.has(Covers::HAT))
}
