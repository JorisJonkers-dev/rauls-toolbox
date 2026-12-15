---
name: write-spec
description: Write a behaviour spec in plain language from the template, with a tag, a source and a falsifier on every claim, and no code or game text. Use when recording how the game behaves from documentation or observation.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Write a spec

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: builder, observer. An analyst uses it only to write the answer to an approved analysis request.

## When to use

- You need to record how a part of the game behaves, so that code can be written from it.
- You found the answer in public documentation, or an observation request is done.

## Steps

1. Read [specs/README.md](../../../specs/README.md). Copy `specs/_templates/spec.md` to `specs/<system>/<topic>.md`. One file per topic, named after the behaviour.
2. For each behaviour, search public documentation first (rung 1). Found: write the claim with `tag: documented` and the URL as `source`.
3. Not found: do not guess a fact and do not look at code. Write the claim with `tag: hypothesis`, then use the `observe-behaviour` skill. When its request is `done`, change the claim to `tag: observed` and `source: observation:<id>`.
4. A behaviour you learned from upstream code is a lead: `tag: hypothesis`, `source: lead:<source id>@<commit>:<path>`. It needs an observation request too.
5. Fill in every field of every claim: claim, tag, source, method, tried, date, by, confidence, falsified-by. Write `none` only where the template allows it.
6. Say each thing in your own words. A formula is a sentence or plain arithmetic. Name records by FormID, by EditorID where one is needed to say which record is meant, or by the name public documentation uses.
7. Remove every address, offset, name from the program, pseudocode and code-shaped listing, and every piece of text from the game.
8. Run `cargo xtask lint`, then open a pull request.

## Rules

- A build-side session never reads analysis notes. It reads only the merged spec.
- `tag: analysed` is written only as the answer to an analysis request whose status is `approved`. Never use it otherwise.
- A hypothesis always has `confidence: low`. `high` needs a second person's repeat (`reproduced-by` in the observation request).
- A guess is welcome as `hypothesis`. An invented offset, opcode or field meaning is not.

## Done when

- Every claim has all nine fields, and each `source` fits its tag as the table in `specs/README.md` says.
- The file holds no code, no pseudocode, no name from the program and no text from the game.
- Someone who has never seen the original program could implement the behaviour from the file.

## Not available yet

- Not available yet: `cargo xtask specs check`, which will refuse a claim with a missing field or a source that does not fit its tag. Until then a reviewer checks by hand.
