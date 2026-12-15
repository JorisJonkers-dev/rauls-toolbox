// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Plain-text rendering of a [`Report`].

use loot_api::api::SortOutput;
use loot_core::check::{AppliedMessage, Finding, FindingKind, Report};
use std::fmt::Write;

/// Group-order findings printed per plugin before the rest are summarised.
const GROUP_LINES_PER_PLUGIN: usize = 5;

use loot_api::contracts::json_string;
pub use loot_api::contracts::{
    CHECK_CONTRACT, CONTRACTS, SCHEMA_VERSION, SORT_CONTRACT, contracts_json,
};

fn message_lines(out: &mut String, indent: &str, message: &AppliedMessage) {
    let mut lines = message.content.trim().lines();
    let _ = writeln!(
        out,
        "{indent}[{}] {}",
        message.kind.as_str(),
        lines.next().unwrap_or("")
    );
    for line in lines {
        let _ = writeln!(out, "{indent}      {line}");
    }
}

/// Render the report as text.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    if !report.globals.is_empty() {
        out.push_str("Global messages\n");
        for message in &report.globals {
            message_lines(&mut out, "  ", message);
        }
        out.push('\n');
    }
    for plugin in &report.plugins {
        let quiet = plugin.messages.is_empty()
            && plugin.tags_add.is_empty()
            && plugin.tags_remove.is_empty()
            && plugin.findings.is_empty();
        if quiet {
            continue;
        }
        let _ = writeln!(
            out,
            "{} (position {}, group \"{}\"{})",
            plugin.name,
            plugin.position,
            plugin.group,
            if plugin.active { "" } else { ", inactive" }
        );
        for message in &plugin.messages {
            message_lines(&mut out, "  ", message);
        }
        if !plugin.tags_add.is_empty() || !plugin.tags_remove.is_empty() {
            let tags: Vec<String> = plugin
                .tags_add
                .iter()
                .map(|tag| format!("+{tag}"))
                .chain(plugin.tags_remove.iter().map(|tag| format!("-{tag}")))
                .collect();
            let _ = writeln!(out, "  tags: {}", tags.join(" "));
        }
        let mut group_lines = 0;
        for finding in &plugin.findings {
            if finding.kind == FindingKind::GroupOrder {
                group_lines += 1;
                if group_lines > GROUP_LINES_PER_PLUGIN {
                    continue;
                }
            }
            let _ = writeln!(
                out,
                "  {} {}: {}",
                if finding.hard { "VIOLATION" } else { "note" },
                finding.kind.label(),
                finding.text
            );
        }
        if group_lines > GROUP_LINES_PER_PLUGIN {
            let _ = writeln!(
                out,
                "  note group order: and {} more group-order findings for this plugin",
                group_lines - GROUP_LINES_PER_PLUGIN
            );
        }
        out.push('\n');
    }
    for finding in &report.general {
        let _ = writeln!(out, "note {}: {}", finding.kind.label(), finding.text);
    }
    for warning in &report.metadata_warnings {
        let _ = writeln!(out, "note masterlist: {warning}");
    }
    if !report.not_installed.is_empty() {
        let _ = writeln!(
            out,
            "note: {} listed plugin(s) are not in the Data directory and were not checked: {}",
            report.not_installed.len(),
            report.not_installed.join(", ")
        );
    }
    for (name, count) in report.unsupported_functions() {
        let _ = writeln!(
            out,
            "note: {count} item(s) use the unsupported condition function {name}() and were not applied"
        );
    }
    let matched = report
        .plugins
        .iter()
        .filter(|plugin| plugin.entries_matched > 0)
        .count();
    let _ = writeln!(
        out,
        "Checked {} plugin(s), {} with masterlist entries. Hard violations: {}.",
        report.plugins.len(),
        matched,
        report.hard_count()
    );
    out
}

fn json_list<T>(out: &mut String, items: &[T], mut each: impl FnMut(&mut String, &T)) {
    out.push('[');
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        each(out, item);
    }
    out.push(']');
}

fn json_message(out: &mut String, message: &AppliedMessage) {
    out.push_str("{\"type\":");
    json_string(out, message.kind.as_str());
    out.push_str(",\"text\":");
    json_string(out, message.content.trim());
    out.push('}');
}

fn json_finding(out: &mut String, finding: &Finding) {
    out.push_str("{\"kind\":");
    json_string(out, finding.kind.label());
    let _ = write!(out, ",\"hard\":{},\"text\":", finding.hard);
    json_string(out, &finding.text);
    out.push('}');
}

fn json_strings(out: &mut String, items: &[String]) {
    json_list(out, items, |out, item| json_string(out, item));
}

/// Render the report as one line of JSON, for tools that compare it with another implementation.
///
/// Keys: `schema_version` (integer, see [`SCHEMA_VERSION`]), `contract` (`loot-check`), `general_messages`, `plugins` (each with `name`, `position`, `active`, `group`, `messages`,
/// `tags_add`, `tags_remove`, `findings`), `general_findings`, `not_installed`, `warnings` and
/// `hard_violations`. Everything is in load order and the text is the same as in [`render`].
#[must_use]
pub fn render_json(report: &Report) -> String {
    let mut out = format!(
        "{{\"schema_version\":{SCHEMA_VERSION},\"contract\":\"{CHECK_CONTRACT}\",\"general_messages\":"
    );
    json_list(&mut out, &report.globals, json_message);
    out.push_str(",\"plugins\":");
    json_list(&mut out, &report.plugins, |out, plugin| {
        out.push_str("{\"name\":");
        json_string(out, &plugin.name);
        let _ = write!(
            out,
            ",\"position\":{},\"active\":{},\"group\":",
            plugin.position, plugin.active
        );
        json_string(out, &plugin.group);
        out.push_str(",\"messages\":");
        json_list(out, &plugin.messages, json_message);
        out.push_str(",\"tags_add\":");
        json_strings(out, &plugin.tags_add);
        out.push_str(",\"tags_remove\":");
        json_strings(out, &plugin.tags_remove);
        out.push_str(",\"findings\":");
        json_list(out, &plugin.findings, json_finding);
        out.push('}');
    });
    out.push_str(",\"general_findings\":");
    json_list(&mut out, &report.general, json_finding);
    out.push_str(",\"not_installed\":");
    json_strings(&mut out, &report.not_installed);
    out.push_str(",\"warnings\":");
    json_strings(&mut out, &report.metadata_warnings);
    let _ = writeln!(out, ",\"hard_violations\":{}}}", report.hard_count());
    out
}

/// The sorted load order as text: the order, then what applies to each plugin that has something to say.
#[must_use]
pub fn render_sort(result: &SortOutput) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Sorted load order ({} plugin(s)):", result.order.len());
    for (index, plugin) in result.plugins.iter().enumerate() {
        let _ = writeln!(
            out,
            "{:>4}. {}{}",
            index + 1,
            plugin.name,
            if plugin.active { "" } else { " (inactive)" }
        );
    }
    for message in result
        .general_messages
        .iter()
        .chain(&result.generated_general_messages)
    {
        let _ = writeln!(
            out,
            "\n{}: {}",
            message_label(message.kind),
            message.text.trim()
        );
    }
    for plugin in &result.plugins {
        let quiet = plugin.messages.is_empty()
            && plugin.generated_messages.is_empty()
            && plugin.tags_added.is_empty()
            && plugin.tags_removed.is_empty()
            && plugin.findings.is_empty();
        if quiet {
            continue;
        }
        let _ = writeln!(out, "\n{} (group \"{}\")", plugin.name, plugin.group);
        for message in plugin.messages.iter().chain(&plugin.generated_messages) {
            let _ = writeln!(
                out,
                "  {}: {}",
                message_label(message.kind),
                message.text.trim()
            );
        }
        for tag in &plugin.tags_added {
            let _ = writeln!(out, "  tag +{tag}");
        }
        for tag in &plugin.tags_removed {
            let _ = writeln!(out, "  tag -{tag}");
        }
        for finding in &plugin.findings {
            let _ = writeln!(
                out,
                "  {} {}: {}",
                if finding.hard { "VIOLATION" } else { "note" },
                finding_label(finding.kind),
                finding.text
            );
        }
    }
    if result.mode == loot_api::api::SortMode::MinimalChange {
        let _ = writeln!(
            out,
            "\nMinimal-change sort: {} plugin(s) moved",
            result.moves.len()
        );
        for moved in &result.moves {
            let _ = writeln!(
                out,
                "  {} moved from {} to {}: {} constraint with {}{}",
                moved.plugin,
                moved.from + 1,
                moved.to + 1,
                moved.reason.label(),
                moved.other,
                if moved.indirect { " (indirect)" } else { "" }
            );
        }
    }
    for (later, earlier) in &result.dropped_group_rules {
        let _ = writeln!(
            out,
            "\nnote: group rule dropped: {later} should load after {earlier}"
        );
    }
    for plugin in &result.not_installed {
        let _ = writeln!(out, "note: {plugin} is listed but not installed, left out");
    }
    for warning in &result.warnings {
        let _ = writeln!(out, "warning: {warning}");
    }
    out
}

fn message_label(kind: loot_api::api::MessageKind) -> &'static str {
    kind.label()
}

fn finding_label(kind: loot_api::api::FindingKind) -> &'static str {
    kind.label()
}

/// The result of a sort as one line of JSON, in the shape of [`render_json`] plus the sort.
///
/// Keys: `schema_version` (integer, see [`SCHEMA_VERSION`]), `contract` (`loot-sort`), `sorted` (names in order), `general_messages`, `plugins` (each with `name`, `position`, `active`, `group`,
/// `messages`, `generated_messages`, `bash_tags`, `tags_add`, `tags_remove`, `locations` (`url`, `name`), `findings`,
/// `missing_masters` (`name`, `state` `missing` or `inactive`); each message is `type`, `text`, `lang`), `generated_general_messages`,
/// `dirty`, `rules` (`before`, `after`, `source`), `dropped_group_rules` (`later`, `earlier`), `not_installed`,
/// `warnings`, `explanations` (`plugin`, `from`, `to`, `reason`, `other`, `indirect`, `reasons`: each `reason`,
/// `other`, `later`, `indirect` and, when they apply, `via` (`before`, `after`), `groups` and `counts`),
/// `hard_violations`. A minimal-change sort adds `mode` (`minimal`) and `moves` (the same shape) before
/// `explanations`.
#[must_use]
pub fn render_sort_json(result: &SortOutput) -> String {
    let mut out = format!(
        "{{\"schema_version\":{SCHEMA_VERSION},\"contract\":\"{SORT_CONTRACT}\",\"sorted\":"
    );
    json_strings(&mut out, &result.order);
    out.push_str(",\"general_messages\":");
    json_list(&mut out, &result.general_messages, json_api_message);
    out.push_str(",\"generated_general_messages\":");
    json_list(
        &mut out,
        &result.generated_general_messages,
        json_api_message,
    );
    out.push_str(",\"plugins\":");
    json_list(&mut out, &result.plugins, json_plugin);
    out.push_str(",\"dirty\":");
    json_list(&mut out, &result.dirty, |out, info| {
        out.push_str("{\"plugin\":");
        json_string(out, &info.plugin);
        let status = match info.status {
            loot_api::api::CleaningStatus::Dirty => "dirty",
            loot_api::api::CleaningStatus::Clean => "clean",
            // `CleaningStatus` is `#[non_exhaustive]` in `loot-api`; both statuses it has today are written above.
            _ => "unknown",
        };
        let _ = write!(
            out,
            ",\"crc\":{},\"status\":\"{status}\",\"utility\":",
            info.crc
        );
        json_string(out, &info.utility);
        let _ = write!(
            out,
            ",\"itm\":{},\"udr\":{},\"nav\":{}}}",
            info.itm, info.udr, info.nav
        );
    });
    out.push_str(",\"rules\":");
    json_list(&mut out, &result.ordering_rules, |out, rule| {
        out.push_str("{\"before\":");
        json_string(out, &rule.before);
        out.push_str(",\"after\":");
        json_string(out, &rule.after);
        out.push_str(",\"source\":");
        json_string(out, rule.source.label());
        out.push('}');
    });
    out.push_str(",\"dropped_group_rules\":");
    json_list(
        &mut out,
        &result.dropped_group_rules,
        |out, (later, earlier)| {
            out.push_str("{\"later\":");
            json_string(out, later);
            out.push_str(",\"earlier\":");
            json_string(out, earlier);
            out.push('}');
        },
    );
    out.push_str(",\"not_installed\":");
    json_strings(&mut out, &result.not_installed);
    out.push_str(",\"warnings\":");
    json_strings(&mut out, &result.warnings);
    json_moves(&mut out, result);
    let _ = writeln!(out, ",\"hard_violations\":{}}}", result.hard_violations());
    out
}

/// `mode` and `moves` (a minimal-change sort only), then `explanations` (every sort).
fn json_moves(out: &mut String, result: &SortOutput) {
    if result.mode == loot_api::api::SortMode::MinimalChange {
        let _ = write!(out, ",\"mode\":\"{}\",\"moves\":", result.mode.label());
        json_move_list(out, &result.moves);
    }
    out.push_str(",\"explanations\":");
    json_move_list(out, &result.explanations);
}

fn json_move_list(out: &mut String, moves: &[loot_api::api::PluginMove]) {
    json_list(out, moves, |out, moved| {
        out.push_str("{\"plugin\":");
        json_string(out, &moved.plugin);
        let _ = write!(
            out,
            ",\"from\":{},\"to\":{},\"reason\":\"{}\",\"other\":",
            moved.from,
            moved.to,
            moved.reason.label()
        );
        json_string(out, &moved.other);
        let _ = write!(out, ",\"indirect\":{},\"reasons\":", moved.indirect);
        json_list(out, &moved.reasons, json_move_reason);
        out.push('}');
    });
}

fn json_move_reason(out: &mut String, reason: &loot_api::api::MoveExplanation) {
    let _ = write!(out, "{{\"reason\":\"{}\",\"other\":", reason.reason.label());
    json_string(out, &reason.other);
    let _ = write!(
        out,
        ",\"later\":{},\"indirect\":{}",
        reason.later, reason.indirect
    );
    if let Some((first, second)) = &reason.via {
        out.push_str(",\"via\":{\"before\":");
        json_string(out, first);
        out.push_str(",\"after\":");
        json_string(out, second);
        out.push('}');
    }
    if let Some((first, second)) = &reason.groups {
        out.push_str(",\"groups\":");
        json_strings(out, &[first.clone(), second.clone()]);
    }
    if let Some((first, second)) = reason.counts {
        let _ = write!(out, ",\"counts\":[{first},{second}]");
    }
    out.push('}');
}

fn json_plugin(out: &mut String, plugin: &loot_api::api::PluginResult) {
    out.push_str("{\"name\":");
    json_string(out, &plugin.name);
    let _ = write!(
        out,
        ",\"position\":{},\"active\":{},\"group\":",
        plugin.position, plugin.active
    );
    json_string(out, &plugin.group);
    out.push_str(",\"messages\":");
    json_list(out, &plugin.messages, json_api_message);
    out.push_str(",\"generated_messages\":");
    json_list(out, &plugin.generated_messages, json_api_message);
    out.push_str(",\"bash_tags\":");
    json_strings(out, &plugin.bash_tags);
    out.push_str(",\"tags_add\":");
    json_strings(out, &plugin.tags_added);
    out.push_str(",\"tags_remove\":");
    json_strings(out, &plugin.tags_removed);
    out.push_str(",\"locations\":");
    json_list(out, &plugin.locations, |out, location| {
        out.push_str("{\"url\":");
        json_string(out, &location.url);
        if let Some(name) = &location.name {
            out.push_str(",\"name\":");
            json_string(out, name);
        }
        out.push('}');
    });
    out.push_str(",\"findings\":");
    json_list(out, &plugin.findings, |out, finding| {
        out.push_str("{\"kind\":");
        json_string(out, finding_label(finding.kind));
        let _ = write!(out, ",\"hard\":{},\"text\":", finding.hard);
        json_string(out, &finding.text);
        out.push('}');
    });
    out.push_str(",\"missing_masters\":");
    json_list(out, &plugin.missing_masters, |out, master| {
        out.push_str("{\"name\":");
        json_string(out, &master.name);
        let state = match master.state {
            loot_api::api::MasterState::Missing => "missing",
            loot_api::api::MasterState::Inactive => "inactive",
            // `MasterState` is `#[non_exhaustive]` in `loot-api`; both states it has today are written above.
            _ => "unknown",
        };
        let _ = write!(out, ",\"state\":\"{state}\"}}");
    });
    out.push('}');
}

fn json_api_message(out: &mut String, message: &loot_api::api::Message) {
    out.push_str("{\"type\":");
    json_string(out, message_label(message.kind));
    out.push_str(",\"text\":");
    json_string(out, message.text.trim());
    out.push_str(",\"lang\":");
    json_string(out, &message.lang);
    out.push('}');
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
