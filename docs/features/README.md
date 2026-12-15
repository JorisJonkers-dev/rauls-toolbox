# Features

One page per feature: what it does for the person who uses it, how to use it, and where it
stops. A feature is something a player, a mod author or a contributor can do with a program
or a command of this repository.

The rule: **work that adds or changes a feature adds or changes its page in the same pull
request.** A change in behaviour that a user can see, a fix included, updates the page. A
feature without a page is not finished.

This folder is not the place for how the code is built (that is the component page under
[components/](../components/) and the crate's README), for why a choice was made (that is an
[ADR](../adr/)), or for how the game behaves (that is [specs/](../../specs/)).

## What a page holds

1. **What it is**, in two or three sentences, in the words of [GLOSSARY.md](../../GLOSSARY.md).
2. **State**: planned, partly built or built, and what is missing. A page may be written
   before the code; it then says so.
3. **How to use it**: the commands or the steps in Raul, with one worked example.
4. **What happens**: the rules a user needs to predict the result, including what happens
   when something fails.
5. **Limits and known faults.**
6. **Where it lives**: links to the component page, the crates, the ADRs and the tests.

Pages use plain words and short sentences. No file path of a machine, no game content, no
name of a real game asset. Name a page by what the user does (`mod-install.md`), not by the
crate that does it.

## The form of a page

A page starts with a level-one title. The first paragraph after the title is one line that
starts with `Summary:`. The title and that line are what the index shows.

```markdown
# Backups of a profile

Summary: snapshots of a Profile's lists and INIs, with restore and prune.

## State
```

## Pages

The list of pages is [INDEX.md](INDEX.md). It is generated from the page files, sorted by
title: **do not edit it by hand.** A new page needs only its own file; then run
`cargo xtask features` and commit the changed `INDEX.md`. `cargo xtask features --check`
fails when the index is stale or when a page lacks its title or its summary line. Two
branches that each add a page do not edit the same line, so they do not conflict; when
`INDEX.md` conflicts anyway, run `cargo xtask features` again.
