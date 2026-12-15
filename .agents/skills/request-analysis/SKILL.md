---
name: request-analysis
description: Write the request for last-resort static analysis of one question, after documentation and observation could not answer it. Use only then. The owner alone approves it.
---
<!-- SPDX-License-Identifier: GPL-3.0-only -->

# Request analysis

Load the `copyright-rules` skill first. Its stop conditions apply to every step below.

Role: anyone may write a request. Only the owner approves one. Only an analyst in the private workspace answers one.

## When to use

- A claim blocks real work, it is still a `hypothesis`, public documentation says nothing, and at least one observation request for it is `done` or `refuted` without settling it.
- Or no probe can exist at all, and you can say why.

Do not use it because analysis would be faster. It is off by default, and most requests should never be needed.

## Steps

1. Read [rung 5 in docs/research-method.md](../../../docs/research-method.md#rung-5-static-analysis-the-last-resort).
2. Copy `specs/_templates/analysis-request.md` to `specs/analysis-requests/<id>.md`.
3. Write the one question. One behaviour. Two questions are two requests.
4. List the observation requests in `observations`, and write what each rung gave.
5. Leave `status: requested`. Leave `executable: gog` unless you can say why the GOG executable cannot answer.
6. Open a pull request and set the label `needs-owner`. Then stop. Keep the claim as `hypothesis`.

## Rules

- You never set `status: approved` or `refused`. The owner does, by reviewing the pull request.
- A build-side session never does the analysis, never reads its notes, and never asks an analyst for details beyond the merged spec.
- The request file holds no code, no addresses and no names from the program, at any time.
- A request is never deleted, whatever its outcome.
- When observation later confirms the answer, set `status: retired` and name the observation request in `retired-by`.

## Done when

- The request exists with status `requested`, the pull request carries `needs-owner`, and the blocked claim is still tagged `hypothesis`.

## Not available yet

- Not available yet: the private analysis workspace holds no decompiler until the owner approves a first request.
