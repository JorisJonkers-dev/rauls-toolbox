// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask claim list`, `overlap` and `duplicates`: the look before a Task is filed, claimed or widened.
//!
//! They only read. GitHub is asked through the [`Reader`] seam, which has nothing to write with.

use std::collections::BTreeSet;

use anyhow::{Context, Result, anyhow, bail};
use clap::{Args, Subcommand};
use globset::Glob;
use serde::Deserialize;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::Value;

use super::paths::meeting;
use super::{BRANCH_TYPES, Gh, STATUS_MARK, State, gh, now_iso, parse_state, task_paths};
use crate::claim_scope::linked_task;

/// How many questions are asked at the same time.
const AT_ONCE: usize = 8;
/// GitHub lists no more files of a pull request than this.
const PULL_FILES_MAX: usize = 3000;
/// How many paths of the other side are named beside one path.
const SHOWN: usize = 5;
/// Words that nearly every title holds, so they say nothing about it.
const FILLERS: [&str; 11] = [
    "a", "an", "and", "for", "in", "is", "of", "on", "the", "to", "with",
];

/// The commands that look and change nothing.
#[derive(Debug, Subcommand)]
pub enum Look {
    /// List the live claims: Task, branch, holder, end and Paths.
    List,
    /// Say whether the Paths of Tasks meet: each other's, those of live claims, or the files of open pull requests.
    ///
    /// The rule is the one of the claim bot. Exits 1 and names each pair when some meet. A Task is not compared with its
    /// own claim or its own pull request.
    Overlap(OverlapArgs),
    /// List the open issues whose title holds at least half of the words.
    ///
    /// Words of four letters or more also match a longer form: `claim` finds `claims`. Words such as `the` do not count.
    Duplicates {
        /// The words, such as the title of the issue you want to file.
        #[arg(required = true)]
        words: Vec<String>,
    },
}

/// Arguments of `cargo xtask claim overlap`.
#[derive(Debug, Args)]
pub struct OverlapArgs {
    /// The numbers of the Task issues.
    #[arg(required = true)]
    issues: Vec<u64>,
    /// Paths that the one named Task would get too, to ask before the Task is changed.
    #[arg(long, value_name = "PATH", num_args = 1..)]
    with: Vec<String>,
}

/// Runs a command that looks.
pub fn run(look: &Look) -> Result<()> {
    match look {
        Look::List => show(&list(&Gh, &now_iso())?),
        Look::Overlap(args) => {
            let found = overlap(&Gh, &args.issues, &args.with)?;
            show(&found.lines());
            match found.pairs.len() {
                0 => {}
                1 => bail!("1 pair overlaps: do one after the other, or change the Paths"),
                n => bail!("{n} pairs overlap: do one after the other, or change the Paths"),
            }
        }
        Look::Duplicates { words } => show(&duplicates(&Gh, &words.join(" "))?),
    }
    Ok(())
}

/// Prints lines. They hold titles and file names that anybody can write, so nothing in them can steer the terminal.
fn show(lines: &[String]) {
    for line in lines {
        println!("{}", line.replace(char::is_control, "?"));
    }
}

/// What answers for GitHub, so that the tests need no network. It can only read.
pub trait Reader: Sync {
    /// What is at a path below the repository in GitHub's API: every entry of a list, or the one thing.
    fn get(&self, path: &str) -> Result<Vec<Value>>;
}

impl Reader for Gh {
    fn get(&self, path: &str) -> Result<Vec<Value>> {
        let path = format!("repos/{{owner}}/{{repo}}/{path}");
        entries(&gh(&["api", "--method", "GET", "--paginate", &path])?)
    }
}

/// The entries of an answer, whose pages are one list or several behind each other.
fn entries(text: &str) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    for page in serde_json::Deserializer::from_str(text).into_iter() {
        match page.context("gh sent bad JSON")? {
            Value::Array(list) => all.extend(list),
            one => all.push(one),
        }
    }
    Ok(all)
}

fn read<T: DeserializeOwned>(github: &dyn Reader, path: &str) -> Result<Vec<T>> {
    github
        .get(path)?
        .into_iter()
        .map(|entry| {
            serde_json::from_value(entry)
                .with_context(|| format!("GitHub's answer to {path} has another form"))
        })
        .collect()
}

/// Reads several paths at the same time, and answers in their order.
fn read_each<T: DeserializeOwned + Send>(
    github: &dyn Reader,
    paths: &[String],
) -> Result<Vec<Vec<T>>> {
    let mut all = Vec::new();
    for some in paths.chunks(AT_ONCE) {
        let answers: Vec<Result<Vec<T>>> = std::thread::scope(|scope| {
            let asked: Vec<_> = some
                .iter()
                .map(|path| scope.spawn(move || read(github, path)))
                .collect();
            asked
                .into_iter()
                .map(|answer| {
                    answer
                        .join()
                        .unwrap_or_else(|_| Err(anyhow!("a question to GitHub was broken off")))
                })
                .collect()
        });
        for answer in answers {
            all.push(answer?);
        }
    }
    Ok(all)
}

#[derive(Debug, Deserialize)]
struct Ticket {
    number: u64,
    title: String,
    body: Option<String>,
    state: String,
    pull_request: Option<IgnoredAny>,
}

impl Ticket {
    fn paths(&self) -> Vec<String> {
        task_paths(self.body.as_deref().unwrap_or_default())
    }
}

#[derive(Debug, Deserialize)]
struct Comment {
    user: Option<User>,
    body: Option<String>,
}

#[derive(Debug, Deserialize)]
struct User {
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Debug, Deserialize)]
struct Pull {
    number: u64,
    body: Option<String>,
    head: Head,
}

#[derive(Debug, Deserialize)]
struct Head {
    #[serde(rename = "ref")]
    branch: String,
}

#[derive(Debug, Deserialize)]
struct File {
    filename: String,
    previous_filename: Option<String>,
}

/// The issues at `path`, without the pull requests that GitHub lists among them.
fn issues(github: &dyn Reader, path: &str) -> Result<Vec<Ticket>> {
    let mut issues: Vec<Ticket> = read(github, path)?;
    issues.retain(|issue| issue.pull_request.is_none());
    issues.sort_by_key(|issue| issue.number);
    Ok(issues)
}

/// The Tasks with a live claim, as the bot finds them: open, with its label, and held in its status comment. A claim
/// that is past its end is live until the bot's next sweep, because until then the bot refuses what overlaps it.
fn live_claims(github: &dyn Reader) -> Result<Vec<(Ticket, State)>> {
    let tasks = issues(github, "issues?state=open&labels=claimed&per_page=100")?;
    let paths: Vec<String> = tasks
        .iter()
        .map(|task| format!("issues/{}/comments?per_page=100", task.number))
        .collect();
    let comments = read_each::<Comment>(github, &paths)?;
    Ok(tasks
        .into_iter()
        .zip(comments)
        .filter_map(|(task, comments)| {
            let status = comments
                .into_iter()
                .filter(|comment| comment.user.as_ref().is_some_and(|user| user.kind == "Bot"))
                .filter_map(|comment| comment.body)
                .find(|body| body.contains(STATUS_MARK))?;
            let state = parse_state(&status).filter(State::is_held)?;
            Some((task, state))
        })
        .collect())
}

fn holder(state: &State) -> String {
    let person = state.claimant.as_deref().unwrap_or_default();
    match &state.agent {
        Some(agent) => format!("agent {agent} of {person}"),
        None => person.to_owned(),
    }
}

/// The lines of `claim list` at `now`, an ISO 8601 time in UTC.
fn list(github: &dyn Reader, now: &str) -> Result<Vec<String>> {
    let claims = live_claims(github)?;
    let mut lines = Vec::new();
    for (task, state) in &claims {
        let end = state.expires_at.as_deref().unwrap_or_default();
        let past = if end <= now {
            " (past: the bot gives it free at its next sweep, unless a push came)"
        } else {
            ""
        };
        lines.push(format!("#{} {}", task.number, task.title));
        lines.push(format!(
            "  {}, held by {} until {} UTC{past}",
            state.branch.as_deref().unwrap_or("no branch"),
            holder(state),
            end.get(..16).unwrap_or(end).replace('T', " "),
        ));
        let paths = task.paths();
        if paths.is_empty() {
            lines.push("  no Paths, so it keeps nobody away".to_owned());
        }
        lines.extend(paths.iter().map(|path| format!("  - {path}")));
    }
    lines.push(match claims.len() {
        1 => "1 live claim".to_owned(),
        n => format!("{n} live claims"),
    });
    Ok(lines)
}

/// Two sides that meet, and every pair of paths that does.
#[derive(Debug, PartialEq, Eq)]
struct Pair {
    left: String,
    right: String,
    paths: Vec<(String, String)>,
}

/// The answer of `claim overlap`.
#[derive(Debug)]
struct Found {
    pairs: Vec<Pair>,
    /// What the reader has to know besides.
    notes: Vec<String>,
    /// What was compared.
    compared: String,
}

impl Found {
    fn add(&mut self, left: String, right: String, mine: &[String], theirs: &[String]) {
        let paths = meeting(mine, theirs);
        if !paths.is_empty() {
            self.pairs.push(Pair { left, right, paths });
        }
    }

    fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for pair in &self.pairs {
            lines.push(format!("{} and {}:", pair.left, pair.right));
            for same in pair.paths.chunk_by(|a, b| a.0 == b.0) {
                let mine = same[0].0.as_str();
                let theirs: Vec<&str> = same.iter().map(|(_, theirs)| theirs.as_str()).collect();
                if theirs == [mine] {
                    lines.push(format!("  {mine}"));
                    continue;
                }
                let more = match theirs.len().saturating_sub(SHOWN) {
                    0 => String::new(),
                    n => format!(" and {n} more"),
                };
                let named = theirs[..theirs.len().min(SHOWN)].join(", ");
                lines.push(format!("  {mine} meets {named}{more}"));
            }
        }
        lines.extend(self.notes.iter().map(|note| format!("note: {note}")));
        lines.push(format!("compared: {}", self.compared));
        lines
    }
}

/// The Tasks that a pull request belongs to: that of its branch, and those that its text says it fixes.
fn tasks_of(pull: &Pull) -> BTreeSet<u64> {
    let of_branch = pull.head.branch.split_once('/').and_then(|(kind, rest)| {
        let number = rest.split_once('-')?.0.parse().ok()?;
        BRANCH_TYPES.contains(&kind).then_some(number)
    });
    let body = pull.body.as_deref().unwrap_or_default();
    body.lines()
        .filter_map(linked_task)
        .chain(of_branch)
        .collect()
}

/// Reads the Tasks `numbers`, each once. `with` are paths that the one Task gets besides.
fn named_tasks(
    github: &dyn Reader,
    numbers: &[u64],
    with: &[String],
) -> Result<Vec<(u64, Vec<String>)>> {
    let mut seen = BTreeSet::new();
    let numbers: Vec<u64> = numbers
        .iter()
        .copied()
        .filter(|n| seen.insert(*n))
        .collect();
    if !with.is_empty() && numbers.len() != 1 {
        bail!("`--with` asks for one Task: name only the one that would get the paths");
    }
    for path in with {
        // `--with` takes every word behind it, also the number of a Task that would then be left out in silence.
        if path.trim_start_matches('#').parse::<u64>().is_ok() {
            bail!("`{path}` is no path: `--with` takes one Task, and its number stands before it");
        }
        Glob::new(path).with_context(|| format!("`{path}` is not a path glob"))?;
    }
    let mut tasks = Vec::new();
    for number in numbers {
        let task: Ticket = read(github, &format!("issues/{number}"))
            .with_context(|| format!("cannot read #{number}"))?
            .pop()
            .with_context(|| format!("GitHub said nothing about #{number}"))?;
        if task.pull_request.is_some() {
            bail!("#{number} is a pull request: name the Task it belongs to");
        }
        if task.state != "open" {
            bail!("#{number} is closed, so it holds nothing and nobody can claim it: leave it out");
        }
        let mut paths = task.paths();
        paths.extend_from_slice(with);
        if paths.is_empty() {
            bail!("#{number} has no Paths section, so there is nothing to compare");
        }
        tasks.push((number, paths));
    }
    Ok(tasks)
}

/// Compares the Paths of the Tasks `numbers` with each other, with the live claims of others and with the files of open
/// pull requests of others.
fn overlap(github: &dyn Reader, numbers: &[u64], with: &[String]) -> Result<Found> {
    let named = named_tasks(github, numbers, with)?;
    let (held, claims): (Vec<_>, Vec<_>) = live_claims(github)?
        .into_iter()
        .partition(|(task, _)| named.iter().any(|(number, _)| *number == task.number));
    let pulls: Vec<Pull> = read(github, "pulls?state=open&per_page=100")?;
    let paths: Vec<String> = pulls
        .iter()
        .map(|pull| format!("pulls/{}/files?per_page=100", pull.number))
        .collect();
    let files = read_each::<File>(github, &paths)?;

    let mut found = Found {
        pairs: Vec::new(),
        notes: held
            .iter()
            .map(|(task, state)| {
                format!("#{} is claimed itself, by {}", task.number, holder(state))
            })
            .collect(),
        compared: format!(
            "{}, {} other live claims, {} open pull requests",
            named
                .iter()
                .map(|(number, _)| format!("#{number}"))
                .collect::<Vec<_>>()
                .join(", "),
            claims.len(),
            pulls.len()
        ),
    };
    for (at, (number, mine)) in named.iter().enumerate() {
        for (other, theirs) in &named[at + 1..] {
            found.add(format!("#{number}"), format!("#{other}"), mine, theirs);
        }
        for (task, state) in &claims {
            let right = format!("#{}, claimed by {}", task.number, holder(state));
            found.add(format!("#{number}"), right, mine, &task.paths());
        }
    }
    for (pull, files) in pulls.iter().zip(files) {
        let name = format!("pull request #{} ({})", pull.number, pull.head.branch);
        if files.len() >= PULL_FILES_MAX {
            found.notes.push(format!(
                "{name} has more files than the {PULL_FILES_MAX} that GitHub lists: only these were compared"
            ));
        }
        // A moved file is changed at its old place too.
        let theirs: Vec<String> = files
            .into_iter()
            .flat_map(|file| [Some(file.filename), file.previous_filename])
            .flatten()
            .collect();
        let own = tasks_of(pull);
        for (number, mine) in &named {
            if own.contains(number) {
                found.notes.push(format!(
                    "{name} belongs to #{number} and was not compared with it"
                ));
            } else {
                found.add(format!("#{number}"), name.clone(), mine, &theirs);
            }
        }
    }
    Ok(found)
}

/// The words of a text that say something, in lower case, each once.
fn words(text: &str) -> BTreeSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty() && !FILLERS.contains(word))
        .map(str::to_owned)
        .collect()
}

/// Whether two words are the same, or a longer form of the same.
fn same_word(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    short == long || (short.chars().count() >= 4 && long.starts_with(short))
}

/// The lines of `claim duplicates`: the open issues whose title holds at least half of the words, the best first.
fn duplicates(github: &dyn Reader, text: &str) -> Result<Vec<String>> {
    let wanted = words(text);
    if wanted.is_empty() {
        bail!("there is no word to look for: give those of the title you have in mind");
    }
    let mut hits: Vec<(usize, Ticket)> = issues(github, "issues?state=open&per_page=100")?
        .into_iter()
        .map(|issue| {
            let title = words(&issue.title);
            let held = |word: &&String| title.iter().any(|other| same_word(word, other));
            (wanted.iter().filter(held).count(), issue)
        })
        .filter(|(held, _)| held * 2 >= wanted.len())
        .collect();
    hits.sort_by_key(|(held, issue)| (std::cmp::Reverse(*held), issue.number));
    if hits.is_empty() {
        return Ok(vec![
            "no open issue has half of these words in its title".to_owned(),
        ]);
    }
    Ok(hits
        .iter()
        .map(|(held, issue)| {
            let of = wanted.len();
            format!("#{} {} ({held} of {of} words)", issue.number, issue.title)
        })
        .collect())
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
