// SPDX-License-Identifier: GPL-3.0-only

//! The letters of signs as strokes. They are drawn for this kit: upright, all strokes of one width, corners cut round.

use super::net::Flat;

/// A letter: how wide it is, and its strokes. It is 1 high, to the right is X and up is Y.
type Letter = (f32, &'static [&'static [Flat]]);

/// Half of a round line at the right side of a letter from the top to the foot.
const fn letter(of: char) -> Option<Letter> {
    Some(match of {
        ' ' => (0.30, &[]),
        'A' => (
            0.62,
            &[
                &[[0.0, 0.0], [0.31, 1.0], [0.62, 0.0]],
                &[[0.11, 0.32], [0.51, 0.32]],
            ],
        ),
        'C' => (
            0.52,
            &[&[
                [0.52, 0.76],
                [0.47, 0.92],
                [0.34, 1.0],
                [0.18, 1.0],
                [0.05, 0.92],
                [0.0, 0.76],
                [0.0, 0.24],
                [0.05, 0.08],
                [0.18, 0.0],
                [0.34, 0.0],
                [0.47, 0.08],
                [0.52, 0.24],
            ]],
        ),
        'D' => (
            0.52,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[
                    [0.0, 1.0],
                    [0.28, 1.0],
                    [0.45, 0.92],
                    [0.52, 0.76],
                    [0.52, 0.24],
                    [0.45, 0.08],
                    [0.28, 0.0],
                    [0.0, 0.0],
                ],
            ],
        ),
        'E' => (
            0.46,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[[0.0, 1.0], [0.46, 1.0]],
                &[[0.0, 0.51], [0.38, 0.51]],
                &[[0.0, 0.0], [0.46, 0.0]],
            ],
        ),
        'I' => (0.0, &[&[[0.0, 0.0], [0.0, 1.0]]]),
        'L' => (
            0.44,
            &[&[[0.0, 1.0], [0.0, 0.0]], &[[0.0, 0.0], [0.44, 0.0]]],
        ),
        'M' => (
            0.66,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[[0.02, 0.97], [0.33, 0.25], [0.64, 0.97]],
                &[[0.66, 1.0], [0.66, 0.0]],
            ],
        ),
        'N' => (
            0.54,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[[0.02, 0.97], [0.52, 0.03]],
                &[[0.54, 0.0], [0.54, 1.0]],
            ],
        ),
        'O' => (
            0.54,
            &[&[
                [0.27, 1.0],
                [0.18, 1.0],
                [0.05, 0.92],
                [0.0, 0.76],
                [0.0, 0.24],
                [0.05, 0.08],
                [0.18, 0.0],
                [0.36, 0.0],
                [0.49, 0.08],
                [0.54, 0.24],
                [0.54, 0.76],
                [0.49, 0.92],
                [0.36, 1.0],
                [0.26, 1.0],
            ]],
        ),
        'P' => (
            0.50,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[
                    [0.0, 1.0],
                    [0.34, 1.0],
                    [0.46, 0.93],
                    [0.50, 0.82],
                    [0.50, 0.64],
                    [0.46, 0.53],
                    [0.34, 0.46],
                    [0.0, 0.46],
                ],
            ],
        ),
        'R' => (
            0.52,
            &[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[
                    [0.0, 1.0],
                    [0.34, 1.0],
                    [0.46, 0.93],
                    [0.50, 0.82],
                    [0.50, 0.67],
                    [0.46, 0.56],
                    [0.34, 0.49],
                    [0.0, 0.49],
                ],
                &[[0.27, 0.49], [0.52, 0.0]],
            ],
        ),
        'T' => (
            0.50,
            &[&[[0.0, 1.0], [0.50, 1.0]], &[[0.25, 1.0], [0.25, 0.0]]],
        ),
        'U' => (
            0.52,
            &[&[
                [0.0, 1.0],
                [0.0, 0.24],
                [0.05, 0.08],
                [0.18, 0.0],
                [0.34, 0.0],
                [0.47, 0.08],
                [0.52, 0.24],
                [0.52, 1.0],
            ]],
        ),
        'Y' => (
            0.58,
            &[
                &[[0.0, 1.0], [0.29, 0.46], [0.58, 1.0]],
                &[[0.29, 0.48], [0.29, 0.0]],
            ],
        ),
        '3' | '5' | '7' | 'S' => return curved(of),
        _ => return None,
    })
}

const fn curved(of: char) -> Option<Letter> {
    Some(match of {
        'S' => (
            0.50,
            &[&[
                [0.49, 0.80],
                [0.45, 0.93],
                [0.33, 1.0],
                [0.17, 1.0],
                [0.05, 0.93],
                [0.0, 0.79],
                [0.03, 0.65],
                [0.13, 0.56],
                [0.36, 0.46],
                [0.47, 0.37],
                [0.50, 0.23],
                [0.45, 0.07],
                [0.33, 0.0],
                [0.17, 0.0],
                [0.05, 0.07],
                [0.01, 0.20],
            ]],
        ),
        '3' => (
            0.48,
            &[&[
                [0.01, 0.82],
                [0.06, 0.94],
                [0.17, 1.0],
                [0.31, 1.0],
                [0.43, 0.93],
                [0.46, 0.78],
                [0.43, 0.61],
                [0.30, 0.53],
                [0.44, 0.45],
                [0.48, 0.28],
                [0.44, 0.08],
                [0.31, 0.0],
                [0.16, 0.0],
                [0.05, 0.06],
                [0.0, 0.18],
            ]],
        ),
        '5' => (
            0.48,
            &[
                &[[0.45, 1.0], [0.05, 1.0]],
                &[
                    [0.05, 1.0],
                    [0.03, 0.55],
                    [0.15, 0.62],
                    [0.31, 0.62],
                    [0.44, 0.52],
                    [0.48, 0.34],
                    [0.44, 0.10],
                    [0.31, 0.0],
                    [0.16, 0.0],
                    [0.05, 0.06],
                    [0.0, 0.18],
                ],
            ],
        ),
        '7' => (
            0.46,
            &[
                &[[0.0, 1.0], [0.46, 1.0]],
                &[[0.45, 0.98], [0.26, 0.45], [0.18, 0.0]],
            ],
        ),
        _ => return None,
    })
}

/// How far two letters are from each other, for letters that are 1 high.
const GAP: f32 = 0.26;

/// How wide a line of text is when its letters are 1 high, without the width of the strokes.
pub(super) fn width(text: &str) -> f32 {
    let all = text.chars().filter_map(letter);
    let sum: f32 = all.map(|(wide, _)| wide + GAP).sum();
    (sum - GAP).max(0.0)
}

/// The strokes of a line of text. Its letters are so high, and its middle is at 0 to the right and its foot at 0.
pub(super) fn strokes(text: &str, high: f32) -> Vec<Vec<Flat>> {
    let mut right = -0.5 * width(text);
    let mut all = Vec::new();
    for (wide, strokes) in text.chars().filter_map(letter) {
        for stroke in strokes {
            let point = |[x, y]: &Flat| [(right + x) * high, y * high];
            all.push(stroke.iter().map(point).collect());
        }
        right += wide + GAP;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text that stands on a sign of the kit.
    #[test]
    fn every_letter_of_the_signs_is_there() {
        for text in super::super::signs::TEXTS {
            for one in text.chars() {
                assert!(letter(one).is_some(), "{one} of {text}");
            }
        }
    }

    #[test]
    fn a_text_is_centred_and_as_high_as_it_should_be() {
        let all: Vec<Flat> = strokes("STOP", 0.25).concat();
        let ends = |n: usize| {
            let each = all.iter().map(|at| at[n]);
            [each.clone().fold(9.0, f32::min), each.fold(-9.0, f32::max)]
        };
        let ([left, right], [foot, top]) = (ends(0), ends(1));
        assert!((left + right).abs() < 0.01, "{left} {right}");
        assert!(foot.abs() < 1e-6 && (top - 0.25).abs() < 1e-6);
    }
}
