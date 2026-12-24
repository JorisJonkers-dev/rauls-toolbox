// SPDX-License-Identifier: GPL-3.0-only

//! What the rules of a masterlist say about a Load order: the messages, the problems, and what was skipped.

use loot_api::api::{CheckOutput, Finding, Message, PluginResult, SortOutput};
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
}

/// What the rules say about a Load order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RulesSay {
    /// How many rules are broken.
    pub problems: usize,
    /// What they say about no plugin in particular.
    pub general: Vec<Said>,
    /// The plugins that they say something about, in Load order.
    pub plugins: Vec<PluginSays>,
    /// The plugins of the Load order that are not in the `Data` folder.
    pub not_installed: Vec<String>,
    /// What was skipped: a plugin header that cannot be read, a name that is twice in the list, an entry of the
    /// masterlist. Also that an older masterlist was used.
    pub warnings: Vec<String>,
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
        })
        .filter(|about| {
            !(about.says.is_empty() && about.tags_added.is_empty() && about.tags_removed.is_empty())
        })
        .collect()
}

impl RulesSay {
    /// What they say after a sort, about the sorted order.
    pub(super) fn of_sort(output: &SortOutput) -> Self {
        Self {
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
    pub(super) fn of_check(output: &CheckOutput) -> Self {
        Self {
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

    /// The text for a person, one line for each thing that is said.
    pub(super) fn lines(&self) -> Vec<String> {
        let said = |said: &Said| format!("  [{}] {}", said.kind, said.text);
        let mut lines = Vec::new();
        for about in &self.plugins {
            lines.push(about.plugin.clone());
            lines.extend(about.says.iter().map(said));
            let tags: Vec<String> = about
                .tags_added
                .iter()
                .map(|tag| format!("+{tag}"))
                .chain(about.tags_removed.iter().map(|tag| format!("-{tag}")))
                .collect();
            if !tags.is_empty() {
                lines.push(format!("  [tags] {}", tags.join(" ")));
            }
        }
        if !self.general.is_empty() {
            lines.push("general".to_owned());
            lines.extend(self.general.iter().map(said));
        }
        lines.extend(
            self.not_installed
                .iter()
                .map(|plugin| format!("not installed: {plugin}")),
        );
        lines.extend(
            self.warnings
                .iter()
                .map(|warning| format!("skipped: {warning}")),
        );
        if self.problems > 0 {
            lines.push(format!("problems: {}", self.problems));
        }
        lines
    }
}
