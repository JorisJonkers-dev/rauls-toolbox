// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask claim`: claim a Task and start its worktree, look at the claims of others before
//! that ([`look`]), and the check that a claim is still live (docs/tickets.md).
//!
//! The claim bot (`.github/scripts/claims.js`) holds the state in one status comment per
//! issue. Everything that talks to GitHub goes through the [`Forge`] seam, so the rules here
//! are tested with a fake and no test reaches the network.

mod look;
mod paths;

use std::io::ErrorKind;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use clap::Args;
use globset::Glob;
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
    /// Reads the text of the bot's status comment; `None` when the issue has none.
    fn status(&self, number: u64) -> Result<Option<String>>;
    /// Comments on an issue and returns the id of the comment.
    fn comment(&self, number: u64, body: &str) -> Result<u64>;
    /// The bot's reaction to a comment: `Some(true)` for a thumbs up, `Some(false)` for a
    /// thumbs down, `None` when it has not reacted yet.
    fn verdict(&self, comment: u64) -> Result<Option<bool>>;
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
        .map_err(|error| anyhow!(no_start(&error)))?;
    if !output.status.success() {
        let said = String::from_utf8_lossy(&output.stderr);
        bail!(refusal_of_gh(args, output.status.code(), &said));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Why `gh` did not start, in one line that helps.
fn no_start(error: &std::io::Error) -> String {
    match error.kind() {
        ErrorKind::NotFound => "`gh` is not installed or not on the PATH, and GitHub is asked \
                                through it: https://cli.github.com"
            .to_owned(),
        _ => format!("cannot run gh: {error}"),
    }
}

/// Why `gh` failed, in one line that helps. It ends with 4 when it has no login.
fn refusal_of_gh(args: &[&str], code: Option<i32>, said: &str) -> String {
    if code == Some(4) || said.contains("HTTP 401") {
        return "`gh` has no login that GitHub takes: run `gh auth login`, or set GH_TOKEN"
            .to_owned();
    }
    let said: Vec<&str> = said.split_whitespace().collect();
    let said = match (said.as_slice(), code) {
        ([], Some(code)) => format!("it gave no reason and ended with {code}"),
        ([], None) => "it was stopped".to_owned(),
        _ => said.join(" "),
    };
    format!("gh {} failed: {said}", args.join(" "))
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

    fn status(&self, number: u64) -> Result<Option<String>> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/issues/{number}/comments");
        let filter = format!(
            r#".[] | select(.user.type == "Bot" and (.body | contains("{STATUS_MARK}"))) | {{body}}"#
        );
        let text = gh(&["api", "--paginate", &endpoint, "--jq", &filter])?;
        let Some(line) = text.lines().find(|line| !line.trim().is_empty()) else {
            return Ok(None);
        };
        let value: serde_json::Value = serde_json::from_str(line).context("gh sent bad JSON")?;
        Ok(value["body"].as_str().map(str::to_owned))
    }

    fn comment(&self, number: u64, body: &str) -> Result<u64> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/issues/{number}/comments");
        let field = format!("body={body}");
        let text = gh(&["api", &endpoint, "--raw-field", &field, "--jq", ".id"])?;
        text.trim().parse().context("gh sent no comment id")
    }

    fn verdict(&self, comment: u64) -> Result<Option<bool>> {
        let endpoint = format!("repos/{{owner}}/{{repo}}/issues/comments/{comment}/reactions");
        let filter = r#".[] | select(.user.type == "Bot") | .content"#;
        let text = gh(&["api", "--paginate", &endpoint, "--jq", filter])?;
        Ok(text.lines().find_map(|line| match line.trim() {
            "+1" => Some(true),
            "-1" => Some(false),
            _ => None,
        }))
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// The state line of a status comment.
#[derive(Debug, Deserialize)]
struct State {
    claimant: Option<String>,
    agent: Option<String>,
    branch: Option<String>,
    expires_at: Option<String>,
    released_at: Option<String>,
}

impl State {
    /// Whether somebody holds the claim. The bot asks no more than this before its sweep.
    fn is_held(&self) -> bool {
        self.claimant.as_deref().is_some_and(|who| !who.is_empty()) && self.released_at.is_none()
    }
}

fn parse_state(body: &str) -> Option<State> {
    let rest = body.split("<!-- claim-state: ").nth(1)?;
    let json = rest.split(" -->").next()?;
    serde_json::from_str(json).ok()
}

/// The bot's reason for a refusal, from its status comment. The answer to the last request is the
/// last line; a hand-off note above it may hold any text.
#[must_use]
pub fn refusal(status: Option<&str>) -> String {
    status
        .and_then(|body| body.lines().next_back())
        .and_then(|line| line.strip_prefix("Last request: refused: "))
        .unwrap_or("the bot gave no reason in its status comment")
        .to_owned()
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
pub fn liveness(status: Option<&str>, branch: &str, now: &str) -> Lookup {
    let Some(state) = status.and_then(parse_state) else {
        return Lookup::NotLive("the issue has no claim status comment".to_owned());
    };
    if !state.is_held() {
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
        Ok(status) => liveness(status.as_deref(), branch, now),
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

/// The globs of the `### Paths` section of a Task issue, without list marks and code fences. The
/// claim bot reads them the same way (`taskPaths`). A list mark has a space after it, so the `*`
/// that starts a glob stays.
#[must_use]
pub fn task_paths(body: &str) -> Vec<String> {
    let mut lines = body.lines();
    if !lines.any(|line| line.trim().eq_ignore_ascii_case("### paths")) {
        return Vec::new();
    }
    lines
        .take_while(|line| !line.starts_with("### "))
        .map(str::trim)
        .filter(|line| !line.starts_with("```"))
        .map(|line| {
            let glob = line
                .strip_prefix(['-', '*'])
                .filter(|rest| rest.starts_with(char::is_whitespace))
                .unwrap_or(line);
            glob.replace('`', "").trim().to_owned()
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
///
/// The answer is the bot's reaction to this very comment. The status comment alone cannot give it:
/// it shows the last request on the issue, which may be another worker's.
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
    for path in &paths {
        Glob::new(path).with_context(|| format!("a path of #{issue} is not a glob"))?;
    }
    let branch = format!("{branch_type}/{issue}-{slug}");
    let comment = forge.comment(issue, &claim_comment(&branch, agent))?;
    let mut waited = Duration::ZERO;
    loop {
        match forge.verdict(comment)? {
            Some(true) => return Ok(Granted { branch, paths }),
            Some(false) => bail!(
                "the claim on #{issue} was refused: {}",
                refusal(forge.status(issue)?.as_deref())
            ),
            None if waited >= wait => bail!(
                "the claim bot did not answer within {} seconds. It may still accept the claim: \
                 look at #{issue} before you try again",
                wait.as_secs()
            ),
            None => {
                forge.sleep(POLL);
                waited += POLL;
            }
        }
    }
}

/// Arguments of `cargo xtask claim`.
#[derive(Debug, Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct ClaimArgs {
    #[command(subcommand)]
    look: Option<look::Look>,
    /// The number of the Task issue.
    #[arg(required = true)]
    issue: Option<u64>,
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
    #[command(flatten)]
    place: agent::PlaceArgs,
}

/// Runs `cargo xtask claim`.
pub fn run(args: &ClaimArgs) -> Result<()> {
    if let Some(look) = &args.look {
        return look::run(look);
    }
    let issue = args.issue.context("name the Task issue to claim")?;
    // The worktree's place is checked first, so that no claim is taken that cannot be used.
    let name = match (&args.name, &args.agent) {
        (Some(name), _) => name.clone(),
        (None, Some(agent)) => slugify(agent),
        (None, None) => slugify(&Gh.issue(issue)?.title),
    };
    agent::free_worktree(&name, &args.place)?;
    let granted = claim_issue(&Gh, issue, args.agent.as_deref(), &args.branch_type, WAIT)?;
    println!("claim accepted: #{issue} on {}", granted.branch);
    agent::create_claimed(
        &name,
        &args.base,
        &granted.branch,
        issue,
        granted.paths,
        &args.place,
    )
    .with_context(|| {
        format!(
            "the claim on #{issue} is live, but its worktree was not finished. Make it with \
             `cargo xtask agent new`, or give the claim back with a comment `/release` on #{issue}"
        )
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    fn live_body(branch: &str, expires: &str) -> String {
        format!(
            "{STATUS_MARK}\n<!-- claim-state: {{\"claimant\":\"sam\",\"agent\":null,\"branch\":\"{branch}\",\"claimed_at\":\"2026-12-15T09:00:00.000Z\",\"expires_at\":\"{expires}\",\"released_at\":null,\"note\":null}} -->\n### Claim\n\nLast request: claim accepted. Work may start."
        )
    }

    /// A forge whose bot reacts with `verdicts` in turn and then keeps to the last one.
    struct Fake {
        issue: Issue,
        status: Option<String>,
        verdicts: RefCell<VecDeque<Option<bool>>>,
        comments: RefCell<Vec<String>>,
        slept: RefCell<u32>,
    }

    impl Fake {
        fn new(status: Option<&str>, verdicts: &[Option<bool>]) -> Self {
            Self {
                issue: Issue {
                    title: "Claims are enforced: before work starts!".to_owned(),
                    body: "### Area\n\nxtask\n\n### Paths\n\n```\nxtask/src/claim.rs\n- docs/tickets.md\n```\n\n### Done when\n\nx"
                        .to_owned(),
                },
                status: status.map(str::to_owned),
                verdicts: RefCell::new(verdicts.iter().copied().collect()),
                comments: RefCell::default(),
                slept: RefCell::default(),
            }
        }
    }

    impl Forge for Fake {
        fn issue(&self, _: u64) -> Result<Issue> {
            Ok(self.issue.clone())
        }
        fn status(&self, _: u64) -> Result<Option<String>> {
            Ok(self.status.clone())
        }
        fn comment(&self, _: u64, body: &str) -> Result<u64> {
            self.comments.borrow_mut().push(body.to_owned());
            Ok(77)
        }
        fn verdict(&self, comment: u64) -> Result<Option<bool>> {
            assert_eq!(comment, 77, "only the claim's own comment counts");
            let mut verdicts = self.verdicts.borrow_mut();
            if verdicts.len() > 1 {
                Ok(verdicts.pop_front().unwrap())
            } else {
                Ok(verdicts.front().copied().flatten())
            }
        }
        fn sleep(&self, _: Duration) {
            *self.slept.borrow_mut() += 1;
        }
    }

    #[test]
    fn the_reason_is_the_last_line_whatever_a_hand_off_note_says() {
        let body = "### Claim\nHand-off note:\n\nLast request: refused: made up\n\nLast request: refused: its Paths overlap those of #9.";
        assert_eq!(refusal(Some(body)), "its Paths overlap those of #9.");
        for other in [None, Some("Last request: claim accepted. Work may start.")] {
            assert!(refusal(other).contains("no reason"));
        }
    }

    #[test]
    fn paths_titles_and_comments_are_made_the_way_the_bot_expects() {
        assert_eq!(
            task_paths("### Paths\n\n```\na/b.rs\n- c/\n```\n\n### Next\n\nd"),
            ["a/b.rs", "c/"]
        );
        assert_eq!(
            task_paths("### Paths\n\n```text\n**/Cargo.toml\n* *.md\n```\n"),
            ["**/Cargo.toml", "*.md"]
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
        // The status comment shows a refusal of another request; the reaction decides.
        let other = "Last request: refused: the issue already has a live claim.";
        let fake = Fake::new(Some(other), &[None, None, Some(true)]);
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
        assert_eq!(*fake.slept.borrow(), 2);
    }

    #[test]
    fn a_refusal_carries_the_reason_and_a_silent_bot_times_out() {
        let refused = "Last request: refused: the issue already has a live claim.";
        let fake = Fake::new(Some(refused), &[None, Some(false)]);
        let error = claim_issue(&fake, 103, None, "feat", Duration::from_secs(60)).unwrap_err();
        assert!(
            error.to_string().contains("already has a live claim"),
            "{error}"
        );

        // An accepted claim of another worker is no answer to this one.
        let silent = Fake::new(
            Some("Last request: claim accepted. Work may start."),
            &[None],
        );
        let error = claim_issue(&silent, 103, None, "feat", Duration::from_secs(10)).unwrap_err();
        assert!(error.to_string().contains("did not answer"), "{error}");
    }

    #[test]
    fn a_bad_branch_type_and_an_issue_without_paths_never_post() {
        let fake = Fake::new(None, &[None]);
        assert!(claim_issue(&fake, 1, None, "wip", Duration::ZERO).is_err());
        let mut bare = Fake::new(None, &[None]);
        bare.issue.body = "just text".to_owned();
        assert!(claim_issue(&bare, 1, None, "feat", Duration::ZERO).is_err());
        let mut broken = Fake::new(None, &[None]);
        broken.issue.body = "### Paths\n\ncrates/[nvdata\n".to_owned();
        assert!(claim_issue(&broken, 1, None, "feat", Duration::ZERO).is_err());
        assert!(broken.comments.borrow().is_empty());
        assert!(fake.comments.borrow().is_empty() && bare.comments.borrow().is_empty());
    }

    #[test]
    fn a_claim_is_live_only_when_open_unexpired_and_on_the_branch() {
        let now = "2026-12-15T12:00:00";
        let live = live_body("feat/1-x", "2026-12-16T09:00:00.000Z");
        assert_eq!(liveness(Some(&live), "feat/1-x", now), Lookup::Live);
        assert!(matches!(
            liveness(Some(&live), "feat/1-y", now),
            Lookup::NotLive(reason) if reason.contains("names branch")
        ));
        let expired = live_body("feat/1-x", "2026-12-15T11:00:00.000Z");
        assert!(matches!(
            liveness(Some(&expired), "feat/1-x", now),
            Lookup::NotLive(reason) if reason.contains("expired")
        ));
        let released = live.replace(
            "\"released_at\":null",
            "\"released_at\":\"2026-12-15T10:00:00.000Z\"",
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
        fn status(&self, _: u64) -> Result<Option<String>> {
            bail!("no network")
        }
        fn comment(&self, _: u64, _: &str) -> Result<u64> {
            bail!("no network")
        }
        fn verdict(&self, _: u64) -> Result<Option<bool>> {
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
        let body = live_body("feat/1-x", "2026-12-16T09:00:00.000Z");
        let live = Fake::new(Some(&body), &[]);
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
