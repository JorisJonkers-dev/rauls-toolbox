// SPDX-License-Identifier: GPL-3.0-only

//! Reading a file with marks. A wrong entry costs only itself. A message says the line and what to write there, and repeats
//! nothing of the file.

use std::collections::HashMap;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use super::{CHOICES, Fastened, Mark, MarkFile, MarkProblem, Moves, PLACES, VERSION};
use super::{can_be_held, listed};

const KEYS: &str = "file, moves, fastened, stiff and parts";

/// A value that is not as it should be: where it is, and what is wrong.
type Wrong = (usize, String);

impl MarkFile {
    /// Reads a file with marks.
    ///
    /// # Errors
    ///
    /// The whole file is refused when it is no text in UTF-8 or no TOML, or when it does not say a version that this program
    /// knows. Anything else is in [`problems`](Self::problems), and the rest counts.
    pub fn read(bytes: &[u8]) -> Result<Self, MarkProblem> {
        let lines = Lines::new(bytes);
        let refused = |at: usize, what: String| MarkProblem {
            line: lines.of(at),
            what,
        };
        let text = std::str::from_utf8(bytes)
            .map_err(|why| refused(why.valid_up_to(), "the text is not UTF-8".to_owned()))?;
        let whole = DeTable::parse(text).map_err(|why| {
            let at = why.span().map_or(0, |span| span.start);
            refused(at, format!("this is not TOML: {}", why.message()))
        })?;
        version(whole.get_ref()).map_err(|(at, what)| refused(at, what))?;

        let mut reader = Reader {
            lines: &lines,
            file: Self::default(),
            place_of: HashMap::new(),
        };
        for (key, value) in whole.get_ref() {
            match key.get_ref().as_ref() {
                "version" => {}
                "model" => reader.models(value),
                _ => reader.problem((key.span().start, unknown("version and model"))),
            }
        }
        reader.file.problems.sort_by_key(|problem| problem.line);
        Ok(reader.file)
    }
}

fn unknown(known: &str) -> String {
    format!("this key is not known here and does not count: there are {known}")
}

fn version(whole: &DeTable<'_>) -> Result<(), Wrong> {
    let Some(value) = whole.get("version") else {
        let what = format!("the file does not say its version: write `version = {VERSION}` first");
        return Err((0, what));
    };
    let number = value
        .get_ref()
        .as_integer()
        .and_then(|number| i64::from_str_radix(number.as_str(), number.radix()).ok());
    let what = match number {
        Some(VERSION) => return Ok(()),
        Some(newer) if newer > VERSION => format!(
            "the file has version {newer}, and this program knows only version {VERSION}: it needs a newer one"
        ),
        _ => format!("this is no version: write `version = {VERSION}`"),
    };
    Err((value.span().start, what))
}

/// Where the lines of a file begin.
struct Lines(Vec<usize>);

impl Lines {
    fn new(bytes: &[u8]) -> Self {
        let ends = bytes.iter().enumerate().filter(|(_, byte)| **byte == b'\n');
        Self(ends.map(|(at, _)| at).collect())
    }

    /// The number of the line with this byte.
    fn of(&self, at: usize) -> usize {
        self.0.partition_point(|end| *end < at) + 1
    }
}

struct Reader<'a> {
    lines: &'a Lines,
    file: MarkFile,
    /// Where the mark for a model is in the file, to find the second for the same one.
    place_of: HashMap<String, usize>,
}

impl Reader<'_> {
    fn problem(&mut self, (at, what): Wrong) {
        let line = self.lines.of(at);
        self.file.problems.push(MarkProblem { line, what });
    }

    fn models(&mut self, value: &Spanned<DeValue<'_>>) {
        let Some(entries) = value.get_ref().as_array() else {
            let what = "a model is written as `[[model]]`, with two brackets".to_owned();
            return self.problem((value.span().start, what));
        };
        for entry in entries {
            let at = entry.span().start;
            let mark = match entry.get_ref().as_table() {
                Some(table) => self.mark(at, table),
                None => Err((
                    at,
                    "this is no entry: a model begins with `[[model]]`".to_owned(),
                )),
            };
            match mark {
                Ok(mark) => self.add(mark),
                Err(wrong) => self.problem(wrong),
            }
        }
    }

    /// Adds a mark. The last one for a model counts, as with several files.
    fn add(&mut self, mark: Mark) {
        let marks = &mut self.file.marks;
        let Some(place) = self.place_of.get(mark.model.as_str()) else {
            self.place_of
                .insert(mark.model.as_str().to_owned(), marks.len());
            return marks.push(mark);
        };
        let earlier = std::mem::replace(&mut marks[*place], mark);
        let later = marks[*place].line;
        self.file.problems.push(MarkProblem {
            line: earlier.line,
            what: format!(
                "this does not count: line {later} says something else of the same model"
            ),
        });
    }

    /// One entry. Without a model or a movement there is none, and anything else that is wrong costs only itself.
    fn mark(&mut self, at: usize, table: &DeTable<'_>) -> Result<Mark, Wrong> {
        let key = |name: &str| {
            table
                .get(name)
                .ok_or_else(|| (at, format!("the entry has no `{name}`")))
        };
        let file = key("file")?;
        let moves = moves(key("moves")?)?;
        let mark = Mark::new(text(file)?, moves);
        let mut mark =
            mark.map_err(|why| (file.span().start, format!("this names no model: {why}")))?;
        mark.line = self.lines.of(at);
        for (key, value) in table {
            let key_at = key.span().start;
            let read = match key.get_ref().as_ref() {
                "file" | "moves" => Ok(()),
                "fastened" | "stiff" | "parts" if moves == Moves::Nothing => Err((
                    key_at,
                    "a model that is still needs only `file` and `moves`".to_owned(),
                )),
                "fastened" => fastened(moves, value).map(|place| mark.fastened = Some(place)),
                "stiff" => stiff(value).map(|stiff| mark.stiff = Some(stiff)),
                "parts" => parts(value).map(|parts| mark.parts = parts),
                _ => Err((key_at, unknown(KEYS))),
            };
            if let Err(wrong) = read {
                self.problem(wrong);
            }
        }
        Ok(mark)
    }
}

fn text<'a>(value: &'a Spanned<DeValue<'_>>) -> Result<&'a str, Wrong> {
    let text = value.get_ref().as_str();
    text.ok_or_else(|| {
        (
            value.span().start,
            "this has to be a text in quotes".to_owned(),
        )
    })
}

fn moves(value: &Spanned<DeValue<'_>>) -> Result<Moves, Wrong> {
    let word = text(value)?;
    let found = CHOICES.into_iter().find(|moves| moves.word() == word);
    found.ok_or_else(|| {
        let known = listed(CHOICES.iter().map(|moves| moves.word()));
        (
            value.span().start,
            format!("nothing moves like that: there are {known}"),
        )
    })
}

fn fastened(moves: Moves, value: &Spanned<DeValue<'_>>) -> Result<Fastened, Wrong> {
    let wrong = |what: String| (value.span().start, what);
    let place = if let Some(numbers) = value.get_ref().as_array() {
        let numbers = numbers.iter().map(|one| number(one.get_ref()));
        let numbers: Option<Vec<f32>> = numbers.collect();
        let at = numbers.and_then(|numbers| <[f32; 3]>::try_from(numbers).ok());
        let at = at.ok_or_else(|| wrong("a place has three numbers: X, Y and Z".to_owned()))?;
        Fastened::Point { at, about: None }
    } else {
        let word = text(value)?;
        let found = PLACES.into_iter().find(|(name, _)| *name == word);
        let known = || listed(PLACES.iter().map(|(name, _)| *name));
        found
            .ok_or_else(|| wrong(format!("nothing is fastened there: there are {}", known())))?
            .1
    };
    can_be_held(moves, place).map_err(|places| {
        wrong(format!(
            "what moves as {} is fastened {places}",
            moves.word()
        ))
    })?;
    Ok(place)
}

fn stiff(value: &Spanned<DeValue<'_>>) -> Result<f32, Wrong> {
    let stiff = number(value.get_ref()).filter(|stiff| (0.0..=1.0).contains(stiff));
    stiff.ok_or_else(|| {
        let what = "this has to be a number from 0 for silk to 1 for a board";
        (value.span().start, what.to_owned())
    })
}

/// A number that is not endless, with or without a point.
fn number(value: &DeValue<'_>) -> Option<f32> {
    let float = value
        .as_float()
        .and_then(|number| number.as_str().parse().ok());
    let number = float.or_else(|| {
        let number = value.as_integer().filter(|number| number.radix() == 10)?;
        number.as_str().parse().ok()
    });
    number.filter(|number: &f32| number.is_finite())
}

fn parts(value: &Spanned<DeValue<'_>>) -> Result<Vec<String>, Wrong> {
    let names = value.get_ref().as_array().and_then(|names| {
        let names = names
            .iter()
            .map(|name| name.get_ref().as_str().map(str::to_owned));
        names.collect::<Option<Vec<_>>>()
    });
    let names =
        names.filter(|names| !names.is_empty() && names.iter().all(|name| !name.is_empty()));
    names.ok_or_else(|| {
        let what = "this has to be a list of names, such as [\"Sheet\"]";
        (value.span().start, what.to_owned())
    })
}
