// SPDX-License-Identifier: GPL-3.0-only

//! The questions of an installer, asked one group at a time as text. The caller owns the terminal ([`Talk`]); this
//! decides what is asked, reads the answer and asks again when it breaks the rule of the group.

use std::collections::BTreeMap;

use super::{FomodEvent, GroupEvent, NEXT, NextRequest, PlanEvent, open_session};
use crate::{CancelToken, ErrorKind, JobError, Outcome};

/// Question id (`step/group`) to the names of the chosen options.
type Answers = BTreeMap<String, Vec<String>>;

/// Where the questions go to and the answers come from.
pub trait Talk {
    /// Shows one line.
    fn say(&mut self, line: &str);

    /// Shows `prompt` and reads a line. None when none comes.
    fn read(&mut self, prompt: &str) -> Option<String>;
}

/// What came out of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// What the installer installs, with every answer.
    pub plan: PlanEvent,
    /// What was answered in this session. Empty when the installer had nothing to ask.
    pub answered: Answers,
}

/// Asks every open group of every step until the plan comes back. The archive is unpacked once for the whole session.
///
/// `request` names the archive (or the Mod to reconfigure) and the answers that are given already. A line is the numbers
/// of the options (separated by commas or spaces), or an empty line to take the ticked ones. A line that breaks the rule of
/// the group is asked again; the end of the input stops with an error.
///
/// # Errors
/// As for [`super::next`], and [`ErrorKind::Refused`] when the input ends before the last question.
pub fn ask(
    request: &NextRequest,
    talk: &mut dyn Talk,
    cancel: &CancelToken,
) -> Result<Outcome<Asked>, JobError> {
    let refused = |why: String| JobError::new(ErrorKind::Refused, NEXT, why);
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    let Outcome::Done((session, previous)) = open_session(request, cancel)? else {
        return Ok(Outcome::Cancelled);
    };
    let mut answers = request.answers.clone();
    let mut answered = Answers::new();
    loop {
        let step = match session
            .next_with(&answers, &previous, request.every_choice)
            .map_err(refused)?
        {
            FomodEvent::Plan(plan) => return Ok(Outcome::Done(Asked { plan, answered })),
            FomodEvent::Step(step) => step,
        };
        talk.say(&format!("Step {}: {}", step.index + 1, plain(&step.step)));
        let open = |group: &&GroupEvent| group.decided.is_none() && !group.answered;
        let before = answered.len();
        for group in step.groups.iter().filter(open) {
            let Some(chosen) = ask_group(group, talk) else {
                if cancel.is_cancelled() {
                    return Ok(Outcome::Cancelled);
                }
                return Err(refused(format!(
                    "input ended before the group `{}` was answered",
                    group.id
                )));
            };
            answers.insert(group.id.clone(), chosen.clone());
            answered.insert(group.id.clone(), chosen);
        }
        if answered.len() == before {
            return Err(refused(format!(
                "step `{}` has nothing to answer",
                step.step
            )));
        }
    }
}

/// `text` without the characters that would steer a terminal: the words are the author's of the Mod.
fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// The chosen options of `group`, or nothing when the input ends.
fn ask_group(group: &GroupEvent, talk: &mut dyn Talk) -> Option<Vec<String>> {
    loop {
        talk.say(&format!(
            "Group {} ({}, choose {} to {})",
            plain(&group.name),
            group.kind.as_str(),
            group.min,
            group.max
        ));
        for (at, option) in group.options.iter().enumerate() {
            let tick = if option.selected { "x" } else { " " };
            let kind = option
                .kind
                .map_or_else(String::new, |k| format!(" [{k:?}]"));
            talk.say(&format!(
                "  {}. [{tick}] {}{kind}",
                at + 1,
                plain(&option.name)
            ));
            for line in option.description.lines().map(plain) {
                if !line.trim().is_empty() {
                    talk.say(&format!("       {line}"));
                }
            }
        }
        let line = talk.read("choose> ")?;
        match parse(line.trim(), group) {
            Err(why) => talk.say(&format!("  {why}")),
            Ok(chosen) if chosen.len() < group.min || chosen.len() > group.max => {
                talk.say(&format!("  choose {} to {} options", group.min, group.max));
            }
            Ok(chosen) => return Some(chosen),
        }
    }
}

fn parse(line: &str, group: &GroupEvent) -> Result<Vec<String>, String> {
    if line.is_empty() {
        let ticked = group.options.iter().filter(|option| option.selected);
        return Ok(ticked.map(|option| option.name.clone()).collect());
    }
    let mut chosen = Vec::new();
    for token in line.split([',', ' ']).filter(|token| !token.is_empty()) {
        let n: usize = token
            .parse()
            .map_err(|_| format!("`{}` is not an option number", plain(token)))?;
        let option = n
            .checked_sub(1)
            .and_then(|at| group.options.get(at))
            .ok_or_else(|| format!("there is no option {n}"))?;
        if !option.usable {
            return Err(format!("option {n} cannot be chosen"));
        }
        if !chosen.contains(&option.name) {
            chosen.push(option.name.clone());
        }
    }
    Ok(chosen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fomod::OptionEvent;
    use nvmod_install::fomod::GroupKind;

    struct Types(Vec<String>);

    impl Talk for Types {
        fn say(&mut self, line: &str) {
            self.0.push(line.to_owned());
        }

        fn read(&mut self, _prompt: &str) -> Option<String> {
            Some("1".to_owned())
        }
    }

    #[test]
    fn the_words_of_an_installer_do_not_steer_the_terminal_and_the_answer_keeps_them() {
        let name = "Red\u{9b}2J";
        let group = GroupEvent {
            id: "Look/Style".to_owned(),
            name: "Style\u{1b}[2J".to_owned(),
            kind: GroupKind::SelectExactlyOne,
            min: 1,
            max: 1,
            decided: None,
            answered: false,
            options: vec![OptionEvent {
                name: name.to_owned(),
                description: "one\u{7}\ntwo\u{1b}]0;x".to_owned(),
                image: None,
                kind: None,
                dynamic: false,
                usable: true,
                selected: false,
            }],
        };
        let mut talk = Types(Vec::new());
        assert_eq!(ask_group(&group, &mut talk).unwrap(), [name]);
        let shown = talk.0.join("\n");
        assert!(
            !shown.contains(|c: char| c.is_control() && c != '\n'),
            "{shown:?}"
        );
        assert!(
            shown.contains("Style[2J") && shown.contains("two]0;x"),
            "{shown}"
        );
    }
}
