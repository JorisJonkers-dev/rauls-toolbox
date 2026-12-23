// SPDX-License-Identifier: GPL-3.0-only

//! What a running job tells its caller: a progress event that can cross a thread, a process or a
//! wire, and the sink that receives it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Progress;

/// One step of a running job: what it is doing, and how far it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Event {
    /// What the job is doing, in a few words. Made up by the job, never taken from a file.
    pub label: String,
    /// Units of work finished.
    pub done: u64,
    /// Units of work in total. Zero means the total is not known yet.
    pub total: u64,
}

impl Event {
    /// An event for `label` at `done` of `total`.
    #[must_use]
    pub fn new(label: impl Into<String>, done: u64, total: u64) -> Self {
        Self {
            label: label.into(),
            done,
            total,
        }
    }

    /// The counts of this event as a [`Progress`].
    #[must_use]
    pub fn progress(&self) -> Progress {
        Progress {
            done: self.done,
            total: self.total,
        }
    }
}

/// A part of the result that is ready before the job ends, such as a new line of a log that is being followed. A job
/// that gives parts says so in its help; most jobs give their result only at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part<'a> {
    /// The part for a person, without a line break at the end.
    pub text: &'a str,
    /// The same for a program: one JSON value on one line.
    pub json: &'a str,
}

/// Receives the events of a running job. A closure over `&Event` is a sink.
pub trait ProgressSink {
    /// Called by the job, on the job's own thread, at each step.
    fn report(&mut self, event: &Event);

    /// Called for each part of the result that is ready early, in order. A sink that does not show them ignores them.
    fn part(&mut self, _part: Part<'_>) {}
}

impl<F: FnMut(&Event)> ProgressSink for F {
    fn report(&mut self, event: &Event) {
        self(event);
    }
}

/// A sink that drops every event.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ProgressSink for NoProgress {
    fn report(&mut self, _event: &Event) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_keeps_its_label_and_counts() {
        let event = Event::new("looking", 2, 5);
        assert_eq!(event.label, "looking");
        assert_eq!(event.progress(), Progress { done: 2, total: 5 });
        assert_eq!(event.progress().per_mille(), Some(400));
    }

    #[test]
    fn an_event_round_trips_through_json() {
        let event = Event::new("looking", 1, 0);
        let text = serde_json::to_string(&event).unwrap();
        assert_eq!(text, r#"{"label":"looking","done":1,"total":0}"#);
        assert_eq!(serde_json::from_str::<Event>(&text).unwrap(), event);
    }

    #[test]
    fn a_sink_gets_the_parts_in_order() {
        #[derive(Default)]
        struct Shown(Vec<String>);
        impl ProgressSink for Shown {
            fn report(&mut self, _: &Event) {}
            fn part(&mut self, part: Part<'_>) {
                self.0.push(format!("{} {}", part.text, part.json));
            }
        }
        let mut shown = Shown::default();
        let sink: &mut dyn ProgressSink = &mut shown;
        for (text, json) in [("one", "1"), ("two", "2")] {
            sink.part(Part { text, json });
        }
        assert_eq!(shown.0, ["one 1", "two 2"]);
    }

    #[test]
    fn a_closure_is_a_sink_and_no_progress_drops_events() {
        let mut seen = Vec::new();
        {
            let mut sink = |event: &Event| seen.push(event.clone());
            sink.report(&Event::new("a", 1, 2));
            sink.report(&Event::new("b", 2, 2));
        }
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1].label, "b");
        let mut none = NoProgress;
        none.report(&Event::new("lost", 1, 1));
        none.part(Part {
            text: "lost",
            json: "1",
        });
    }
}
