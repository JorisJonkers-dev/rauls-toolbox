// SPDX-License-Identifier: GPL-3.0-only

use nvbase_jobs::ProgressSink;
use nvplay_contract::events::{Event, Level, LineError, parse_line};
use nvplay_contract::protocol::{ExitCode, Verb};

use crate::EngineError;

/// How many reasons are kept. A person does not read more.
const REASONS: usize = 10;

/// Reads the event stream of one verb, line by line, and says at the end what came of it.
///
/// A line that is not an event is left out: a library inside an engine may print something, and that
/// is no reason to end a game.
#[derive(Debug)]
pub struct Answer {
    verb: Verb,
    started: bool,
    finished: Option<u8>,
    reasons: Vec<String>,
    version: Option<String>,
}

impl Answer {
    /// Nothing was read yet from a program that runs `verb`.
    #[must_use]
    pub const fn new(verb: Verb) -> Self {
        Self {
            verb,
            started: false,
            finished: None,
            reasons: Vec::new(),
            version: None,
        }
    }

    /// Takes one line of standard output and passes its event on.
    pub fn line(&mut self, line: &str, progress: &mut dyn ProgressSink<Event>) {
        let event = match parse_line(line) {
            Ok(Some(event)) => event,
            Ok(None) | Err(LineError::Malformed(_)) => return,
            Err(error @ LineError::Version(_)) => {
                self.version.get_or_insert(error.to_string());
                return;
            }
        };
        match &event {
            Event::Started { verb, .. } => self.started |= *verb == self.verb,
            Event::Finished { exit_code } => self.finished = Some(*exit_code),
            Event::Log {
                level: Level::Error,
                message,
            } if self.reasons.len() < REASONS => self.reasons.push(message.clone()),
            _ => {}
        }
        progress.report(&event);
    }

    /// What came of it, when the program ended with `code` (`None` when a signal ended it) and wrote
    /// `said` to standard error.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError`] unless the program did what was asked and said so.
    pub fn end(self, code: Option<i32>, said: &str) -> Result<(), EngineError> {
        if let Some(why) = self.version {
            return Err(EngineError::Contract(why));
        }
        if let Some(said) = self.finished
            && code != Some(i32::from(said))
        {
            let ended =
                code.map_or_else(|| "without one".to_owned(), |code| format!("with {code}"));
            return Err(EngineError::Contract(format!(
                "it said that it ends with exit code {said}, and ended {ended}"
            )));
        }
        let mut reasons = self.reasons;
        if reasons.is_empty() {
            // An engine that failed before its first event tells a person only.
            reasons.extend(
                said.lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .map(str::to_owned),
            );
        }
        let exit = code
            .and_then(|code| u8::try_from(code).ok())
            .and_then(ExitCode::from_code);
        match exit {
            Some(ExitCode::Ok) if self.started && self.finished.is_some() => Ok(()),
            Some(ExitCode::Ok) => Err(EngineError::Contract(format!(
                "it ended well and did not say that it did `{}`",
                self.verb
            ))),
            Some(ExitCode::Failed) => Err(EngineError::Failed(reasons)),
            Some(ExitCode::NotOwned) => Err(EngineError::NotOwned(reasons)),
            Some(ExitCode::StalePlan) => Err(EngineError::StalePlan(reasons)),
            Some(ExitCode::Usage) => Err(EngineError::Contract(reasons.join("; "))),
            None => {
                let how = code.map_or_else(
                    || "it was ended by the system".to_owned(),
                    |code| format!("exit code {code}"),
                );
                reasons.insert(0, how);
                Err(EngineError::Crashed(reasons.join("; ")))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_jobs::NoProgress;

    fn read(lines: &[&str]) -> Answer {
        let mut answer = Answer::new(Verb::Check);
        for line in lines {
            answer.line(line, &mut NoProgress);
        }
        answer
    }

    const STARTED: &str = r#"{"event":"started","schema_version":2,"verb":"check"}"#;
    const FINISHED: &str = r#"{"event":"finished","exit_code":0}"#;

    #[test]
    fn events_are_passed_on_and_other_lines_are_not() {
        let mut seen = Vec::new();
        let mut answer = Answer::new(Verb::Check);
        for line in [STARTED, "a library says hello", "", FINISHED] {
            answer.line(line, &mut |event: &Event| seen.push(event.clone()));
        }
        assert_eq!(seen.len(), 2, "{seen:?}");
        assert_eq!(answer.end(Some(0), ""), Ok(()));
    }

    #[test]
    fn a_good_end_without_the_events_is_not_believed() {
        for lines in [&[][..], &[STARTED], &[FINISHED]] {
            let end = read(lines).end(Some(0), "");
            assert!(matches!(end, Err(EngineError::Contract(_))), "{end:?}");
        }
        let other = STARTED.replace("check", "play");
        let end = read(&[&other, FINISHED]).end(Some(0), "");
        assert!(matches!(end, Err(EngineError::Contract(_))), "{end:?}");
    }

    #[test]
    fn an_engine_that_says_another_end_than_its_exit_code_is_not_believed() {
        for (said, code) in [(1, Some(0)), (0, Some(1)), (0, None)] {
            let finished = FINISHED.replace('0', &said.to_string());
            let end = read(&[STARTED, &finished]).end(code, "");
            assert!(matches!(end, Err(EngineError::Contract(_))), "{end:?}");
        }
    }

    #[test]
    fn a_newer_engine_is_named_as_that_whatever_its_exit_code() {
        let newer = STARTED.replace(":2,", ":99,");
        let Err(EngineError::Contract(why)) = read(&[&newer]).end(Some(1), "") else {
            panic!("a version that Raul does not read");
        };
        assert!(why.contains("99"), "{why}");
    }

    #[test]
    fn each_exit_code_has_its_own_words_with_the_reasons_of_the_engine() {
        let log =
            |level: &str| format!(r#"{{"event":"log","level":"{level}","message":"{level}!"}}"#);
        let (warning, error) = (log("warning"), log("error"));
        for (code, want) in [
            (Some(1), "the engine failed: error!"),
            (
                Some(2),
                "Raul and this engine do not understand each other: error!",
            ),
            (
                Some(3),
                "the engine found no proof that you own the game: error!",
            ),
            (Some(4), "the game changed since Raul prepared it: error!"),
            (Some(101), "the engine crashed: exit code 101; error!"),
            (
                Some(-1_073_741_819),
                "the engine crashed: exit code -1073741819; error!",
            ),
            (
                None,
                "the engine crashed: it was ended by the system; error!",
            ),
        ] {
            let end = read(&[STARTED, &warning, &error]).end(code, "not used");
            assert_eq!(end.unwrap_err().to_string(), want);
        }
    }

    #[test]
    fn without_a_reason_in_the_stream_the_first_words_for_a_person_are_it() {
        let end = read(&[]).end(Some(2), "\n  usage: engine\nmore");
        assert_eq!(end, Err(EngineError::Contract("usage: engine".to_owned())));
    }
}
