// SPDX-License-Identifier: GPL-3.0-only
//! `nvmod picks list|set|clear` and `nvmod groups`: the asset groups of a Profile and the picks that decide which mod
//! wins each (ADR 0054). `list` and `groups` only read; `set` and `clear` write the Profile's `profile.json`.
//!
//! Exit codes: 0 done (also "nothing to clear" and "already picked"), 2 refused (the Instance, the group or the mod is
//! not usable, or `profile.json` is not readable), 5 usage.

use crate::{OK, REFUSED, USAGE, args::Args};
use nvmod_api::picks::{self as job, ChangeOutput, ListOutput, Target};
use nvmod_api::{NoProgress, Outcome};
use nvmod_assets::GroupsReport;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

const PICKS_USAGE: &str = "usage: nvmod picks list --instance <dir> [--profile <name>] [--json]\n       nvmod picks set <group> <mod> [--fallback] --instance <dir> [--profile <name>] [--json]\n       nvmod picks clear <group> [<mod>] --instance <dir> [--profile <name>] [--json]";
const GROUPS_USAGE: &str =
    "usage: nvmod groups [<group>] --instance <dir> [--profile <name>] [--json]";

/// What `nvmod picks` was asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Picks {
    List,
    Set {
        group: String,
        mod_name: String,
        fallback: bool,
    },
    Clear {
        group: String,
        mod_name: Option<String>,
    },
}

/// What every command of this file takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Common {
    pub(crate) target: Target,
    pub(crate) json: bool,
}

fn common(args: &Args) -> Option<Common> {
    Some(Common {
        target: Target {
            instance: PathBuf::from(args.option("instance")?),
            profile: args.option("profile").map(str::to_owned),
        },
        json: args.flag("json"),
    })
}

/// Parse the words after `nvmod picks`. The error is the whole usage text to print.
pub(crate) fn parse_picks(words: &[String]) -> Result<(Picks, Common), String> {
    let args = Args::parse(words, &["json", "fallback"], &["instance", "profile"])
        .map_err(|why| format!("nvmod picks: {why}\n{PICKS_USAGE}"))?;
    let usage = || PICKS_USAGE.to_owned();
    let common = common(&args).ok_or_else(usage)?;
    let words: Vec<&str> = args.positional.iter().map(String::as_str).collect();
    let picks = match words.as_slice() {
        ["list"] if !args.flag("fallback") => Picks::List,
        ["set", group, mod_name] => Picks::Set {
            group: (*group).to_owned(),
            mod_name: (*mod_name).to_owned(),
            fallback: args.flag("fallback"),
        },
        ["clear", group] if !args.flag("fallback") => Picks::Clear {
            group: (*group).to_owned(),
            mod_name: None,
        },
        ["clear", group, mod_name] if !args.flag("fallback") => Picks::Clear {
            group: (*group).to_owned(),
            mod_name: Some((*mod_name).to_owned()),
        },
        _ => return Err(usage()),
    };
    Ok((picks, common))
}

/// Parse the words after `nvmod groups`.
pub(crate) fn parse_groups(words: &[String]) -> Result<(Option<String>, Common), String> {
    let args = Args::parse(words, &["json"], &["instance", "profile"])
        .map_err(|why| format!("nvmod groups: {why}\n{GROUPS_USAGE}"))?;
    let usage = || GROUPS_USAGE.to_owned();
    let common = common(&args).ok_or_else(usage)?;
    match args.positional.as_slice() {
        [] => Ok((None, common)),
        [group] => Ok((Some(group.clone()), common)),
        _ => Err(usage()),
    }
}

pub(crate) fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let (command, common) = match parse_picks(args) {
        Ok(parsed) => parsed,
        Err(usage) => {
            let _ = writeln!(err, "{usage}");
            return USAGE;
        }
    };
    let token = crate::process_token();
    let cancelled = |err: &mut dyn Write| {
        let _ = writeln!(err, "nvmod picks: cancelled");
        REFUSED
    };
    match command {
        Picks::List => match job::list(&common.target, &mut NoProgress, &token) {
            Ok(Outcome::Done(done)) => print_list(&done, common.json, out),
            Ok(Outcome::Cancelled) => cancelled(err),
            Err(e) => refused(&e, err),
        },
        Picks::Set {
            group,
            mod_name,
            fallback,
        } => {
            let request = job::SetRequest {
                target: common.target,
                group,
                mod_name,
                fallback,
            };
            match job::set(&request, &mut NoProgress, &token) {
                Ok(Outcome::Done(done)) => print_change(&done, "set", common.json, out),
                Ok(Outcome::Cancelled) => cancelled(err),
                Err(e) => refused(&e, err),
            }
        }
        Picks::Clear { group, mod_name } => {
            let request = job::ClearRequest {
                target: common.target,
                group,
                mod_name,
            };
            match job::clear(&request, &mut NoProgress, &token) {
                Ok(Outcome::Done(done)) => print_change(&done, "clear", common.json, out),
                Ok(Outcome::Cancelled) => cancelled(err),
                Err(e) => refused(&e, err),
            }
        }
    }
}

fn refused(error: &nvmod_api::JobError, err: &mut dyn Write) -> u8 {
    let _ = writeln!(err, "nvmod picks: refused: {error}");
    REFUSED
}

pub(crate) fn run_groups(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let (group, common) = match parse_groups(args) {
        Ok(parsed) => parsed,
        Err(usage) => {
            let _ = writeln!(err, "{usage}");
            return USAGE;
        }
    };
    let request = job::GroupsRequest {
        target: common.target,
        group,
    };
    match job::groups(&request, &mut NoProgress, &crate::process_token()) {
        Ok(Outcome::Done(report)) => print_groups(&report, common.json, out),
        Ok(Outcome::Cancelled) => {
            let _ = writeln!(err, "nvmod groups: cancelled");
            REFUSED
        }
        Err(e) => {
            let _ = writeln!(err, "nvmod groups: refused: {e}");
            REFUSED
        }
    }
}

fn print_json(value: &impl serde::Serialize, out: &mut dyn Write) -> u8 {
    let _ = writeln!(
        out,
        "{}",
        serde_json::to_string_pretty(value).unwrap_or_default()
    );
    OK
}

/// The picks, one line per group: the mods strongest first.
pub(crate) fn print_list(list: &ListOutput, json: bool, out: &mut dyn Write) -> u8 {
    if json {
        return print_json(list, out);
    }
    if list.picks.is_empty() {
        let _ = writeln!(out, "nvmod picks: profile `{}`: no picks", list.profile);
    } else {
        let _ = writeln!(
            out,
            "nvmod picks: profile `{}`: {} pick(s), strongest first",
            list.profile,
            list.picks.len()
        );
        let mut seen: Vec<&str> = Vec::new();
        for pick in &list.picks {
            if seen.contains(&pick.group.as_str()) {
                continue;
            }
            seen.push(&pick.group);
            let mods: Vec<&str> = list
                .picks
                .iter()
                .filter(|p| p.group == pick.group)
                .map(|p| p.mod_id.as_str())
                .collect();
            let _ = writeln!(out, "  {}: {}", pick.group, mods.join(", "));
        }
    }
    for problem in &list.problems {
        let _ = writeln!(out, "  problem: {problem}");
    }
    OK
}

/// What `set` or `clear` did.
pub(crate) fn print_change(
    change: &ChangeOutput,
    command: &str,
    json: bool,
    out: &mut dyn Write,
) -> u8 {
    if json {
        return print_json(change, out);
    }
    let now = if change.picks.is_empty() {
        "no picks".to_owned()
    } else {
        format!("picks {} (strongest first)", change.picks.join(", "))
    };
    let line = match (command, change.changed) {
        ("clear", true) => format!(
            "{}: cleared {} pick(s); now {now}",
            change.group, change.removed
        ),
        ("clear", false) => format!("{}: no picks to clear", change.group),
        (_, true) => format!("{}: now {now}", change.group),
        (_, false) => format!("{}: no change; {now}", change.group),
    };
    let _ = writeln!(
        out,
        "nvmod picks {command}: profile `{}`: {line}",
        change.profile
    );
    OK
}

/// The groups view: per group the mods that offer files in it, then the warnings.
pub(crate) fn print_groups(report: &GroupsReport, json: bool, out: &mut dyn Write) -> u8 {
    if json {
        return print_json(report, out);
    }
    let _ = writeln!(
        out,
        "nvmod groups: rule set `{}` v{}: {} group(s) with files or picks, {} pick(s)",
        report.rule_set,
        report.rule_set_version,
        report.groups.len(),
        report.picks.len()
    );
    for group in &report.groups {
        let picked = if group.picked.is_empty() {
            String::new()
        } else {
            format!(" [picked: {}]", group.picked.join(", "))
        };
        let _ = writeln!(out, "{}: {}{picked}", group.id, group.title);
        for m in &group.mods {
            let sizes: Vec<String> = m
                .dimensions
                .iter()
                .map(|d| format!("{}x{} x{}", d.width, d.height, d.count))
                .collect();
            let formats: Vec<String> = m
                .formats
                .iter()
                .map(|f| format!("{} x{}", f.format, f.count))
                .collect();
            let mut line = format!("  {}: {} file(s), {} byte(s)", m.mod_id, m.files, m.bytes);
            if !sizes.is_empty() {
                let _ = write!(line, "; {}; {}", sizes.join(", "), formats.join(", "));
            }
            if let Some(place) = m.pick {
                let _ = write!(line, "; pick {place}");
            }
            let _ = write!(line, "; wins {}", m.wins);
            let _ = writeln!(out, "{line}");
        }
    }
    for problem in &report.problems {
        let _ = writeln!(out, "problem: {problem}");
    }
    for warning in &report.warnings {
        let _ = writeln!(out, "warning ({}): {}", warning.kind, warning.message);
    }
    for d in &report.disagreements {
        let _ = writeln!(
            out,
            "note: {} is in `{}` by its path and in `{}` by its use",
            d.path, d.path_group, d.use_group
        );
    }
    OK
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_assets::PickRow;
    use nvmod_testkit::{covers, ids};

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    fn target() -> Target {
        Target {
            instance: PathBuf::from("/i"),
            profile: None,
        }
    }

    #[test]
    fn picks_list_set_and_clear_parse_with_their_options() {
        covers(&[ids::staging::asset_groups::PICK_COMMANDS]);
        let (command, common) = parse_picks(&words("list --instance /i --json")).unwrap();
        assert_eq!(command, Picks::List);
        assert_eq!(
            common,
            Common {
                target: target(),
                json: true
            }
        );
        let (command, common) = parse_picks(&words(
            "set roads Crisp --instance /i --profile P --fallback",
        ))
        .unwrap();
        assert_eq!(
            command,
            Picks::Set {
                group: "roads".to_owned(),
                mod_name: "Crisp".to_owned(),
                fallback: true
            }
        );
        assert_eq!(common.target.profile.as_deref(), Some("P"));
        let (command, _) = parse_picks(&words("clear roads --instance /i")).unwrap();
        assert_eq!(
            command,
            Picks::Clear {
                group: "roads".to_owned(),
                mod_name: None
            }
        );
        let (command, _) = parse_picks(&words("clear roads Crisp --instance /i")).unwrap();
        assert_eq!(
            command,
            Picks::Clear {
                group: "roads".to_owned(),
                mod_name: Some("Crisp".to_owned())
            }
        );
    }

    #[test]
    fn a_picks_command_that_does_not_parse_is_a_usage_error() {
        for bad in [
            "",
            "list",
            "list --instance /i extra",
            "set roads --instance /i",
            "set roads A B --instance /i",
            "clear --instance /i",
            "clear roads A B --instance /i",
            "list --fallback --instance /i",
            "clear roads --fallback --instance /i",
            "frobnicate --instance /i",
            "list --instance",
            "list --nope --instance /i",
        ] {
            let error = parse_picks(&words(bad)).unwrap_err();
            assert!(error.contains("usage: nvmod picks list"), "{bad}: {error}");
        }
        assert!(
            parse_picks(&words("list --nope --instance /i"))
                .unwrap_err()
                .starts_with("nvmod picks: unknown option --nope")
        );
    }

    #[test]
    fn groups_parses_an_optional_group() {
        let (group, common) = parse_groups(&words("--instance /i")).unwrap();
        assert_eq!((group, common.json), (None, false));
        let (group, _) = parse_groups(&words("roads --instance /i --json")).unwrap();
        assert_eq!(group.as_deref(), Some("roads"));
        for bad in ["", "a b --instance /i", "--instance /i --fallback"] {
            assert!(parse_groups(&words(bad)).is_err(), "{bad}");
        }
    }

    fn list(picks: &[(&str, &str)], problems: &[&str]) -> ListOutput {
        ListOutput {
            schema_version: 1,
            profile: "Default".to_owned(),
            picks: picks
                .iter()
                .map(|(g, m)| PickRow {
                    group: (*g).to_owned(),
                    mod_id: (*m).to_owned(),
                })
                .collect(),
            problems: problems.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    fn text(f: impl FnOnce(&mut dyn Write) -> u8) -> (String, u8) {
        let mut out = Vec::new();
        let code = f(&mut out);
        (String::from_utf8(out).unwrap(), code)
    }

    #[test]
    fn the_list_names_each_group_once_with_its_mods_strongest_first() {
        let (shown, code) = text(|o| {
            print_list(
                &list(
                    &[("roads", "B"), ("rocks", "C"), ("roads", "A")],
                    &["the profile has no mod `C`"],
                ),
                false,
                o,
            )
        });
        assert_eq!(code, OK);
        assert_eq!(
            shown,
            "nvmod picks: profile `Default`: 3 pick(s), strongest first\n  roads: B, A\n  rocks: C\n  problem: the profile has no mod `C`\n"
        );
        let (shown, _) = text(|o| print_list(&list(&[], &[]), false, o));
        assert_eq!(shown, "nvmod picks: profile `Default`: no picks\n");
    }

    #[test]
    fn the_list_in_json_is_the_output_value() {
        let (shown, _) = text(|o| print_list(&list(&[("roads", "A")], &[]), true, o));
        let value: serde_json::Value = serde_json::from_str(&shown).unwrap();
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["picks"][0]["mod"], "A");
        assert_eq!(value["picks"][0]["group"], "roads");
    }

    fn change(changed: bool, removed: usize, picks: &[&str]) -> ChangeOutput {
        ChangeOutput {
            schema_version: 1,
            profile: "Default".to_owned(),
            group: "roads".to_owned(),
            changed,
            removed,
            picks: picks.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn set_and_clear_say_what_changed() {
        let say = |c: &ChangeOutput, command: &str| text(|o| print_change(c, command, false, o)).0;
        assert_eq!(
            say(&change(true, 0, &["A", "B"]), "set"),
            "nvmod picks set: profile `Default`: roads: now picks A, B (strongest first)\n"
        );
        assert_eq!(
            say(&change(false, 0, &["A"]), "set"),
            "nvmod picks set: profile `Default`: roads: no change; picks A (strongest first)\n"
        );
        assert_eq!(
            say(&change(true, 2, &[]), "clear"),
            "nvmod picks clear: profile `Default`: roads: cleared 2 pick(s); now no picks\n"
        );
        assert_eq!(
            say(&change(false, 0, &[]), "clear"),
            "nvmod picks clear: profile `Default`: roads: no picks to clear\n"
        );
        let json = text(|o| print_change(&change(true, 0, &["A"]), "set", true, o)).0;
        assert!(
            json.contains("\"changed\": true") && json.contains("\"picks\""),
            "{json}"
        );
    }

    #[test]
    fn the_groups_view_lists_offers_picks_wins_and_warnings() {
        use nvmod_assets::{DimensionRow, FormatRow, GroupRow, ModRow, WarningRow};
        let report = GroupsReport {
            rule_set: "shipped".to_owned(),
            rule_set_version: 1,
            picks: vec![PickRow {
                group: "roads".to_owned(),
                mod_id: "B".to_owned(),
            }],
            problems: vec!["the profile has no mod `Z`".to_owned()],
            groups: vec![GroupRow {
                id: "roads".to_owned(),
                title: "Roads".to_owned(),
                picked: vec!["B".to_owned()],
                mods: vec![
                    ModRow {
                        mod_id: "B".to_owned(),
                        files: 2,
                        bytes: 300,
                        dimensions: vec![DimensionRow {
                            width: 128,
                            height: 128,
                            count: 2,
                        }],
                        formats: vec![FormatRow {
                            format: "BC1".to_owned(),
                            count: 2,
                        }],
                        pick: Some(1),
                        wins: 2,
                    },
                    ModRow {
                        mod_id: "A".to_owned(),
                        files: 1,
                        bytes: 50,
                        dimensions: vec![],
                        formats: vec![],
                        pick: None,
                        wins: 0,
                    },
                ],
            }],
            warnings: vec![WarningRow {
                kind: "pick-wins-nothing",
                message: "m".to_owned(),
            }],
            disagreements: vec![],
        };
        let (shown, code) = text(|o| print_groups(&report, false, o));
        assert_eq!(code, OK);
        assert_eq!(
            shown,
            "nvmod groups: rule set `shipped` v1: 1 group(s) with files or picks, 1 pick(s)\nroads: Roads [picked: B]\n  B: 2 file(s), 300 byte(s); 128x128 x2; BC1 x2; pick 1; wins 2\n  A: 1 file(s), 50 byte(s); wins 0\nproblem: the profile has no mod `Z`\nwarning (pick-wins-nothing): m\n"
        );
        let (json, _) = text(|o| print_groups(&report, true, o));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["groups"][0]["mods"][0]["mod"], "B");
        assert_eq!(value["warnings"][0]["kind"], "pick-wins-nothing");
    }
}
