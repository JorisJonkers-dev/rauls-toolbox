// SPDX-License-Identifier: GPL-3.0-only
//! How the Mods of a Profile stand with `nvengine`, the engine of this project, for a Profile that is played with it.
//! What was seen comes from [`crate::engine_signs`], and the verdicts are data of `nvmod-catalog`.
//!
//! What a plugin or a tool does to the original program is not there in this engine, and the picture would be the first
//! to say so. So it is one finding for the Profile, and one line for each Mod in the report. The game starts all the same.

use crate::engine_signs::{Place, Seen, SeenFile};
use nvmod_catalog::{Catalog, EngineMod, EngineMods, PLAY_THE_ORIGINAL, Sign, Stand, Tag, Verdict};
use nvmod_core::games::GameValues;
use nvmod_core::{Finding, Severity, Target};
use serde::Serialize;
use std::collections::BTreeMap;

/// The code of the finding.
const CODE: &str = "nvengine.mods";
/// The most files that one line of the report names.
const FILES_NAMED: usize = 3;
/// The most names in the finding.
const NAMES: usize = 5;

/// How one Mod or tool stands with the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Standing {
    /// The id of the row that knows it, or of the way in which it works.
    pub id: String,
    /// Its name: the one that people know, or that of its file or its folder.
    pub name: String,
    /// Where it is: `game`, `mod` or `overwrite`.
    pub place: &'static str,
    /// The folder name of the Mod that it is, or that it is in.
    #[serde(rename = "mod", skip_serializing_if = "Option::is_none")]
    pub in_mod: Option<String>,
    /// The files by which it was known, the first few. Empty when the number or the name of the Mod says it.
    pub files: Vec<String>,
    /// How many more files there are.
    pub more_files: usize,
    /// The verdict.
    pub verdict: Verdict,
    /// The verdict in the words for a person.
    pub words: &'static str,
    /// The sentence for a person, which goes on after the name.
    pub says: String,
    /// What the player has to do, if anything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_do: Option<String>,
    /// Whether the verdict is what should be, and nobody has seen it with the Mod itself.
    pub expected: bool,
    /// Whether the engine is to have the same by itself, and has not yet.
    pub planned: bool,
    /// The settings of the engine that do the same.
    pub settings: Vec<String>,
    /// The rows of the feature catalogue of the engine that the verdict hangs on.
    pub rows: Vec<String>,
    /// The public page that says what the mod does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// How sure that is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<Tag>,
}

/// How the Mods and tools of a Profile stand with the engine of this project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OurEngineReport {
    /// The name of the engine.
    pub engine: &'static str,
    /// How many have each verdict. Every verdict is there.
    pub counts: BTreeMap<Verdict, usize>,
    /// What was found, in the order of the verdicts, and then the copy of the game, the Mods from the strongest and
    /// Overwrite.
    pub mods: Vec<Standing>,
}

impl OurEngineReport {
    /// The report as lines for people. Empty when nothing was found.
    #[must_use]
    pub fn to_lines(&self) -> Vec<String> {
        if self.mods.is_empty() {
            return Vec::new();
        }
        let counted: Vec<String> = self
            .counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(verdict, count)| format!("{count} {}", verdict.words()))
            .collect();
        let mut lines = vec![format!(
            "Mods and tools with `{}`, the engine of this Instance: {}",
            self.engine,
            counted.join(", ")
        )];
        lines.extend(self.mods.iter().map(Standing::line));
        if self
            .counts
            .get(&Verdict::OnlyOriginal)
            .is_some_and(|count| *count > 0)
        {
            lines.push(format!("  {PLAY_THE_ORIGINAL}"));
        }
        lines
    }

    /// The one finding about the Profile `profile`: what is not there with this engine. None when nothing is missing.
    pub(crate) fn finding(&self, profile: &str) -> Option<Finding> {
        let named = |verdict| {
            let of_it = self.mods.iter().filter(|one| one.verdict == verdict);
            let mut names: Vec<&str> = Vec::new();
            for one in of_it {
                if !names.contains(&one.name.as_str()) {
                    names.push(&one.name);
                }
            }
            names
        };
        let (only, unknown) = (named(Verdict::OnlyOriginal), named(Verdict::NotKnown));
        let mut parts = Vec::new();
        if !only.is_empty() {
            let who = match only.len() {
                1 => "1 mod or tool of this Profile works".to_owned(),
                many => format!("{many} mods and tools of this Profile work"),
            };
            parts.push(format!(
                "{who} only with the original game: {}",
                listed(&only)
            ));
        }
        if !unknown.is_empty() {
            parts.push(format!(
                "Raul does not know how this stands: {}",
                listed(&unknown)
            ));
        }
        if parts.is_empty() {
            return None;
        }
        let severity = if only.is_empty() {
            Severity::Info
        } else {
            Severity::Warning
        };
        parts.push(format!(
            "This does not stop a start with `{}`. The report says of each what is missing",
            self.engine
        ));
        Some(Finding::new(CODE, severity, profile, parts.join(". ")))
    }
}

/// `names`, the first few of them.
fn listed(names: &[&str]) -> String {
    let shown = names[..names.len().min(NAMES)].join(", ");
    match names.len().saturating_sub(NAMES) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

impl Standing {
    fn new(id: &str, name: &str, place: &Place, files: &[&str], stand: &Stand) -> Self {
        let (word, in_mod) = match place {
            Place::Game => ("game", None),
            Place::Mod(name) => ("mod", Some(name.clone())),
            Place::Overwrite => ("overwrite", None),
        };
        Self {
            id: id.to_owned(),
            name: name.to_owned(),
            place: word,
            in_mod,
            files: files
                .iter()
                .take(FILES_NAMED)
                .map(ToString::to_string)
                .collect(),
            more_files: files.len().saturating_sub(FILES_NAMED),
            verdict: stand.verdict,
            words: stand.verdict.words(),
            says: stand.says(),
            to_do: stand.to_do().map(str::to_owned),
            expected: stand.is_expected(),
            planned: stand.is_planned(),
            settings: stand.settings.clone(),
            rows: stand.rows.clone(),
            source: stand.source.clone(),
            tag: stand.tag,
        }
    }

    /// The line of the report.
    fn line(&self) -> String {
        let place = match (&self.in_mod, self.place) {
            (Some(name), _) if *name == self.name => String::new(),
            (Some(name), _) => format!(" (in the mod {name})"),
            (None, "game") => " (in the copy of the game)".to_owned(),
            (None, _) => " (in Overwrite)".to_owned(),
        };
        // What is the same for all is said once, at the end.
        let own = self
            .to_do
            .as_ref()
            .filter(|to_do| *to_do != PLAY_THE_ORIGINAL);
        let own = own.map_or_else(String::new, |to_do| format!("; {to_do}"));
        format!(
            "  [{}] {}{place}: {}{own}",
            self.words, self.name, self.says
        )
    }
}

/// The name of the file at the end of `path`.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// What the verdicts come from.
struct Known<'a> {
    game: &'a GameValues,
    table: &'a EngineMods,
    catalog: &'a Catalog,
}

impl Known<'_> {
    /// The line for what only `sign` says, in `place`, under the name `name`.
    fn by_sign(&self, sign: Sign, name: &str, place: &Place, files: &[&str]) -> Option<Standing> {
        let way = self.table.way_of(sign)?;
        Some(Standing::new(&way.id, name, place, files, &way.nvengine))
    }

    /// The line for a Mod or a tool that has a row.
    fn by_row(one: &EngineMod, place: &Place, files: &[&str]) -> Standing {
        Standing::new(&one.id, &one.name, place, files, &one.stand)
    }

    /// The line for the library `file` of the script extender or of a plugin of it, and whether the catalogue knows it.
    fn by_library(&self, sign: Sign, file: &str, place: &Place) -> (Option<Standing>, bool) {
        let entry = self.catalog.by_dll(file_name(file));
        if let Some((entry, stand)) = entry.and_then(|e| Some((e, e.nvengine.as_ref()?))) {
            let line = Standing::new(&entry.id, &entry.name, place, &[file], stand);
            return (Some(line), true);
        }
        let name = match sign {
            Sign::Extender => self.game.extender.name,
            _ => entry.map_or_else(|| file_name(file), |entry| entry.name.as_str()),
        };
        (self.by_sign(sign, name, place, &[file]), false)
    }

    /// The tools that `files` in `place` are the sign of, and the libraries in front of the graphics driver that no
    /// tool explains.
    fn tools(&self, files: &[&str], place: &Place) -> Vec<Standing> {
        let is_front = |file: &&&str| self.table.sign_of(file) == Some(Sign::DriverLibrary);
        let front: Vec<&str> = files.iter().filter(is_front).copied().collect();
        let mut found = Vec::new();
        for one in self.table.mods.iter().filter(|one| !one.files.is_empty()) {
            let own = |file: &&&str| {
                let name = file_name(file).to_ascii_lowercase();
                one.files.contains(&name)
            };
            let own: Vec<&str> = files.iter().filter(own).copied().collect();
            if !own.is_empty() {
                let shown: Vec<&str> = front.iter().chain(&own).copied().collect();
                found.push(Self::by_row(one, place, &shown));
            }
        }
        if found.is_empty() && !front.is_empty() {
            let name = file_name(front[0]);
            found.extend(self.by_sign(Sign::DriverLibrary, name, place, &front));
        }
        found
    }

    /// What is beside the program of the game.
    fn beside(&self, seen: &Seen) -> Vec<Standing> {
        let files: Vec<&str> = seen.beside.iter().map(String::as_str).collect();
        let library = self.game.extender.library;
        let mut found = self.tools(&files, &Place::Game);
        if let Some(file) = files.iter().find(|file| file.eq_ignore_ascii_case(library)) {
            found.extend(self.by_library(Sign::Extender, file, &Place::Game).0);
        }
        if seen.more_memory {
            let changed = self.table.mods.iter().find(|one| one.changes_the_program);
            found.extend(changed.map(|one| Self::by_row(one, &Place::Game, &[])));
        }
        found
    }

    /// What is in the data folder that comes from `place`. `whole` is the row of the Mod itself, when it has one.
    fn inside(&self, seen: &Seen, place: &Place, whole: Option<&EngineMod>) -> Vec<Standing> {
        let is_here = |file: &&SeenFile| file.place == *place;
        let here = seen.files.iter().filter(is_here);
        let files: Vec<&str> = here.map(|file| file.path.as_str()).collect();
        let mut found: Vec<Standing> = Vec::new();
        found.extend(whole.map(|one| Self::by_row(one, place, &[])));
        // A row that says of the whole Mod that it does not work here, or is not needed, holds for all in it that has no
        // row of its own. One that says that a part works does not speak for its libraries and shaders.
        let in_part =
            |one: &EngineMod| matches!(one.stand.verdict, Verdict::Works | Verdict::WorksInPart);
        let is_told = whole.is_some_and(|one| !in_part(one));
        for tool in self.tools(&files, place) {
            let is_whole = whole.is_some_and(|one| one.id == tool.id);
            if !(is_whole || is_told && tool.is_a_guess()) {
                found.push(tool);
            }
        }
        for file in &files {
            if crate::plugins::is_library_of(&file.to_ascii_lowercase(), self.game) {
                let (line, is_known) = self.by_library(Sign::ExtenderPlugin, file, place);
                if is_known || !is_told {
                    found.extend(line);
                }
            }
        }
        // The files of the game itself are no sign of a Mod, and what works only with the original game is said already.
        let is_said = |one: &Standing| one.verdict == Verdict::OnlyOriginal;
        if is_told || *place == Place::Game || found.iter().any(is_said) {
            return found;
        }
        let name = match place {
            Place::Mod(name) => name,
            _ => crate::OVERWRITE,
        };
        for sign in [Sign::ShaderFiles, Sign::MenuFiles] {
            let of_it = |file: &&&str| self.table.sign_of(file) == Some(sign);
            let of_it: Vec<&str> = files.iter().filter(of_it).copied().collect();
            if !of_it.is_empty() {
                found.extend(self.by_sign(sign, name, place, &of_it));
            }
        }
        found
    }
}

impl Standing {
    /// Whether only a file says it, and no row knows the Mod.
    fn is_a_guess(&self) -> bool {
        self.verdict == Verdict::NotKnown
    }
}

/// How what was `seen` stands with the engine of this project.
pub(crate) fn judge(
    seen: &Seen,
    game: &GameValues,
    table: &EngineMods,
    catalog: &Catalog,
) -> OurEngineReport {
    let known = Known {
        game,
        table,
        catalog,
    };
    let mut mods = known.beside(seen);
    mods.extend(known.inside(seen, &Place::Game, None));
    for one in &seen.mods {
        let by_number = one
            .number
            .and_then(|(game, number)| table.by_number(game, number));
        let whole = by_number.or_else(|| table.by_name(&one.name));
        mods.extend(known.inside(seen, &Place::Mod(one.name.clone()), whole));
    }
    mods.extend(known.inside(seen, &Place::Overwrite, None));
    mods.sort_by_key(|one| one.verdict);
    let mut counts: BTreeMap<Verdict, usize> = Verdict::ALL.map(|verdict| (verdict, 0)).into();
    for one in &mods {
        *counts.entry(one.verdict).or_default() += 1;
    }
    OurEngineReport {
        engine: Target::NvEngine.engine(),
        counts,
        mods,
    }
}

#[cfg(test)]
mod tests;
