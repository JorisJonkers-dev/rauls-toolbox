// SPDX-License-Identifier: GPL-3.0-only

//! Writing a run: `observe write` puts everything one start needs into a folder — the plugins
//! (built with the writer of `crates/nvdata-testkit`), the load order, the script texts under
//! `nvse/user_defined_functions/` and a short numbered START-HERE text. The folder of a start
//! lies under the folder of its request, so two requests with a start of the same name never
//! write into one folder. `observe write all` puts all requests into one folder and says how
//! many starts of the game it takes: starts whose active load order is the same share one start
//! of the game, and starts with different load orders are not interleaved, because the probes
//! ask about the same object indexes in different plugins and an interleaved order could put a
//! form where a probe expects none.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::observe::request::{Request, Start};

/// What `write` did.
#[derive(Debug)]
pub struct WriteReport {
    /// The folders written, one per start of the game.
    pub folders: Vec<PathBuf>,
    /// How many starts of the game the written folders need.
    pub starts: usize,
    /// The summary, as printed.
    pub text: String,
}

/// The starts that share one start of the game: the same active load order.
struct Group<'a> {
    /// The active file names in order; starts with the same key share one start of the game.
    key: Vec<String>,
    /// The members: the request and the start.
    members: Vec<(&'a Request, &'a Start)>,
}

fn groups<'a>(requests: &'a [Request]) -> Vec<Group<'a>> {
    let mut groups: Vec<Group<'a>> = Vec::new();
    for request in requests {
        for start in &request.starts {
            let key = active_names(start);
            match groups.iter_mut().find(|group| group.key == key) {
                Some(group) => group.members.push((request, start)),
                None => groups.push(Group {
                    key,
                    members: vec![(request, start)],
                }),
            }
        }
    }
    groups
}

/// The active file names of a start, in load order.
fn active_names(start: &Start) -> Vec<String> {
    let active: Vec<usize> = if start.active.is_empty() {
        (0..start.plugins.len()).collect()
    } else {
        start.active.clone()
    };
    active
        .iter()
        .map(|&i| start.plugins[i].name.clone())
        .collect()
}

/// Writes one request into `out`: one folder per start of the game.
///
/// # Errors
/// [`std::io::Error`] when a file cannot be written.
pub fn write_one(request: &Request, out: &Path) -> Result<WriteReport, std::io::Error> {
    write_groups(&groups(std::slice::from_ref(request)), out, false)
}

/// Writes all requests into `out` and says how many starts of the game they take.
///
/// # Errors
/// [`std::io::Error`] when a file cannot be written.
pub fn write_all(requests: &[Request], out: &Path) -> Result<WriteReport, std::io::Error> {
    write_groups(&groups(requests), out, true)
}

fn write_groups(
    groups: &[Group<'_>],
    out: &Path,
    all: bool,
) -> Result<WriteReport, std::io::Error> {
    let mut folders = Vec::new();
    let mut text = String::new();
    for group in groups {
        // One folder per start of the game, under the folder of its request, so that two
        // requests with a start of the same name never write into one folder.
        let folder = if group.members.len() == 1 {
            let (request, start) = group.members[0];
            out.join(request.id).join(start.name)
        } else {
            out.join("shared").join(format!(
                "{}+{}starts",
                group.members[0].1.name,
                group.members.len()
            ))
        };
        write_start_folder(&folder, group)?;
        folders.push(folder);
    }
    if all {
        let members: usize = groups.iter().map(|group| group.members.len()).sum();
        let _ = writeln!(
            text,
            "{members} starts of the requests need {} starts of the game.",
            groups.len()
        );
        if groups.len() == members {
            let _ = writeln!(
                text,
                "No two starts share an active load order, so no start of the game was saved. Starts with different load orders are not interleaved: the probes ask about the same object indexes (000800, 000900) in different plugins, and an interleaved order could put a form where a probe expects none."
            );
        } else {
            let _ = writeln!(
                text,
                "{} starts share an active load order and run in one start of the game.",
                members - groups.len()
            );
        }
        for group in groups {
            let label = group
                .members
                .iter()
                .map(|(request, start)| format!("{} / {}", request.id, start.name))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(text, "  {} start(s): {label}", group.members.len());
        }
    }
    Ok(WriteReport {
        folders,
        starts: groups.len(),
        text,
    })
}

/// Writes the folder of one start of the game: the plugins, the load order, the script texts
/// and the START-HERE page.
fn write_start_folder(folder: &Path, group: &Group<'_>) -> Result<(), std::io::Error> {
    std::fs::create_dir_all(folder)?;
    // The plugins: the union of the members, by file name.
    let mut seen: Vec<&str> = Vec::new();
    for (_, start) in &group.members {
        for plugin in &start.plugins {
            if !seen.contains(&plugin.name.as_str()) {
                seen.push(plugin.name.as_str());
                std::fs::write(folder.join(&plugin.name), plugin.file.build())?;
            }
        }
    }
    // The script texts, under nvse/user_defined_functions/.
    for (_, start) in &group.members {
        for script in &start.scripts {
            let path = folder
                .join("nvse")
                .join("user_defined_functions")
                .join(script.path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(path, script.source)?;
        }
    }
    std::fs::write(folder.join("load-order.txt"), load_order_text(group))?;
    std::fs::write(folder.join("START-HERE.txt"), start_here_text(group))?;
    Ok(())
}

/// The load order page of a start folder.
fn load_order_text(group: &Group<'_>) -> String {
    let first = group.members[0].1;
    let active = active_names(first);
    let mut text = String::from(
        "Load order for this start. Place 00 is always FalloutNV.esm.\n\nActive, in this order:\n",
    );
    for (i, name) in active.iter().enumerate() {
        let _ = writeln!(text, "  {:02} {}", i + 1, name);
    }
    let inactive: Vec<&str> = first
        .plugins
        .iter()
        .map(|plugin| plugin.name.as_str())
        .filter(|name| !active.iter().any(|active| active.as_str() == *name))
        .collect();
    if !inactive.is_empty() {
        text.push_str("\nNot active in this start (do not load):\n");
        for name in inactive {
            let _ = writeln!(text, "  {name}");
        }
    }
    text
}

/// The START-HERE page of a start folder: the numbered steps.
fn start_here_text(group: &Group<'_>) -> String {
    let (request, first) = group.members[0];
    let mut text = String::new();
    let _ = writeln!(text, "START HERE — {}", request.title);
    let _ = writeln!(text, "Request: {} (issue #{})", request.id, request.issue);
    let _ = writeln!(text, "Start: {}", first.name);
    text.push('\n');
    text.push_str(
        "This folder is a mod of its own. The tool that wrote it never changes the game's own\n\
         folder; the plugins and script texts lie in this folder, and you install them through a\n\
         mod manager or by copying them into the game's Data folder. What the run itself writes\n\
         (the console output file) lands in the game's installation folder; delete it there by\n\
         hand after the run.\n",
    );
    text.push('\n');
    let _ = writeln!(
        text,
        "1. Install this folder as a mod, or copy its content into the game's Data folder."
    );
    let _ = writeln!(
        text,
        "2. Activate the plugins in the order of load-order.txt (FalloutNV.esm is always first, place 00)."
    );
    let _ = writeln!(text, "3. Start the game.");
    let mut step = 4;
    if first.needs_world {
        let _ = writeln!(text, "{step}. {}", first.world_step);
        step += 1;
    }
    for (request, start) in &group.members {
        let _ = writeln!(
            text,
            "{step}. Open the console and type this line, exactly, for the request {}:",
            request.id
        );
        let _ = writeln!(text, "   {}", start.console_line);
        step += 1;
    }
    let _ = writeln!(
        text,
        "{step}. Wait. The script prints its lines, then `done <request id> start=<start name>`, and Con_QuitGame ends the game. Each console output file holds one start of the game."
    );
    if !first.extra_steps.is_empty() {
        let _ = writeln!(text, "   {}", first.extra_steps);
    }
    step += 1;
    let mut read_listed: Vec<&str> = Vec::new();
    for (request, _) in &group.members {
        if read_listed.contains(&request.id) {
            continue;
        }
        read_listed.push(request.id);
        let files = request
            .starts
            .iter()
            .map(|start| format!("\"<game folder>/{}\"", start.output_file))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            text,
            "{step}. When every start of the request {} has run, read all its files in one command: observe read {} {files}",
            request.id, request.id
        );
        step += 1;
    }
    let _ = writeln!(
        text,
        "{step}. Delete the console output file from the game's folder."
    );
    text.push('\n');
    let _ = writeln!(text, "Notes: {}", request.notes);
    text.push_str(
        "\nA result from this run comes from the script extender, a compatibility layer: it is\n\
         class B and provisional until it is cross-checked on the original game alone (ADR 0040,\n\
         docs/adr/0040-oracle-classes-for-original-game-capture.md).\n",
    );
    text
}
