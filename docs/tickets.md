# Tickets, claims and where to talk

Work is tracked in GitHub Issues with one Project. This page is for anyone who picks up work
here. The design and its reasons are in section 16 of [PLAN.md](PLAN.md).

The repository is public and the forms, workflows and scripts are live. Some parts are still
unproven; the list at the end says which. The work on them is in the open issues labelled
[`area:github`](https://github.com/JorisJonkers-dev/rauls-toolbox/issues?q=is%3Aopen+label%3Aarea%3Agithub).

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
when the Lane does not allow the claimant, or when the claimant holds too many claims.

| | Agent | Person |
| --- | --- | --- |
| Open claims at once | 1 per agent id | 3 |
| Claim lasts | 24 hours | 7 days |
| A push to the pull request | Extends the claim to 24 hours after the push | The same |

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
author holds the live claim, and that the changed paths are inside the Task's Paths. The label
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
- Shared files (root manifests, lock files, `.github/`, `areas.toml`, `docs/adr/`) are changed
  only by a Task that says so.

## To prove on GitHub

The repository is published. These lines are proven one by one: the pull request workflow in
[#37](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/37), the guards in
[#38](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/38), the queue and the claims in
[#39](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/39), the digest in
[#44](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/44) and the Project in
[#45](https://github.com/JorisJonkers-dev/rauls-toolbox/issues/45). Remove a line when it is proven.

- The issue forms render, and their `type:` key sets the issue type.
- `gh issue create` with the Task form works with an agent's token.
- Two claims posted on one Task at the same moment: exactly one is accepted.
- A claim with a short expiry and no push is released by the sweep.
- An agent's claim with no draft pull request is released after 2 hours.
- A push to the pull request extends the claim, also when the pull request comes from a fork.
- The blocked-by lookup works; the bot uses the issue-dependencies endpoint and skips the
  check with a warning when the endpoint answers with an error.
- The limits hold: a second claim by the same agent id is refused; a fourth by one person.
- A hand-off note cannot change the claim state and notifies nobody.
- The digest posts once per day to the Discussion.
- The Project, its fields and its views exist as [.github/project.md](../.github/project.md)
  describes.
- The scope check in `pr.yml` fails a pull request that touches two areas without
  `cross-cutting`.
