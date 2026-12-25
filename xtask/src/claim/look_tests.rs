// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;
use std::io::Write as _;
use std::process::{Command, Stdio};

use clap::Parser;
use serde_json::json;

use super::*;
use crate::claim::{ClaimArgs, no_start, refusal_of_gh};

const NOW: &str = "2026-12-25T12:00:00";
const NONE: [&str; 0] = [];

/// A made-up GitHub that answers as the real one does, for this command and for the claim bot.
#[derive(Default)]
struct World {
    issues: Vec<Value>,
    comments: BTreeMap<u64, Vec<Value>>,
    pulls: Vec<Value>,
    files: BTreeMap<u64, Vec<Value>>,
}

impl World {
    /// An open Task with these Paths.
    fn task(mut self, number: u64, title: &str, paths: &[&str]) -> Self {
        let paths = paths.join("\n");
        let body = format!("### Paths\n\n```\n{paths}\n```\n\n### Lane\n\nagent\n");
        self.issues.push(json!({
            "number": number, "title": title, "body": body, "state": "open", "labels": [],
        }));
        self
    }

    /// Gives the last Task a field.
    fn with(mut self, field: &str, value: Value) -> Self {
        self.issues.last_mut().unwrap()[field] = value;
        self
    }

    /// Claims the last Task, with these fields of the state changed.
    fn claimed(self, changes: &Value) -> Self {
        self.claimed_as("Bot", changes)
    }

    fn claimed_as(mut self, author: &str, changes: &Value) -> Self {
        let task = self.issues.last_mut().unwrap();
        task["labels"] = json!([{ "name": "claimed" }]);
        let number = task["number"].as_u64().unwrap();
        let mut state = json!({
            "claimant": "sam", "agent": null, "branch": format!("feat/{number}-x"),
            "claimed_at": "2026-12-25T09:00:00.000Z", "expires_at": "2026-12-26T09:00:00.000Z",
            "released_at": null, "note": null,
        });
        for (field, value) in changes.as_object().unwrap() {
            state[field] = value.clone();
        }
        let body = format!("{STATUS_MARK}\n<!-- claim-state: {state} -->\n### Claim");
        self.comments.entry(number).or_default().extend([
            json!({ "id": 1, "user": { "type": "User" }, "body": "/claim branch=a" }),
            json!({ "id": 2, "user": { "type": author }, "body": body }),
        ]);
        self
    }

    fn pull(mut self, number: u64, branch: &str, body: &str, files: &[&str]) -> Self {
        self.pulls
            .push(json!({ "number": number, "body": body, "head": { "ref": branch } }));
        let files = files.iter().map(|file| json!({ "filename": file }));
        self.files.insert(number, files.collect());
        self
    }
}

impl Reader for World {
    fn get(&self, path: &str) -> Result<Vec<Value>> {
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let words: Vec<&str> = path.split('/').collect();
        let number = || words[1].parse::<u64>().unwrap();
        let labelled = |issue: &&Value| {
            !query.contains("labels=claimed") || issue["labels"] == json!([{ "name": "claimed" }])
        };
        Ok(match words.as_slice() {
            ["issues"] => {
                assert!(query.contains("state=open"));
                let open = self.issues.iter().filter(|issue| issue["state"] == "open");
                open.filter(labelled).cloned().collect()
            }
            ["issues", _] => {
                let mut all = self.issues.iter();
                vec![
                    all.find(|i| i["number"] == number())
                        .context("HTTP 404")?
                        .clone(),
                ]
            }
            ["issues", _, "comments"] => self.comments.get(&number()).cloned().unwrap_or_default(),
            ["pulls"] => self.pulls.clone(),
            ["pulls", _, "files"] => self.files[&number()].clone(),
            _ => panic!("nothing asks for {path}"),
        })
    }
}

fn world() -> World {
    World::default()
}

/// The pairs that `overlap` names, each as `left|right`.
fn pairs(world: &World, numbers: &[u64], with: &[&str]) -> Vec<String> {
    let with: Vec<String> = with.iter().map(|path| (*path).to_owned()).collect();
    let found = overlap(world, numbers, &with).unwrap();
    let names = found.pairs.iter();
    names
        .map(|pair| format!("{}|{}", pair.left, pair.right))
        .collect()
}

fn problem(world: &World, numbers: &[u64], with: &[&str]) -> String {
    let with: Vec<String> = with.iter().map(|path| (*path).to_owned()).collect();
    format!("{:#}", overlap(world, numbers, &with).unwrap_err())
}

/// What the bot answers to a claim on each `number`: the two paths of a refusal, or `None` when it accepts.
fn ask_the_bot(asks: &[(World, u64)]) -> Vec<Option<(String, String)>> {
    let asks: Vec<Value> = asks
        .iter()
        .map(|(world, number)| {
            json!({ "issues": world.issues, "comments": world.comments, "number": number })
        })
        .collect();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/src/claim/ask_bot.js");
    let mut node = Command::new("node")
        .arg(script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| {
            panic!(
                "this test runs the claim bot, which needs Node.js: `node` did not start ({error})"
            )
        });
    // `node` reads everything before it writes, so neither waits for the other. The pipe closes after this line.
    let text = serde_json::to_vec(&asks).unwrap();
    node.stdin.take().unwrap().write_all(&text).unwrap();
    let output = node.wait_with_output().unwrap();
    assert!(output.status.success(), "the bot failed");
    let answers: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answers.len(), asks.len());
    answers
        .iter()
        .map(|answer| {
            let line = answer["line"].as_str().unwrap();
            if answer["reaction"] == "+1" {
                assert_eq!(line, "Last request: claim accepted. Work may start.");
                return None;
            }
            let named = line
                .strip_prefix("Last request: refused: its Paths overlap those of #1 (`")
                .and_then(|rest| rest.strip_suffix("`), which has a live claim."))
                .and_then(|rest| rest.split_once("` and `"));
            let (mine, theirs) = named.unwrap_or_else(|| panic!("another answer: {line}"));
            Some((mine.to_owned(), theirs.to_owned()))
        })
        .collect()
}

/// The first pair of paths that `overlap` names for a Task and the claim on #1.
fn ask_overlap(world: &World, numbers: &[u64]) -> Option<(String, String)> {
    let found = overlap(world, numbers, &[]).unwrap();
    assert!(found.pairs.len() <= 1);
    found.pairs.first().map(|pair| pair.paths[0].clone())
}

/// Lists of Paths, and in them everything that the rule tells apart.
const LISTS: [&[&str]; 49] = [
    &["docs/"],
    &["docs/a.md"],
    &["docs/**"],
    &["docs/a*", "xtask/src/hook/"],
    &["docs/features/"],
    &["docs/features/a.md"],
    &["docs/features/b.md", "docs/features/INDEX.md"],
    &["./docs/features/INDEX.md"],
    &["docs/features/INDEX.md", "docs/tickets.md"],
    &["docs/features/INDEX.md", "docs/features/a.png"],
    &["docs/features/INDEX.md", "docs/feat*"],
    &["docs/features/INDEX.md/"],
    &["xtask/src/hook/decide.rs", "./xtask/src/main.rs"],
    &["xtask/src/main.rs.bak"],
    &["* *.md"],
    &["- `AGENTS.md`", "crates/nv*"],
    &["crates/nvdata/**", "AGENTS.mdx"],
    &["crates/{nvdata,raul}/src/", "crates/[a-m]*"],
    &["**"],
    &["Cargo.lock"],
    &["./Cargo.lock", "docs/x"],
    &["Cargo.lock/"],
    &["Cargo.lock", "crates/a/"],
    &["Cargo.lock", "crates/"],
    &["Cargo.lock", "crates/b/Cargo.toml"],
    &["Cargo.lock", "crates/b/src/lib.rs"],
    &["Cargo.lock", "crates/b/src/*.rs"],
    &["Cargo.lock", "crates/b/*.toml"],
    &["Cargo.lock", "crates/b/C?rgo.t*l"],
    &["Cargo.lock", "crates/b/C?rgo.t?l"],
    &["Cargo.lock", "crates/b-*"],
    &["Cargo.lock", "crates/{b,c}/Cargo.toml"],
    &["Cargo.lock", "[a-z]*.toml"],
    &["Cargo.lock", "Cargo.toml"],
    &["Cargo.lock", "Cargo.toml/"],
    &["Cargo.lock", "**/Cargo.toml"],
    &["Cargo.lock", "a/**/**/Cargo.toml"],
    &["Cargo.lock", "x*k/Cargo.toml"],
    &["Cargo.lock", "xtask/"],
    &["Cargo.lock", "workspace-hack/"],
    &["Cargo.lock", "fuzz/a/"],
    &["Cargo.lock", "crates/a/fuzz/Cargo.toml"],
    &["Cargo.lock", "engine/crates/a/"],
    &["engine/Cargo.lock"],
    &["engine/Cargo.lock", "engine/crates/a/"],
    &["engine/Cargo.lock", "engine/Cargo.toml", "Cargo.lock"],
    &["engine/Cargo.lock", "crates/a/"],
    &["engine/Cargo.lock", "**/crates/**"],
    &["fuzz/a/Cargo.lock", "fuzz/a/Cargo.toml"],
];

/// The rule of this command is a copy of the rule of the bot. Both are asked about every two lists of Paths, once with
/// a claim on the one Task and once, here only, with both Tasks named.
#[test]
fn the_bot_and_overlap_give_the_same_answer() {
    let mut asks = Vec::new();
    for first in LISTS {
        for second in LISTS {
            let world = world()
                .task(1, "one", first)
                .claimed(&json!({}))
                .task(2, "two", second);
            asks.push((world, 2));
        }
    }
    let answers = ask_the_bot(&asks);
    for ((world, number), bot) in asks.iter().zip(&answers) {
        let bodies = || (&world.issues[0]["body"], &world.issues[1]["body"]);
        assert_eq!(&ask_overlap(world, &[*number]), bot, "{:?}", bodies());
        assert_eq!(&ask_overlap(world, &[*number, 1]), bot, "{:?}", bodies());
    }
    let refused = answers.iter().flatten().count();
    assert!((200..asks.len() - 200).contains(&refused), "{refused}");
}

#[test]
fn the_bot_and_overlap_agree_on_which_claims_are_live() {
    let claims = [
        (
            true,
            "live",
            world().task(1, "", &["a/"]).claimed(&json!({})),
        ),
        (
            true,
            "past its end, before the sweep",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({ "expires_at": "2026-01-01T00:00:00.000Z" })),
        ),
        (
            false,
            "released",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({ "released_at": "2026-12-25T10:00:00.000Z" })),
        ),
        (
            false,
            "nobody",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({ "claimant": null })),
        ),
        (
            false,
            "closed, with its label",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({}))
                .with("state", json!("closed")),
        ),
        (
            false,
            "without the label",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({}))
                .with("labels", json!([])),
        ),
        (
            false,
            "a pull request",
            world()
                .task(1, "", &["a/"])
                .claimed(&json!({}))
                .with("pull_request", json!({})),
        ),
        (
            false,
            "a person wrote the state",
            world().task(1, "", &["a/"]).claimed_as("User", &json!({})),
        ),
        (
            false,
            "only the label",
            world()
                .task(1, "", &["a/"])
                .with("labels", json!([{ "name": "claimed" }])),
        ),
        (
            false,
            "no Paths",
            world().task(1, "", &[]).claimed(&json!({})),
        ),
    ];
    let mut asks = Vec::new();
    let mut expected = Vec::new();
    for (live, name, world) in claims {
        asks.push((world.task(2, "", &["a/b"]), 2));
        expected.push((live, name));
    }
    for (((world, _), bot), (live, name)) in asks.iter().zip(ask_the_bot(&asks)).zip(expected) {
        assert_eq!(bot.is_some(), live, "the bot, {name}");
        assert_eq!(ask_overlap(world, &[2]), bot, "{name}");
    }
}

#[test]
fn named_tasks_meet_each_other_live_claims_and_pull_requests() {
    let world = world()
        .task(1, "", &["a/", "b.rs"])
        .task(2, "", &["a/x.rs", "a/y.rs"])
        .task(3, "", &["c/"])
        .task(4, "", &["c/z.rs", "b.rs"])
        .claimed(&json!({ "agent": "w4" }))
        .pull(
            9,
            "fix/8-y",
            "",
            &["c/new.rs", "Cargo.lock", "c/Cargo.toml"],
        );
    assert_eq!(
        pairs(&world, &[1, 2, 3, 2], &[]),
        [
            "#1|#2",
            "#1|#4, claimed by agent w4 of sam",
            "#3|#4, claimed by agent w4 of sam",
            "#3|pull request #9 (fix/8-y)",
        ]
    );
    assert!(
        pairs(&world, &[2, 3], &[])
            .iter()
            .all(|pair| pair.starts_with("#3"))
    );
    assert_eq!(
        overlap(&world, &[1, 2], &[]).unwrap().lines(),
        [
            "#1 and #2:",
            "  a/ meets a/x.rs, a/y.rs",
            "#1 and #4, claimed by agent w4 of sam:",
            "  b.rs",
            "compared: #1, #2, 1 other live claims, 1 open pull requests",
        ]
    );
}

#[test]
fn a_task_meets_neither_its_own_claim_nor_its_own_pull_request() {
    let own = |branch: &str, body: &str| {
        world()
            .task(1, "", &["a/"])
            .claimed(&json!({}))
            .task(2, "", &["a/b.rs"])
            .pull(9, branch, body, &["a/b.rs"])
    };
    for (branch, body) in [
        ("feat/1-x", ""),
        ("other", "What changed\n\nFixes #7\nFixes #1"),
    ] {
        let world = own(branch, body);
        let found = overlap(&world, &[1], &[]).unwrap();
        assert!(found.pairs.is_empty(), "{branch} {body}");
        assert_eq!(found.notes[0], "#1 is claimed itself, by sam");
        assert!(
            found.notes[1].contains("belongs to #1"),
            "{:?}",
            found.notes
        );
        // For another Task it is a claim and a pull request like any other.
        assert_eq!(pairs(&world, &[2], &[]).len(), 2);
    }
    for (branch, body) in [("feat/12-x", ""), ("patch/1-x", "see #1"), ("1-x", "")] {
        assert_eq!(pairs(&own(branch, body), &[1], &[]).len(), 1, "{branch}");
    }
}

#[test]
fn a_task_can_ask_for_more_paths_before_it_gets_them() {
    let world = world()
        .task(1, "", &["Cargo.lock"])
        .claimed(&json!({}))
        .task(2, "", &["b/"])
        .claimed(&json!({}))
        .task(3, "", &[]);
    assert_eq!(pairs(&world, &[1], &[]), NONE);
    assert_eq!(pairs(&world, &[1], &["c/", "d.rs"]), NONE);
    assert_eq!(pairs(&world, &[1], &["c/", "b/x.rs"]).len(), 1);
    // The rule reads the Paths as they would be: with a manifest the lock file no longer counts.
    assert_eq!(pairs(&world, &[2], &["Cargo.lock"]).len(), 1);
    assert_eq!(pairs(&world, &[2], &["Cargo.lock", "crates/b/"]), NONE);
    assert_eq!(pairs(&world, &[3], &["b/"]).len(), 1);

    assert!(problem(&world, &[1, 2], &["c/"]).contains("asks for one Task"));
    assert!(problem(&world, &[1], &["crates/[nv"]).contains("not a path glob"));
    for number in ["2", "#2"] {
        assert!(problem(&world, &[1], &["c/", number]).contains("is no path"));
    }
}

#[test]
fn what_cannot_be_compared_is_said_and_never_passes() {
    let world = world()
        .task(1, "", &["a/"])
        .with("state", json!("closed"))
        .task(2, "", &[])
        .task(3, "", &["a/"])
        .with("pull_request", json!({}));
    assert!(problem(&world, &[1], &[]).contains("#1 is closed"));
    assert!(problem(&world, &[2], &[]).contains("no Paths"));
    assert!(problem(&world, &[3], &[]).contains("is a pull request"));
    assert!(problem(&world, &[4], &[]).contains("cannot read #4"));
}

#[test]
fn many_paths_are_counted_moved_files_have_two_and_a_cut_list_is_said() {
    let names: Vec<String> = (0..PULL_FILES_MAX).map(|n| format!("a/{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut world = world()
        .task(1, "", &["a/", "old/"])
        .pull(9, "x", "", &names);
    world.files.get_mut(&9).unwrap()[7]["previous_filename"] = json!("old/7");
    let lines = overlap(&world, &[1], &[]).unwrap().lines();
    assert_eq!(lines[1], "  a/ meets a/0, a/1, a/2, a/3, a/4 and 2995 more");
    assert_eq!(lines[2], "  old/ meets old/7");
    assert!(
        lines[3].contains("only these were compared"),
        "{}",
        lines[3]
    );
}

#[test]
fn the_list_shows_each_live_claim_with_its_holder_end_and_paths() {
    let world = world()
        .task(5, "Five", &["a/", "b.rs"])
        .claimed(&json!({ "agent": "w5" }))
        .task(3, "Three", &[])
        .claimed(&json!({ "expires_at": "2026-12-25T11:30:00.000Z" }))
        .task(4, "Four", &["c/"])
        .claimed(&json!({}))
        .with("state", json!("closed"));
    assert_eq!(
        list(&world, NOW).unwrap(),
        [
            "#3 Three",
            "  feat/3-x, held by sam until 2026-12-25 11:30 UTC (past: the bot gives it free at its next sweep, unless a push came)",
            "  no Paths, so it keeps nobody away",
            "#5 Five",
            "  feat/5-x, held by agent w5 of sam until 2026-12-26 09:00 UTC",
            "  - a/",
            "  - b.rs",
            "2 live claims",
        ]
    );
}

#[test]
fn duplicates_hold_half_of_the_words_and_the_best_comes_first() {
    let world = world()
        .task(1, "xtask: a list of live claims", &[])
        .task(2, "Claims: overlap of the Paths, and a list", &[])
        .task(3, "The sky of the engine", &[])
        .task(4, "The claim that is closed", &[])
        .with("state", json!("closed"))
        .task(5, "A pull request about claims", &[])
        .with("pull_request", json!({}));
    let found = |text: &str| duplicates(&world, text).unwrap();
    assert_eq!(
        found("The claim overlap-list"),
        [
            "#2 Claims: overlap of the Paths, and a list (3 of 3 words)",
            "#1 xtask: a list of live claims (2 of 3 words)",
        ]
    );
    // One of two words is half of them, one of three is not.
    assert_eq!(
        found("sky moon"),
        ["#3 The sky of the engine (1 of 2 words)"]
    );
    assert!(found("sky moon stars")[0].starts_with("no open issue"));
    // A short word has no longer form.
    assert!(found("lis")[0].starts_with("no open issue"));
    assert!(duplicates(&world, "the - of").is_err());
}

#[test]
fn a_gh_that_does_not_answer_is_told_in_one_line_that_helps() {
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    assert!(no_start(&missing).contains("https://cli.github.com"));
    let other = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(no_start(&other).starts_with("cannot run gh: "));

    let args = ["api", "x"];
    let no_login = "To get started with GitHub CLI, please run:  gh auth login\nAlternatively, …";
    for (code, said) in [(4, no_login), (1, "gh: Bad credentials (HTTP 401)")] {
        assert!(refusal_of_gh(&args, Some(code), said).contains("run `gh auth login`"));
    }
    assert_eq!(
        refusal_of_gh(
            &args,
            Some(1),
            "error connecting\ncheck your\tinternet connection\n"
        ),
        "gh api x failed: error connecting check your internet connection"
    );
    assert!(refusal_of_gh(&args, Some(2), "\n").ends_with("no reason and ended with 2"));
    assert!(refusal_of_gh(&args, None, "").ends_with("it was stopped"));
}

#[test]
fn the_pages_of_an_answer_become_one_list() {
    assert_eq!(
        entries("[1,2]\n[3]").unwrap(),
        [json!(1), json!(2), json!(3)]
    );
    assert_eq!(entries("[]").unwrap(), Vec::<Value>::new());
    assert_eq!(entries("{\"number\":1}").unwrap(), [json!({ "number": 1 })]);
    assert!(entries("[1").is_err());
}

#[derive(Debug, Parser)]
struct Line {
    #[command(flatten)]
    claim: ClaimArgs,
}

#[test]
fn a_number_claims_and_a_word_looks() {
    let read = |line: &str| {
        Line::try_parse_from(["claim"].into_iter().chain(line.split(' '))).map(|line| line.claim)
    };
    let claim = read("100 --agent w1").unwrap();
    assert!(claim.look.is_none() && claim.issue == Some(100));
    assert!(matches!(read("list").unwrap().look, Some(Look::List)));
    assert!(matches!(
        read("overlap 1 2 --with a/ b.rs").unwrap().look,
        Some(Look::Overlap(args)) if args.issues == [1, 2] && args.with == ["a/", "b.rs"]
    ));
    assert!(matches!(
        read("duplicates two words").unwrap().look,
        Some(Look::Duplicates { words }) if words == ["two", "words"]
    ));
    for bad in [
        "--agent w1",
        "overlap",
        "overlap x",
        "duplicates",
        "list 5",
        "5 list",
    ] {
        assert!(read(bad).is_err(), "{bad}");
    }
}
