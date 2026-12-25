// SPDX-License-Identifier: GPL-3.0-only

//! What a person sees while a job runs: one line on the terminal that says what the job is doing, written over itself
//! and gone when the job ends. The parts of a result go to the output as they come.

use std::io::Write;
use std::time::{Duration, Instant};

use nvbase_jobs::{CancelToken, Event, Part, ProgressSink};
use raul_job::Format;

use crate::console::on_screen;

/// How long the line stays before new numbers replace it. A new step replaces it at once.
const REDRAW_AFTER: Duration = Duration::from_millis(100);

/// The most characters of the line. A line that wraps cannot be written over, and 80 columns is the least that a
/// terminal has.
const WIDTH: usize = 79;

/// The line for `event`: the step, and how far it is when the job says so.
fn line_of(event: &Event) -> String {
    // A step in progress is cut, never the numbers behind it.
    let numbers = match (event.progress().per_mille(), event.done) {
        (Some(share), done) => format!(" {done}/{} ({}%)", event.total, share / 10),
        (None, 0) => String::new(),
        (None, done) => format!(" {done}"),
    };
    let label: Vec<char> = event
        .label
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let room = WIDTH.saturating_sub(numbers.chars().count());
    let label: String = if label.len() > room {
        label[..room.saturating_sub(3)]
            .iter()
            .chain(&['.', '.', '.'])
            .collect()
    } else {
        label.into_iter().collect()
    };
    format!("{label}{numbers}")
}

/// The line that is on the terminal now.
struct Shown {
    label: String,
    width: usize,
    since: Instant,
}

/// The line of progress on a terminal.
struct Line {
    redraw_after: Duration,
    shown: Option<Shown>,
}

impl Line {
    fn show(&mut self, event: &Event, err: &mut dyn Write) {
        let now = Instant::now();
        if self.shown.as_ref().is_some_and(|shown| {
            shown.label == event.label && now.duration_since(shown.since) < self.redraw_after
        }) {
            return;
        }
        let line = line_of(event);
        let width = line.chars().count();
        // Spaces cover what is left of the line before, which works on every terminal.
        let rest = self
            .shown
            .as_ref()
            .map_or(0, |shown| shown.width.saturating_sub(width));
        let _ = write!(err, "\r{line}{}", " ".repeat(rest)).and_then(|()| err.flush());
        self.shown = Some(Shown {
            label: event.label.clone(),
            width: width + rest,
            since: now,
        });
    }

    fn clear(&mut self, err: &mut dyn Write) {
        if let Some(shown) = self.shown.take() {
            let _ = write!(err, "\r{}\r", " ".repeat(shown.width)).and_then(|()| err.flush());
        }
    }
}

/// Shows the progress and the parts of a running job.
pub struct Screen<'a> {
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
    format: Format,
    stop: CancelToken,
    line: Option<Line>,
}

impl<'a> Screen<'a> {
    /// A screen that prints parts to `out` in `format`, and shows progress on `err` when `terminal` says that a person
    /// reads it. Nobody reads on when the output is closed, so `stop` is cancelled then.
    pub fn new(
        out: &'a mut dyn Write,
        err: &'a mut dyn Write,
        terminal: bool,
        format: Format,
        stop: CancelToken,
    ) -> Self {
        Self {
            out,
            err,
            format,
            stop,
            line: terminal.then_some(Line {
                redraw_after: REDRAW_AFTER,
                shown: None,
            }),
        }
    }

    /// Takes the line of progress away, so that something else can be printed.
    pub fn clear(&mut self) {
        if let Some(line) = &mut self.line {
            line.clear(self.err);
        }
    }
}

impl ProgressSink for Screen<'_> {
    fn report(&mut self, event: &Event) {
        if let Some(line) = &mut self.line {
            line.show(event, self.err);
        }
    }

    fn part(&mut self, part: Part<'_>) {
        self.clear();
        let line = match self.format {
            Format::Json => part.json,
            Format::Text => &on_screen(part.text),
        };
        if writeln!(self.out, "{line}")
            .and_then(|()| self.out.flush())
            .is_err()
        {
            self.stop.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_has_the_step_and_how_far_it_is_when_that_is_known() {
        assert_eq!(line_of(&Event::new("reading", 0, 0)), "reading");
        assert_eq!(line_of(&Event::new("reading", 7, 0)), "reading 7");
        assert_eq!(line_of(&Event::new("reading", 1, 3)), "reading 1/3 (33%)");
    }

    #[test]
    fn a_long_step_is_cut_before_the_numbers_and_control_characters_are_spaces() {
        let long = line_of(&Event::new("x".repeat(200), 1, 2));
        assert_eq!(long.chars().count(), WIDTH);
        assert!(long.ends_with("x... 1/2 (50%)"), "{long}");
        assert_eq!(line_of(&Event::new("a\r\u{1b}b", 0, 0)), "a  b");
    }

    fn shown(terminal: bool, run: impl Fn(&mut Screen<'_>)) -> (String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut screen = Screen::new(
            &mut out,
            &mut err,
            terminal,
            Format::Text,
            CancelToken::new(),
        );
        run(&mut screen);
        drop(screen);
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn a_new_step_covers_the_one_before_and_clearing_leaves_an_empty_line() {
        let (out, err) = shown(true, |screen| {
            screen.report(&Event::new("reading", 0, 0));
            screen.report(&Event::new("sort", 0, 0));
            screen.clear();
            screen.clear();
        });
        assert_eq!(out, "");
        assert_eq!(err, "\rreading\rsort   \r       \r");
    }

    #[test]
    fn many_numbers_of_one_step_are_not_all_drawn() {
        let (_, err) = shown(true, |screen| {
            screen.line.as_mut().unwrap().redraw_after = Duration::MAX;
            for done in 0..1000 {
                screen.report(&Event::new("reading", done, 1000));
            }
        });
        assert_eq!(err, "\rreading 0/1000 (0%)");
        let (_, err) = shown(true, |screen| {
            screen.line.as_mut().unwrap().redraw_after = Duration::ZERO;
            screen.report(&Event::new("r", 1, 2));
            screen.report(&Event::new("r", 2, 2));
        });
        assert_eq!(err, "\rr 1/2 (50%)\rr 2/2 (100%)");
    }

    #[test]
    fn without_a_terminal_there_is_no_progress_and_a_part_is_a_line_of_output() {
        let run = |screen: &mut Screen<'_>| {
            screen.report(&Event::new("reading", 0, 0));
            screen.part(Part {
                text: "one",
                json: "1",
            });
        };
        assert_eq!(shown(false, run), ("one\n".to_owned(), String::new()));
        // On a terminal the line of progress makes room for the part.
        assert_eq!(
            shown(true, run),
            ("one\n".to_owned(), "\rreading\r       \r".to_owned())
        );
    }
}
