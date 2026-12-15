// SPDX-License-Identifier: GPL-3.0-only

//! The engine program.
//!
//! A launcher drives it with the verbs of `nvplay-contract`. It does not start the game yet.

#![forbid(unsafe_code)]

use nvplay_contract::protocol::{ExitCode, Verb};

/// What the program prints and how it exits for one command line.
fn respond(args: &[String]) -> (String, ExitCode) {
    let Some(word) = args.first() else {
        return (usage(), ExitCode::Usage);
    };
    match word.parse::<Verb>() {
        Ok(Verb::Describe) => (Verb::ALL.map(Verb::as_str).join("\n"), ExitCode::Ok),
        Ok(Verb::Play) => (
            "The engine cannot check ownership of the game yet, so it does not start.".to_owned(),
            ExitCode::NotOwned,
        ),
        Ok(verb) => (format!("{verb}: not available yet"), ExitCode::Failed),
        Err(error) => (format!("{error}\n{}", usage()), ExitCode::Usage),
    }
}

fn usage() -> String {
    format!(
        "usage: nvengine <{}>",
        Verb::ALL.map(Verb::as_str).join("|")
    )
}

fn main() -> std::process::ExitCode {
    // The plugin wiring is linked so that the program and its wiring cannot drift apart.
    let _ = nvengine_app::EnginePlugins;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (text, code) = respond(&args);
    if code == ExitCode::Ok {
        println!("{text}");
    } else {
        eprintln!("{text}");
    }
    std::process::ExitCode::from(code as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exit(args: &[&str]) -> ExitCode {
        respond(&args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>()).1
    }

    #[test]
    fn play_refuses_without_an_ownership_check() {
        assert_eq!(exit(&["play"]), ExitCode::NotOwned);
    }

    #[test]
    fn describe_lists_the_verbs_and_unknown_words_are_usage_errors() {
        assert_eq!(exit(&["describe"]), ExitCode::Ok);
        assert_eq!(exit(&["launch"]), ExitCode::Usage);
        assert_eq!(exit(&[]), ExitCode::Usage);
    }
}
