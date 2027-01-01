# 0002: The engine is clean-room, with a build side and an analysis side

- Status: Accepted, with an open part (legal review before the first public release). The
  legal review is done since 2027-01-01; see
  [0063](0063-the-legal-review-is-done.md).
- Date: 2026-12-13
- Plan: decisions 8, 9, 15, 16; sections 4 and 19

## Context

The engine reimplements a commercial game. Several existing projects reach the same goal by
translating the original program function by function. That gives fast results and code whose
copyright status is doubtful. The owner's requirement is that the code must not infringe any
copyright (decision 9), while still learning how the original program behaves (decision 8).

## Decision

The engine contains no code from the game, from decompilers, or from translations of the
game's code. It is organised by game system, not as a function-by-function copy.

Research into behaviour is split into two sides that never share a session:

- The **build side** writes code. It sees specs, public documentation (including the documented
  interfaces of script extenders), clear upstream code, and the running original game from the
  outside.
- The **analysis side** studies the original program with decompilers such as Zword, in a
  separate private repository. It writes only plain-language specs and recordings. A spec
  reaches this repository through a pull request that the owner reviews.

Every claim in a spec is tagged `[documented]`, `[observed]` or `[hypothesis]`. Translated code
from nv-rs and projects built on it is never ported; only their original code may be.

Static analysis may use the Steam executable (decision 16). The GOG executable of the same
version is preferred where it gives the same answer.

## Consequences

- The two sides are configuration: separate agent profiles, hooks and MCP servers, and a
  different repository. They do not depend on good intentions.
- CI carries the checks: the upstream scan, the marker strings, and a clone check against
  fingerprints of known translated code. Only hashes reach CI.
- People who have worked from decompiled or translated game code write specs or Raul code, not
  engine code for the same systems (rule 11).
- Progress is slower than translation. Observation of the original game, with recordings and
  hidden holdouts, decides when a system is done.
- This is the classic clean-room method. It lowers the copyright risk and does not remove it,
  especially for specs derived from decompilation.
- If the Steam executable's code section is encrypted, unpacking it is circumvention. That risk
  is noted in rule 8 and goes to the lawyer.
- NVForever will not accept code from a project whose analysis side used decompilation.

## Alternatives considered

- **Use the owner's nv-rs fork as the engine base.** Rejected: its bulk is translated code.
- **No analysis side at all**, as NVForever does. Rejected by decision 8: analysis of the
  original binary is wanted. The price is the last consequence above.
- **Static analysis on the GOG executable only.** Replaced by decision 16; GOG stays preferred.
