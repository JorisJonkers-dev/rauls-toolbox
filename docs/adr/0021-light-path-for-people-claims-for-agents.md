# 0021: A light path for people; required claims for agents

- Status: Superseded in part by [0024](0024-everyone-claims-a-task.md): the claim is now required for people too
- Date: 2026-12-13
- Plan: decision 37; section 16

## Context

The claim protocol exists to keep many parallel agents from working on the same thing: a bot
command, one open claim, an expiry, a draft pull request within two hours, changes only inside
the Task's paths. The sources' histories show why: in NVForever, 43% of pull requests merged
`main` back in and 53% touched a shared file. For a person making a first contribution, the
same protocol is a wall. The owner wants others to be able to help.

## Decision

- **Agents must claim** a Task before they start, and stay inside its paths.
- **For people a claim is optional.** A comment on the issue is enough. `CONTRIBUTING.md` leads
  with a short path: fork, `cargo xtask dev setup`, pick a `good-first-task`, sign off, open a
  pull request.
- The same content rules hold for everyone: the copyright rules, the DCO sign-off, one area per
  change, the guard and the tests.
- The repository carries a code of conduct, a security policy, and a pull request template that
  asks about provenance and about clean-room eligibility (rule 11).

## Consequences

- A person can contribute without learning the claim bot.
- `claim-scope` must tell a person's pull request from an agent's. It cannot do that reliably:
  GitHub's agent controls are a preview and not a security boundary. For people the check is
  limited to the one-area rule.
- A person and an agent can end up on the same Task. The person's comment on the issue is the
  signal, and Coordination issues carry "do not touch" notes.
- The clean-room question relies on an honest answer. CODEOWNERS on engine areas backs it up.

## Alternatives considered

- **The same claim rules for everyone.** Rejected: too heavy for a first contribution.
- **People are asked to claim; the check only warns.** Not chosen: a warning nobody must heed
  is noise.
