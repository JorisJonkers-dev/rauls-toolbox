# Tickets, claims and where to talk

Work is tracked in GitHub Issues with one Project. This page is for anyone who picks up work
here. The design and its reasons are in section 16 of [PLAN.md](PLAN.md).

The repository is public and the forms, workflows and scripts are live. Some parts are still
unproven; the list at the end says which, each with its issue.

## Kinds of issue

| Type | Is |
| --- | --- |
| Epic | A large goal, split into Features |
| Feature | Something the project should be able to do, split into Tasks |
| Task | The piece of work someone can take: one area, about 400 changed lines, under a day |
| Bug | Something does the wrong thing |
| Decision | A choice that needs the owner. The answer becomes an ADR in `docs/adr/`. |
| Import | A proposal to take a piece of work from another project |
| Coordination | One pinned issue per area, for interface changes and planned refactors |

A Task says its **Area** (a name from `areas.toml`), its **Paths** (globs the change may
touch), its **Done when** (commands that must pass) and its **Lane**.

The **Lane** says who may take the Task:

| Lane | Who |
| --- | --- |
| `agent` | An agent or a person |
| `human-only` | A person |
| `needs-owner` | Nobody yet: the owner must decide something first |

## Claims

A claim says that one person or agent is working on a Task, until a set time.

- **Everyone claims before they start**, people and agents alike. No claim, no work. This is
  what stops two contributors from doing the same Task.
- Using an agent is allowed and never required. The rules do not depend on it.
- **Two exceptions.** Pull requests of the dependency and release bots need no Task. A small
  fix needs none either: label the pull request `no-task`. CI then requires at most 25
  changed lines, one area and no new file.

### How to claim

The short way is `cargo xtask claim <issue> [--agent <id>]`. It posts the `/claim` below with a
branch named from the issue title, waits for the bot's reaction to that comment, and on a thumbs
up makes the worktree with its `.claim.json` (the Task's Paths are read from the issue). On a
refusal it prints the bot's reason and exits non-zero. The same steps by hand:

1. Pick a Task with no open blockers and no live claim. Agents take only Lane `agent`.
2. Comment on the issue. The command is the first line of the comment:

   ```
   /claim branch=<type>/<issue>-<slug> agent=<id>
   ```

   - `<type>` is the conventional-commit type: `feat`, `fix`, `docs`, `refactor`, `test`,
     `chore`, `build`, `ci`, `perf` or `port`.
   - `<issue>` is the number of this issue. `<slug>` is lower case with hyphens.
   - `agent=<id>` marks an agent's claim. People leave it out.

   Example: `/claim branch=fix/123-empty-master-list`

3. Wait for the answer. The bot edits its one status comment on the issue and reacts to your
   comment: thumbs up means accepted, thumbs down means refused, with the reason in the status
   comment. Work starts only after the thumbs up.
4. Agents open a draft pull request with `Fixes #<issue>` within 2 hours.

The bot refuses a claim when the issue already has a live claim, when an open issue blocks it,
when the Lane does not allow the claimant, when the claimant holds too many claims, or when the
Task's Paths overlap the Paths of another live claim (the answer names that issue). Two globs
overlap when one could match a path the other matches; the bot compares the fixed parts, so a
folder overlaps everything below it. The bot answers one request at a time per issue, not per
repository: two overlapping Tasks claimed within the same seconds can both be accepted. Whoever
starts several workers claims one Task after another. The comparison is made once, with the Paths
the issues have at that moment: a Task with no Paths is compared with nothing, and Paths added to a
claimed Task later are not compared again. A closed issue holds no claim.

**Lock files.** The lock file of a workspace follows from its manifests. The engine, Raul's window
(`apps/raul-desktop`) and the fuzz workspaces are built from crates of the root workspace, so their
lock files follow from its manifests too. A Task that adds a crate or a dependency does not name any
of them, and a lock file that a changed manifest explains counts for no area. A pull request may
change a lock file when it also changes a manifest of the same workspace; with only a manifest of the
root workspace it needs the label `deps`. A Task that names a lock file without a path that can hold
such a manifest, such as an update of the lock file, still keeps out a second Task that does the same.
When two pull requests change one lock file, the second one takes the version of `main` and lets
Cargo write it again (the `sync` skill).

**The page index.** `docs/features/INDEX.md` follows from the feature pages in the same way. A Task
that names a page does not name the index, and a pull request that changes a page may change it.
When two pull requests change it, the second one runs `cargo xtask features` again. CI refuses an
index that is out of date. Every other generated file is an ordinary path.

**Who claims.** Whoever starts workers opens and claims one Task per worker first, and hands
each worker its worktree. A worker never claims for another worker.

| | Agent | Person |
| --- | --- | --- |
| Open claims at once | 1 per agent id | 3 |
| Claim lasts | 24 hours | 7 days |
| A push to the pull request | Extends the claim to 24 hours after the push | The same |

### Enforcement on the machine

- The agent write hook refuses an edit in a worktree with no `.claim.json`. The one exception
  is a worktree made with `cargo xtask agent new <name> --no-task`, for a fix of at most 25
  lines in one area with no new file.
- The git `pre-commit` hook refuses a commit on a branch other than the claim's.
- The git `pre-push` hook (installed by `cargo xtask dev setup`) asks GitHub with `gh` whether
  the claim is still live and refuses the push when it is not. With no network it refuses with
  a message. Only the owner sets `RAUL_ALLOW_OFFLINE_PUSH=1` to push anyway; nothing sets it
  automatically, and it does not help when the claim is known not to be live.

These hooks run on the client. They can be absent, and nothing stops another program from setting
the variable: that only the owner does so is a rule. The scope check below stays the real boundary.

### Giving a claim back

- `/release` gives the claim back.
- `/handoff` gives it back with a state note. Write the note on the lines after the command:
  what is done, what is left, what you learned. An agent that ends a session with unfinished
  work hands off.

The claimant or a maintainer may release a claim.

### Expiry

A sweep runs every hour. It releases a claim that has expired, and an agent's claim that has
no draft pull request after 2 hours. A draft pull request left behind by an expired claim is
closed 48 hours later, unless the claim was handed off with a note.

### The scope check

On a pull request, CI checks that the change stays inside one area
(`cargo xtask areas --base <rev> --one`). A change across areas needs the label
`cross-cutting` and the owner's review. CI also checks, with
`cargo xtask claim-scope`, that the pull request links a Task (`Fixes #<issue>`), that its
author holds the live claim, and that the changed paths are inside the Task's Paths. Both
checks leave out a lock file that a changed manifest explains, and the page index next to a
changed page (see Lock files above). The label
`no-task` replaces this check with the small-fix limits.

## Where to talk

| Channel | Use it for |
| --- | --- |
| The Task issue | Scope, claim, blockers, hand-off notes |
| The pull request | What changed, and the evidence that it was checked |
| The Coordination issue of the area | Interface changes, planned refactors, "do not touch X until #n" |
| A Decision issue | A choice that needs the owner. The merged ADR is the record. |
| The daily digest | One Discussion, one new comment per day: merged work by area, live claims, what waits for the owner, the state of `main` |

Keep the noise down:

- Agents never @-mention people. Put the label `needs-owner` on the issue instead.
- No comments that only acknowledge something.
- Bots edit their one status comment. They do not add new ones.

## Sizing and conflicts

- One Task changes one crate or one folder. Split larger work before anyone takes it.
- Rebase on `main`. Do not merge `main` into a branch.
- Aim for a branch that lives less than a day.
- Shared files (root manifests, `.github/`, `areas.toml`, `docs/adr/`) are changed only by a Task
  that says so. A lock file changes only with a manifest, or in a dependency change.

## To prove on GitHub

Remove a line when a run or an issue shows it.

- The issue forms render, and their `type:` key sets the issue type ([#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37)).
- `gh issue create` with the Task form works with an agent's token ([#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37)).
- Two claims posted on one Task at the same moment: exactly one is accepted ([#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39)).
- A push to a pull request from a fork extends the claim, as a push from this repository does ([#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39)).
- The blocked-by lookup, which works, uses the issue-dependencies endpoint and skips the
  check with a warning when the endpoint answers with an error.
- Two Tasks with overlapping Paths: the second claim is refused, naming the first.
- `cargo xtask claim` sees the bot's reaction to its comment and reads the reason of a refusal
  from the status comment; the `pre-push` check reads the claim with `gh api` as the same user.
- The limits hold: a second claim by the same agent id is refused; a fourth by one person.
- A hand-off note cannot change the claim state and notifies nobody ([#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39)).
- The digest posts once per day to the Discussion, which the workflow finds or opens itself ([#44](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/44)).
- The Project, its fields and its views exist as [.github/project.md](../.github/project.md)
  describes ([#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45)).
