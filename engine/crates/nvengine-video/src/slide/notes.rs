// SPDX-License-Identifier: GPL-3.0-only

//! The sound of a slide film without a sound file: tones that code makes.

use std::f32::consts::TAU;

use super::file::Note;

/// How many samples a second has.
pub const RATE: u32 = 44_100;

/// The overtones of a note, each with its number and how loud it is. They make it sound more like a string than like a test
/// tone.
const OVERTONES: [(f32, f32); 4] = [(1.0, 0.6), (2.0, 0.24), (3.0, 0.1), (4.0, 0.06)];

/// How much higher a note is on the right than on the left. So it comes from everywhere and not from the middle.
const WIDTH: f32 = 1.002;

/// The samples of these notes, `count` of them from this one on.
pub fn play(notes: &[Note], from: u64, count: usize) -> Vec<[f32; 2]> {
    let mut samples = vec![[0.0_f32; 2]; count];
    #[expect(
        clippy::cast_precision_loss,
        reason = "a film is no longer than an hour"
    )]
    let second = |sample: u64| sample as f64 / f64::from(RATE);
    let [begins, ends] = [from, from + count as u64].map(second);
    for note in notes {
        if f64::from(note.at) > ends || f64::from(note.at) + f64::from(note.lasts) < begins {
            continue;
        }
        for (sample, number) in samples.iter_mut().zip(from..) {
            // Counted from its own beginning, so that the number stays small and exact.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a note is no longer than ten minutes"
            )]
            let at = (second(number) - f64::from(note.at)) as f32;
            let loud = note.loud * swell(at, note.lasts);
            if loud > 0.0 {
                sample[0] += loud * tone(at * note.hertz);
                sample[1] += loud * tone(at * note.hertz * WIDTH);
            }
        }
    }
    for sample in &mut samples {
        // Many notes together stay below the loudest that there is, without a crack.
        *sample = sample.map(f32::tanh);
    }
    samples
}

/// The wave of a tone after so many turns.
fn tone(turns: f32) -> f32 {
    let waves = OVERTONES.map(|(number, loud)| loud * ((turns * number).fract() * TAU).sin());
    waves.iter().sum()
}

/// How loud a note is at a time after its beginning: it comes softly, stays, and goes for half of its time.
fn swell(at: f32, lasts: f32) -> f32 {
    let comes = (lasts / 4.0).min(0.6);
    let up = (at / comes).clamp(0.0, 1.0);
    let down = ((lasts - at) / (lasts / 2.0)).clamp(0.0, 1.0);
    let both = up * down;
    both * both * (3.0 - 2.0 * both)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_comes_softly_and_goes_and_pieces_fit_together() {
        let note = Note {
            at: 0.5,
            lasts: 1.0,
            hertz: 220.0,
            loud: 0.8,
        };
        let all = play(&[note], 0, 2 * RATE as usize);
        let loudest = |from: f32, to: f32| {
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let [from, to] = [from, to].map(|second| (second * 44_100.0) as usize);
            let samples = all[from..to].iter().map(|[left, _]| left.abs());
            samples.fold(0.0, f32::max)
        };
        assert!(loudest(0.0, 0.5) < f32::EPSILON && loudest(1.51, 2.0) < f32::EPSILON);
        assert!(loudest(0.5, 0.52) < 0.05 && loudest(1.45, 1.5) < 0.05);
        assert!(loudest(0.75, 1.0) > 0.3);
        let piece = play(&[note], 40_000, 1000);
        assert_eq!(piece, all[40_000..41_000]);
        // However many there are, nothing is louder than the loudest.
        let many = play(&[note; 50], 0, 2 * RATE as usize);
        assert!(many.iter().flatten().all(|side| side.abs() <= 1.0));
    }
}
