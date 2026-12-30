// SPDX-License-Identifier: GPL-3.0-only

//! The kit of people: twelve of them, each with a face, hair, skin, a skeleton and a way to stand.
//!
//! The shape of a human comes from the base mesh and the targets of `MakeHuman`, which are free under CC0 1.0
//! (`notices/makehuman/`). Nothing of them is in this repository: [`fetch`] brings the files of `source.toml` into a folder
//! that git ignores, when somebody asks for it. Without them the kit makes [round stand-ins](stand_in) and says so with
//! [`stands_in`]. All else is made here by code: the bones and what they move, the cuts of the body, the picture of the
//! skin, eyes, hair, beards, stances, steps, and the files and records that name all of it.
//!
//! - [`source`] and [`mesh`] read the model, [`stand_in`] makes one up;
//! - [`shapes`] says what the 50 and 30 numbers of a face move, [`skin`] what those of its colour do;
//! - [`body`], [`bones`], [`eyes`] and [`hair`] make the parts, and [`cast`] ties them together;
//! - [`folk`] has the twelve, [`pose`] how they stand and walk;
//! - [`files`], [`nif`] and [`records`] write it all down.

#![allow(
    clippy::must_use_candidate,
    clippy::similar_names,
    clippy::many_single_char_names,
    reason = "numbers of shapes, whose usual names are one letter, in functions that only work something out"
)]

mod body;
pub(super) mod bones;
pub(super) mod cast;
mod eyes;
mod files;
pub(super) mod folk;
mod hair;
pub(super) mod maths;
mod mesh;
mod nif;
pub(super) mod pose;
mod records;
mod shapes;
pub(super) mod sheet;
mod skin;
pub(super) mod source;
mod stand_in;
mod strands;
pub(super) mod thin;

#[cfg(test)]
mod tests;

use std::io;
use std::sync::OnceLock;

use nvbase_fetch::Fetcher;
use nvbase_jobs::CancelToken;

use crate::kit::{Bodies, Body, Budget, Kit, Map, Piece, Space, Town, With};
use body::{Cut, Who};
use cast::Cast;
use folk::FOLK;

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &People
}

/// Brings the files of `MakeHuman` that are not there yet, and says how many came. Nothing else in this crate reaches the net.
///
/// # Errors
/// When a file does not come, or is not the one of the list.
pub fn fetch(with: &dyn Fetcher, cancel: &CancelToken) -> Result<usize, String> {
    source::fetch(&source::folder(), with, cancel)
}

/// The people are worked out once for each run of a program.
static CAST: OnceLock<Cast> = OnceLock::new();

/// From here on the people are made from the model that somebody fetched. Without this call they are stand-ins, so that every
/// test says the same on every machine; `tests.rs` has one for the model itself, which runs when somebody asks for it.
///
/// # Errors
/// When the model is not there or is another one, or when the people have been worked out already. They are stand-ins then.
pub fn take_the_model() -> io::Result<()> {
    let cast = Cast::new(source::read(&source::folder())?);
    CAST.set(cast)
        .map_err(|_| io::Error::other("the people are there already"))
}

pub(super) fn cast() -> &'static Cast {
    CAST.get_or_init(|| Cast::new(stand_in::person()))
}

struct People;

impl Kit for People {
    fn name(&self) -> &'static str {
        "people"
    }

    fn ids(&self) -> u32 {
        records::IDS
    }

    /// None: a person is painted on its own sheets, which no [`Surface`](crate::kit::Surface) has, so all of it is in
    /// [`Kit::files`].
    fn pieces(&self, _with: &With) -> Vec<Piece> {
        Vec::new()
    }

    fn place(&self, map: &Map, town: &mut Town) {
        for record in records::all() {
            town.record(record);
        }
        for who in &FOLK {
            town.person(who.person(), who.at.on(map), Space::Open);
        }
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 200_000,
            drawn: 60,
            texture_mib: 110,
        }
    }

    /// They are kept: a town asks for them twice, to look for problems and to write them, and the people do not change.
    fn files(&self) -> Vec<(String, Vec<u8>)> {
        static KEPT: OnceLock<Vec<(String, Vec<u8>)>> = OnceLock::new();
        KEPT.get_or_init(|| files::all(cast())).clone()
    }

    fn bodies(&self) -> Option<&dyn Bodies> {
        Some(self)
    }
}

impl Bodies for People {
    fn body(&self, female: bool, weight: f32) -> Body {
        Of(cast()).body(female, weight)
    }
}

/// The bodies of a cast.
pub(super) struct Of<'a>(pub(super) &'a Cast);

impl Bodies for Of<'_> {
    fn body(&self, female: bool, weight: f32) -> Body {
        let cast = self.0;
        let human = &cast.bodies[usize::from(female)];
        let human = human.with_weight(&cast.source, weight.clamp(0.0, 1.0));
        // The whole skin in one: clothes lie over the wrists and up to the neck.
        let faces: Vec<_> = [Cut::Body, Cut::Head, Cut::LeftHand, Cut::RightHand]
            .iter()
            .filter_map(|cut| human.cuts.get(cut))
            .flatten()
            .copied()
            .collect();
        Body {
            surface: human.faces(&cast.source, &faces, |uv| uv).0,
            bones: bones::as_kit(&human.joints),
        }
    }
}

/// Who a body of the middle weight is made for.
const fn plain(female: bool) -> Who {
    Who {
        female,
        old: 0.0,
        weight: 0.5,
    }
}
