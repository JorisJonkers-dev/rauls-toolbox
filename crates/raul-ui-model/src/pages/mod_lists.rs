// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
// Seeded-Long-File: 2026-12-14
//! The toolkit-free state of the Mod lists tab of the Mods page (ADR-0023, #690): the lists raul carries
//! (`raul modlist list`), what is in one (`modlist show`), what the Profile has and lacks of it (`modlist plan`), what an
//! install would put in (`modlist install --dry-run`), the install itself, and the files a person downloads by hand
//! (`modlist watch`).
//!
//! Every number and name on the page comes from those answers. The rows of a plan are the list's own Mods, in the
//! list's own order; nothing here makes up an id, a size or a file name.

use super::settings::Command;
use serde_json::Value;

/// The pages "Open next N pages" opens at once.
pub const OPEN_AT_ONCE: usize = 10;

/// `raul modlist list`: the lists raul carries.
pub fn list_command() -> Command {
    Command::read("modlist-list", 2, &["modlist", "list"])
}

/// `raul modlist show <list>`: what is in a list.
pub fn show_command(list: &str) -> Command {
    Command::read("modlist-show", 2, &["modlist", "show", list])
}

/// `raul modlist plan <list> --instance <dir> [--profile <name>]`: what the Profile has and lacks.
pub fn plan_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "plan", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    Command::read("modlist-plan", 2, &words)
}

/// `raul modlist masters --instance <dir> [--profile <name>] --json`: the plugins of the Mods the Profile has and the
/// masters their headers name.
pub fn masters_command(instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "masters", "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    Command::read("modlist-masters", 2, &words)
}

/// `raul modlist install <list> ... --dry-run`: what an install would put in; nothing is written.
pub fn preview_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    super::setup::list_preview_command(list, instance, profile)
}

/// `raul modlist install <list> ... --no-sort`: puts in the Mods whose archive is in the downloads folder, in the
/// list's order. The sort of the plugins is the Load order page's.
pub fn install_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    super::setup::list_install_command(list, instance, profile)
}

/// `raul modlist watch <list> ... --once [--fetch]`: takes in the archives of the list that are in the download folders
/// now and, with `fetch`, downloads the files whose entry gives a direct link.
pub fn watch_command(list: &str, instance: &str, profile: Option<&str>, fetch: bool) -> Command {
    let mut words = vec!["modlist", "watch", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    words.push("--once");
    if fetch {
        words.push("--fetch");
    }
    Command::read("modlist-watch", 2, &words)
}

/// Whether any Mod of the plan still has to be downloaded, so the download folders are worth a look now and then.
pub fn has_files_to_get(rows: &[PlanRow]) -> bool {
    rows.iter().any(|r| r.row == Row::ToDownload)
}

/// The files page of a mod.pub mod, from any of its addresses (`https://mod.pub/falloutnv/27-skill-book-checklist`,
/// `https://mod.pub/falloutnv/27/files`). mod.pub needs a login and its terms forbid automated downloads, so the
/// Toolbox only opens this page and picks the file up from Downloads.
pub fn modpub_files_page(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://mod.pub/")
        .or_else(|| url.strip_prefix("https://www.mod.pub/"))?;
    let mut parts = rest.split(['/', '?', '#']);
    let game = parts.next().filter(|g| !g.is_empty())?;
    let id: String = parts
        .next()?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!id.is_empty()).then(|| format!("https://mod.pub/{game}/{id}/files"))
}

/// The steps a mod.pub download takes, as one text (a sentence for each step).
pub const MODPUB_STEPS: &str =
    "Open the files page. Log in. Click \"Manual download\". The file is picked up from Downloads.";

/// The site of an address, as a person reads it: `moddb.com` for `http://www.moddb.com/mods/x`.
pub fn site_of(page: &str) -> Option<String> {
    let rest = page.split_once("://")?.1;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.strip_prefix("www.").unwrap_or(host);
    (!host.is_empty()).then(|| host.to_owned())
}

/// `raul modlist export --instance <dir> [--profile <name>] --name <text> --id <slug> -o <file>`: writes the Profile
/// as a Mod list file; the Instance is only read.
pub fn export_command(
    instance: &str,
    profile: Option<&str>,
    name: &str,
    id: &str,
    file: &str,
    ttw: bool,
) -> Command {
    let mut words = vec!["modlist", "export", "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    let target = if ttw { "ttw" } else { "vanilla" };
    words.extend(["--name", name, "--id", id, "--target", target, "-o", file]);
    Command::read("modlist-export", 2, &words)
}

/// `raul modlist enable <list> [--off] --instance <dir> [--profile <name>]`: switches the Mods of the list that the
/// Profile has on (or off) as one change, and puts the ones in no group into the list's own groups on the Installed
/// page. The groups stay when the Mods are switched off.
pub fn enable_command(list: &str, instance: &str, profile: Option<&str>, on: bool) -> Command {
    let mut words = vec!["modlist", "enable", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    if !on {
        words.push("--off");
    }
    Command::write("modlist-enable", 2, &words)
}

/// `raul profile create --name <name> --instance <dir>`: a new Profile, for a collection added as everything on.
pub fn profile_create_command(instance: &str, name: &str) -> Command {
    Command::write(
        "profile-create",
        2,
        &["profile", "create", "--name", name, "--instance", instance],
    )
}

/// `raul lod generate --instance <dir>`: builds the generated LOD with the Profile's own settings.
pub fn lod_command(instance: &str) -> Command {
    Command::write(
        "lod-generate",
        2,
        &["lod", "generate", "--instance", instance],
    )
}

/// `raul modlist nexus <link> --json`: reads a Nexus collection and says what it holds. Nothing changes.
pub fn nexus_check_command(link: &str) -> Command {
    Command::read("modlist-nexus-check", 2, &["modlist", "nexus", link])
}

/// `raul modlist nexus <link> --save [--all-enabled]`: saves the collection as a Mod list in the Toolbox.
pub fn nexus_save_command(link: &str, all_enabled: bool) -> Command {
    let mut words = vec!["modlist", "nexus", link, "--save"];
    if all_enabled {
        words.push("--all-enabled");
    }
    Command::write("modlist-nexus-save", 2, &words)
}

/// The install's own document in what a command printed. `raul modlist fill --json` ends with a `done` line that
/// carries it; any other answer is read as it is.
#[must_use]
pub fn install_text(stdout: &str) -> String {
    let done = stdout
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v.get("stream").and_then(Value::as_str) == Some(crate::events::FILL_STREAM));
    match done.and_then(|v| v.get("install").cloned()) {
        Some(install) => install.to_string(),
        None => stdout.to_owned(),
    }
}

/// How a download run (`raul modlist fill --json`) ended, read from its `start` and `done` lines.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FillOutcome {
    /// How many files the run set out to fetch.
    pub to_fetch: usize,
    /// How many files are in place now (fetched, or there already and intact).
    pub in_place: usize,
    /// The files that failed, each with the reason.
    pub failed: Vec<(String, String)>,
    /// The mods left for a hand download, each with why.
    pub by_hand: Vec<(String, String)>,
    /// Why the run ended before the end of its list, when it did.
    pub stopped: Option<String>,
}

/// The outcome of a download run in what it printed, or `None` when it printed no `done` line.
#[must_use]
pub fn parse_fill(stdout: &str) -> Option<FillOutcome> {
    let mut out = FillOutcome::default();
    let mut done = false;
    for line in stdout.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v.get("stream").and_then(Value::as_str) != Some(crate::events::FILL_STREAM) {
            continue;
        }
        let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
        match v.get("event").and_then(Value::as_str) {
            Some("start") => {
                out.to_fetch = v
                    .get("to_fetch")
                    .and_then(Value::as_u64)
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(0);
            }
            Some("done") => {
                done = true;
                let list = |key: &str| {
                    v.get(key)
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default()
                };
                out.in_place = list("in_place").len();
                out.failed = list("failed")
                    .iter()
                    .map(|f| {
                        (
                            text(f, "name").unwrap_or_default(),
                            text(f, "reason").unwrap_or_default(),
                        )
                    })
                    .collect();
                out.by_hand = list("by_hand")
                    .iter()
                    .map(|h| {
                        (
                            text(h, "name").unwrap_or_default(),
                            text(h, "why")
                                .or_else(|| text(h, "page"))
                                .unwrap_or_default(),
                        )
                    })
                    .collect();
                out.stopped = text(&v, "stopped");
            }
            _ => {}
        }
    }
    done.then_some(out)
}

/// What `raul modlist nexus --json` says about a collection before it is added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NexusCheck {
    /// The collection's id (its slug), which names the saved list.
    pub id: String,
    /// The collection's name.
    pub name: String,
    /// The revision number.
    pub revision: u64,
    /// How many mods it names.
    pub mods: usize,
    /// The total size in bytes.
    pub bytes: u64,
    /// Whether it needs Tale of Two Wastelands.
    pub needs_ttw: bool,
    /// Where the saved list went, once it was saved.
    pub saved: Option<String>,
}

/// Reads what `raul modlist nexus --json` printed.
///
/// # Errors
/// When it is not a collection answer.
pub fn parse_nexus(stdout: &str) -> Result<NexusCheck, String> {
    let v = json(stdout)?;
    Ok(NexusCheck {
        id: text(&v, "slug").ok_or("the answer names no slug")?,
        name: text(&v, "name").ok_or("the answer names no name")?,
        revision: v.get("revision").and_then(Value::as_u64).unwrap_or(0),
        mods: v
            .get("mods")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0),
        bytes: v.get("total_size").and_then(Value::as_u64).unwrap_or(0),
        needs_ttw: text(&v, "target").as_deref() == Some("ttw"),
        saved: text(&v, "saved"),
    })
}

/// One list of `raul modlist list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// The id the other commands take.
    pub id: String,
    /// What a person reads.
    pub name: String,
    /// How many Mods it has.
    pub mods: usize,
    /// Whether the Toolbox carries it (`false` for a collection a person saved or added from Nexus).
    pub bundled: bool,
}

/// Reads what `raul modlist list --json` printed.
///
/// # Errors
/// When it is not that document.
pub fn parse_lists(stdout: &str) -> Result<Vec<Summary>, String> {
    let v = json(stdout)?;
    let rows = v
        .get("lists")
        .and_then(Value::as_array)
        .ok_or("the answer has no lists")?;
    rows.iter()
        .map(|r| {
            Ok(Summary {
                id: text(r, "id").ok_or("a list has no id")?,
                name: text(r, "name").ok_or("a list has no name")?,
                mods: count(r, "mods"),
                bundled: r.get("bundled").and_then(Value::as_bool).unwrap_or(true),
            })
        })
        .collect()
}

/// Where a Mod comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// A file on Nexus Mods.
    Nexus,
    /// A direct download from another site, checked by its hash.
    Site,
    /// A file the person finds.
    ByHand,
    /// Built from the person's own files (Tale of Two Wastelands).
    Tool,
    /// Generated by a Component once the others are in.
    Generated,
    /// One of raul's own add-ons.
    Addon,
}

impl Where {
    /// What the row says.
    pub fn label(self) -> &'static str {
        match self {
            Where::Nexus => "Nexus Mods",
            Where::Site => "Mod site",
            Where::ByHand => "By hand",
            Where::Tool => "Built from your files",
            Where::Generated => "Built by the Toolbox",
            Where::Addon => "Made by raul",
        }
    }

    /// Whether there is nothing to download.
    pub fn is_built(self) -> bool {
        matches!(self, Where::Tool | Where::Generated | Where::Addon)
    }
}

/// One Mod of a list, as `raul modlist show` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListMod {
    /// Its id in the list.
    pub id: String,
    /// Its folder name.
    pub name: String,
    /// The id of its group.
    pub group: Option<String>,
    /// Whether the list leaves it on.
    pub enabled: bool,
    /// Why the list switches it off.
    pub why_off: Option<String>,
    /// Where it comes from.
    pub from: Where,
    /// The archive's name, when the list knows it.
    pub file: Option<String>,
    /// The archive's size in bytes, when the list knows it.
    pub size: Option<u64>,
    /// The page to open: the Mod's Nexus page, its site, or the by-hand source.
    pub page: Option<String>,
    /// What the person does to get it, in words for them (the list's `how`); the maintainer's `note` is never read.
    pub how: Option<String>,
    /// The names of the Mods whose files this one's plugins need first (their masters). Such a Mod is not switched
    /// on while one of them is not in the Profile.
    pub needs: Vec<String>,
}

/// A group of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// Its id.
    pub id: String,
    /// What a person reads.
    pub title: String,
}

/// A list, as `raul modlist show` reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListDoc {
    /// The id.
    pub id: String,
    /// The name.
    pub name: String,
    /// What it says about itself.
    pub description: Option<String>,
    /// The games it needs, for example `fnv`.
    pub requires: Vec<String>,
    /// Its groups, in order.
    pub groups: Vec<Group>,
    /// Its Mods, in the list's order (the first goes in first).
    pub mods: Vec<ListMod>,
}

impl ListDoc {
    /// Whether the list needs Tale of Two Wastelands: it has a Mod that a Component builds from the person's own
    /// files, and Tale of Two Wastelands is the one such Mod a list can hold (`ttwright-rs`).
    pub fn needs_ttw(&self) -> bool {
        self.mods.iter().any(|m| m.from == Where::Tool)
    }

    /// The size of the archives together, when the list knows the size of every one it has to download.
    pub fn total_bytes(&self) -> Option<u64> {
        let mut total = 0_u64;
        for m in self.mods.iter().filter(|m| !m.from.is_built()) {
            total = total.checked_add(m.size?)?;
        }
        (total > 0).then_some(total)
    }
}

/// Reads what `raul modlist show --json` printed.
///
/// # Errors
/// When it is not a Mod list.
pub fn parse_list(stdout: &str) -> Result<ListDoc, String> {
    let v = json(stdout)?;
    let mods = v
        .get("mods")
        .and_then(Value::as_array)
        .ok_or("the answer has no mods")?;
    Ok(ListDoc {
        id: text(&v, "id").ok_or("the list has no id")?,
        name: text(&v, "name").ok_or("the list has no name")?,
        description: text(&v, "description"),
        requires: v
            .get("requires")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|r| r.as_str().map(str::to_owned))
                    .collect()
            }),
        groups: v
            .get("groups")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|g| {
                        Some(Group {
                            id: text(g, "id")?,
                            title: text(g, "title")?,
                        })
                    })
                    .collect()
            }),
        mods: mods.iter().map(list_mod).collect::<Result<Vec<_>, _>>()?,
    })
}

fn list_mod(m: &Value) -> Result<ListMod, String> {
    let source = m.get("source").ok_or("a Mod has no source")?;
    let kind = text(source, "type").ok_or("a source has no type")?;
    let (from, page, file, size) = match kind.as_str() {
        "nexus" => (
            Where::Nexus,
            nexus_page(source),
            text(source, "file_name"),
            source.get("size").and_then(Value::as_u64),
        ),
        "url" => (
            Where::Site,
            text(source, "url"),
            text(source, "file_name"),
            None,
        ),
        // A hand entry that names a Nexus Mod page and a file is fetched like a Nexus file: the file is found by name.
        "manual"
            if text(source, "url").is_some_and(|u| {
                u.starts_with("https://www.nexusmods.com/")
                    && u.contains("/mods/")
                    && source.get("file_name").is_some()
            }) =>
        {
            (
                Where::Nexus,
                text(source, "url"),
                text(source, "file_name"),
                None,
            )
        }
        "manual"
            if text(source, "url")
                .and_then(|u| modpub_files_page(&u))
                .is_some() =>
        {
            (
                Where::ByHand,
                text(source, "url").and_then(|u| modpub_files_page(&u)),
                text(source, "file_name"),
                None,
            )
        }
        "manual" => (
            Where::ByHand,
            text(source, "url"),
            text(source, "file_name"),
            None,
        ),
        "tool" => (Where::Tool, None, None, None),
        "generated" => (Where::Generated, None, None, None),
        "addon" => (Where::Addon, None, None, None),
        other => {
            return Err(format!(
                "a source of a kind this Toolbox does not know: {other}"
            ));
        }
    };
    Ok(ListMod {
        id: text(m, "id").ok_or("a Mod has no id")?,
        name: text(m, "name").ok_or("a Mod has no name")?,
        group: text(m, "group"),
        enabled: m.get("enabled").and_then(Value::as_bool).unwrap_or(true),
        why_off: text(m, "why_off"),
        from,
        file,
        size,
        how: if page
            .as_deref()
            .is_some_and(|p| p.starts_with("https://mod.pub/"))
        {
            Some(MODPUB_STEPS.to_owned())
        } else {
            text(m, "how")
        },
        page,
        needs: m
            .get("needs")
            .and_then(Value::as_array)
            .map_or_else(Vec::new, |a| {
                a.iter()
                    .filter_map(|r| r.as_str().map(str::to_owned))
                    .collect()
            }),
    })
}

/// The Nexus page of a Mod: the file's page when the file id is known, else the Mod's files. This is what
/// `raul_modlist::plan::nexus_page` builds, so the row and `raul modlist fetch` open the same address.
fn nexus_page(source: &Value) -> Option<String> {
    let game = text(source, "game")?;
    let id = source.get("mod").and_then(Value::as_u64)?;
    let file = source.get("file").and_then(Value::as_u64);
    Some(match file {
        Some(f) => format!("https://www.nexusmods.com/{game}/mods/{id}?tab=files&file_id={f}"),
        None => format!("https://www.nexusmods.com/{game}/mods/{id}?tab=files"),
    })
}

/// Where a Mod stands in the Profile, from `raul modlist plan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stand {
    /// The Profile has it.
    Present,
    /// The Profile lacks it and the list wants it.
    Missing,
    /// The list switches it off, so nothing is needed.
    Skipped,
}

/// One line of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanItem {
    /// Its place in the list, 1 first.
    pub position: usize,
    /// Its id.
    pub id: String,
    /// Where it stands.
    pub stand: Stand,
    /// The page to open for a Mod that has to be downloaded.
    pub page: Option<String>,
}

/// What the Profile has and lacks of a list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Every Mod of the list, in order.
    pub items: Vec<PlanItem>,
}

/// Reads what `raul modlist plan --json` printed.
///
/// # Errors
/// When it is not a plan.
pub fn parse_plan(stdout: &str) -> Result<Plan, String> {
    let v = json(stdout)?;
    let items = v
        .get("items")
        .and_then(Value::as_array)
        .ok_or("the answer has no items")?;
    items
        .iter()
        .map(|i| {
            let stand = match i.get("state").and_then(Value::as_str) {
                Some("present") => Stand::Present,
                Some("missing") => Stand::Missing,
                Some("skipped") => Stand::Skipped,
                other => return Err(format!("a state this Toolbox does not know: {other:?}")),
            };
            let acquire = i.get("acquire").filter(|a| !a.is_null());
            let page = acquire.and_then(|a| text(a, "page").or_else(|| text(a, "url")));
            Ok(PlanItem {
                position: count(i, "position"),
                id: text(i, "id").ok_or("an item has no id")?,
                stand,
                page,
            })
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|items| Plan { items })
}

/// What happened to one step of an install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepResult {
    /// A dry run: it would go in.
    Would,
    /// It went in.
    Installed,
    /// Its installer asks questions; it stays staged.
    Asks,
    /// It did not go in; why.
    Failed(String),
    /// A stop came before it started; nothing of it went in.
    Stopped,
}

/// One step of an install: a Mod whose archive is in the downloads folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// The Mod's id in the list.
    pub id: String,
    /// The archive.
    pub archive: String,
    /// What happened (or would).
    pub result: StepResult,
}

/// What `raul modlist install --json` printed, for a dry run or a run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Install {
    /// The Profile it went into.
    pub profile: String,
    /// The steps.
    pub steps: Vec<Step>,
    /// How many Mods the Profile had already.
    pub present: usize,
}

impl Install {
    /// How many steps went in.
    pub fn installed(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.result == StepResult::Installed)
            .count()
    }

    /// The steps that did not go in because they failed.
    pub fn failed(&self) -> impl Iterator<Item = (&Step, &str)> {
        self.steps.iter().filter_map(|s| match &s.result {
            StepResult::Failed(why) => Some((s, why.as_str())),
            _ => None,
        })
    }

    /// How many steps wait for answers.
    pub fn asking(&self) -> usize {
        self.steps
            .iter()
            .filter(|s| s.result == StepResult::Asks)
            .count()
    }
}

/// Reads what `raul modlist install --json` printed.
///
/// # Errors
/// When it is not that document.
pub fn parse_install(stdout: &str) -> Result<Install, String> {
    let v = json(stdout)?;
    let steps = v
        .get("steps")
        .and_then(Value::as_array)
        .ok_or("the answer has no steps")?;
    Ok(Install {
        profile: text(&v, "profile").unwrap_or_default(),
        present: count(&v, "present"),
        steps: steps
            .iter()
            .map(|s| {
                let result = match s.get("result").and_then(Value::as_str) {
                    Some("would-install") => StepResult::Would,
                    Some("installed") => StepResult::Installed,
                    Some("needs-answers") => StepResult::Asks,
                    Some("cancelled") => StepResult::Stopped,
                    Some("failed") => StepResult::Failed(
                        text(s, "why").unwrap_or_else(|| "it did not go in".to_owned()),
                    ),
                    other => return Err(format!("a result this Toolbox does not know: {other:?}")),
                };
                Ok(Step {
                    id: text(s, "id").ok_or("a step has no id")?,
                    archive: text(s, "archive").unwrap_or_default(),
                    result,
                })
            })
            .collect::<Result<Vec<_>, String>>()?,
    })
}

/// What `raul modlist watch --once` said about the files it found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Watched {
    /// Files it took in: the file and the Mod it is.
    pub found: Vec<(String, String)>,
    /// Files it refused: the Mod's id, and why (the words of the command).
    pub refused: Vec<(String, String)>,
    /// How many Mods it still waits for, when it says so.
    pub wanted: Option<usize>,
}

/// Reads what `raul modlist watch --once --json` printed: the files taken in, the files refused and how many Mods are
/// still wanted.
///
/// # Errors
/// When it is not that document.
pub fn parse_watch(stdout: &str) -> Result<Watched, String> {
    let v = json(stdout)?;
    let list = |key: &str| {
        v.get(key)
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice)
    };
    Ok(Watched {
        found: list("found")
            .iter()
            .filter_map(|f| Some((text(f, "file")?, text(f, "name")?)))
            .collect(),
        refused: list("refused")
            .iter()
            .filter_map(|r| {
                let file = text(r, "file")?;
                let why = text(r, "why")?;
                let said = why.trim_end_matches('.');
                // The command's own reason starts with the file's name when it is about its size or checksum.
                let words = if said.starts_with(&file) {
                    format!("{said}. It was not used.")
                } else {
                    format!("The file {file}: {said}. It was not used.")
                };
                Some((text(r, "id")?, words))
            })
            .collect(),
        wanted: v
            .get("wanted")
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok()),
    })
}

/// How a row of the plan stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    /// The Profile has it.
    Present,
    /// Its archive is in the downloads folder: the install puts it in.
    Ready,
    /// It has to be downloaded.
    ToDownload,
    /// Built from the person's files, by raul or by a Component: nothing to download.
    Built,
    /// The list switches it off and it has no archive here: nothing is needed.
    Off,
    /// It did not go in; why.
    Failed(String),
    /// Its installer asks questions.
    Asks,
}

/// The first of the Mods that the row at `at` needs which is not in the Profile yet: a Mod whose master has not
/// arrived is not switched on, and says what it waits for.
pub fn waiting_for(rows: &[PlanRow], masters: &[ModPlugins], at: usize) -> Option<String> {
    header_master_missing(&rows[at], masters).or_else(|| {
        rows[at].item.needs.iter().find_map(|need| {
            let master = rows
                .iter()
                .find(|r| r.item.name == *need || r.item.id == *need)?;
            (master.row != Row::Present && master.row != Row::Off).then(|| master.item.name.clone())
        })
    })
}

/// One installed Mod's plugins, each with the masters its own header names (`raul modlist masters`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModPlugins {
    /// The Mod's name.
    pub name: String,
    /// Each plugin file and its masters, in header order.
    pub plugins: Vec<(String, Vec<String>)>,
}

/// Reads what `raul modlist masters --json` printed.
///
/// # Errors
/// When it is not that answer.
pub fn parse_masters(stdout: &str) -> Result<Vec<ModPlugins>, String> {
    let v = json(stdout)?;
    let mods = v
        .get("mods")
        .and_then(Value::as_array)
        .ok_or("the answer has no mods")?;
    Ok(mods
        .iter()
        .filter_map(|m| {
            let names = |v: &Value| -> Vec<String> {
                v.as_array().map_or_else(Vec::new, |a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_owned))
                        .collect()
                })
            };
            Some(ModPlugins {
                name: text(m, "name")?,
                plugins: m
                    .get("plugins")
                    .and_then(Value::as_array)
                    .map_or_else(Vec::new, |a| {
                        a.iter()
                            .filter_map(|p| Some((text(p, "file")?, names(p.get("masters")?))))
                            .collect()
                    }),
            })
        })
        .collect())
}

/// The first master, by file name, that a plugin of the row's Mod names and that nothing provides: not the game, its
/// add-ons, Tale of Two Wastelands, nor a plugin of an installed Mod. The row waits for it.
fn header_master_missing(row: &PlanRow, masters: &[ModPlugins]) -> Option<String> {
    let own = masters.iter().find(|m| m.name == row.item.name)?;
    let provided = |file: &str| {
        let same = |c: &str| c.eq_ignore_ascii_case(file);
        super::load_order::BASE_GAME.iter().any(|c| same(c))
            || super::load_order::TALE_OF_TWO_WASTELANDS
                .iter()
                .any(|c| same(c))
            || masters
                .iter()
                .any(|m| m.plugins.iter().any(|(f, _)| same(f)))
    };
    own.plugins
        .iter()
        .flat_map(|(_, ms)| ms.iter())
        .find(|m| !provided(m))
        .cloned()
}

/// The Mods that can be switched on now: in the Profile, off, with every master in the Profile too. The Mods
/// `profile_on` says nothing about (not in the Profile) are left.
pub fn enable_targets(
    rows: &[PlanRow],
    masters: &[ModPlugins],
    profile_on: &dyn Fn(&PlanRow) -> Option<bool>,
) -> Vec<String> {
    rows.iter()
        .enumerate()
        .filter(|(i, r)| profile_on(r) == Some(false) && waiting_for(rows, masters, *i).is_none())
        .map(|(_, r)| r.item.name.clone())
        .collect()
}

/// A failed download in plain words, from what the command said. The raw words stay what the person copies.
pub fn plain_reason(raw: &str) -> String {
    let l = raw.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| l.contains(w));
    if has(&["429", "rate limit", "slow down"]) {
        "Nexus asked to slow down: the hourly limit is used up. Try again later.".to_owned()
    } else if has(&["401", "403", "premium", "api key", "unauthor"]) {
        "Nexus refused the key or the account: automatic downloads need a valid key and Premium."
            .to_owned()
    } else if has(&[
        "checksum",
        "md5",
        "damaged",
        "ends too early",
        "size mismatch",
        "wrong size",
    ]) {
        "The file that came does not match what Nexus lists (damaged or the wrong size).".to_owned()
    } else if has(&["no space", "disk full", "enospc", "disk"]) {
        "The disk is full or cannot be written.".to_owned()
    } else if let Some(code) = l.split("curl").nth(1).and_then(|t| {
        t.split(|c: char| !c.is_ascii_digit())
            .find(|x| !x.is_empty())
            .map(str::to_owned)
    }) {
        format!("The download tool (curl) stopped with exit code {code}.")
    } else if let Some(code) = l.split("http").nth(1).and_then(|t| {
        t.split(|c: char| !c.is_ascii_digit())
            .find(|x| x.len() == 3)
            .map(str::to_owned)
    }) {
        format!("Nexus answered with HTTP {code}.")
    } else {
        raw.to_owned()
    }
}

/// One row of the plan view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanRow {
    /// The Mod, as the list has it.
    pub item: ListMod,
    /// Its place in the list, 1 first.
    pub position: usize,
    /// Where it stands.
    pub row: Row,
    /// The page to open, from the plan (the list's own when the plan has none).
    pub page: Option<String>,
}

impl PlanRow {
    /// Whether the list switches it off and the Profile does not have it yet.
    pub fn off(&self) -> bool {
        !self.item.enabled && self.row != Row::Present
    }
}

/// What one run left behind that the next read of the Profile does not show: the Mods that failed or ask questions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Overlay {
    /// Mod id and the reason it did not go in.
    pub failed: Vec<(String, String)>,
    /// Mod ids whose installer asks questions.
    pub asking: Vec<String>,
}

impl Overlay {
    /// What a finished run leaves.
    pub fn of(run: &Install) -> Overlay {
        Overlay {
            failed: run
                .failed()
                .map(|(s, why)| {
                    (
                        s.id.clone(),
                        super::mods_install::plain_reason(&s.archive, why),
                    )
                })
                .collect(),
            asking: run
                .steps
                .iter()
                .filter(|s| s.result == StepResult::Asks)
                .map(|s| s.id.clone())
                .collect(),
        }
    }
}

/// What a run left, with the list it ran on: two lists can name a Mod by the same id, so what one run left says
/// nothing about another list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RunOverlay {
    /// The id of the list the run was of.
    pub list: String,
    /// What it left.
    pub left: Overlay,
}

impl RunOverlay {
    /// What a finished run of `list` leaves.
    pub fn of(list: &str, run: &Install) -> RunOverlay {
        RunOverlay {
            list: list.to_owned(),
            left: Overlay::of(run),
        }
    }

    /// What the rows of `list` take: what the run left when it was a run of that list, else nothing.
    pub fn on(&self, list: &str) -> Overlay {
        if self.list == list {
            self.left.clone()
        } else {
            Overlay::default()
        }
    }
}

/// The plan view's rows: the list's Mods with where each stands, from the three answers.
pub fn rows(list: &ListDoc, plan: &Plan, preview: &Install, overlay: &Overlay) -> Vec<PlanRow> {
    list.mods
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let item = plan.items.iter().find(|p| p.id == m.id);
            let row = if item.is_some_and(|p| p.stand == Stand::Present) {
                Row::Present
            } else if let Some((_, why)) = overlay.failed.iter().find(|(id, _)| *id == m.id) {
                Row::Failed(why.clone())
            } else if overlay.asking.contains(&m.id) {
                Row::Asks
            } else if preview.steps.iter().any(|s| s.id == m.id) {
                Row::Ready
            } else if item.is_some_and(|p| p.stand == Stand::Skipped) {
                Row::Off
            } else if m.from.is_built() {
                Row::Built
            } else {
                Row::ToDownload
            };
            PlanRow {
                position: item.map_or(i + 1, |p| p.position.max(1)),
                page: item.and_then(|p| p.page.clone()).or_else(|| m.page.clone()),
                item: m.clone(),
                row,
            }
        })
        .collect()
}

/// The four tiles of the plan view, and the counts of the filter chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    /// Every Mod of the list.
    pub all: usize,
    /// The Profile has it.
    pub present: usize,
    /// The archive is here: ready, or failed or asking after a run (they are staged too).
    pub ready: usize,
    /// Still to download.
    pub to_download: usize,
    /// Switched off by the list and not in the Profile.
    pub off: usize,
    /// Failed in the last run.
    pub failed: usize,
    /// Asking questions after the last run.
    pub asking: usize,
}

impl Counts {
    /// The counts of `rows`.
    pub fn of(rows: &[PlanRow]) -> Counts {
        let n = |f: &dyn Fn(&PlanRow) -> bool| rows.iter().filter(|r| f(r)).count();
        Counts {
            all: rows.len(),
            present: n(&|r| r.row == Row::Present),
            ready: n(&|r| matches!(r.row, Row::Ready | Row::Failed(_) | Row::Asks)),
            to_download: n(&|r| r.row == Row::ToDownload),
            off: n(&PlanRow::off),
            failed: n(&|r| matches!(r.row, Row::Failed(_))),
            asking: n(&|r| r.row == Row::Asks),
        }
    }

    /// The Mods an install would put in: the ready ones, without the failed and the asking.
    pub fn installable(&self) -> usize {
        self.ready - self.failed - self.asking
    }
}

/// The filter chips of the plan view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Everything.
    #[default]
    All,
    /// Archive here.
    Ready,
    /// Still to download.
    ToDownload,
    /// In the Profile.
    Present,
    /// Switched off by the list.
    Off,
}

impl Filter {
    /// Every chip, left to right.
    pub const ALL: [Filter; 5] = [
        Filter::All,
        Filter::Ready,
        Filter::ToDownload,
        Filter::Present,
        Filter::Off,
    ];

    /// What the chip says, without its count.
    pub fn label(self) -> &'static str {
        match self {
            Filter::All => "All",
            Filter::Ready => "Ready",
            Filter::ToDownload => "To download",
            Filter::Present => "Present",
            Filter::Off => "Disabled",
        }
    }

    /// The count the chip shows.
    pub fn count(self, c: &Counts) -> usize {
        match self {
            Filter::All => c.all,
            Filter::Ready => c.ready,
            Filter::ToDownload => c.to_download,
            Filter::Present => c.present,
            Filter::Off => c.off,
        }
    }

    /// Whether `row` passes the chip.
    pub fn passes(self, row: &PlanRow) -> bool {
        match self {
            Filter::All => true,
            Filter::Ready => matches!(row.row, Row::Ready | Row::Failed(_) | Row::Asks),
            Filter::ToDownload => row.row == Row::ToDownload,
            Filter::Present => row.row == Row::Present,
            Filter::Off => row.off(),
        }
    }
}

/// Whether `row` matches the search and the chip.
pub fn matches(row: &PlanRow, query: &str, filter: Filter) -> bool {
    filter.passes(row)
        && (query.is_empty() || row.item.name.to_lowercase().contains(&query.to_lowercase()))
}

/// The pages "Open next 10 pages" opens: the Mods still to download that have a page and are not waited for, in
/// the list's order.
pub fn next_pages<'a>(rows: &'a [PlanRow], waiting: &[String]) -> Vec<&'a PlanRow> {
    rows.iter()
        .filter(|r| {
            r.row == Row::ToDownload
                && matches!(r.item.from, Where::Nexus | Where::Site | Where::ByHand)
                && r.page.is_some()
                && !waiting.contains(&r.item.id)
        })
        .take(OPEN_AT_ONCE)
        .collect()
}

/// Whether an address may be opened in the browser: only http and https, as `raul modlist fetch` does.
pub fn openable(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// A size in plain words: `47.3 GB`, `520 MB`.
#[allow(clippy::cast_precision_loss)] // a figure for people, rounded to a tenth
pub fn size_words(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

fn json(stdout: &str) -> Result<Value, String> {
    serde_json::from_str(crate::events::without_install_stream(stdout).trim())
        .map_err(|e| format!("not a Mod list answer: {e}"))
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn count(v: &Value, key: &str) -> usize {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {

    fn row(name: &str, row: Row, needs: &[&str]) -> PlanRow {
        PlanRow {
            item: ListMod {
                id: name.to_lowercase(),
                name: name.to_owned(),
                group: None,
                enabled: true,
                why_off: None,
                from: Where::Nexus,
                file: Some(format!("{name}.7z")),
                size: None,
                page: None,
                how: None,
                needs: needs.iter().map(|n| (*n).to_owned()).collect(),
            },
            position: 1,
            row,
            page: None,
        }
    }

    #[test]
    fn a_partial_enable_takes_exactly_the_present_mods_and_a_later_arrival_is_taken_next() {
        let mut rows = vec![
            row("A", Row::Present, &[]),
            row("B", Row::Present, &[]),
            row("C", Row::Present, &[]),
            row("D", Row::ToDownload, &[]),
            row("E", Row::Ready, &[]),
        ];
        let on_when_present = |r: &PlanRow| (r.row == Row::Present).then_some(false);
        assert_eq!(
            enable_targets(&rows, &[], &on_when_present),
            ["A", "B", "C"]
        );
        // D arrives and goes in: it is the next one to switch on.
        rows[3].row = Row::Present;
        let after = |r: &PlanRow| {
            (r.row == Row::Present).then_some(["A", "B", "C"].contains(&r.item.name.as_str()))
        };
        assert_eq!(enable_targets(&rows, &[], &after), ["D"]);
    }

    #[test]
    fn a_plugin_whose_master_is_missing_waits_and_is_not_switched_on_until_it_arrives() {
        let mut rows = vec![
            row("TTW Reputations", Row::ToDownload, &[]),
            row("Reputations patch", Row::Present, &["TTW Reputations"]),
        ];
        let off = |r: &PlanRow| (r.row == Row::Present).then_some(false);
        assert_eq!(
            waiting_for(&rows, &[], 1).as_deref(),
            Some("TTW Reputations")
        );
        assert!(enable_targets(&rows, &[], &off).is_empty());
        rows[0].row = Row::Present;
        assert_eq!(waiting_for(&rows, &[], 1), None);
        assert_eq!(
            enable_targets(&rows, &[], &off),
            ["TTW Reputations", "Reputations patch"]
        );
    }

    fn plugins(name: &str, files: &[(&str, &[&str])]) -> ModPlugins {
        ModPlugins {
            name: name.to_owned(),
            plugins: files
                .iter()
                .map(|(f, ms)| {
                    (
                        (*f).to_owned(),
                        ms.iter().map(|m| (*m).to_owned()).collect(),
                    )
                })
                .collect(),
        }
    }

    #[test]
    fn a_plugin_whose_header_names_a_master_nothing_provides_waits_for_that_file() {
        let rows = vec![
            row("Reputations patch", Row::Present, &[]),
            row("Plain mod", Row::Present, &[]),
        ];
        let off = |r: &PlanRow| (r.row == Row::Present).then_some(false);
        let mut masters = vec![
            plugins(
                "Reputations patch",
                &[(
                    "Patch.esp",
                    &[
                        "FalloutNV.esm",
                        "TaleOfTwoWastelands.esm",
                        "TTW Reputations.esm",
                    ],
                )],
            ),
            plugins(
                "Plain mod",
                &[("Plain.esp", &["falloutnv.esm", "Anchorage.esm"])],
            ),
        ];
        // The base game, a DLC and Tale of Two Wastelands count as there (whatever the case); the rest is waited for.
        assert_eq!(
            waiting_for(&rows, &masters, 0).as_deref(),
            Some("TTW Reputations.esm")
        );
        assert_eq!(waiting_for(&rows, &masters, 1), None);
        assert_eq!(enable_targets(&rows, &masters, &off), ["Plain mod"]);
        // The master's Mod goes in: its plugin file is among those installed, and the patch is let through.
        masters.push(plugins(
            "TTW Reputations",
            &[("ttw reputations.ESM", &["FalloutNV.esm"])],
        ));
        assert_eq!(waiting_for(&rows, &masters, 0), None);
    }

    #[test]
    fn the_masters_answer_is_read_into_each_mods_plugins() {
        let text = r#"{"mods":[{"name":"A","plugins":[{"file":"A.esp","masters":["FalloutNV.esm","B.esm"]}]},{"name":"C","plugins":[]}]}"#;
        let got = parse_masters(text).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].plugins[0].1, ["FalloutNV.esm", "B.esm"]);
        assert!(got[1].plugins.is_empty());
        assert!(parse_masters("{}").is_err());
    }

    #[test]
    fn a_failure_is_said_in_plain_words() {
        assert!(plain_reason("HTTP 429 too many requests").contains("slow down"));
        assert!(plain_reason("curl: exit 28 timed out").contains("exit code 28"));
        assert!(plain_reason("HTTP 503").contains("HTTP 503"));
        assert!(plain_reason("checksum mismatch").contains("does not match"));
        assert!(plain_reason("No space left on device").contains("disk"));
        assert_eq!(plain_reason("something odd"), "something odd");
    }
    use super::*;

    const LIST: &str = r#"{
      "schema":"raul-modlist/1","id":"synthetic","name":"Synthetic","description":"A made-up list.",
      "game":"newvegas","target":"ttw","plugins":"loot","requires":["fnv","fo3"],
      "groups":[{"id":"a","title":"Group A"},{"id":"b","title":"Group B"}],
      "mods":[
        {"id":"one","name":"One","group":"a","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":10,"file":20,"file_name":"one.7z","size":2000000}},
        {"id":"two","name":"Two","group":"a","enabled":false,"why_off":"Replaced","source":{"type":"url","url":"https://example.org/two","sha256":"00","file_name":"two.7z"}},
        {"id":"three","name":"Three","group":"b","enabled":true,"how":"Ask the author.","note":"maintainer only","source":{"type":"manual","url":"https://example.org/page","file_name":"three.7z"}},
        {"id":"four","name":"Four","group":"b","enabled":true,"source":{"type":"tool","tool":"ttw"}}
      ]}"#;

    fn doc() -> ListDoc {
        parse_list(LIST).unwrap()
    }

    fn plan_of(states: [&str; 4]) -> Plan {
        let items: Vec<String> = ["one", "two", "three", "four"]
            .iter()
            .zip(states)
            .enumerate()
            .map(|(i, (id, st))| {
                format!(
                    r#"{{"position":{},"id":"{id}","name":"x","group":null,"state":"{st}","acquire":null}}"#,
                    i + 1
                )
            })
            .collect();
        parse_plan(&format!(
            r#"{{"list":"synthetic","name":"S","counts":{{}},"items":[{}]}}"#,
            items.join(",")
        ))
        .unwrap()
    }

    fn preview(ids: &[&str]) -> Install {
        let steps: Vec<String> = ids
            .iter()
            .map(|id| {
                format!(
                    r#"{{"id":"{id}","name":"x","archive":"{id}.7z","result":"would-install"}}"#
                )
            })
            .collect();
        parse_install(&format!(
            r#"{{"list":"synthetic","profile":"Default","dry_run":true,"present":0,"steps":[{}],"missing":[],"elsewhere":[]}}"#,
            steps.join(",")
        ))
        .unwrap()
    }

    #[test]
    fn the_install_of_a_fill_is_read_from_its_done_line() {
        let fill = "{\"stream\":\"modlist-fill\",\"seq\":1,\"event\":\"progress\"}\n{\"stream\":\"modlist-fill\",\"seq\":2,\"event\":\"done\",\"install\":{\"list\":\"t\",\"installed\":0}}\n";
        let text = install_text(fill);
        assert_eq!(text, r#"{"installed":0,"list":"t"}"#);
        assert_eq!(install_text(r#"{"list":"t"}"#), r#"{"list":"t"}"#);
    }

    #[test]
    fn the_outcome_of_a_fill_is_read_from_its_start_and_done_lines() {
        let fill = concat!(
            "{\"stream\":\"modlist-fill\",\"seq\":1,\"event\":\"start\",\"to_fetch\":4}\n",
            "{\"stream\":\"modlist-fill\",\"seq\":2,\"event\":\"progress\"}\n",
            "{\"stream\":\"modlist-fill\",\"seq\":9,\"event\":\"done\",\"in_place\":[\"a\",\"b\"],",
            "\"by_hand\":[{\"name\":\"M\",\"page\":\"p\",\"why\":\"no Nexus file is named for it\"},{\"name\":\"N\",\"page\":\"q\"}],",
            "\"failed\":[{\"name\":\"c\",\"reason\":\"damaged\"}],\"stopped\":\"Nexus asked to slow down\"}\n"
        );
        let out = parse_fill(fill).unwrap();
        assert_eq!((out.to_fetch, out.in_place), (4, 2));
        assert_eq!(out.failed, vec![("c".to_owned(), "damaged".to_owned())]);
        assert_eq!(
            out.by_hand[0],
            ("M".to_owned(), "no Nexus file is named for it".to_owned())
        );
        assert_eq!(
            out.by_hand[1].1, "q",
            "the page stands in for a missing reason"
        );
        assert_eq!(out.stopped.as_deref(), Some("Nexus asked to slow down"));
        assert_eq!(
            parse_fill("{\"stream\":\"modlist-fill\",\"event\":\"start\"}"),
            None
        );
        assert_eq!(parse_fill("nothing"), None);
    }

    #[test]
    fn the_lists_the_toolbox_carries_are_read_from_modlist_list() {
        let lists =
            parse_lists(r#"{"lists":[{"id":"beautiful","name":"Beautiful","mods":332}]}"#).unwrap();
        assert_eq!(
            lists,
            vec![Summary {
                id: "beautiful".into(),
                name: "Beautiful".into(),
                mods: 332,
                bundled: true,
            }]
        );
        assert!(parse_lists("nothing").is_err());
        assert!(parse_lists(r#"{"other":1}"#).is_err());
    }

    #[test]
    fn enable_names_the_list_the_profile_and_only_off_when_switching_off() {
        let on = enable_command("tiny", "/inst", Some("Default"), true);
        assert_eq!(on.id, "modlist-enable");
        assert!(on.writes);
        assert_eq!(
            on.words,
            [
                "modlist",
                "enable",
                "tiny",
                "--instance",
                "/inst",
                "--profile",
                "Default"
            ]
        );
        let off = enable_command("tiny", "/inst", None, false);
        assert_eq!(off.words.last().map(String::as_str), Some("--off"));
        assert!(!off.words.iter().any(|w| w == "--profile"));
    }

    #[test]
    fn a_hand_entry_on_a_nexus_mod_page_with_a_file_name_is_a_nexus_file() {
        let nexus = list_mod(&serde_json::json!({
            "id": "m", "name": "M",
            "source": {"type": "manual", "url": "https://www.nexusmods.com/newvegas/mods/43135?tab=files", "file_name": "M-43135-1-0.7z"}
        }))
        .unwrap();
        assert_eq!(nexus.from, Where::Nexus);
        let hand = list_mod(&serde_json::json!({
            "id": "m", "name": "M",
            "source": {"type": "manual", "url": "https://www.moddb.com/mods/x", "file_name": "M.7z"}
        }))
        .unwrap();
        assert_eq!(hand.from, Where::ByHand);
    }

    #[test]
    fn a_mod_pub_address_in_any_form_opens_the_files_page_and_has_the_manual_steps() {
        for url in [
            "https://mod.pub/falloutnv/27-skill-book-checklist",
            "https://mod.pub/falloutnv/27/files",
            "https://mod.pub/falloutnv/27",
        ] {
            assert_eq!(
                modpub_files_page(url).as_deref(),
                Some("https://mod.pub/falloutnv/27/files"),
                "{url}"
            );
        }
        assert_eq!(modpub_files_page("https://example.org/falloutnv/27"), None);
        let m = list_mod(&serde_json::json!({
            "id": "s", "name": "S",
            "source": {"type": "manual", "url": "https://mod.pub/falloutnv/27-skill-book-checklist"}
        }))
        .unwrap();
        assert_eq!(m.from, Where::ByHand);
        assert_eq!(
            m.page.as_deref(),
            Some("https://mod.pub/falloutnv/27/files")
        );
        assert_eq!(m.how.as_deref(), Some(MODPUB_STEPS));
    }

    #[test]
    fn a_list_is_read_with_its_groups_sources_pages_and_what_it_needs() {
        let d = doc();
        assert_eq!(d.name, "Synthetic");
        assert!(d.needs_ttw());
        assert_eq!(d.groups.len(), 2);
        let one = &d.mods[0];
        assert_eq!(one.from, Where::Nexus);
        assert_eq!(
            one.page.as_deref(),
            Some("https://www.nexusmods.com/newvegas/mods/10?tab=files&file_id=20")
        );
        assert_eq!(
            (one.file.as_deref(), one.size),
            (Some("one.7z"), Some(2_000_000))
        );
        let two = &d.mods[1];
        assert!(!two.enabled);
        assert_eq!(two.why_off.as_deref(), Some("Replaced"));
        assert_eq!(two.from, Where::Site);
        assert_eq!(d.mods[2].from, Where::ByHand);
        assert_eq!(d.mods[2].how.as_deref(), Some("Ask the author."));
        assert_eq!(d.mods[3].from, Where::Tool);
        assert!(d.mods[3].from.is_built() && d.mods[3].page.is_none());
        assert!(
            parse_list(
                r#"{"id":"x","name":"X","mods":[{"id":"a","name":"A","source":{"type":"zip"}}]}"#
            )
            .is_err()
        );
    }

    #[test]
    fn the_size_is_given_only_when_the_list_knows_every_download() {
        assert_eq!(doc().total_bytes(), None, "the other sources carry no size");
        let mut d = doc();
        d.mods
            .retain(|m| m.from == Where::Nexus || m.from.is_built());
        assert_eq!(d.total_bytes(), Some(2_000_000));
        assert_eq!(size_words(47_300_000_000), "47.3 GB");
        assert_eq!(size_words(520_000_000), "520 MB");
    }

    #[test]
    fn the_rows_say_where_each_mod_stands() {
        let d = doc();
        let r = rows(
            &d,
            &plan_of(["present", "skipped", "missing", "missing"]),
            &preview(&["three"]),
            &Overlay::default(),
        );
        let stands: Vec<&Row> = r.iter().map(|x| &x.row).collect();
        assert_eq!(stands, [&Row::Present, &Row::Off, &Row::Ready, &Row::Built]);
        let c = Counts::of(&r);
        assert_eq!(
            (c.all, c.present, c.ready, c.to_download, c.off),
            (4, 1, 1, 0, 1),
            "Two is off and not present: nothing is needed for it"
        );
        assert_eq!(c.installable(), 1);
        assert!(r[1].off() && !r[0].off());
    }

    #[test]
    fn a_run_leaves_the_failed_and_the_asking_marked_and_they_count_as_ready() {
        let d = doc();
        let run = parse_install(
            r#"{"profile":"Default","present":0,"dry_run":false,"steps":[
              {"id":"one","archive":"one.7z","result":"installed"},
              {"id":"three","archive":"three.7z","result":"needs-answers"},
              {"id":"two","archive":"two.7z","result":"failed","why":"The archive ends too early."}]}"#,
        )
        .unwrap();
        assert_eq!(run.installed(), 1);
        assert_eq!(run.asking(), 1);
        assert_eq!(run.failed().count(), 1);
        let overlay = Overlay::of(&run);
        let r = rows(
            &d,
            &plan_of(["present", "missing", "missing", "missing"]),
            &preview(&["two", "three"]),
            &overlay,
        );
        assert_eq!(r[1].row, Row::Failed("The archive ends too early.".into()));
        assert_eq!(r[2].row, Row::Asks);
        let c = Counts::of(&r);
        assert_eq!((c.ready, c.failed, c.asking, c.installable()), (2, 1, 1, 0));
    }

    #[test]
    fn what_a_run_left_marks_only_the_list_it_ran_on() {
        let d = doc();
        let run = parse_install(
            r#"{"profile":"Default","present":0,"dry_run":false,"steps":[
              {"id":"one","archive":"one.7z","result":"failed","why":"The archive ends too early."},
              {"id":"three","archive":"three.7z","result":"needs-answers"}]}"#,
        )
        .unwrap();
        let left = RunOverlay::of("synthetic", &run);
        assert_eq!(left.on("synthetic"), Overlay::of(&run));
        assert_eq!(left.on("another"), Overlay::default());
        let plan = plan_of(["missing", "missing", "missing", "missing"]);
        let other = rows(&d, &plan, &preview(&["one", "three"]), &left.on("another"));
        assert_eq!((&other[0].row, &other[2].row), (&Row::Ready, &Row::Ready));
        assert_eq!(RunOverlay::default().on("synthetic"), Overlay::default());
    }

    #[test]
    fn search_and_filters_narrow_the_rows() {
        let d = doc();
        let r = rows(
            &d,
            &plan_of(["present", "skipped", "missing", "missing"]),
            &preview(&["three"]),
            &Overlay::default(),
        );
        assert!(matches(&r[0], "", Filter::All));
        assert!(
            matches(&r[0], "ONE", Filter::All),
            "the search ignores case"
        );
        assert!(!matches(&r[0], "two", Filter::All));
        assert!(Filter::Present.passes(&r[0]) && !Filter::Present.passes(&r[1]));
        assert!(Filter::Off.passes(&r[1]));
        assert!(Filter::Ready.passes(&r[2]));
        assert!(
            !Filter::ToDownload.passes(&r[1]),
            "an off mod needs no download"
        );
        let c = Counts::of(&r);
        assert_eq!(Filter::ToDownload.count(&c), 0);
        assert_eq!(Filter::ALL.map(Filter::label)[2], "To download");
    }

    #[test]
    fn the_next_pages_are_the_first_ten_downloads_that_have_a_page_and_are_not_waited_for() {
        let mut d = doc();
        d.mods.retain(|m| m.id != "four");
        for i in 0..12 {
            d.mods.push(ListMod {
                id: format!("n{i}"),
                name: format!("N{i}"),
                group: None,
                enabled: true,
                why_off: None,
                from: Where::Nexus,
                file: None,
                size: None,
                page: Some(format!(
                    "https://www.nexusmods.com/newvegas/mods/{i}?tab=files"
                )),
                how: None,
                needs: Vec::new(),
            });
        }
        let plan = Plan::default();
        let r = rows(&d, &plan, &Install::default(), &Overlay::default());
        let waiting = vec!["n0".to_owned()];
        let next = next_pages(&r, &waiting);
        assert_eq!(next.len(), OPEN_AT_ONCE);
        assert!(next.iter().all(|p| p.item.id != "n0"));
        assert!(openable("https://example.org") && !openable("file:///etc/passwd"));
    }

    #[test]
    fn the_install_answer_is_read_and_a_bad_one_is_refused() {
        let i = preview(&["a", "b"]);
        assert_eq!((i.steps.len(), i.profile.as_str()), (2, "Default"));
        assert!(parse_install("nothing").is_err());
        assert!(parse_install(r#"{"steps":[{"id":"a","result":"odd"}]}"#).is_err());
    }

    #[test]
    fn a_step_a_stop_came_before_is_read_as_stopped_not_refused() {
        let run = parse_install(
            r#"{"profile":"Default","present":0,"steps":[
              {"id":"a","archive":"a.7z","result":"installed"},
              {"id":"b","archive":"b.7z","result":"cancelled"}]}"#,
        )
        .unwrap();
        assert_eq!(run.steps[0].result, StepResult::Installed);
        assert_eq!(run.steps[1].result, StepResult::Stopped);
        assert_eq!(
            run.failed().count(),
            0,
            "a stopped step is not a failed one"
        );
    }

    #[test]
    fn the_watch_answer_tells_what_was_found_and_what_was_refused() {
        let out = r#"{"found":[{"file":"one.7z","name":"One"}],
            "refused":[{"id":"three","file":"three.7z","why":"the size is 5 bytes where the list says 9"}],
            "imported":1,"wanted":3}"#;
        let w = parse_watch(out).unwrap();
        assert_eq!(w.found, vec![("one.7z".to_owned(), "One".to_owned())]);
        assert_eq!(w.refused.len(), 1);
        assert_eq!(w.refused[0].0, "three");
        assert!(
            w.refused[0].1.contains("three.7z") && w.refused[0].1.ends_with("It was not used.")
        );
        assert_eq!(w.wanted, Some(3));
        assert_eq!(parse_watch("{}").unwrap(), Watched::default());
        assert!(parse_watch("Nothing to wait for.").is_err());
    }

    #[test]
    fn the_commands_carry_the_list_the_instance_and_the_profile() {
        assert_eq!(list_command().shown(), "raul modlist list");
        assert_eq!(
            show_command("beautiful").shown(),
            "raul modlist show beautiful"
        );
        assert_eq!(
            plan_command("beautiful", "/i", Some("Default")).shown(),
            "raul modlist plan beautiful --instance /i --profile Default"
        );
        assert_eq!(
            watch_command("beautiful", "/i", None, false).shown(),
            "raul modlist watch beautiful --instance /i --once"
        );
        assert_eq!(
            watch_command("beautiful", "/i", Some("P"), true).shown(),
            "raul modlist watch beautiful --instance /i --profile P --once --fetch"
        );
        assert_eq!(
            site_of("http://www.moddb.com/mods/x?a=1").as_deref(),
            Some("moddb.com")
        );
        assert_eq!(site_of("not an address"), None);
        assert!(install_command("beautiful", "/i", None).writes);
        assert!(!preview_command("beautiful", "/i", None).writes);
    }
}
