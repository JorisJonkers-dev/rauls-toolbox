// SPDX-License-Identifier: GPL-3.0-only

//! What is in a file of the game or of a mod: `raul inspect`. Everything here only reads.

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvdata_pe::{PeError, PeReport, inspect_file};
use nvmod_api::plugins;
use nvmod_catalog::{Catalog, Provided};
use nvmod_instance::{CatalogOverlayDir as _, InstanceError, NvmodInstance};
use nvmod_tools::{Capabilities, CommandNames, ExtenderUsage, UsageRequest, extender_usage};
use raul_job::{Entry, Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::env::Env;
use crate::family::Family;
use crate::instance::{WITH_PATHS, clean, json};
use crate::nvmod::carry;

const PAGE: &str = "nvdata-inspector";

/// What `inspect pe` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InspectPeRequest {
    /// The program or the DLL.
    pub file: PathBuf,
}

/// What a program or a DLL says about itself.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct PeInspected {
    /// The file.
    pub file: PathBuf,
    /// The machine type, the flags, the versions, the exports, the imports and the view of the script extender.
    pub report: Value,
    /// The same, one line each.
    pub lines: Vec<String>,
}

/// What `inspect catalog` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct InspectCatalogRequest {
    /// The name of the Instance whose installed nv-rs is looked at. Without it, the current Instance, if there is one.
    pub instance: Option<String>,
}

/// A script extender plugin that Raul knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct KnownDll {
    /// Its id.
    pub id: String,
    /// The name of its file.
    pub dll: String,
    /// The number of its mod on Nexus Mods, as text, when it is recorded.
    pub nexus_mod_id: Option<String>,
    /// Whether what is said here was observed. If not, it comes from a document.
    pub observed: bool,
    /// The day it was last checked.
    pub checked_on: String,
    /// What provides it in the original game.
    pub original: String,
    /// What provides it in nv-rs.
    pub nv_rs: String,
}

/// How much of a script extender the installed nv-rs has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ExtenderCoverage {
    /// The id of the extender.
    pub id: String,
    /// Its name.
    pub name: String,
    /// How many of its commands nv-rs has.
    pub implemented: u64,
    /// How many it has itself.
    pub total: u64,
}

/// The catalogue of script extender plugins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CatalogShown {
    /// The plugins, in the order of the catalogue.
    pub plugins: Vec<KnownDll>,
    /// What the installed nv-rs of the Instance says it has. Empty when that is not known.
    pub nv_rs: Vec<ExtenderCoverage>,
    /// Why nothing is known of an installed nv-rs, when an Instance was looked at.
    pub nv_rs_unknown: Option<String>,
}

/// What `inspect nvse-usage` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct NvseUsageRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// A list with the names of commands: on each line the opcode in hexadecimal digits, a tab, and the name.
    pub names: Option<PathBuf>,
}

/// The commands of the script extenders that a Profile uses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NvseUsage {
    /// The Profile.
    pub profile: String,
    /// What was found.
    #[serde(flatten)]
    pub usage: ExtenderUsage,
}

/// `report` as lines for a person.
fn pe_lines(report: &PeReport) -> Vec<String> {
    let yes_no = |on: bool| if on { "yes" } else { "no" };
    let mut lines = vec![
        format!(
            "format: {:?} {} {}",
            report.format,
            report.machine_name,
            if report.is_dll { "dll" } else { "exe" }
        ),
        format!(
            "large address aware: {}",
            yes_no(report.large_address_aware)
        ),
    ];
    let versions = [
        ("file version", report.file_version),
        ("product version", report.product_version),
    ];
    for (what, version) in versions {
        lines.extend(version.map(|version| format!("{what}: {version}")));
    }
    let nvse = &report.nvse;
    lines.push(if nvse.is_plugin {
        let version = match nvse.version_struct {
            Some(v) => format!("info {} version {}", v.info_version, v.version),
            None if nvse.has_version_export => "exported, but it cannot be read".to_owned(),
            None => "not exported".to_owned(),
        };
        format!(
            "script extender plugin: query {}, load {}, version {version}",
            yes_no(nvse.has_query),
            yes_no(nvse.has_load)
        )
    } else {
        "script extender plugin: no".to_owned()
    });
    lines.push(format!("exports: {}", report.exports.len()));
    if !report.imports.is_empty() {
        lines.push(format!("imports: {}", report.imports.join(", ")));
    }
    lines.extend(
        report
            .issues
            .iter()
            .map(|issue| format!("not read: {issue}")),
    );
    lines
}

/// `inspect pe`.
fn pe() -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InspectPeRequest, PeInspected>(
        &["inspect", "pe"],
        "Say what a program or a DLL is.",
        "Reads the headers of a program or a DLL, such as a plugin of the script extender: 32 or 64 bit, its versions, \
         what it exports and imports, and which entry points of the script extender it has. The file is never run.",
        PAGE,
    )
    .positional("file")
    .path_param("file")
    .faces(WITH_PATHS)
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        |request: InspectPeRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let file = request.file;
            Outcome::from_result(match inspect_file(&file) {
                Ok(report) => Ok(PeInspected {
                    lines: pe_lines(&report),
                    report: json(&report),
                    file,
                }),
                Err(error @ PeError::Io(_)) => Err(Failure::refused(format!(
                    "{} cannot be read: {error}",
                    file.display()
                ))),
                Err(error) => Err(Failure::corrupt(format!(
                    "{} is not a program or a DLL: {error}",
                    file.display()
                ))),
            })
        },
        |done: &PeInspected| {
            let lines = done.lines.iter().map(|line| format!("\n  {line}"));
            done.file.display().to_string() + &lines.collect::<Vec<_>>().concat()
        },
        clean,
    )))
}

fn provided(by: &Provided) -> String {
    match &by.extender {
        Some(id) => format!("{} ({id})", by.kind.label()),
        None => by.kind.label().to_owned(),
    }
}

fn catalog_text(shown: &CatalogShown) -> String {
    let mut lines: Vec<String> = shown
        .plugins
        .iter()
        .map(|plugin| {
            let nexus = plugin.nexus_mod_id.as_ref();
            format!(
                "{} ({}{}), {} on {}: original: {}; nv-rs: {}",
                plugin.id,
                plugin.dll,
                nexus.map_or_else(String::new, |id| format!(", Nexus {id}")),
                if plugin.observed {
                    "observed"
                } else {
                    "not observed, checked"
                },
                plugin.checked_on,
                plugin.original,
                plugin.nv_rs
            )
        })
        .collect();
    lines.extend(shown.nv_rs.iter().map(|e| {
        format!(
            "the installed nv-rs has {} of the {} commands of {}",
            e.implemented, e.total, e.name
        )
    }));
    let unknown = shown.nv_rs_unknown.iter();
    lines.extend(unknown.map(|why| format!("what the installed nv-rs has is not known: {why}")));
    lines.join("\n")
}

fn refused(error: &InstanceError) -> Failure {
    Failure::refused(error.to_string())
}

/// What the nv-rs of the Instance that `name` names says it has, or why that is not known. None without an Instance.
fn coverage(
    env: &Env,
    name: Option<&str>,
) -> Result<Option<Result<Vec<ExtenderCoverage>, String>>, Failure> {
    let folder = match env.resolve_instance(name) {
        Ok(instance) => &instance.folder,
        Err(failure) if name.is_some() => return Err(failure),
        Err(_) => return Ok(None),
    };
    let instance = NvmodInstance::open_read_only(folder).map_err(|error| refused(&error))?;
    let found = Capabilities::load(&instance.nv_rs_capabilities());
    let of = |found: Capabilities| {
        let extenders = found.extenders.into_iter();
        let one = |e: nvmod_tools::Coverage| ExtenderCoverage {
            id: e.id,
            name: e.name,
            implemented: e.implemented,
            total: e.total,
        };
        extenders.map(one).collect()
    };
    Ok(Some(found.map(of).map_err(|error| error.to_string())))
}

/// `inspect catalog`.
fn catalog(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<InspectCatalogRequest, CatalogShown>(
        &["inspect", "catalog"],
        "List the script extender plugins that Raul knows.",
        "Lists the plugins of the script extender in the catalogue of Raul and in your own additions to it, with what \
         provides each in the original game and in nv-rs. For an Instance with nv-rs it also says how many commands of \
         each extender that nv-rs has.",
        PAGE,
    )
    .report(true)
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: InspectCatalogRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let coverage = coverage(&env, request.instance.as_deref());
            Outcome::from_result(coverage.map(|coverage| {
                let (nv_rs, nv_rs_unknown) = match coverage {
                    None => (Vec::new(), None),
                    Some(Ok(extenders)) => (extenders, None),
                    Some(Err(why)) => (Vec::new(), Some(why)),
                };
                let plugins = Catalog::user().plugins.into_iter();
                CatalogShown {
                    plugins: plugins
                        .map(|plugin| KnownDll {
                            original: provided(&plugin.provided_by.vanilla),
                            nv_rs: provided(&plugin.provided_by.nv_rs),
                            id: plugin.id,
                            dll: plugin.dll,
                            nexus_mod_id: plugin.nexus_mod_id.map(|id| id.to_string()),
                            observed: plugin.provenance.verified,
                            checked_on: plugin.provenance.verified_on,
                        })
                        .collect(),
                    nv_rs,
                    nv_rs_unknown,
                }
            }))
        },
        catalog_text,
        clean,
    )))
}

fn usage_text(done: &NvseUsage) -> String {
    let usage = &done.usage;
    let mut lines = vec![format!(
        "{} plugins of the Profile `{}` read, with {} compiled scripts",
        usage.plugins_read, done.profile, usage.scripts
    )];
    for not_read in &usage.plugins_not_read {
        lines.push(format!("not read: {}: {}", not_read.plugin, not_read.why));
    }
    let in_part = usage.plugins_read_in_part.iter();
    lines.extend(in_part.map(|part| format!("not read whole, so its counts are too low: {part}")));
    if usage.commands.is_empty() {
        lines.push("no script calls a command of an extender".to_owned());
    }
    for command in &usage.commands {
        let name = command.name.as_ref();
        lines.push(format!(
            "{} {}{}: {}, in nv-rs: {}, from {}",
            command.opcode,
            command.extender,
            name.map_or_else(String::new, |name| format!(" {name}")),
            match command.calls {
                1 => "1 call".to_owned(),
                calls => format!("{calls} calls"),
            },
            command.in_nv_rs,
            command
                .plugins
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    lines.join("\n")
}

/// The `Data` folder in the Staging tree of `profile`, which the plugins are read from.
pub(crate) fn staged_data(instance: &NvmodInstance, profile: &str) -> Result<PathBuf, Failure> {
    let data = instance.staging_dir(profile).join("data");
    if data.is_dir() {
        return Ok(data);
    }
    Err(Failure::refused(format!(
        "the Profile `{profile}` has no Staging tree, which the plugins are read from; `raul profile stage` builds it"
    )))
}

/// The commands that the scripts of the active plugins in the Staging tree call.
fn usage_of(
    env: &Env,
    request: &NvseUsageRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<NvseUsage, Failure> {
    let opened = env
        .resolve_instance(request.instance.as_deref())
        .and_then(|known| {
            let instance = NvmodInstance::open_read_only(&known.folder);
            let instance = instance.map_err(|error| refused(&error))?;
            let profile = instance.resolve_profile(request.profile.as_deref());
            let profile = profile.map_err(|error| refused(&error))?;
            let names = request.names.as_deref().map(CommandNames::load);
            let names = names.transpose().map_err(Failure::refused)?;
            Ok((instance, profile, names.unwrap_or_default()))
        });
    let (instance, profile, names) = match opened {
        Ok(opened) => opened,
        Err(failure) => return Outcome::Failed(failure),
    };
    let data = match staged_data(&instance, &profile) {
        Ok(data) => data,
        Err(failure) => return Outcome::Failed(failure),
    };
    let list = plugins::ListRequest {
        instance: instance.root.clone(),
        profile: Some(profile.clone()),
    };
    let active = carry(
        progress,
        cancel,
        |progress, cancel| plugins::list(&list, progress, cancel),
        |listed| {
            let active = listed.plugins.into_iter().filter(|plugin| plugin.active);
            active.map(|plugin| plugin.name).collect::<Vec<_>>()
        },
    );
    let active = match active {
        Outcome::Completed(active) => active,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    progress.report(&Event::new("inspect.read_plugins", 0, 0));
    let request = UsageRequest {
        plugins: &active,
        data: &data,
        names: &names,
        capabilities: &instance.nv_rs_capabilities(),
    };
    match extender_usage(&request, cancel) {
        Some(usage) => Outcome::Completed(NvseUsage { profile, usage }),
        None => Outcome::Cancelled,
    }
}

/// `inspect nvse-usage`.
fn nvse_usage(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<NvseUsageRequest, NvseUsage>(
        &["inspect", "nvse-usage"],
        "Say which commands of the script extenders the active plugins call.",
        "Counts the commands of the script extenders in the compiled scripts of the active plugins, with the plugins \
         that call them. It reads the plugins from the Staging tree of the Profile. With --names, a list that you give, \
         a command is shown with its name, and with nv-rs in the Instance also whether that has it. A plugin that is \
         damaged, or that ends too early, is counted as far as it can be read, and named with the reason and the place. \
         It shows numbers and names only, never the text of a script.",
        PAGE,
    )
    .path_param("names")
    .param_faces("names", WITH_PATHS)
    .report(true)
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: NvseUsageRequest, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
            usage_of(&env, &request, progress, cancel)
        },
        usage_text,
        clean,
    )))
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["inspect"],
            "Look inside the files of the game and of mods.",
        )
        .job(pe()?)
        .job(catalog(env)?)
        .job(nvse_usage(env)?))
}
