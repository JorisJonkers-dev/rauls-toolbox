# 0027: Documentation and observation before analysis

- Status: Accepted
- Date: 2026-12-13
- Plan: decisions 8, 16 and 43; rules 6, 7, 8 and 11 of section 4; section 19. Amends
  [0002](0002-clean-room-engine-with-two-sides.md): the two sides stay, their weight changes.

## Context

ADR 0002 set up two sides: a build side that writes code from specs, and an analysis side that
studies the game's program with decompilers and hands over plain-language specs. Decision 8
said both analysis and observation are wanted, and decision 16 allowed the Steam executable for
analysis. Nothing ranked the two. An agent blocked on a question could fairly read that as:
ask the analysis side.

The owner wants the project to stay clear of copyrighted work as far as it possibly can, and
to decompile only when nothing else works. Decompiling makes a copy and a translation of the
program; the exceptions for interoperability are narrow and differ by country. A clean-room
wall lowers the risk that expression leaks; it does not undo the analysis. Reading published
documentation and measuring a running program from the outside carry neither problem.

Two smaller gaps showed up on the way:

- A claim that came from analysis carried the same tag as one that was measured, so nobody
  could count how much of the engine rests on analysis.
- Behaviour learned from another project's code looked like a fact, although nobody can see
  how that project learned it.

## Decision

- **A source ladder with a strict order** replaces "two sides, side by side": (1) public
  documentation; (2) the player's data files read as data; (3) observation of the running game
  from the outside; (4) clear upstream code, as a lead; (5) static analysis.
- **A step down needs a reason** written in the claim. Rungs 1 to 4 need no permission.
- **Rung 5 is off by default.** It opens for one question, by a written request that shows
  what rungs 1 to 3 gave, approved in writing by the owner. The private workspace holds no
  decompiler until a first approval. Every request stays in a public register,
  `specs/analysis-requests/`; the count of live requests is shown and the aim is zero.
- **A fourth tag, `[analysed]`,** marks claims from rung 5, with the request id. Such a claim
  is replaced by an `[observed]` one as soon as a probe can confirm it.
- **Upstream code gives leads, not facts:** a behaviour read from it enters as `[hypothesis]`.
- **Observation records values, never expression:** numbers, flags, ids, orderings, state
  changes, timings. No text type exists in the observation template.
- **Observation stays outside the program:** no debugger, no memory dump, no access by address
  except through a script extender's published interface.
- **Rule 8 is tightened:** for an approved analysis the GOG executable comes first; the Steam
  executable only with a stated reason and never if anything must be unpacked.
- **Leaked source and leaked debug symbols are used on no rung**, the analysis side included.
- **No analysis profile lives in this repository**, and none is added.
- The method is [docs/research-method.md](../research-method.md). Decisions 8 and 16 keep
  their text and get a dated amendment.

## Consequences

- Some questions will take longer: a probe has to be designed where a decompiler would have
  answered in minutes. That cost is accepted.
- Some behaviour will stay `[hypothesis]` for a while. Code built on it must say so.
- The capture harness becomes more important. On 2026-12-13 the owner moved it ahead of the
  analysis workspace: it is phase 10 now (plan decision 59).
- The analysis repository (phase 11 now) starts as a place for fingerprints and private captures
  only. Zword is not installed, and its fitness for this executable is not tested, unless a
  request is approved.
- Tools must learn the fourth tag and the request files: see the enforcement list in the
  hand-over of this change.
- The lawyer review stays required, and now covers the research method as a whole.

## Alternatives considered

- **Keep the two sides as equals:** fastest, and the largest exposure. It also blocks sending
  work to projects that refuse anything that touched decompilation.
- **Forbid static analysis outright:** cleanest. Rejected for now because one unanswerable
  question could then block a system for good; the register makes the same outcome reachable
  by never approving a request. The owner can still choose this (see open decisions).
- **Allow analysis but demand observation afterwards:** this keeps analysis routine. The
  request and approval step is what makes it rare.
- **Record analysis use only in the private workspace:** then the public cannot see how much
  rests on it, and the count cannot be driven down in the open.
