// SPDX-License-Identifier: GPL-3.0-only

//! What the city is made of. Every different surface is a picture of its own in the memory of the card, so there are few, and
//! those that other kits have too are asked for in the same words.

use crate::form::Tint;
use crate::kit::{Material, State, Surface};

/// Tints for what is painted: one enamel has all of these colours.
pub(super) const CREAM: Tint = [255, 250, 236];
pub(super) const RED: Tint = [190, 62, 48];
pub(super) const GREEN: Tint = [78, 118, 98];
pub(super) const TEAL: Tint = [96, 160, 152];
pub(super) const AMBER: Tint = [230, 166, 74];
pub(super) const DARK: Tint = [62, 58, 54];
pub(super) const BLACK: Tint = [34, 33, 33];
/// Copper that turned green, and bronze below it.
pub(super) const VERDIGRIS: Tint = [128, 176, 156];
pub(super) const BRONZE: Tint = [132, 104, 66];

/// The light of tubes and of windows, as a screen has it.
pub(super) const ROSE: [u8; 3] = [255, 84, 66];
pub(super) const SEA: [u8; 3] = [84, 232, 214];
pub(super) const WARM: [u8; 3] = [255, 208, 142];

/// How far a wall is gone: broken walls are as old as worn ones and have holes, so two pictures are enough.
const fn two(state: State) -> State {
    match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    }
}

/// The red brick of 1910.
pub(super) const fn brick(state: State) -> Surface {
    Surface::new(Material::Brick, two(state)).colour([164, 98, 74])
}

/// The light brick of the hotel and of the flats.
pub(super) const fn buff(state: State) -> Surface {
    Surface::new(Material::Brick, two(state))
        .colour([178, 150, 112])
        .seed(2)
}

/// Stone that was cut: sills, cornices, the bank, and the tower.
pub(super) const fn stone() -> Surface {
    let surface = Surface::new(Material::Stucco, State::Worn)
        .colour([198, 188, 166])
        .seed(3);
    // The plaster would come off to the laths, and stone has none.
    Surface {
        wear: 0.3,
        ..surface
    }
}

/// Concrete with the marks of its boards.
pub(super) const fn concrete() -> Surface {
    Surface::new(Material::Concrete, State::Worn)
}

/// Enamel and paint on steel, as the road stop has it. A tint makes the colour.
pub(super) const fn enamel(state: State) -> Surface {
    let surface = Surface::new(Material::PaintedMetal, State::Kept).colour([222, 215, 194]);
    let wear = match state {
        State::Kept | State::Worn => 0.05,
        State::Broken | State::Ruined => 0.3,
    };
    Surface { wear, ..surface }
}

pub(super) const fn steel() -> Surface {
    let surface = Surface::new(Material::Steel, State::Worn).colour([150, 153, 152]);
    Surface {
        wear: 0.3,
        ..surface
    }
}

pub(super) const fn rust() -> Surface {
    Surface::new(Material::Rust, State::Broken)
}

pub(super) const fn glass() -> Surface {
    Surface::new(Material::Glass, State::Worn)
}

/// The walls and ceilings of the rooms behind the windows.
pub(super) const fn plaster() -> Surface {
    Surface::new(Material::Plaster, State::Broken)
}

pub(super) const fn boards() -> Surface {
    Surface::new(Material::BareBoards, State::Broken)
}

/// Curtains, shades and awnings: one cloth, and the tint has the colour.
pub(super) const fn cloth() -> Surface {
    Surface::new(Material::Canvas, State::Worn).colour([190, 170, 134])
}

pub(super) const fn tar() -> Surface {
    Surface::new(Material::Asphalt, State::Broken)
}

pub(super) const fn slabs(state: State) -> Surface {
    Surface::new(Material::Slabs, two(state))
}

/// What is between the bricks of a heap: mortar, plaster and dust.
pub(super) const fn rubble() -> Surface {
    Surface::new(Material::Gravel, State::Worn)
}

pub(super) const fn sand() -> Surface {
    Surface::new(Material::Sand, State::Worn)
}

/// Something that gives light.
pub(super) const fn glow(colour: [u8; 3]) -> Surface {
    let surface = Surface::new(Material::PaintedMetal, State::Kept);
    Surface {
        wear: 0.0,
        ..surface.colour(colour).glows()
    }
}
