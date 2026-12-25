// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-cli

//! Which commands of the script extenders the compiled scripts of some plugins call, and whether the installed nv-rs
//! has them. Only opcode numbers, the names that the caller gives, counts and plugin names come out: no text of a
//! script and no content of a record. `nvmod nvse-usage` has these rules in its command line still.

use crate::{Capabilities, CapabilitiesError};
use nvbase_files::{CaseFold, OsFs, Want, find_ci};
use nvbase_jobs::CancelToken;
use nvdata_esm::scripts::{Fault, ScanLimits, ScanReport, command_calls, visit_compiled_scripts};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::Read as _;
use std::path::Path;

/// The largest plugin that is read, as a bound on memory.
const MAX_PLUGIN_BYTES: u64 = 1 << 30;

/// The id of the extender that has the opcode, or None for a command of the game itself.
///
/// `[hypothesis]`: the ranges are those of `nvmod nvse-usage`, which names no public source for them.
fn extender_of(opcode: u16) -> Option<&'static str> {
    match opcode {
        ..0x1400 => None,
        0x1400..=0x1fff => Some("xnvse"),
        0x2200..=0x233a | 0x2600..=0x2942 => Some("jip-ln"),
        0x21c0..=0x21c8 => Some("mcm"),
        0x3100..=0x329b => Some("johnnyguitar"),
        0x3920..=0x3929 => Some("knvse"),
        0x3c93..=0x3d74 => Some("showoff"),
        _ => Some("unknown"),
    }
}

/// The names of commands by their opcode, from a list that a person gives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandNames(BTreeMap<u16, Vec<String>>);

impl CommandNames {
    /// The names in `text`: a line for each, with the opcode in hexadecimal digits, a tab and the name. An opcode with
    /// a second name has a second line. A line that starts with `#`, and one that does not fit, is left out.
    #[must_use]
    pub fn parse(text: &str) -> CommandNames {
        let mut names: BTreeMap<u16, Vec<String>> = BTreeMap::new();
        for line in text.lines().filter(|line| !line.starts_with('#')) {
            let mut columns = line.split('\t').map(str::trim);
            let (Some(opcode), Some(name)) = (columns.next(), columns.next()) else {
                continue;
            };
            let digits = opcode.trim_start_matches("0x").trim_start_matches("0X");
            if let (Ok(opcode), false) = (u16::from_str_radix(digits, 16), name.is_empty()) {
                names.entry(opcode).or_default().push(name.to_owned());
            }
        }
        CommandNames(names)
    }

    /// The names in the file at `path`.
    ///
    /// # Errors
    /// A reason when it cannot be read.
    pub fn load(path: &Path) -> Result<CommandNames, String> {
        let text = std::fs::read_to_string(path);
        text.map(|text| CommandNames::parse(&text))
            .map_err(|e| format!("the list of names {} cannot be read: {e}", path.display()))
    }
}

/// Where to look for the commands.
#[derive(Debug, Clone, Copy)]
pub struct UsageRequest<'a> {
    /// The names of the plugins, in any case of their letters.
    pub plugins: &'a [String],
    /// The folder with the plugins.
    pub data: &'a Path,
    /// The names of the commands.
    pub names: &'a CommandNames,
    /// The file in which the installed nv-rs says what it has. It need not exist.
    pub capabilities: &'a Path,
}

/// One command of an extender that a script calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CommandUse {
    /// The opcode, as `0x` and four digits.
    pub opcode: String,
    /// The id of the extender that has it, or `unknown`.
    pub extender: &'static str,
    /// Its name, when the list of names has it.
    pub name: Option<String>,
    /// Whether the installed nv-rs has it: `built`, `missing`, or `unchecked` when that cannot be told.
    pub in_nv_rs: &'static str,
    /// How many calls there are.
    pub calls: u64,
    /// The plugins whose scripts call it.
    pub plugins: BTreeSet<String>,
}

/// A place in a plugin that could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Place {
    /// The offset in the file, in bytes.
    pub at: u64,
    /// What is wrong there. It never repeats what the file says.
    pub why: String,
}

impl From<Fault> for Place {
    fn from(fault: Fault) -> Self {
        Self {
            at: fault.at as u64,
            why: fault.kind.to_string(),
        }
    }
}

/// A plugin that was read only in part, so that it can call more than was counted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ReadInPart {
    /// Its name.
    pub plugin: String,
    /// How many of its records could not be read. The reading went on after each.
    pub records_not_read: u64,
    /// The first of them.
    pub first_not_read: Option<Place>,
    /// Where the reading ended before the end of the file, or of the group of records around that place.
    pub ended_early: Option<Place>,
}

impl ReadInPart {
    fn of(plugin: &str, report: &ScanReport) -> Option<Self> {
        (!report.is_whole()).then(|| Self {
            plugin: plugin.to_owned(),
            records_not_read: report.unread_records as u64,
            first_not_read: report.first_unread.map(Place::from),
            ended_early: report.ended_early.map(Place::from),
        })
    }
}

impl fmt::Display for ReadInPart {
    /// `Made.esp: 2 records could not be read, the first at byte 80: <why>; the reading ended early at byte 912: <why>`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.plugin)?;
        let mut mark = ": ";
        if let Some(Place { at, why }) = &self.first_not_read {
            match self.records_not_read {
                1 => write!(f, "{mark}a record could not be read, at byte {at}: {why}"),
                count => write!(
                    f,
                    "{mark}{count} records could not be read, the first at byte {at}: {why}"
                ),
            }?;
            mark = "; ";
        }
        if let Some(Place { at, why }) = &self.ended_early {
            write!(f, "{mark}the reading ended early, at byte {at}: {why}")?;
        }
        Ok(())
    }
}

/// A plugin that could not be read at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct NotRead {
    /// Its name.
    pub plugin: String,
    /// Why not.
    pub why: String,
}

/// The commands of the extenders that some plugins call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ExtenderUsage {
    /// How many plugins were read, those that were read in part among them.
    pub plugins_read: u64,
    /// The plugins that were read in part. The counts are too low by what is in the rest of them.
    pub plugins_read_in_part: Vec<ReadInPart>,
    /// The plugins that could not be read at all.
    pub plugins_not_read: Vec<NotRead>,
    /// How many compiled scripts they have.
    pub scripts: u64,
    /// What came of the file of the installed nv-rs: `used`, `missing` or `invalid`.
    pub capabilities: &'static str,
    /// The commands, the one with the most calls first.
    pub commands: Vec<CommandUse>,
}

/// The names of the commands that the installed nv-rs has, by the id of the extender and in small letters.
type Built = BTreeMap<String, BTreeSet<String>>;

fn built(path: &Path) -> (&'static str, Built) {
    match Capabilities::load(path) {
        Err(CapabilitiesError::Missing) => return ("missing", Built::new()),
        Err(CapabilitiesError::Invalid(_)) => return ("invalid", Built::new()),
        Ok(_) => {}
    }
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let Ok(file) = serde_json::from_str::<Value>(&text) else {
        return ("invalid", Built::new());
    };
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let mut built = Built::new();
    for extender in list(&file["extenders"]) {
        let names = list(&extender["commands"]["implemented_names"]);
        let names = names.iter().filter_map(Value::as_str);
        if let Some(id) = extender["id"].as_str() {
            built.insert(id.to_owned(), names.map(str::to_lowercase).collect());
        }
    }
    ("used", built)
}

/// The bytes of the plugin `name`, or why there are none.
fn read_plugin(data: &Path, name: &str) -> Result<Vec<u8>, String> {
    let file = find_ci(&OsFs, data, name, Want::File, CaseFold::Ascii);
    let file = file.ok_or("it is not in the Staging tree")?;
    let mut bytes = Vec::new();
    std::fs::File::open(file)
        .and_then(|file| file.take(MAX_PLUGIN_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("it cannot be opened or read: {}", e.kind()))?;
    if bytes.len() as u64 > MAX_PLUGIN_BYTES {
        return Err(format!("it is larger than {MAX_PLUGIN_BYTES} bytes"));
    }
    Ok(bytes)
}

/// The commands of the extenders that the scripts of the plugins of `request` call. Reads only. None when `cancel` is
/// cancelled, which is looked at before each plugin. One plugin and one of its scripts are in memory at a time.
#[must_use]
pub fn extender_usage(request: &UsageRequest, cancel: &CancelToken) -> Option<ExtenderUsage> {
    let mut calls: BTreeMap<u16, (u64, BTreeSet<String>)> = BTreeMap::new();
    let mut plugins_not_read = Vec::new();
    let mut plugins_read_in_part = Vec::new();
    let mut scripts = 0;
    for plugin in request.plugins {
        if cancel.is_cancelled() {
            return None;
        }
        let bytes = match read_plugin(request.data, plugin) {
            Ok(bytes) => bytes,
            Err(why) => {
                let plugin = plugin.clone();
                plugins_not_read.push(NotRead { plugin, why });
                continue;
            }
        };
        let report = visit_compiled_scripts(&bytes, &ScanLimits::DEFAULT, |script| {
            let of_an_extender = |opcode: &u16| extender_of(*opcode).is_some();
            for opcode in command_calls(script).into_iter().filter(of_an_extender) {
                let (count, callers) = calls.entry(opcode).or_default();
                *count += 1;
                callers.insert(plugin.clone());
            }
        });
        scripts += report.scripts as u64;
        plugins_read_in_part.extend(ReadInPart::of(plugin, &report));
    }
    let (capabilities, built) = built(request.capabilities);
    let mut commands: Vec<CommandUse> = calls
        .into_iter()
        .filter_map(|(opcode, (calls, plugins))| {
            let extender = extender_of(opcode)?;
            let names = request.names.0.get(&opcode).map_or(&[][..], Vec::as_slice);
            let has = |built: &BTreeSet<String>| {
                names
                    .iter()
                    .any(|name| built.contains(&name.to_lowercase()))
            };
            Some(CommandUse {
                opcode: format!("0x{opcode:04X}"),
                extender,
                name: names.first().cloned(),
                in_nv_rs: match built.get(extender) {
                    Some(built) if has(built) => "built",
                    Some(_) if !names.is_empty() => "missing",
                    _ => "unchecked",
                },
                calls,
                plugins,
            })
        })
        .collect();
    commands.sort_by(|a, b| b.calls.cmp(&a.calls).then_with(|| a.opcode.cmp(&b.opcode)));
    Some(ExtenderUsage {
        plugins_read: (request.plugins.len() - plugins_not_read.len()) as u64,
        plugins_read_in_part,
        plugins_not_read,
        scripts,
        capabilities,
        commands,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::plugin_builder::{PluginBuilder, ScdaBuilder};
    use nvdata_testkit::{TempDir, write_file};
    use nvmod_testkit::capabilities_json;

    const MARKER: &str = "a line of made-up script text";

    /// A folder with two plugins whose scripts call commands.
    fn folder() -> TempDir {
        let dir = TempDir::new("extender-usage");
        let one = ScdaBuilder::new()
            .call(0x0100)
            .call(0x1401)
            .call(0x1401)
            .call(0x2201)
            .call(0x5000);
        let two = ScdaBuilder::new().call(0x1401).call(0x3101);
        let plugin = |code: ScdaBuilder| PluginBuilder::new().script(code.build(), MARKER).build();
        write_file(dir.path(), "One.esp", &plugin(one));
        write_file(dir.path(), "two.ESP", &plugin(two));
        dir
    }

    fn usage(dir: &TempDir, names: &str) -> ExtenderUsage {
        let plugins = ["One.esp", "Two.esp", "Gone.esp"].map(str::to_owned);
        let request = UsageRequest {
            plugins: &plugins,
            data: dir.path(),
            names: &CommandNames::parse(names),
            capabilities: &dir.path().join("capabilities.json"),
        };
        extender_usage(&request, &CancelToken::new()).unwrap()
    }

    #[test]
    fn calls_are_counted_for_each_command_of_an_extender_and_nothing_else_is_told() {
        let usage = usage(&folder(), "");
        assert_eq!((usage.plugins_read, usage.scripts), (2, 2));
        let why = "it is not in the Staging tree".to_owned();
        let plugin = "Gone.esp".to_owned();
        assert_eq!(usage.plugins_not_read, [NotRead { plugin, why }]);
        assert_eq!(usage.plugins_read_in_part, []);
        assert_eq!(usage.capabilities, "missing");
        let rows: Vec<_> = usage
            .commands
            .iter()
            .map(|c| (c.opcode.as_str(), c.extender, c.calls, c.plugins.len()))
            .collect();
        assert_eq!(
            rows,
            [
                ("0x1401", "xnvse", 3, 2),
                ("0x2201", "jip-ln", 1, 1),
                ("0x3101", "johnnyguitar", 1, 1),
                ("0x5000", "unknown", 1, 1),
            ]
        );
        assert!(usage.commands.iter().all(|c| c.in_nv_rs == "unchecked"));
        assert!(!serde_json::to_string(&usage).unwrap().contains(MARKER));
    }

    #[test]
    fn a_command_with_a_name_is_looked_up_in_what_nv_rs_says_it_has() {
        let dir = folder();
        let names =
            "# made up\n1401\tMadeOne\n0x1401\tCOMMAND1\n2201\tMadeTwo\nnot a line\n3101\t\n";
        let file = dir.path().join("capabilities.json");
        std::fs::write(
            &file,
            capabilities_json(&[("xnvse", "X", 1, 9), ("jip-ln", "J", 1, 9)]),
        )
        .unwrap();
        let states = |usage: &ExtenderUsage| -> Vec<(Option<String>, &'static str)> {
            let commands = usage.commands.iter();
            commands.map(|c| (c.name.clone(), c.in_nv_rs)).collect()
        };
        let known = |name: &str| Some(name.to_owned());
        assert_eq!(
            states(&usage(&dir, names)),
            [
                (known("MadeOne"), "built"),
                (known("MadeTwo"), "missing"),
                (None, "unchecked"),
                (None, "unchecked"),
            ]
        );
        std::fs::write(&file, "{}").unwrap();
        assert_eq!(usage(&dir, names).capabilities, "invalid");
        assert!(CommandNames::load(&dir.path().join("none")).is_err());
    }

    #[test]
    fn a_plugin_that_ends_early_is_named_with_the_reason_and_the_place() {
        let dir = folder();
        let script = || ScdaBuilder::new().call(0x1401).build();
        let plugin = PluginBuilder::new()
            .script(script(), MARKER)
            .script(script(), MARKER)
            .build();
        let whole = plugin.len();
        write_file(dir.path(), "One.esp", &plugin[..whole - 1]);
        let usage = usage(&dir, "");
        // The group with the scripts says that it is larger than the file, so none of it is read.
        assert_eq!((usage.plugins_read, usage.scripts), (2, 1));
        let [part] = usage.plugins_read_in_part.as_slice() else {
            panic!("{:?}", usage.plugins_read_in_part);
        };
        assert_eq!(part.plugin, "One.esp");
        let end = part.ended_early.as_ref().unwrap();
        assert!(end.at > 0 && end.at < whole as u64);
        let text = part.to_string();
        let expected = format!("One.esp: the reading ended early, at byte {}: ", end.at);
        assert!(text.starts_with(&expected), "{text}");
        assert!(!serde_json::to_string(&usage).unwrap().contains(MARKER));
    }

    #[test]
    fn records_that_could_not_be_read_are_counted_with_the_first_place() {
        let place = |at| Place {
            at,
            why: "made up".to_owned(),
        };
        let mut part = ReadInPart {
            plugin: "Made.esp".to_owned(),
            records_not_read: 1,
            first_not_read: Some(place(80)),
            ended_early: None,
        };
        assert_eq!(
            part.to_string(),
            "Made.esp: a record could not be read, at byte 80: made up"
        );
        part.records_not_read = 3;
        part.ended_early = Some(place(912));
        assert_eq!(
            part.to_string(),
            "Made.esp: 3 records could not be read, the first at byte 80: made up; the reading ended early, at byte \
             912: made up"
        );
    }

    #[test]
    fn a_cancelled_run_reads_no_plugin() {
        let cancel = CancelToken::new();
        cancel.cancel();
        let request = UsageRequest {
            plugins: &["One.esp".to_owned()],
            data: Path::new("nowhere"),
            names: &CommandNames::default(),
            capabilities: Path::new("nowhere"),
        };
        assert_eq!(extender_usage(&request, &cancel), None);
    }
}
