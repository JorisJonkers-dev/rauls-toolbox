// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask claim`: claim a Task and start its worktree, and the check that a claim is
//! still live (docs/tickets.md).
//!
//! The claim bot (`.github/scripts/claims.js`) holds the state in one status comment per
//! issue. Everything that talks to GitHub goes through the [`Forge`] seam, so the rules here
//! are tested with a fake and no test reaches the network.

use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use clap::Args;
use serde::Deserialize;

use crate::agent;

/// The line that marks the bot's status comment.
const STATUS_MARK: &str = "<!-- claim-status -->";
/// The branch types the bot accepts.
const BRANCH_TYPES: [&str; 10] = [
    "feat", "fix", "docs", "refactor", "test", "chore", "build", "ci", "perf", "port",
];
/// The longest slug a branch gets.
const SLUG_MAX: usize = 40;
/// How long to wait for the bot, and how often to look.
const WAIT: Duration = Duration::from_secs(180);
const POLL: Duration = Duration::from_secs(5);

/// The bot's status comment on an issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
    /// The text of the comment.
    pub body: String,
    /// When GitHub last changed it.
    pub updated_at: String,
}

/// The parts of a Task issue this command needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// The title.
    pub title: String,
    /// The body, an issue form rendered as text.
    pub body: String,
}

/// Everything that needs GitHub or the clock. The real one runs `gh`; tests use a fake.
pub trait Forge {
    /// Reads an issue.
    fn issue(&self, number: u64) -> Result<Issue>;
    /// Reads the bot's status comment; `None` when the issue has none.
    fn status(&self, number: u64) -> Result<Option<Status>>;
    /// Comments on an issue.
    fn comment(&self, number: u64, body: &str) -> Result<()>;
    /// Waits.
    fn sleep(&self, time: Duration);
}

/// The forge that runs the `gh` program.
#[derive(Debug, Default)]
pub struct Gh;

fn gh(args: &[&str]) -> Result<String> {
    let output = Command::new("gh")
        .args(args)
        .output()
        .context("cannot run gh")?;
    if !output.status.success() {
        bail!(
            "gh {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

impl Forge for Gh {
    fn issue(&self, number: u64) -> Result<Issue> {
        let text = gh(&["issue", "view", &number.to_string(), "--json", "title,body"])?;
        let value: serde_json::Value = serde_json::from_str(&text).context("gh sent bad JSON")?;
        let field = |name: &str| value[name].as_str().unwrap_or_default().to_owned();
        Ok(Issue {
            title: field("title"),
            body: field("body"),
        })
    }

    fn status(&self, number: u64) -> Result<Option<Status>> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/issues/{number}/comments");
        let filter = format!(
            r#".[] | select(.user.type == "Bot" and (.body | contains("{STATUS_MARK}"))) | {{body, updated_at}}"#
        );
        let text = gh(&["api", "--paginate", &endpoint, "--jq", &filter])?;
        let Some(line) = text.lines().find(|line| !line.trim().is_empty()) else {
            return Ok(None);
        };
        let value: serde_json::Value = serde_json::from_str(line).context("gh sent bad JSON")?;
        Ok(Some(Status {
            body: value["body"].as_str().unwrap_or_default().to_owned(),
            updated_at: value["updated_at"].as_str().unwrap_or_default().to_owned(),
        }))
    }

    fn comment(&self, number: u64, body: &str) -> Result<()> {
        gh(&["issue", "comment", &number.to_string(), "--body", body]).map(drop)
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// The state line of a status comment.
#[derive(Debug, Deserialize)]
struct State {
    claimant: Option<String>,
    branch: Option<String>,
    expires_at: Option<String>,
    released_at: Option<String>,
}

fn parse_state(body: &str) -> Option<State> {
    let rest = body.split("<!-- claim-state: ").nth(1)?;
    let json = rest.split(" -->").next()?;
    serde_json::from_str(json).ok()
}

/// What the claim bot answered.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing new yet.
    Waiting,
    /// The claim is accepted.
    Accepted,
    /// The claim is refused, with the bot's reason.
    Refused(String),
}

/// Reads the bot's answer by comparing the status comment before the request and now.
#[must_use]
pub fn answer(before: Option<&Status>, now: Option<&Status>) -> Answer {
    let Some(now) = now else {
        return Answer::Waiting;
    };
    if before == Some(now) {
        return Answer::Waiting;
    }
    let Some(last) = now
        .body
        .lines()
        .find_map(|line| line.strip_prefix("Last request: "))
    else {
        return Answer::Waiting;
    };
    match last.strip_prefix("refused: ") {
        Some(reason) => Answer::Refused(reason.to_owned()),
        None if last.starts_with("claim accepted") => Answer::Accepted,
        None => Answer::Waiting,
    }
}

/// Whether a claim is live on GitHub.
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup {
    /// The claim is live and names the branch.
    Live,
    /// The claim is not live; the reason says why.
    NotLive(String),
    /// GitHub could not be asked.
    Unreachable(String),
}

/// Decides from a status comment whether the claim on `branch` is live at `now` (an ISO 8601
/// time in UTC, which compares as text).
#[must_use]
pub fn liveness(status: Option<&Status>, branch: &str, now: &str) -> Lookup {
    let Some(state) = status.and_then(|status| parse_state(&status.body)) else {
        return Lookup::NotLive("the issue has no claim status comment".to_owned());
    };
    if state.claimant.as_deref().is_none_or(str::is_empty) || state.released_at.is_some() {
        return Lookup::NotLive("the claim was released".to_owned());
    }
    if state.expires_at.as_deref().is_none_or(|end| end <= now) {
        return Lookup::NotLive("the claim expired".to_owned());
    }
    if state.branch.as_deref() != Some(branch) {
        return Lookup::NotLive(format!(
            "the live claim names branch `{}`, not `{branch}`",
            state.branch.as_deref().unwrap_or("none")
        ));
    }
    Lookup::Live
}

/// Asks GitHub whether the claim on `issue` is live.
pub fn lookup(forge: &dyn Forge, issue: u64, branch: &str, now: &str) -> Lookup {
    match forge.status(issue) {
        Ok(status) => liveness(status.as_ref(), branch, now),
        Err(error) => Lookup::Unreachable(format!("{error:#}")),
    }
}

/// The current time as `YYYY-MM-DDTHH:MM:SS` in UTC.
#[must_use]
pub fn now_iso() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    iso_from_unix(seconds)
}

/// Formats seconds since the epoch as `YYYY-MM-DDTHH:MM:SS` in UTC.
#[must_use]
pub fn iso_from_unix(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The globs of the `### Paths` section of a Task issue, without list marks and code fences.
#[must_use]
pub fn task_paths(body: &str) -> Vec<String> {
    let mut lines = body.lines();
    if !lines.any(|line| line.trim().eq_ignore_ascii_case("### paths")) {
        return Vec::new();
    }
    lines
        .take_while(|line| !line.starts_with("### "))
        .map(|line| {
            line.trim()
                .trim_start_matches(['-', '*'])
                .replace('`', "")
                .trim()
                .to_owned()
        })
        .filter(|line| !line.is_empty())
        .collect()
}

/// A branch slug from an issue title: lower case, hyphens, at most [`SLUG_MAX`] characters.
#[must_use]
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    slug.truncate(SLUG_MAX);
    slug.trim_end_matches('-').to_owned()
}

/// The comment that asks the bot for a claim.
#[must_use]
pub fn claim_comment(branch: &str, agent: Option<&str>) -> String {
    match agent {
        Some(agent) => format!("/claim branch={branch} agent={agent}"),
        None => format!("/claim branch={branch}"),
    }
}

/// What a granted claim gives the worktree.
#[derive(Debug, PartialEq, Eq)]
pub struct Granted {
    /// The branch the claim names.
    pub branch: String,
    /// The Task's Paths.
    pub paths: Vec<String>,
}

/// Claims `issue` and waits for the bot. Returns the branch and Paths on a thumbs up, and an
/// error carrying the bot's reason on a refusal.
pub fn claim_issue(
    forge: &dyn Forge,
    issue: u64,
    agent: Option<&str>,
    branch_type: &str,
    wait: Duration,
) -> Result<Granted> {
    if !BRANCH_TYPES.contains(&branch_type) {
        bail!("`{branch_type}` is not a branch type: use one of {BRANCH_TYPES:?}");
    }
    let task = forge.issue(issue)?;
    let slug = slugify(&task.title);
    if slug.is_empty() {
        bail!("the title of #{issue} gives no branch name");
    }
    let paths = task_paths(&task.body);
    if paths.is_empty() {
        bail!("#{issue} has no Paths section, so it is not a Task");
    }
    let branch = format!("{branch_type}/{issue}-{slug}");
    let before = forge.status(issue)?;
    forge.comment(issue, &claim_comment(&branch, agent))?;
    let mut waited = Duration::ZERO;
    loop {
        match answer(before.as_ref(), forge.status(issue)?.as_ref()) {
            Answer::Accepted => return Ok(Granted { branch, paths }),
            Answer::Refused(reason) => bail!("the claim on #{issue} was refused: {reason}"),
            Answer::Waiting if waited >= wait => {
                bail!(
                    "the claim bot did not answer within {} seconds",
                    wait.as_secs()
                )
            }
            Answer::Waiting => {
                forge.sleep(POLL);
                waited += POLL;
            }
        }
    }
}

/// Arguments of `cargo xtask claim`.
#[derive(Debug, Args)]
pub struct ClaimArgs {
    /// The number of the Task issue.
    issue: u64,
    /// The agent id, for an agent's claim. Leave it out for a person.
    #[arg(long)]
    agent: Option<String>,
    /// The conventional-commit type of the branch.
    #[arg(long = "type", default_value = "feat")]
    branch_type: String,
    /// The worktree's name. Default: the agent id, else the slug of the title.
    #[arg(long)]
    name: Option<String>,
    /// The revision the branch starts from.
    #[arg(long, default_value = "origin/main")]
    base: String,
}

/// Runs `cargo xtask claim`.
pub fn run(args: &ClaimArgs) -> Result<()> {
    let granted = claim_issue(
        &Gh,
        args.issue,
        args.agent.as_deref(),
        &args.branch_type,
        WAIT,
    )?;
    println!("claim accepted: #{} on {}", args.issue, granted.branch);
    let name = args.name.clone().unwrap_or_else(|| {
        args.agent
            .as_deref()
            .map_or_else(|| slugify(&granted.branch), slugify)
    });
    agent::create_claimed(
        &name,
        &args.base,
        &granted.branch,
        args.issue,
        granted.paths,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    fn status(body: &str, at: &str) -> Status {
        Status {
            body: body.to_owned(),
            updated_at: at.to_owned(),
        }
    }

    fn live_body(branch: &str, expires: &str) -> String {
        format!(
            "{STATUS_MARK}\n<!-- claim-state: {{\"claimant\":\"sam\",\"agent\":null,\"branch\":\"{branch}\",\"claimed_at\":\"2026-12-15T09:00:00.000Z\",\"expires_at\":\"{expires}\",\"released_at\":null,\"note\":null}} -->\n### Claim\n\nLast request: claim accepted. Work may start."
        )
    }

    struct Fake {
        issue: Issue,
        answers: RefCell<VecDeque<Option<Status>>>,
        comments: RefCell<Vec<String>>,
        slept: RefCell<u32>,
    }

    impl Fake {
        fn new(answers: Vec<Option<Status>>) -> Self {
            Self {
                issue: Issue {
                    title: "Claims are enforced: before work starts!".to_owned(),
                    body: "### Area\n\nxtask\n\n### Paths\n\n```\nxtask/src/claim.rs\n- docs/tickets.md\n```\n\n### Done when\n\nx"
                        .to_owned(),
                },
                answers: RefCell::new(answers.into()),
                comments: RefCell::default(),
                slept: RefCell::default(),
            }
        }
    }

    impl Forge for Fake {
        fn issue(&self, _: u64) -> Result<Issue> {
            Ok(self.issue.clone())
        }
        fn status(&self, _: u64) -> Result<Option<Status>> {
            let mut answers = self.answers.borrow_mut();
            if answers.len() > 1 {
                Ok(answers.pop_front().unwrap())
            } else {
                Ok(answers.front().cloned().flatten())
            }
        }
        fn comment(&self, _: u64, body: &str) -> Result<()> {
            self.comments.borrow_mut().push(body.to_owned());
            Ok(())
        }
        fn sleep(&self, _: Duration) {
            *self.slept.borrow_mut() += 1;
        }
    }

    #[test]
    fn the_bots_answer_is_read_from_the_status_comment() {
        let old = status("Last request: refused: the issue is closed.", "t1");
        assert_eq!(answer(Some(&old), Some(&old)), Answer::Waiting);
        assert_eq!(answer(None, None), Answer::Waiting);
        let refused = status(
            "x\n\nLast request: refused: its Paths overlap those of #9.",
            "t2",
        );
        assert_eq!(
            answer(Some(&old), Some(&refused)),
            Answer::Refused("its Paths overlap those of #9.".to_owned())
        );
        let accepted = status("Last request: claim accepted. Work may start.", "t3");
        assert_eq!(answer(None, Some(&accepted)), Answer::Accepted);
        let same_text = status("Last request: refused: the issue is closed.", "t4");
        assert_eq!(
            answer(Some(&old), Some(&same_text)),
            Answer::Refused("the issue is closed.".to_owned())
        );
    }

    #[test]
    fn paths_titles_and_comments_are_made_the_way_the_bot_expects() {
        assert_eq!(
            task_paths("### Paths\n\n```\na/b.rs\n- c/\n```\n\n### Next\n\nd"),
            ["a/b.rs", "c/"]
        );
        assert_eq!(task_paths("no form"), Vec::<String>::new());
        assert_eq!(
            slugify("Claims are enforced: before work!"),
            "claims-are-enforced-before-work"
        );
        assert!(slugify(&"word ".repeat(20)).len() <= SLUG_MAX);
        assert!(!slugify(&"word ".repeat(20)).ends_with('-'));
        assert_eq!(claim_comment("fix/1-a", None), "/claim branch=fix/1-a");
        assert_eq!(
            claim_comment("fix/1-a", Some("w1")),
            "/claim branch=fix/1-a agent=w1"
        );
    }

    #[test]
    fn a_thumbs_up_gives_the_branch_and_paths_after_waiting() {
        let accepted = status("Last request: claim accepted. Work may start.", "t2");
        let fake = Fake::new(vec![None, None, Some(accepted)]);
        let granted = claim_issue(&fake, 103, Some("w1"), "feat", Duration::from_secs(60)).unwrap();
        assert_eq!(
            granted.branch,
            "feat/103-claims-are-enforced-before-work-starts"
        );
        assert_eq!(granted.paths, ["xtask/src/claim.rs", "docs/tickets.md"]);
        assert_eq!(
            fake.comments.borrow().as_slice(),
            ["/claim branch=feat/103-claims-are-enforced-before-work-starts agent=w1"]
        );
        assert!(*fake.slept.borrow() >= 1);
    }

    #[test]
    fn a_refusal_carries_the_reason_and_a_silent_bot_times_out() {
        let refused = status(
            "Last request: refused: the issue already has a live claim.",
            "t2",
        );
        let fake = Fake::new(vec![None, Some(refused)]);
        let error = claim_issue(&fake, 103, None, "feat", Duration::from_secs(60)).unwrap_err();
        assert!(
            error.to_string().contains("already has a live claim"),
            "{error}"
        );

        let silent = Fake::new(vec![None]);
        let error = claim_issue(&silent, 103, None, "feat", Duration::from_secs(10)).unwrap_err();
        assert!(error.to_string().contains("did not answer"), "{error}");
    }

    #[test]
    fn a_bad_branch_type_and_an_issue_without_paths_never_post() {
        let fake = Fake::new(vec![None]);
        assert!(claim_issue(&fake, 1, None, "wip", Duration::ZERO).is_err());
        let mut bare = Fake::new(vec![None]);
        bare.issue.body = "just text".to_owned();
        assert!(claim_issue(&bare, 1, None, "feat", Duration::ZERO).is_err());
        assert!(fake.comments.borrow().is_empty() && bare.comments.borrow().is_empty());
    }

    #[test]
    fn a_claim_is_live_only_when_open_unexpired_and_on_the_branch() {
        let now = "2026-12-15T12:00:00";
        let live = status(&live_body("feat/1-x", "2026-12-16T09:00:00.000Z"), "t");
        assert_eq!(liveness(Some(&live), "feat/1-x", now), Lookup::Live);
        assert!(matches!(
            liveness(Some(&live), "feat/1-y", now),
            Lookup::NotLive(reason) if reason.contains("names branch")
        ));
        let expired = status(&live_body("feat/1-x", "2026-12-15T11:00:00.000Z"), "t");
        assert!(matches!(
            liveness(Some(&expired), "feat/1-x", now),
            Lookup::NotLive(reason) if reason.contains("expired")
        ));
        let released = status(
            &live_body("feat/1-x", "2026-12-16T09:00:00.000Z").replace(
                "\"released_at\":null",
                "\"released_at\":\"2026-12-15T10:00:00.000Z\"",
            ),
            "t",
        );
        assert!(matches!(
            liveness(Some(&released), "feat/1-x", now),
            Lookup::NotLive(reason) if reason.contains("released")
        ));
        assert!(matches!(
            liveness(None, "feat/1-x", now),
            Lookup::NotLive(_)
        ));
    }

    struct Offline;

    impl Forge for Offline {
        fn issue(&self, _: u64) -> Result<Issue> {
            bail!("no network")
        }
        fn status(&self, _: u64) -> Result<Option<Status>> {
            bail!("no network")
        }
        fn comment(&self, _: u64, _: &str) -> Result<()> {
            bail!("no network")
        }
        fn sleep(&self, _: Duration) {}
    }

    #[test]
    fn no_network_is_its_own_answer() {
        assert!(matches!(
            lookup(&Offline, 1, "feat/1-x", "2026-12-15T12:00:00"),
            Lookup::Unreachable(reason) if reason.contains("no network")
        ));
        let live = Fake::new(vec![Some(status(
            &live_body("feat/1-x", "2026-12-16T09:00:00.000Z"),
            "t",
        ))]);
        assert_eq!(
            lookup(&live, 1, "feat/1-x", "2026-12-15T12:00:00"),
            Lookup::Live
        );
    }

    #[test]
    fn times_are_formatted_in_utc() {
        assert_eq!(iso_from_unix(0), "1970-01-01T00:00:00");
        assert_eq!(iso_from_unix(1_781_526_000), "2026-06-15T12:20:00");
        assert_eq!(iso_from_unix(951_782_400), "2000-02-29T00:00:00");
    }
}
