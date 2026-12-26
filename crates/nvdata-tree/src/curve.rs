// SPDX-License-Identifier: GPL-3.0-only
//! The curves that say how something changes along a branch. They stand in the file as text (C6).

use crate::section::{Section, Value};
use crate::{LARGEST, Result, TreeError};

const NAME: &str = "BezierSpline";

/// A curve with the numbers in front of it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curve {
    /// The value where the curve is lowest. A trunk has the same number twice where only one value is asked for.
    pub from: f32,
    /// The value where the curve is highest.
    pub to: f32,
    /// How far chance may move the value.
    pub variance: f32,
    /// The points, from the start of the branch to its end.
    pub points: Vec<Point>,
}

/// A point that a curve goes through.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    /// Where on the way it is, from 0 to 1, and how high.
    pub place: [f32; 2],
    /// The way the curve has there, one long.
    pub direction: [f32; 2],
    /// How far that way pulls the curve.
    pub weight: f32,
}

/// Words, and braces also when they touch a word. Each with its place in the text.
fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let brace = |c: char| c == '{' || c == '}';
    let pieces = text.split_inclusive(move |c: char| c.is_whitespace() || brace(c));
    let mut at = 0;
    let pieces = pieces.flat_map(move |piece| {
        let start = at;
        at += piece.len();
        let end = piece.trim_end_matches(brace);
        [
            (start, end.trim_end()),
            (start + end.len(), &piece[end.len()..]),
        ]
    });
    pieces.filter(|(_, word)| !word.is_empty())
}

impl Curve {
    /// Reads the text of a section.
    ///
    /// # Errors
    /// When the section holds no text, or the text is no curve. The error says where the reading stopped.
    pub fn read(section: &Section) -> Result<Self> {
        let Section { number, at, .. } = *section;
        let Value::Text(text) = &section.value else {
            return Err(TreeError::WrongKind { number, at });
        };
        // The text starts behind the number of the section and its own length.
        let start = at.saturating_add(8);
        let bad = |place: usize, expected| TreeError::BadCurve {
            number,
            at: start.saturating_add(place),
            expected,
        };
        let text = std::str::from_utf8(text).map_err(|error| bad(error.valid_up_to(), "text"))?;
        let mut words = words(text.trim_end_matches('\0'));
        let mut word = |expected| words.next().ok_or(bad(text.len(), expected));
        let float = |(place, word): (usize, &str)| {
            let number = word.parse::<f32>().ok();
            let number = number.filter(|number| number.abs() <= LARGEST);
            number.ok_or(bad(place, "a number"))
        };
        let exactly = |(place, word): (usize, &str), expected| {
            if word == expected {
                Ok(())
            } else {
                Err(bad(place, expected))
            }
        };

        exactly(word(NAME)?, NAME)?;
        let from = float(word("a number")?)?;
        let to = float(word("a number")?)?;
        let variance = float(word("a number")?)?;
        exactly(word("{")?, "{")?;
        let (mut first, mut numbers) = (None, Vec::new());
        let end = loop {
            match word("}")? {
                (place, "}") => break place,
                other => {
                    first = first.or(Some(other.1));
                    numbers.push(float(other)?);
                }
            }
        };
        if let Some((place, _)) = words.next() {
            return Err(bad(place, "nothing more"));
        }
        // Whether the number of points stands in front of them is not described (C7). Both can be told apart.
        let numbers = match numbers.as_slice() {
            [_, points @ ..] if points.len() % 5 == 0 => {
                if first.and_then(|count| count.parse().ok()) != Some(points.len() / 5) {
                    return Err(bad(end, "as many points as it says"));
                }
                points
            }
            points => points,
        };
        let (points, []) = numbers.as_chunks::<5>() else {
            return Err(bad(end, "five numbers for each point"));
        };
        let points = points.iter().map(|&[x, y, along, up, weight]| Point {
            place: [x, y],
            direction: [along, up],
            weight,
        });
        Ok(Self {
            from,
            to,
            variance,
            points: points.collect(),
        })
    }
}
