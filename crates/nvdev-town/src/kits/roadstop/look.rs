// SPDX-License-Identifier: GPL-3.0-only

//! What the road stop is made of. Every different surface is a picture of its own in the memory of the card, so there are
//! few, and small things take their colour as a tint of one of them.

use super::form::Tint;
use crate::kit::{Material, State, Surface};

/// Tints for the cream enamel, which is the lightest paint here.
pub(super) const CREAM: Tint = [255, 252, 240];
pub(super) const RED: Tint = [196, 62, 48];
pub(super) const GREEN: Tint = [62, 104, 82];
pub(super) const AMBER: Tint = [232, 164, 70];
/// What is in the shade behind something.
pub(super) const DARK: Tint = [58, 54, 50];
pub(super) const BLACK: Tint = [34, 33, 33];

/// The light of the tubes, as a screen has it.
pub(super) const ROSE: [u8; 3] = [255, 84, 66];
/// What the tubes high on a pole send to the ground: less than what one sees of them.
pub(super) const EMBER: [u8; 3] = [150, 50, 39];
pub(super) const SEA: [u8; 3] = [84, 232, 214];
pub(super) const WARM: [u8; 3] = [255, 214, 150];

/// Stainless steel that is brushed along.
pub(super) const fn steel(state: State) -> Surface {
    // It does not rust as other steel does.
    let surface = Surface::new(Material::Steel, state).colour([150, 153, 152]);
    let wear = match state {
        State::Ruined => 0.75,
        _ => 0.3,
    };
    Surface { wear, ..surface }
}

/// Cream enamel or paint on steel. Tints make the other colours of small things of it.
pub(super) const fn enamel(state: State) -> Surface {
    // The rust of this material lies in flecks all over it. A white wall rusts from its edges, which `dirt` draws.
    let wear = match state {
        State::Kept | State::Worn => 0.05,
        State::Broken => 0.3,
        State::Ruined => 0.6,
    };
    Surface {
        wear,
        ..Surface::new(Material::PaintedMetal, state).colour([222, 215, 194])
    }
}

/// How far paint is gone. What is broken is as old as what is worn: `dirt` draws the rust at its edges, and the card holds
/// one picture less.
const fn paint(state: State) -> State {
    match state {
        State::Broken => State::Worn,
        state => state,
    }
}

/// The colour of the diner: a sea green that the sun has bleached.
pub(super) const fn teal(state: State) -> Surface {
    Surface::new(Material::PaintedMetal, paint(state))
        .colour([92, 158, 152])
        .seed(2)
}

/// The green of the filling station.
pub(super) const fn green(state: State) -> Surface {
    Surface::new(Material::PaintedMetal, state)
        .colour([44, 92, 70])
        .seed(3)
}

pub(super) const fn red(state: State) -> Surface {
    Surface::new(Material::PaintedMetal, paint(state))
        .colour([176, 46, 36])
        .seed(4)
}

/// What is nothing but rust.
pub(super) const fn rust() -> Surface {
    Surface::new(Material::Rust, State::Broken)
}

/// Steel that carries something, with zinc on it.
pub(super) const fn zinc(state: State) -> Surface {
    // Its picture is small, so much rust would show how often it is there.
    match state {
        State::Kept | State::Worn => Surface::new(Material::Galvanised, State::Worn),
        State::Broken | State::Ruined => Surface::new(Material::Galvanised, State::Broken),
    }
}

pub(super) const fn concrete(state: State) -> Surface {
    // It ages slowly, and one wall has one foot.
    match state {
        State::Ruined => Surface::new(Material::Concrete, State::Ruined),
        _ => Surface::new(Material::Concrete, State::Worn),
    }
}

pub(super) const fn glass(state: State) -> Surface {
    // Clean glass is dark by day. `panes` lays the dust on its lower edge.
    match state {
        State::Kept | State::Worn => Surface::new(Material::Glass, State::Kept),
        State::Broken | State::Ruined => Surface::new(Material::Glass, State::Worn),
    }
}

pub(super) const fn rubber() -> Surface {
    Surface::new(Material::Rubber, State::Worn)
}

/// A sheet that covers the edge of a table or a counter: paint that does not rust.
pub(super) const fn laminate() -> Surface {
    enamel(State::Kept)
}

/// Tar with gravel on a flat roof.
pub(super) const fn tar(state: State) -> Surface {
    Surface::new(Material::Asphalt, state)
}

/// The boards that somebody nailed up, and the timber of frames.
pub(super) const fn timber(state: State) -> Surface {
    Surface::new(Material::BareBoards, state)
}

/// A tube or a lamp that burns.
pub(super) const fn glow(colour: [u8; 3]) -> Surface {
    let surface = Surface::new(Material::PaintedMetal, State::Kept);
    Surface {
        wear: 0.0,
        ..surface.colour(colour).glows()
    }
}

/// Plaster on blocks, for walls that no visitor was meant to look at.
pub(super) const fn stucco(state: State) -> Surface {
    Surface::new(Material::Stucco, state).colour([206, 196, 174])
}

/// Paint with aluminium in it, as a water tower has.
pub(super) const fn silver(state: State) -> Surface {
    let surface = Surface::new(Material::PaintedMetal, state)
        .colour([176, 180, 176])
        .seed(5);
    // Its picture is a metre wide, so one fleck of rust would be on every metre of the tank. `dirt` draws the rust.
    let wear = match state {
        State::Kept | State::Worn => 0.05,
        State::Broken => 0.35,
        State::Ruined => 0.7,
    };
    Surface { wear, ..surface }
}
