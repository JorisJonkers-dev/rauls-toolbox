// SPDX-License-Identifier: GPL-3.0-only

//! What a model does by itself.

use nvdata_nif::NifFile;
use nvdata_nif::model::ModelError;
use nvdata_nif::motion::{Motion, Sequence};
use nvdata_nif::particles::Particles;

/// The sequences that play without anybody asking for one, the first of them that a file has. `[hypothesis]` of claim C49 of
/// `specs/nif/particles.md`.
const BY_ITSELF: [&str; 2] = ["Idle", "SpecialIdle"];

/// The particles of a model file as they are while nobody plays another animation with it: most of the systems in the games have no
/// births of their own, but in a sequence of their file.
///
/// # Errors
/// As [`Particles::read`]. A file whose sequences do not read has its particles without them.
pub fn idle(bytes: &[u8]) -> Result<Particles, ModelError> {
    let file = NifFile::read_ignoring_trailing_bytes(bytes)?;
    let mut particles = Particles::of(&file)?;
    if !particles.systems.is_empty() {
        let motion = Motion::of(&file).unwrap_or_default();
        if let Some(sequence) = by_itself(&motion.sequences) {
            particles.play(sequence);
        }
    }
    Ok(particles)
}

fn by_itself(sequences: &[Sequence]) -> Option<&Sequence> {
    BY_ITSELF.iter().find_map(|name| {
        let mut all = sequences.iter();
        all.find(|sequence| sequence.name.eq_ignore_ascii_case(name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_plays_its_idle_sequence_and_no_other_one() {
        let sequences = |names: &[&str]| -> Vec<Sequence> {
            let one = |name: &&str| Sequence {
                name: (*name).to_owned(),
                ..Sequence::default()
            };
            names.iter().map(one).collect()
        };
        for (names, expected) in [
            (&["Forward", "SpecialIdle", "idle"][..], Some("idle")),
            (&["Forward", "SpecialIdle"], Some("SpecialIdle")),
            (&["Forward", "Backward", "SpecialIdle_Hit"], None),
            (&[], None),
        ] {
            let all = sequences(names);
            let found = by_itself(&all).map(|sequence| &*sequence.name);
            assert_eq!(found, expected, "{names:?}");
        }
    }
}
