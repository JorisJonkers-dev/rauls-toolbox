// SPDX-License-Identifier: GPL-3.0-only

//! Writing a file with marks.

use std::fmt::Write as _;

use super::{CHOICES, Fastened, Mark, MarkFile, MarkProblem, Moves, PLACES, VERSION, can_be_held};

impl MarkFile {
    /// Its marks as the text of a file. The reader reads the same marks from it.
    ///
    /// # Errors
    ///
    /// The first mark that no such file can say, with the line that it came from.
    pub fn to_text(&self) -> Result<String, MarkProblem> {
        let mut text = format!("version = {VERSION}\n");
        for mark in &self.marks {
            let refused = |what: &str| MarkProblem {
                line: mark.line,
                what: format!("the mark for {} cannot be written: {what}", mark.model),
            };
            entry(&mut text, mark).map_err(refused)?;
        }
        Ok(text)
    }
}

fn entry(text: &mut String, mark: &Mark) -> Result<(), &'static str> {
    let moves = mark.moves;
    if !CHOICES.contains(&moves) {
        return Err("no mark says this movement");
    }
    let says_more = mark.fastened.is_some() || mark.stiff.is_some() || !mark.parts.is_empty();
    if moves == Moves::Nothing && says_more {
        return Err("a model that is still is not fastened and has no parts that move");
    }
    let quoted = |text: &str| toml::Value::from(text).to_string();
    // Writing into a text does not fail.
    let _ = write!(
        text,
        "\n[[model]]\nfile = {}\nmoves = {}\n",
        quoted(mark.model.as_str()),
        quoted(moves.word())
    );
    if let Some(fastened) = mark.fastened {
        can_be_held(moves, fastened)?;
        let place = match fastened {
            Fastened::Point { about: Some(_), .. } => {
                return Err("a mark names no line about which it swings");
            }
            Fastened::Point { at, about: None } if at.iter().all(|n| n.is_finite()) => {
                format!("{at:?}")
            }
            Fastened::Point { .. } => return Err("the place has a number without an end"),
            word => {
                let known = PLACES.into_iter().find(|(_, place)| *place == word);
                quoted(known.ok_or("no word says where it is fastened")?.0)
            }
        };
        let _ = writeln!(text, "fastened = {place}");
    }
    if let Some(stiff) = mark.stiff {
        if !(0.0..=1.0).contains(&stiff) {
            return Err("how stiff it is goes from 0 to 1");
        }
        let _ = writeln!(text, "stiff = {stiff:?}");
    }
    if !mark.parts.is_empty() {
        if mark.parts.iter().any(String::is_empty) {
            return Err("a part has no name");
        }
        let names = mark.parts.iter().map(String::as_str).map(quoted);
        let _ = writeln!(text, "parts = [{}]", names.collect::<Vec<_>>().join(", "));
    }
    Ok(())
}
