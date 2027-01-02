// SPDX-License-Identifier: GPL-3.0-only

//! Which Mod wins for a group of files: `raul picks`.
//!
//! Each job is a job of `nvmod-api` with the name of an Instance in the place of its folder; the rules are there. A pick is
//! in the record of the Profile and not in the journal, so the text of a change says how to take it back.

use std::path::Path;
use std::sync::Arc;

use nvmod_api::Outcome;
use nvmod_api::picks::{self as api, ChangeOutput, ListOutput, RulesOutput, Target};
use raul_job::{Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::family::Family;
use crate::instance::{Changed, Shown, changing, clean, names_instance, reading};

const PAGE: &str = "asset-groups-and-picks";

const ASKS: &str = "The command shows what it would change and asks first; --yes does not ask and --dry-run only shows.";

/// What `picks list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `picks groups` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct GroupsRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Only this group. Without it, every group that has files or picks.
    pub group: Option<String>,
}

/// What `picks set` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The group of files, by its id, such as `roads`.
    pub group: String,
    /// The mod that wins the group, as the mod list names it.
    pub name: String,
    /// Make it the weakest pick of the group, for the files that the others do not have.
    #[serde(default)]
    pub fallback: bool,
}

/// What `picks clear` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClearRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The group of files, by its id, such as `roads`.
    pub group: String,
    /// Only the pick of this mod. Without it, every pick of the group.
    #[serde(default)]
    pub name: Option<String>,
}

/// What `picks rules` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct RulesRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
}

names_instance!(
    ListRequest,
    GroupsRequest,
    SetRequest,
    ClearRequest,
    RulesRequest
);

/// The picks of one group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct GroupPicks {
    /// The id of the group.
    pub group: String,
    /// The picked mods, the strongest first.
    pub mods: Vec<String>,
}

/// The picks of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Listed {
    /// The Profile.
    pub profile: String,
    /// The groups that have a pick.
    pub picks: Vec<GroupPicks>,
    /// Picks that fit no group or no enabled mod, and asset rules that are not in use, one sentence each.
    pub problems: Vec<String>,
}

/// What one mod has in a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Offer {
    /// The mod.
    pub name: String,
    /// How many textures and meshes it has in the group.
    pub files: u64,
    /// Their size in bytes.
    pub bytes: u64,
    /// The sizes of its textures, as `width x height`, with how many there are of each.
    pub sizes: Vec<Counted>,
    /// The formats of its textures, with how many there are of each.
    pub formats: Vec<Counted>,
    /// Its place among the picks of the group, 1 for the strongest. None when it is not picked.
    pub pick: Option<u64>,
    /// How many files of the group it wins.
    pub wins: u64,
}

/// How many there are of something.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Counted {
    /// What it is.
    pub what: String,
    /// How many.
    pub count: u64,
}

/// One group of files.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Group {
    /// Its id.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The picked mods, the strongest first.
    pub picked: Vec<String>,
    /// The mods that have files in it.
    pub mods: Vec<Offer>,
}

/// A file whose folder says one group and whose use says another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Disagreement {
    /// The path of the file.
    pub path: String,
    /// The group its folder says.
    pub by_path: String,
    /// The group its use says.
    pub by_use: String,
}

/// What the mods of a Profile have in each group, and who wins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Offers {
    /// The groups that have files or picks.
    pub groups: Vec<Group>,
    /// Picks and rules that cannot be used, and archives that the game does not load.
    pub problems: Vec<String>,
    /// Picks that do nothing, and meshes that may not fit the texture that wins.
    pub warnings: Vec<String>,
    /// Files whose folder and use say different groups.
    pub disagreements: Vec<Disagreement>,
}

/// The asset rules of an Instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Rules {
    /// Where the file with your own rules is, or would be.
    pub file: String,
    /// Whether there is such a file.
    pub exists: bool,
    /// Why the file is not in use, when it is there and has a mistake.
    pub problem: Option<String>,
    /// The groups that can be picked.
    pub groups: Vec<RuleGroup>,
}

/// A group that can be picked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct RuleGroup {
    /// Its id.
    pub id: String,
    /// Its title.
    pub title: String,
}

fn target(folder: &Path, profile: Option<&String>) -> Target {
    Target {
        instance: folder.to_owned(),
        profile: profile.cloned(),
    }
}

fn listed(list: ListOutput) -> Listed {
    let mut picks: Vec<GroupPicks> = Vec::new();
    for pick in list.picks {
        match picks.iter_mut().find(|group| group.group == pick.group) {
            Some(group) => group.mods.push(pick.mod_id),
            None => picks.push(GroupPicks {
                group: pick.group,
                mods: vec![pick.mod_id],
            }),
        }
    }
    Listed {
        profile: list.profile,
        picks,
        problems: list.problems,
    }
}

fn listed_text(list: &Listed) -> String {
    let mut lines = vec![if list.picks.is_empty() {
        format!("the Profile `{}` has no picks", list.profile)
    } else {
        format!(
            "the picks of the Profile `{}`, the strongest first",
            list.profile
        )
    }];
    lines.extend(
        list.picks
            .iter()
            .map(|group| format!("  {}: {}", group.group, group.mods.join(", "))),
    );
    lines.extend(
        list.problems
            .iter()
            .map(|problem| format!("problem: {problem}")),
    );
    lines.join("\n")
}

fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ListRequest, Listed>(
        &["picks", "list"],
        "Show which mods are picked for which group of files.",
        "Shows the picks of a Profile: for each group of files, such as roads or rocks, the mods that win it whatever their \
         priority. It also names picks that no longer fit. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &ListRequest, progress, cancel| {
            api::list(&target(folder, request.profile.as_ref()), progress, cancel)
        },
        |_, list| listed(list),
        listed_text,
        clean,
    ))
}

fn grouped(report: api::GroupsReport) -> Offers {
    let offer = |row: api::ModRow| Offer {
        name: row.mod_id,
        files: row.files,
        bytes: row.bytes,
        sizes: row
            .dimensions
            .iter()
            .map(|size| Counted {
                what: format!("{}x{}", size.width, size.height),
                count: size.count,
            })
            .collect(),
        formats: row
            .formats
            .into_iter()
            .map(|format| Counted {
                what: format.format,
                count: format.count,
            })
            .collect(),
        pick: row.pick.map(|place| place as u64),
        wins: row.wins,
    };
    Offers {
        groups: report
            .groups
            .into_iter()
            .map(|group| Group {
                id: group.id,
                title: group.title,
                picked: group.picked,
                mods: group.mods.into_iter().map(offer).collect(),
            })
            .collect(),
        problems: report.problems,
        warnings: report
            .warnings
            .into_iter()
            .map(|warning| warning.message)
            .collect(),
        disagreements: report
            .disagreements
            .into_iter()
            .map(|file| Disagreement {
                path: file.path,
                by_path: file.path_group,
                by_use: file.use_group,
            })
            .collect(),
    }
}

fn offer_text(offer: &Offer) -> String {
    let mut parts = vec![format!(
        "  {}: {}, {}",
        offer.name,
        crate::instance::plural(offer.files, "file"),
        crate::packages::size(offer.bytes)
    )];
    for counted in [&offer.sizes, &offer.formats] {
        if !counted.is_empty() {
            let all: Vec<String> = counted
                .iter()
                .map(|of| format!("{} ({})", of.what, of.count))
                .collect();
            parts.push(all.join(", "));
        }
    }
    if let Some(place) = offer.pick {
        parts.push(format!("pick {place}"));
    }
    parts.push(format!("wins {}", offer.wins));
    parts.join("; ")
}

fn groups_text(shown: &Offers) -> String {
    let mut lines = Vec::new();
    for group in &shown.groups {
        let picked = if group.picked.is_empty() {
            String::new()
        } else {
            format!(" [picked: {}]", group.picked.join(", "))
        };
        lines.push(format!("{}: {}{picked}", group.id, group.title));
        lines.extend(group.mods.iter().map(offer_text));
    }
    if lines.is_empty() {
        lines.push("no enabled mod has a texture or a mesh, and nothing is picked".to_owned());
    }
    lines.extend(
        shown
            .problems
            .iter()
            .map(|problem| format!("problem: {problem}")),
    );
    lines.extend(
        shown
            .warnings
            .iter()
            .map(|warning| format!("warning: {warning}")),
    );
    lines.extend(shown.disagreements.iter().map(|file| {
        format!(
            "note: {} is in `{}` by its folder and in `{}` by its use",
            file.path, file.by_path, file.by_use
        )
    }));
    lines.join("\n")
}

fn groups(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<GroupsRequest, Offers>(
        &["picks", "groups"],
        "Show what each mod has in each group of files, and who wins.",
        "Reads the textures and meshes of the enabled mods and shows them by group: how many files each mod has, their size, \
         the sizes and formats of the textures, and how many files of the group the mod wins. It warns about picks that do \
         nothing and about meshes that may not fit the texture that wins. It reads only.",
        PAGE,
    )
    .positional("group")
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &GroupsRequest, progress, cancel| {
            let groups = api::GroupsRequest {
                target: target(folder, request.profile.as_ref()),
                group: request.group.clone(),
            };
            api::groups(&groups, progress, cancel)
        },
        |_, report| grouped(report),
        groups_text,
        clean,
    ))
}

/// What a change of the picks says. `how` is the change itself, `back` how to take it back.
fn change_shown(done: &ChangeOutput, how: String, back: String) -> Shown {
    let mut lines = Vec::new();
    if done.changed {
        lines.push(how);
        lines.push(if done.picks.is_empty() {
            format!("`{}` then follows the priority of the mods", done.group)
        } else {
            format!(
                "`{}` then has these picks, the strongest first: {}",
                done.group,
                done.picks.join(", ")
            )
        });
        lines.push(
            "the game gets it when the mods of the Profile are prepared again: at its next start, or now with `raul profile stage`"
                .to_owned(),
        );
        lines.push(back);
    }
    Shown {
        profile: Some(done.profile.clone()),
        lines,
        undo: false,
    }
}

/// A change of the picks with the names it was asked for.
#[derive(Debug, Serialize)]
struct Asked<R> {
    #[serde(flatten)]
    done: ChangeOutput,
    #[serde(skip)]
    request: R,
}

fn asked<R: Clone>(ran: Outcome<ChangeOutput>, request: &R) -> Outcome<Asked<R>> {
    match ran {
        Outcome::Done(done) => Outcome::Done(Asked {
            done,
            request: request.clone(),
        }),
        Outcome::Cancelled => Outcome::Cancelled,
    }
}

fn set_shown(asked: &Asked<SetRequest>) -> Shown {
    let (group, name) = (&asked.request.group, &asked.request.name);
    let place = if asked.request.fallback {
        "the weakest"
    } else {
        "the strongest"
    };
    change_shown(
        &asked.done,
        format!(
            "pick `{name}` for the group `{group}` in the Profile `{}`, as {place} pick",
            asked.done.profile
        ),
        format!("`raul picks clear {group} \"{name}\"` takes the pick away again"),
    )
}

fn set(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SetRequest, Changed>(
        &["picks", "set"],
        "Pick the mod that wins a group of files.",
        &format!(
            "Makes one mod win a group of files in this Profile, such as roads or rocks, whatever its priority. Files that it \
             does not have go to the next pick, and then to the mod with the highest priority. `raul picks groups` shows the \
             groups and what each mod has in them. {ASKS} `raul picks clear` takes a pick away again."
        ),
        PAGE,
    )
    .positional("group")
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SetRequest, dry_run, progress, cancel| {
            let change = api::SetRequest {
                target: target(folder, request.profile.as_ref()),
                group: request.group.clone(),
                mod_name: request.name.clone(),
                fallback: request.fallback,
            };
            let run = if dry_run { api::plan_set } else { api::set };
            Ok(asked(run(&change, progress, cancel)?, request))
        },
        set_shown,
    )
}

fn clear_shown(asked: &Asked<ClearRequest>) -> Shown {
    let (group, done) = (&asked.request.group, &asked.done);
    let how = match &asked.request.name {
        Some(name) => format!(
            "take the pick of `{name}` for the group `{group}` away in the Profile `{}`",
            done.profile
        ),
        None if done.removed == 1 => format!(
            "take the only pick of the group `{group}` away in the Profile `{}`",
            done.profile
        ),
        None => format!(
            "take all {} of the group `{group}` away in the Profile `{}`",
            crate::instance::plural(done.removed, "pick"),
            done.profile
        ),
    };
    change_shown(
        done,
        how,
        format!("`raul picks set {group} <mod>` picks a mod again"),
    )
}

fn clear_picks(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ClearRequest, Changed>(
        &["picks", "clear"],
        "Take the picks of a group away.",
        &format!(
            "Takes the pick of one mod for a group away, or every pick of the group when no mod is named. The group then \
             follows the picks that are left, and the priority of the mods. No file of a mod changes. {ASKS}"
        ),
        PAGE,
    )
    .positional("group")
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ClearRequest, dry_run, progress, cancel| {
            let change = api::ClearRequest {
                target: target(folder, request.profile.as_ref()),
                group: request.group.clone(),
                mod_name: request.name.clone(),
            };
            let run = if dry_run { api::plan_clear } else { api::clear };
            Ok(asked(run(&change, progress, cancel)?, request))
        },
        clear_shown,
    )
}

fn ruled(rules: RulesOutput) -> Rules {
    Rules {
        file: rules.file.display().to_string(),
        exists: rules.exists,
        problem: rules.problem,
        groups: rules
            .groups
            .into_iter()
            .map(|group| RuleGroup {
                id: group.id,
                title: group.title,
            })
            .collect(),
    }
}

fn rules_text(rules: &Rules) -> String {
    let mut lines = vec![match (&rules.problem, rules.exists) {
        (Some(why), _) => format!(
            "your own rules have a mistake: {why}\nthe file: {}",
            rules.file
        ),
        (None, true) => format!(
            "your own rules are in use, before those that Raul ships: {}",
            rules.file
        ),
        (None, false) => format!(
            "only the rules that Raul ships are in use; your own would be in {}",
            rules.file
        ),
    }];
    lines.push("the groups that can be picked:".to_owned());
    lines.extend(
        rules
            .groups
            .iter()
            .map(|group| format!("  {}: {}", group.id, group.title)),
    );
    lines.join("\n")
}

fn rules_verdict(rules: &Rules) -> Verdict {
    if rules.problem.is_some() {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

fn rules(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<RulesRequest, Rules>(
        &["picks", "rules"],
        "Show the rules that sort files into groups, and check your own.",
        "Shows which groups there are, and whether the file with your own rules is there and in use. A file with a mistake is \
         not used at all: the command then says what is wrong and exits with 1. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, _: &RulesRequest, progress, cancel| api::rules(folder, progress, cancel),
        |_, rules| ruled(rules),
        rules_text,
        rules_verdict,
    ))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(&["picks"], "Choose which mod wins for a group of files.")
        .job(list(env)?)
        .job(groups(env)?)
        .job(set(env)?)
        .job(clear_picks(env)?)
        .job(rules(env)?))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::instance::UNDO;
    use crate::instance::tests::World;

    /// A file that the shipped rules sort into the group `roads`.
    const ROAD: &str = "textures/landscape/roads/road_a.dds";

    /// `Alpha` and `Beta` both have the road.
    fn world() -> World {
        let world = World::new();
        for name in ["Alpha", "Beta"] {
            world.write(&format!("mods/{name}/{ROAD}"), name.as_bytes());
        }
        world
    }

    fn staged_road(world: &World) -> String {
        world.ok(&["profile", "stage"], json!({}));
        world.text(&format!("staging/Default/data/{ROAD}"))
    }

    #[test]
    fn a_pick_wins_its_group_whatever_the_priority_until_it_is_cleared() {
        let world = world();
        assert_eq!(staged_road(&world), "Alpha", "the highest priority");
        let of_beta = json!({"group": "roads", "name": "Beta"});
        let plan = world.plan(&["picks", "set"], of_beta.clone());
        assert_eq!(
            plan.changes[0],
            "pick `Beta` for the group `roads` in the Profile `Default`, as the strongest pick"
        );
        let done = world.ok(&["picks", "set"], of_beta.clone());
        assert!(
            done.text.contains("`raul picks clear roads \"Beta\"`"),
            "{}",
            done.text
        );
        assert!(
            !done.text.contains(UNDO),
            "a pick is not in the journal: {}",
            done.text
        );
        assert_eq!(staged_road(&world), "Beta");
        assert_eq!(world.plan(&["picks", "set"], of_beta).changes, [""; 0]);

        world.ok(
            &["picks", "set"],
            json!({"group": "roads", "name": "Alpha", "fallback": true}),
        );
        let list = world.ok(&["picks", "list"], json!({}));
        assert_eq!(
            list.text,
            "the picks of the Profile `Default`, the strongest first\n  roads: Beta, Alpha"
        );
        let shown = world.ok(&["picks", "groups"], json!({"group": "roads"}));
        assert!(
            shown.text.contains(" [picked: Beta, Alpha]\n"),
            "{}",
            shown.text
        );
        assert_eq!(shown.value["groups"][0]["mods"][1]["pick"], 1);
        assert_eq!(shown.value["groups"][0]["mods"][1]["wins"], 1);

        let done = world.ok(&["picks", "clear"], json!({"group": "roads"}));
        assert!(
            done.text
                .starts_with("done: take all 2 picks of the group `roads` away")
        );
        assert_eq!(
            world
                .plan(&["picks", "clear"], json!({"group": "roads"}))
                .changes,
            [""; 0]
        );
        let list = world.ok(&["picks", "list"], json!({}));
        assert_eq!(list.text, "the Profile `Default` has no picks");
        assert_eq!(staged_road(&world), "Alpha");
    }

    #[test]
    fn a_pick_for_no_group_or_for_a_mod_that_is_off_is_refused() {
        let world = world();
        for request in [
            json!({"group": "nowhere", "name": "Alpha"}),
            json!({"group": "roads", "name": "Gamma"}),
            json!({"group": "roads", "name": "Nope"}),
        ] {
            world.refused(&["picks", "set"], request);
        }
        world.refused(&["picks", "groups"], json!({"group": "nowhere"}));
    }

    #[test]
    fn the_rules_of_the_player_add_a_group_and_a_mistake_in_them_is_told() {
        let world = world();
        let rules = || world.ok(&["picks", "rules"], json!({}));
        assert_eq!(
            (rules().verdict, rules().value["exists"].clone()),
            (Verdict::Clean, json!(false))
        );
        let own = "schema_version = 1\nid = \"mine\"\nrule_set_version = 1\ntitle = \"Mine\"\n\
                   [[group]]\nid = \"signs\"\ntitle = \"Signs\"\n\
                   [[rule]]\ngroup = \"signs\"\nname = \"*sign*\"\n";
        world.write("asset-rules.toml", own.as_bytes());
        let used = rules();
        assert!(
            used.text.starts_with("your own rules are in use"),
            "{}",
            used.text
        );
        assert!(used.text.contains("\n  signs: Signs"), "{}", used.text);
        world.ok(&["picks", "set"], json!({"group": "signs", "name": "Beta"}));

        world.write("asset-rules.toml", b"not rules");
        let wrong = rules();
        assert_eq!(wrong.verdict, Verdict::Problem);
        assert!(
            wrong.text.starts_with("your own rules have a mistake: "),
            "{}",
            wrong.text
        );
        assert!(!wrong.text.contains("signs"), "{}", wrong.text);
    }
}
