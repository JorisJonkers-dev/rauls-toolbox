---
id: replace-with-file-name
spec: system/topic
status: requested
requested-by: your-handle
date: 2026-01-31
observations: []
executable: gog
approved-by: none
approved-on: none
analyst: none
reviewed-by: none
closed-on: none
retired-by: none
---

# Analysis request: replace with the one question

<!--
This is the last resort (rule 7). Read docs/research-method.md first. Delete this comment
when done.
- `id` equals the file name without `.md`.
- `status`: requested | approved | refused | withdrawn | done | retired.
  Only the owner sets `approved` or `refused`, by reviewing the pull request. An agent never
  sets either. `done`: the answer is merged. `retired`: every claim from this request has been
  replaced by an observed claim; `retired-by` then names the observation request.
- `observations`: the ids of the observation requests that tried to answer this, each with
  status done or refuted. If the list is empty, the section "Why no probe can answer" is
  required and must say why no probe can exist at all.
- `executable`: gog, or steam. `steam` needs the section "Why not the GOG executable", and is
  refused if anything would have to be unpacked or decrypted (rule 8).
- For status approved, done or retired: approved-by and approved-on are filled.
- For status done or retired: analyst, reviewed-by and closed-on are filled, and reviewed-by
  is not the analyst.
- The file never holds the analysis itself: no code, no pseudocode, no addresses, no names
  from the program. The answer goes into the spec as claims with tag `analysed`.
- This file is never deleted, whatever its outcome. The folder is the register.
-->

## The one question

One sentence. One behaviour. A request with two questions is two requests.

## What it blocks

The spec claim that stays a hypothesis without an answer, and what cannot be built or tested
because of it.

## What rungs 1 to 3 gave

- rung 1: which documentation was searched, and what it says and does not say.
- rung 2: what the data files show, or why they cannot show it.
- rung 3: each observation request, and what its result leaves open.

## Why no probe can answer

Required when `observations` is empty; otherwise write `not applicable`.

## Why not the GOG executable

Required when `executable` is `steam`; otherwise write `not applicable`.

## What the answer may contain

Plain-language behaviour, orderings and numbers that answer the one question. Nothing else
crosses over.

## Outcome

Filled when closed: the ids of the claims that came from this request, or the reason it was
refused or withdrawn.
