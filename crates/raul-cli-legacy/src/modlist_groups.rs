// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The groups of a collection on the Installed mods page (#1035), and `raul modlist enable <list> [--off]`.
//!
//! A group of the page is a separator of the Profile's `modlist.txt`. After `raul modlist install` (and so `fill`)
//! and `raul modlist enable`, the Mods of the list sit in separators named after the list's own groups, in the list's
//! order. The rules are `raul_modlist::groups` (pure); this file reads the Profile, runs nvmod's own jobs in process
//! and says what it did. A Mod the person put in a group is not moved, the person's own groups are not touched, and
//! `--off` switches the Mods off and keeps every group.

use std::io::Write;
use std::path::{Path, PathBuf};

use nvmod_api::mods::{
    Change, ChangeRequest, Place, SeparatorOp, SeparatorRequest, change, separator,
};
use nvmod_api::{CancelToken, NoProgress};
use nvmod_install::mods;
use nvmod_instance::NvmodInstance;
use raul_core::context::Context;
use raul_modlist::ModList;
use raul_modlist::groups::{Entry, Step, plan_groups};
use serde_json::json;

const USAGE_LINE: &str =
    "modlist enable takes `<list> [--off] [--instance <dir>] [--profile <name>] [--json]`";

/// What putting the Mods into groups did.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Grouped {
    /// Groups made.
    pub(crate) made: usize,
    /// Mods moved into a group.
    pub(crate) moved: usize,
}

impl Grouped {
    /// The line that says it, or `None` when nothing changed.
    pub(crate) fn note(&self) -> Option<String> {
        (self.made + self.moved > 0).then(|| {
            format!(
                "{} group{} made, {} mod{} placed in the list's groups",
                self.made,
                if self.made == 1 { "" } else { "s" },
                self.moved,
                if self.moved == 1 { "" } else { "s" }
            )
        })
    }
}

fn entries_of(root: &Path, profile: &str) -> Result<Vec<mods::ModRow>, String> {
    let instance =
        NvmodInstance::open_read_only(root).map_err(|e| format!("{}: {e}", root.display()))?;
    Ok(mods::list(&instance, profile))
}

/// Puts the Mods of `list` into the groups of the list, in `profile` of the Instance `root`. The Mods that may move
/// are the ones in `fresh` (a run has just installed them, and they sit wherever the install put them) and the ones
/// in no group; a Mod already in a group stays.
///
/// # Errors
/// The reason when the Profile cannot be read or a change was refused (for example the game is running); what was
/// done before it stays done and each change is its own journal entry.
pub(crate) fn place(
    root: &Path,
    profile: &str,
    list: &ModList,
    fresh: &[String],
) -> Result<Grouped, String> {
    let rows = entries_of(root, profile)?;
    let entries: Vec<Entry> = rows
        .iter()
        .filter(|r| r.installed || r.kind == "separator")
        .filter(|r| r.state != "foreign")
        .map(|r| Entry {
            name: r.name.clone(),
            separator: r.kind == "separator",
            group: r.group.clone(),
        })
        .collect();
    let mut names: Vec<String> = fresh.to_vec();
    names.extend(
        entries
            .iter()
            .filter(|e| !e.separator && e.group.is_none())
            .map(|e| e.name.clone()),
    );
    let mut done = Grouped::default();
    for step in plan_groups(list, &entries, &names) {
        let result = match step {
            Step::AddSeparator { label, after } => {
                let to = after.map_or(Place::Top, Place::After);
                let request = SeparatorRequest {
                    instance: root.to_path_buf(),
                    profile: Some(profile.to_owned()),
                    op: SeparatorOp::Add { label, to },
                    all_profiles: false,
                    dry_run: false,
                };
                separator(&request, &mut NoProgress, &CancelToken::new()).map(|_| done.made += 1)
            }
            Step::Move {
                name,
                separator: before,
            } => {
                let request = ChangeRequest {
                    instance: root.to_path_buf(),
                    profile: Some(profile.to_owned()),
                    change: Change::Move {
                        name,
                        to: Place::Before(before),
                    },
                    dry_run: false,
                };
                change(&request, &mut NoProgress, &CancelToken::new()).map(|_| done.moved += 1)
            }
        };
        result.map_err(|e| e.summary)?;
    }
    Ok(done)
}

struct Flags {
    list: Option<String>,
    instance: Option<PathBuf>,
    profile: Option<String>,
    off: bool,
    json: bool,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags {
        list: None,
        instance: None,
        profile: None,
        off: false,
        json: false,
    };
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let mut value = || {
            rest.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--off" => f.off = true,
            "--json" => f.json = true,
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other if f.list.is_none() => f.list = Some(other.to_owned()),
            other => return Err(format!("unexpected argument {other}")),
        }
    }
    Ok(f)
}

/// Switches the Mods of `list` that `rows` shows in the other state on (or off), as one change; their names.
fn switch(
    root: &Path,
    profile: &str,
    list: &ModList,
    rows: &[mods::ModRow],
    off: bool,
) -> Result<Vec<String>, String> {
    let wanted_state = if off { "enabled" } else { "disabled" };
    let names: Vec<String> = rows
        .iter()
        .filter(|r| r.kind == "mod" && r.installed && r.state == wanted_state)
        .filter(|r| {
            list.mods
                .iter()
                .any(|m| m.name.eq_ignore_ascii_case(&r.name))
        })
        .map(|r| r.name.clone())
        .collect();
    if names.is_empty() {
        return Ok(names);
    }
    let request = ChangeRequest {
        instance: root.to_path_buf(),
        profile: Some(profile.to_owned()),
        change: if off {
            Change::Disable {
                mods: names.clone(),
            }
        } else {
            Change::Enable {
                mods: names.clone(),
            }
        },
        dry_run: false,
    };
    change(&request, &mut NoProgress, &CancelToken::new()).map_err(|e| e.summary)?;
    Ok(names)
}

/// `raul modlist enable ...`; `args` are the words after `enable`. Switches the installed Mods of the list on (or off
/// with `--off`) as one change, then puts the ones that are in no group into the list's groups.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    let Some(name) = flags.list.as_deref() else {
        return crate::usage(err, &format!("modlist enable needs a list\n{USAGE_LINE}"));
    };
    let refuse = |err: &mut dyn Write, why: String| {
        let _ = writeln!(err, "raul modlist enable: refused: {why}");
        crate::REFUSED
    };
    let list = match crate::modlist::load(name) {
        Ok(l) => l,
        Err(why) => return refuse(err, why),
    };
    let Some(root) = flags
        .instance
        .clone()
        .or_else(|| crate::lod::configured_instance(ctx))
    else {
        return refuse(
            err,
            "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`".into(),
        );
    };
    let profile = match NvmodInstance::open_read_only(&root)
        .map_err(|e| format!("{}: {e}", root.display()))
        .and_then(|i| {
            i.resolve_profile(flags.profile.as_deref())
                .map_err(|e| e.to_string())
        }) {
        Ok(p) => p,
        Err(why) => return refuse(err, why),
    };
    let rows = match entries_of(&root, &profile) {
        Ok(r) => r,
        Err(why) => return refuse(err, why),
    };
    let to_switch = match switch(&root, &profile, &list, &rows, flags.off) {
        Ok(names) => names,
        Err(why) => return refuse(err, why),
    };
    let (grouped, failed) = match place(&root, &profile, &list, &[]) {
        Ok(g) => (g, None),
        Err(why) => (Grouped::default(), Some(why)),
    };
    let verb = if flags.off {
        "switched off"
    } else {
        "switched on"
    };
    let text = if flags.json {
        let doc = json!({ "list": list.id, "profile": profile, "switched": to_switch,
            "action": if flags.off { "disable" } else { "enable" },
            "groups_made": grouped.made, "moved": grouped.moved, "grouping_failed": failed });
        format!(
            "{}\n",
            serde_json::to_string_pretty(&doc).unwrap_or_default()
        )
    } else {
        let mut s = format!(
            "{}: {} mod(s) {verb} in {profile}\n",
            list.name,
            to_switch.len()
        );
        if let Some(note) = grouped.note() {
            s.push_str(&note);
            s.push('\n');
        }
        s
    };
    if let Some(why) = &failed {
        let _ = writeln!(err, "raul modlist enable: could not group the mods: {why}");
    }
    let code = crate::write_or_fail(out, err, &text);
    if code != crate::OK {
        code
    } else if failed.is_some() {
        crate::FAILED
    } else {
        crate::OK
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_note_says_what_was_done_and_is_silent_when_nothing_was() {
        assert_eq!(Grouped::default().note(), None);
        assert_eq!(
            Grouped { made: 1, moved: 2 }.note().as_deref(),
            Some("1 group made, 2 mods placed in the list's groups")
        );
        assert_eq!(
            Grouped { made: 3, moved: 1 }.note().as_deref(),
            Some("3 groups made, 1 mod placed in the list's groups")
        );
    }

    #[test]
    fn enable_flags_are_read_and_a_stray_option_is_refused() {
        let args = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let f = parse(&args(&[
            "tiny",
            "--off",
            "--profile",
            "P",
            "--instance",
            "/i",
        ]))
        .unwrap();
        assert!(f.off && !f.json);
        assert_eq!(f.list.as_deref(), Some("tiny"));
        assert_eq!(f.profile.as_deref(), Some("P"));
        assert!(parse(&args(&["--nope"])).is_err());
        assert!(parse(&args(&["a", "b"])).is_err());
        assert!(parse(&args(&["--profile"])).is_err());
    }
}
