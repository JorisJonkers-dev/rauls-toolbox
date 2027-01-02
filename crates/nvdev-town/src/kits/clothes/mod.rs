// SPDX-License-Identifier: GPL-3.0-only
//! The kit of clothes: sixteen garments that a small tailor cuts for a body, sews, and hangs on it until they lie still. The
//! cloth falls by its own weight, so its folds are where a body makes them.
//!
//! Clothes lie in layers. Each outfit is put on from the skin outwards, and each garment knows what is below it. A garment is
//! made for each sex and for three weights of a body, takes the weights of its bones from the skin below, and so moves with it.
mod cloth;
mod crease;
mod feet;
mod field;
mod form;
mod garments;
mod hats;
mod icon;
mod legs;
mod math;
mod mesh;
pub(super) mod outfits;
mod over;
pub(super) mod records;
mod sewn;
mod shell;
#[cfg(test)]
mod tests;
mod things;
mod top;
mod wear;
mod worn;
use super::people::{self, sheet, thin::thin};
#[cfg(test)]
use crate::kit::Covers;
use crate::kit::{Bodies, Budget, Kind, Kit, Map, Name, Piece, Surface, Town, With};
use form::Form;
use garments::Dress;
use nvbase_digest::Sha256;
use outfits::{Cut, OUTFITS, WEIGHTS};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use worn::Worn;
/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Clothes
}
struct Clothes;
impl Kit for Clothes {
    fn name(&self) -> &'static str {
        "clothes"
    }
    fn ids(&self) -> u32 {
        records::IDS
    }
    fn pieces(&self, with: &With) -> Vec<Piece> {
        wardrobe(with.bodies).to_vec()
    }
    /// Nothing stands anywhere: the people have it, and their records name the records of the clothes.
    fn place(&self, _map: &Map, town: &mut Town) {
        for record in records::all() {
            town.record(record);
        }
    }
    /// The pictures for the list of things. They are kept, because a town asks for them twice.
    fn files(&self) -> Vec<(String, Vec<u8>)> {
        static KEPT: OnceLock<Vec<(String, Vec<u8>)>> = OnceLock::new();
        KEPT.get_or_init(pictures).clone()
    }
    fn budget(&self) -> Budget {
        Budget {
            triangles: 80_000,
            drawn: 60,
            texture_mib: 110,
        }
    }
    /// The kit is divided for its tests: hanging cloth takes long, so no test makes all of it at once.
    fn part(&self, number: usize, parts: usize) -> Option<Box<dyn Kit>> {
        Some(Box::new(Part::new(number, parts)))
    }
    /// Its front faces to the outside, or the engine would light its other side, and it has no more triangles than its
    /// garment may have. Into a ring, such as a belt, one looks from above.
    #[cfg(test)]
    fn sound_piece(&self, piece: &Piece) -> Vec<String> {
        let name = piece.name.piece.clone() + "_" + piece.name.state.word();
        let cut = Cut::named(&name).expect("a piece is a cut");
        let rings = Covers::NECKLACE.and(Covers::HEADBAND).and(Covers::BACK);
        let most_inside = if cut.garment.covers.meets(rings) {
            0.5
        } else {
            0.3
        };
        let inside = icon::inside(piece);
        let mut found = Vec::new();
        if inside >= most_inside {
            found.push(format!("{name}: {inside} of what one sees is its inside"));
        }
        let most = cut.garment.most;
        if piece.triangles() > most + most / 50 + 40 {
            found.push(format!("{name}: {} and not {most}", piece.triangles()));
        }
        found
    }
}
/// A picture of each garment for the list of things, drawn from its model.
fn pictures() -> Vec<(String, Vec<u8>)> {
    let bodies = people::kit().bodies().expect("the people have bodies");
    pictures_of(&wardrobe(bodies))
}

/// The pictures of these pieces for the list of things, each drawn from its model.
fn pictures_of(all: &[Piece]) -> Vec<(String, Vec<u8>)> {
    let named = |name: &str| {
        all.iter()
            .find(|piece| piece.name.file().ends_with(&format!(r"\{name}.nif")))
    };
    let drawn: Vec<_> = records::all_names()
        .into_iter()
        .filter_map(|name| {
            let path = format!(r"textures\{}", records::picture(name));
            named(name).map(|piece| (path, piece))
        })
        .collect();
    // Each picture has a painter of its own. All of them work at the same time, as the tailors do.
    std::thread::scope(|scope| {
        let painted: Vec<_> = drawn
            .iter()
            .map(|(path, piece)| {
                scope.spawn(move || (path.clone(), sheet::file(&icon::picture(piece), true)))
            })
            .collect();
        painted
            .into_iter()
            .map(|one| one.join().expect("a picture is drawn"))
            .collect()
    })
}

/// All clothes for these bodies: what the twelve wear, and the same for the other sex. A town asks for them several times, and to
/// hang cloth takes long, so they are kept.
fn wardrobe(bodies: &dyn Bodies) -> Arc<Vec<Piece>> {
    static KEPT: Mutex<BTreeMap<String, Arc<Vec<Piece>>>> = Mutex::new(BTreeMap::new());
    let points = bodies.body(false, 0.5).surface.at;
    let bytes: Vec<u8> = points
        .as_flattened()
        .iter()
        .flat_map(|n| n.to_le_bytes())
        .collect();
    let whose = Sha256::of(&bytes).to_string();
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let all = kept.entry(whose).or_insert_with(|| {
        let numbers = 0..OUTFITS.len();
        let all: Vec<_> = [false, true]
            .into_iter()
            .flat_map(|other| numbers.clone().map(move |number| cuts(number, other)))
            .collect();
        Arc::new(dressed(bodies, &all))
    });
    Arc::clone(all)
}

/// One part of the kit, for a test that is too slow with all of it. The parts together make what the kit makes. A part
/// is made once, for the bodies it is first asked with, which are the bodies of the people, as they are in the town.
struct Part {
    /// Which part, from 0.
    number: usize,
    /// Into how many parts the kit is divided.
    parts: usize,
    /// Its pieces, made once.
    made: OnceLock<Vec<Piece>>,
}

impl Part {
    /// The `number` of `parts` of the kit.
    fn new(number: usize, parts: usize) -> Self {
        assert!(number < parts, "a part is below the number of parts");
        Self {
            number,
            parts,
            made: OnceLock::new(),
        }
    }

    /// The outfits of this part, sorted by the body they are cut for, so that a part measures few bodies.
    fn outfits(&self) -> Vec<Vec<Cut>> {
        let numbers = 0..OUTFITS.len();
        let mut all: Vec<_> = [false, true]
            .into_iter()
            .flat_map(|other| numbers.clone().map(move |number| cuts(number, other)))
            .collect();
        all.sort_by_key(|outfit| outfit.first().map(|cut| (cut.female, cut.weight)));
        let len = all.len();
        let first = self.number * len / self.parts;
        let end = (self.number + 1) * len / self.parts;
        all[first..end].to_vec()
    }

    /// Its pieces, made once.
    fn pieces_of(&self, bodies: &dyn Bodies) -> &[Piece] {
        self.made.get_or_init(|| dressed(bodies, &self.outfits()))
    }
}

impl Kit for Part {
    fn name(&self) -> &'static str {
        "clothes"
    }
    fn ids(&self) -> u32 {
        records::IDS
    }
    fn pieces(&self, with: &With) -> Vec<Piece> {
        self.pieces_of(with.bodies).to_vec()
    }
    /// Nothing stands anywhere: the people have it, and their records name the records of the clothes.
    fn place(&self, map: &Map, town: &mut Town) {
        kit().place(map, town);
    }
    /// The pictures of its own garments for the list of things.
    fn files(&self) -> Vec<(String, Vec<u8>)> {
        let bodies = people::kit().bodies().expect("the people have bodies");
        pictures_of(self.pieces_of(bodies))
    }
    /// The bodies of the people, that its clothes are cut for, as in the town.
    fn bodies(&self) -> Option<&dyn Bodies> {
        people::kit().bodies()
    }
    fn budget(&self) -> Budget {
        kit().budget()
    }
}

/// The garments of some of the outfits, each once.
#[cfg(test)]
fn outfits_of(bodies: &dyn Bodies, numbers: &[usize]) -> Vec<Piece> {
    dressed(
        bodies,
        &numbers
            .iter()
            .map(|number| cuts(*number, false))
            .collect::<Vec<_>>(),
    )
}
/// What one of the twelve wears, or the same for the other sex.
fn cuts(number: usize, other: bool) -> Vec<Cut> {
    let all = OUTFITS[number].iter().filter_map(|name| Cut::named(name));
    all.map(|cut| Cut {
        female: cut.female != other,
        ..cut
    })
    .collect()
}
fn dressed(bodies: &dyn Bodies, outfits: &[Vec<Cut>]) -> Vec<Piece> {
    let whose = |outfit: &[Cut]| outfit.first().map(|cut| (cut.female, cut.weight));
    let all: BTreeSet<(bool, usize)> = outfits.iter().filter_map(|outfit| whose(outfit)).collect();
    // Each body is measured once, and then every outfit has a tailor of its own. All of them work at the same time.
    let forms: BTreeMap<(bool, usize), Form> = std::thread::scope(|scope| {
        let measured: Vec<_> = all
            .into_iter()
            .map(|(female, weight)| {
                scope.spawn(move || {
                    (
                        (female, weight),
                        Form::new(bodies.body(female, WEIGHTS[weight].1)),
                    )
                })
            })
            .collect();
        measured
            .into_iter()
            .map(|one| one.join().expect("a body is measured"))
            .collect()
    });
    let made: Vec<Vec<Piece>> = std::thread::scope(|scope| {
        let tailors: Vec<_> = outfits
            .iter()
            .filter_map(|outfit| Some((forms.get(&whose(outfit)?)?, outfit)))
            .map(|(form, outfit)| scope.spawn(move || tailor(form, outfit)))
            .collect();
        tailors
            .into_iter()
            .map(|one| one.join().expect("a tailor works"))
            .collect()
    });
    let mut known = BTreeSet::new();
    made.into_iter()
        .flatten()
        .filter(|piece| known.insert(piece.name.clone()))
        .collect()
}
/// Dresses a body in an outfit, from the skin outwards.
fn tailor(form: &Form, outfit: &[Cut]) -> Vec<Piece> {
    let mut all = Vec::new();
    let mut worn = Worn::nothing();
    for cut in outfit {
        let dress = Dress {
            form,
            worn: &worn,
            state: cut.state,
        };
        let mut sheets = (cut.garment.make)(&dress);
        // A shoe is no cloth that a coat would have to go around.
        for sheet in &sheets {
            worn.add(form, &sheet.mesh);
        }
        let mut piece = Piece::new(Name::new("clothes", &cut.piece(), cut.state));
        piece.kind = Kind::Worn {
            covers: cut.garment.covers,
            layer: cut.garment.layer,
        };
        let triangles: usize = sheets.iter().map(|sheet| sheet.mesh.triangles.len()).sum();
        for (number, sheet) in sheets.iter_mut().enumerate() {
            let seed = u32::try_from(number).unwrap_or(0) * 7 + 11;
            wear::wear(&mut sheet.mesh, form, cut.state, seed);
            let mut surface = Surface::new(sheet.kind, cut.state).colour(
                if sheet.kind == crate::kit::Material::Steel {
                    sheet.colour
                } else {
                    wear::washed(sheet.colour)
                },
            );
            // Cloth that is worn through in many places hangs on nobody.
            surface.wear = surface.wear.min(0.55);
            if sheet.mesh.triangles.is_empty() {
                continue;
            }
            let worth = sheet.mesh.worth();
            let part = std::mem::take(&mut sheet.mesh).part(surface, form);
            let share = part.triangles.len() * cut.garment.most / triangles.max(1);
            piece.near.push(thin(&part, share, |point| worth[point]).0);
        }
        all.push(piece);
    }
    all
}
