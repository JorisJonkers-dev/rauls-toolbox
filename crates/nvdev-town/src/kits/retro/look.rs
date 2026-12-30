// SPDX-License-Identifier: GPL-3.0-only

//! What the kit is made of. Every different surface is a picture of its own in the memory of the card, so these are asked for in
//! the same words as those of the road stop and of the city, and a tint makes the colours of the paint.

use crate::form::Tint;
use crate::kit::{Kind, Lamp, Material, State, Surface};

pub(super) const CREAM: Tint = [255, 250, 236];
pub(super) const CORAL: Tint = [214, 88, 62];
pub(super) const RED: Tint = [190, 52, 42];
pub(super) const BLUE: Tint = [74, 112, 150];
pub(super) const TEAL: Tint = [96, 168, 160];
pub(super) const DARK: Tint = [62, 58, 54];
pub(super) const BLACK: Tint = [34, 33, 33];

/// The light of what still burns, as a screen has it.
pub(super) const WARM: [u8; 3] = [255, 208, 142];
pub(super) const SEA: [u8; 3] = [84, 232, 214];
pub(super) const ROSE: [u8; 3] = [255, 84, 66];

/// Enamel and paint on steel.
pub(super) const fn enamel(state: State) -> Surface {
    let wear = match state {
        // The rust of what is broken is where the water runs, and the kit lays it there: as a picture it would be spots.
        State::Kept | State::Worn | State::Broken => 0.05,
        State::Ruined => 0.3,
    };
    Surface {
        wear,
        ..Surface::new(Material::PaintedMetal, state).colour([222, 215, 194])
    }
}

/// Steel that does not rust, brushed along. One picture serves all states.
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

pub(super) const fn concrete() -> Surface {
    Surface::new(Material::Concrete, State::Worn)
}

pub(super) const fn rubber() -> Surface {
    Surface::new(Material::Rubber, State::Worn)
}

pub(super) const fn glass(state: State) -> Surface {
    match state {
        State::Kept | State::Worn => Surface::new(Material::Glass, State::Kept),
        State::Broken | State::Ruined => Surface::new(Material::Glass, State::Worn),
    }
}

/// The cloth of seats and awnings.
pub(super) const fn cloth() -> Surface {
    Surface::new(Material::Canvas, State::Worn).colour([190, 170, 134])
}

/// The paper of a poster under its varnish: the enamel serves for it, since a picture of its own would show nothing more.
pub(super) const fn paper() -> Surface {
    enamel(State::Kept)
}

/// Sand that the wind left.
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

/// How a lamp is in a state: it burns, it flickers, or it is dead.
pub(super) fn lamp(state: State, colour: [u8; 3], radius: f32) -> Kind {
    Kind::Lamp(Lamp {
        colour,
        radius,
        flickers: state == State::Worn,
        burns: state < State::Broken,
    })
}
