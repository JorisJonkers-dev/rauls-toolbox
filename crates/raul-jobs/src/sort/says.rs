// SPDX-License-Identifier: GPL-3.0-only

//! What the rules of a masterlist say about a Load order: the messages, the problems, and what was skipped.

use std::path::Path;

use loot_api::api::{
    CheckOutput, Finding, Identity, Location, Message, PluginResult, SortOutput, plain,
};
use raul_job::Verdict;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One thing that the rules say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Said {
    /// What it is: `say`, `warn` or `error` for a message of the masterlist or of LOOT, `problem` for a rule that is
    /// broken, `note` for something to know about a rule.
    pub kind: String,
    /// The text. A message is in Markdown, as the masterlist writes it.
    pub text: String,
}

/// A page about a plugin, as the masterlist names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginLink {
    /// The address, `http` or `https`.
    pub url: String,
    /// The name of the page.
    pub name: Option<String>,
}

/// Which masterlist the rules are from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RulesFrom {
    /// The version, when it is the masterlist that this Raul pins.
    pub version: Option<String>,
    /// The git blob id of the file: what `git hash-object` prints, and what LOOT keeps of its own masterlist.
    pub digest: String,
    /// When LOOT updated the file. None when LOOT did not write it.
    pub updated: Option<String>,
}

impl RulesFrom {
    /// `identity`, of a masterlist that this Raul pins as `version`.
    pub(super) fn new(identity: Identity, version: Option<String>) -> Self {
        Self {
            version,
            digest: identity.digest,
            updated: identity.updated,
        }
    }

    /// The masterlist `file` in one line.
    fn line(&self, file: &Path) -> String {
        let version = self.version.as_ref();
        let version = version.map_or_else(String::new, |v| format!(", version {v}"));
        let updated = self.updated.as_deref().map(plain);
        let updated = updated.map_or_else(String::new, |day| format!(", updated by LOOT {day}"));
        format!(
            "masterlist: {}{version}{updated}, id {}",
            file.display(),
            self.digest
        )
    }
}

/// What the rules say about one plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PluginSays {
    /// The plugin.
    pub plugin: String,
    /// The messages and the problems.
    pub says: Vec<Said>,
    /// The Bash Tags to add.
    pub tags_added: Vec<String>,
    /// The Bash Tags to remove.
    pub tags_removed: Vec<String>,
    /// The Bash Tags that the description of the plugin lists.
    pub tags_in_description: Vec<String>,
    /// The pages about the plugin.
    pub links: Vec<PluginLink>,
}

impl PluginSays {
    /// Whether there is only something to look up, and nothing that the rules say.
    fn is_quiet(&self) -> bool {
        self.says.is_empty() && self.tags_added.is_empty() && self.tags_removed.is_empty()
    }

    /// The lines below the name of the plugin.
    fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self.says.iter().map(Said::line).collect();
        let tags: Vec<String> = (self.tags_added.iter().map(|tag| format!("+{tag}")))
            .chain(self.tags_removed.iter().map(|tag| format!("-{tag}")))
            .collect();
        if !tags.is_empty() {
            lines.push(format!("  [tags] {}", plain(&tags.join(" "))));
        }
        if !self.tags_in_description.is_empty() {
            let listed = plain(&self.tags_in_description.join(" "));
            lines.push(format!("  [tags of its description] {listed}"));
        }
        lines.extend(self.links.iter().map(|link| {
            let name = link.name.as_deref().map(plain);
            name.map_or_else(
                || format!("  [link] {}", link.url),
                |name| format!("  [link] {} ({name})", link.url),
            )
        }));
        lines
    }
}

/// What the rules say about a Load order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RulesSay {
    /// Which masterlist they are from.
    pub from: RulesFrom,
    /// How many rules are broken.
    pub problems: usize,
    /// What they say about no plugin in particular.
    pub general: Vec<Said>,
    /// The plugins that they say something about, or that have a page or Bash Tags to look up, in Load order.
    pub plugins: Vec<PluginSays>,
    /// The plugins of the Load order that are not in the `Data` folder.
    pub not_installed: Vec<String>,
    /// What was skipped: a plugin header that cannot be read, a name that is twice in the list, an entry of the
    /// masterlist. Also that an older masterlist was used.
    pub warnings: Vec<String>,
}

impl Said {
    fn line(&self) -> String {
        format!("  [{}] {}", self.kind, plain(&self.text))
    }
}

/// `location` when a person may open it.
fn link(location: &Location) -> Option<PluginLink> {
    let url = location.web()?.to_owned();
    Some(PluginLink {
        url,
        name: location.name.clone(),
    })
}

fn message(message: &Message) -> Said {
    Said {
        kind: message.kind.label().to_owned(),
        text: message.text.clone(),
    }
}

fn finding(finding: &Finding) -> Said {
    Said {
        kind: if finding.hard { "problem" } else { "note" }.to_owned(),
        text: finding.text.clone(),
    }
}

fn about(plugins: &[PluginResult]) -> Vec<PluginSays> {
    plugins
        .iter()
        .map(|plugin| PluginSays {
            plugin: plugin.name.clone(),
            says: plugin
                .messages
                .iter()
                .chain(&plugin.generated_messages)
                .map(message)
                .chain(plugin.findings.iter().map(finding))
                .collect(),
            tags_added: plugin.tags_added.clone(),
            tags_removed: plugin.tags_removed.clone(),
            tags_in_description: plugin.bash_tags.clone(),
            links: plugin.locations.iter().filter_map(link).collect(),
        })
        .filter(|about| {
            !(about.is_quiet() && about.tags_in_description.is_empty() && about.links.is_empty())
        })
        .collect()
}

impl RulesSay {
    /// What they say after a sort, about the sorted order.
    pub(super) fn of_sort(output: &SortOutput, from: RulesFrom) -> Self {
        Self {
            from,
            problems: output.hard_violations(),
            general: output
                .general_messages
                .iter()
                .chain(&output.generated_general_messages)
                .map(message)
                .collect(),
            plugins: about(&output.plugins),
            not_installed: output.not_installed.clone(),
            warnings: output.warnings.clone(),
        }
    }

    /// What they say about an order that was not sorted.
    pub(super) fn of_check(output: &CheckOutput, from: RulesFrom) -> Self {
        Self {
            from,
            problems: output.hard_violations(),
            general: output
                .general_messages
                .iter()
                .chain(&output.generated_general_messages)
                .map(message)
                .chain(output.general_findings.iter().map(finding))
                .collect(),
            plugins: about(&output.plugins),
            not_installed: output.not_installed.clone(),
            warnings: output.warnings.clone(),
        }
    }

    /// The same with `older` as its first warning: what to know about the masterlist that was used.
    pub(super) fn noting(mut self, older: Option<String>) -> Self {
        self.warnings.splice(0..0, older);
        self
    }

    /// A broken rule is a problem (exit 1).
    pub(super) fn verdict(&self) -> Verdict {
        if self.problems == 0 {
            Verdict::Clean
        } else {
            Verdict::Problem
        }
    }

    /// The text for a person, one line for each thing that is said, and which masterlist said it: `file`. A plugin that
    /// has only something to look up is not in it, because most plugins of a masterlist have a page.
    pub(super) fn lines(&self, file: &Path) -> Vec<String> {
        let mut lines = Vec::new();
        for about in self.plugins.iter().filter(|about| !about.is_quiet()) {
            lines.push(about.plugin.clone());
            lines.extend(about.lines());
        }
        if !self.general.is_empty() {
            lines.push("general".to_owned());
            lines.extend(self.general.iter().map(Said::line));
        }
        lines.extend(
            self.not_installed
                .iter()
                .map(|plugin| format!("not installed: {plugin}")),
        );
        lines.extend(
            self.warnings
                .iter()
                .map(|warning| format!("skipped: {}", plain(warning))),
        );
        lines.push(self.from.line(file));
        if self.problems > 0 {
            lines.push(format!("problems: {}", self.problems));
        }
        lines
    }
}
