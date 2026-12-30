// SPDX-License-Identifier: GPL-3.0-only

//! What becomes of the kits: a [`Town`] that holds what they put, a [check](problems) of all of it, stand-in
//! [bodies](Tubes), the tools of [`Part`](crate::kit::Part) that make triangles, and the [files] of the town: a plugin, an
//! archive and the views.

mod folder;
mod ground;
mod model;
mod pictures;
mod records;
mod shape;
mod town;
mod tubes;
mod units;
mod views;
mod weather;

pub use folder::{Options, Written, files, write};
pub use shape::Turn;
pub use town::{Placed, Put, Space, Town, problems};
pub use tubes::Tubes;

/// The test of one kit, or of one part of it, which the build writes for every kit it finds: what is
/// [wrong](problems) with it, and what the kit itself asks of each of its pieces. The bodies are the ones that
/// [`files`] would give the kits, so that the clothes are cut for the bodies the town writes them for.
#[cfg(test)]
pub(crate) fn sound_kit(name: &str, number: usize, parts: usize) {
    use crate::kit::{Kit, With};

    let all = crate::kits::all();
    let (_, kit) = all
        .iter()
        .find(|(folder, _)| *folder == name)
        .expect("the build found the kit");
    assert_eq!(kit.name(), name, "a kit is called like its folder");
    let one = (parts > 1).then(|| {
        kit.part(number, parts)
            .expect("the kit is divided into parts")
    });
    let kits: Vec<&dyn Kit> = match &one {
        Some(one) => vec![&**one],
        None => vec![*kit],
    };
    let with = With {
        seed: 1,
        bodies: all
            .iter()
            .find_map(|(_, kit)| kit.bodies())
            .unwrap_or(&Tubes),
    };
    let made = town::made(&kits, &with);
    let mut found = made.wrong;
    found.extend(town::wrong_among_all(name, &made.pieces));
    for (_, piece) in &made.pieces {
        found.extend(kit.sound_piece(piece));
    }
    assert!(found.is_empty(), "{found:#?}");
}
