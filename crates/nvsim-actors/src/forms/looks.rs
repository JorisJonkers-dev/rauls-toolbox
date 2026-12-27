// SPDX-License-Identifier: GPL-3.0-only

//! How a person and a creature look, as the plugins say it.
//!
//! - [`PersonLook`] is who they are: sex, race, face, hair, eyes, what else is on the head, and how tall they are.
//! - [`RaceLook`] has the files of a body and a head for each sex. [`HairLook`], [`EyesLook`] and [`HeadPartLook`] have
//!   those of one hair, one colour of eyes and one beard or the like.
//! - [`Garment`] is something to wear. [`worn`] says which of the things that somebody has are on them.
//! - [`Look::of`] joins the record of a person with those of their templates, and [`Look::things`] is what they start with.
//! - [`CreatureLook`] is what a creature consists of, with what comes from its templates.
//!
//! Every path here counts from the folder of the game. The claims are those of `specs/actors/looks-of-a-person.md`, and for
//! creatures those of `specs/actors/looks-of-a-creature.md`.

#[path = "looks/clothes.rs"]
mod clothes;
#[path = "looks/creature.rs"]
mod creature;
#[path = "looks/face.rs"]
mod face;
#[path = "looks/parts.rs"]
mod parts;
#[path = "looks/person.rs"]
mod person;
#[path = "looks/race.rs"]
mod race;
#[path = "looks/read.rs"]
mod read;
#[path = "looks/whole.rs"]
mod whole;
#[path = "looks/worn.rs"]
mod worn;

use nvsim_core::FormKinds;

pub use clothes::{Garment, Slots};
pub use creature::CreatureLook;
pub use face::Face;
pub use parts::{EyesLook, HairLook, HeadPartLook, OtherTexture, TextureSet};
pub use person::PersonLook;
pub use race::{HeadSlot, PartFiles, RaceLook, RaceParts};
pub use whole::Look;
pub use worn::worn;

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<PersonLook>();
    kinds.add::<RaceLook>();
    kinds.add::<HairLook>();
    kinds.add::<EyesLook>();
    kinds.add::<HeadPartLook>();
    kinds.add::<TextureSet>();
    clothes::register(kinds);
    creature::register(kinds);
    whole::register(kinds);
}

#[cfg(test)]
#[path = "looks/tests.rs"]
mod tests;
