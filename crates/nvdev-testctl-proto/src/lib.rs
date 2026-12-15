// SPDX-License-Identifier: GPL-3.0-only

//! Wire types of the engine test-control channel.
//!
//! The lab sends one [`Request`] per line and the engine answers each with one [`Response`]
//! that echoes the request's `id`. Commands are a closed list. There is no command that
//! evaluates text or writes a free-form field.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// The version of the protocol these types define.
///
/// The first command on a channel is [`Command::Hello`] with this number. An engine refuses a
/// number it does not speak.
pub const PROTOCOL_VERSION: u32 = 1;

/// One command from the lab to the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// Chosen by the lab; the response carries the same number.
    pub id: u64,
    /// What the engine is asked to do.
    #[serde(flatten)]
    pub command: Command,
}

/// What the lab can ask a running engine to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum Command {
    /// Opens the channel and states the protocol version of the lab.
    Hello {
        /// The lab's [`PROTOCOL_VERSION`].
        protocol: u32,
        /// The token the launcher handed to both sides for this run.
        token: String,
    },
    /// Loads a save by its handle in the lab store. Never a path.
    LoadSave {
        /// The handle of the save.
        handle: String,
    },
    /// Moves the player.
    Goto {
        /// Where to.
        target: Target,
    },
    /// Runs a named route to its end.
    RunRoute {
        /// The id of the route in the scenario registry.
        route: String,
    },
    /// Advances the simulation by a number of frames.
    Step {
        /// How many frames.
        frames: u32,
    },
    /// Chooses the clock the simulation follows.
    SetClock {
        /// The clock.
        clock: Clock,
    },
    /// Stops or resumes everything in the world except the player.
    FreezeWorld {
        /// `true` stops the world.
        frozen: bool,
    },
    /// Sends one named input action, as if the player had pressed its key.
    Input {
        /// The name of the action, for example `jump`.
        action: String,
    },
    /// Captures the next frame under a name. The frame stays in the run folder.
    CaptureFrame {
        /// The name of the frame inside the run.
        name: String,
    },
    /// Writes a summary of one part of the game state to the run folder.
    DumpState {
        /// Which part.
        scope: StateScope,
    },
    /// Asks for the engine's counters.
    Counters,
    /// Waits until a condition holds or the time runs out.
    WaitUntil {
        /// The condition.
        condition: Condition,
        /// The longest wait, in milliseconds.
        timeout_ms: u32,
    },
    /// Ends the engine.
    Quit,
}

/// A place the player can be sent to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum Target {
    /// A named place of a scenario.
    Place(String),
    /// A marker, by its editor id.
    Marker(String),
    /// A cell, by its editor id.
    Cell(String),
}

/// The clock a simulation follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clock {
    /// Time advances by a fixed step per frame, so runs repeat exactly.
    Virtual,
    /// Time follows the wall clock.
    Real,
}

/// A part of the game state that can be dumped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateScope {
    /// The player.
    Player,
    /// The loaded cells and their references.
    World,
    /// The quests and their stages.
    Quests,
}

/// A condition the engine can wait for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Every cell around the player has finished loading.
    CellsLoaded,
    /// No menu is open.
    MenusClosed,
    /// The running route has ended.
    RouteEnded,
}

/// The engine's answer to one [`Request`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response {
    /// The `id` of the request this answers.
    pub id: u64,
    /// What happened.
    #[serde(flatten)]
    pub outcome: Outcome,
}

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Outcome {
    /// The command was done and has nothing to report.
    Done,
    /// The channel is open. Answers [`Command::Hello`].
    Welcome {
        /// The engine's [`PROTOCOL_VERSION`].
        protocol: u32,
    },
    /// The engine's counters. Answers [`Command::Counters`].
    Counters {
        /// Frames rendered since the start.
        frames: u64,
        /// Simulation ticks since the start.
        ticks: u64,
    },
    /// The wait ended because the time ran out.
    TimedOut,
    /// The command was not done.
    Refused {
        /// Why.
        reason: Refusal,
    },
}

/// Why an engine did not do a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The lab speaks a protocol version the engine does not.
    ProtocolMismatch,
    /// The token is not the one for this run.
    BadToken,
    /// A command came before [`Command::Hello`].
    NotGreeted,
    /// The command names something the engine does not know.
    UnknownName,
    /// The engine cannot do this command in its present state.
    NotNow,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_command() -> Vec<Command> {
        vec![
            Command::Hello {
                protocol: PROTOCOL_VERSION,
                token: "made-up".to_owned(),
            },
            Command::LoadSave {
                handle: "save-1".to_owned(),
            },
            Command::Goto {
                target: Target::Place("start".to_owned()),
            },
            Command::Goto {
                target: Target::Marker("TestMarker".to_owned()),
            },
            Command::Goto {
                target: Target::Cell("TestCell".to_owned()),
            },
            Command::RunRoute {
                route: "loop".to_owned(),
            },
            Command::Step { frames: 3 },
            Command::SetClock {
                clock: Clock::Virtual,
            },
            Command::FreezeWorld { frozen: true },
            Command::Input {
                action: "jump".to_owned(),
            },
            Command::CaptureFrame {
                name: "first".to_owned(),
            },
            Command::DumpState {
                scope: StateScope::Quests,
            },
            Command::Counters,
            Command::WaitUntil {
                condition: Condition::CellsLoaded,
                timeout_ms: 500,
            },
            Command::Quit,
        ]
    }

    #[test]
    fn every_request_round_trips_as_one_line() {
        for (id, command) in (0_u64..).zip(every_command()) {
            let request = Request { id, command };
            let line = serde_json::to_string(&request).unwrap();
            assert!(!line.contains('\n'), "{line}");
            assert_eq!(serde_json::from_str::<Request>(&line).unwrap(), request);
        }
    }

    #[test]
    fn every_response_round_trips() {
        let outcomes = [
            Outcome::Done,
            Outcome::Welcome {
                protocol: PROTOCOL_VERSION,
            },
            Outcome::Counters {
                frames: 7,
                ticks: 9,
            },
            Outcome::TimedOut,
            Outcome::Refused {
                reason: Refusal::BadToken,
            },
        ];
        for (id, outcome) in (0_u64..).zip(outcomes) {
            let response = Response { id, outcome };
            let line = serde_json::to_string(&response).unwrap();
            assert_eq!(serde_json::from_str::<Response>(&line).unwrap(), response);
        }
    }

    #[test]
    fn the_wire_form_is_stable() {
        let request = Request {
            id: 4,
            command: Command::Step { frames: 2 },
        };
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"id":4,"command":"step","frames":2}"#
        );
        let response = Response {
            id: 4,
            outcome: Outcome::Refused {
                reason: Refusal::NotNow,
            },
        };
        assert_eq!(
            serde_json::to_string(&response).unwrap(),
            r#"{"id":4,"outcome":"refused","reason":"not_now"}"#
        );
    }

    #[test]
    fn an_unknown_command_is_refused() {
        assert!(
            serde_json::from_str::<Request>(r#"{"id":1,"command":"eval","text":"x"}"#).is_err()
        );
    }
}
