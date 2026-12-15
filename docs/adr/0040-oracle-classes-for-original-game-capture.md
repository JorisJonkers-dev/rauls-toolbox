# 0040: Oracle classes for original-game capture

- Status: Accepted; amended on 2026-12-13 after the owner chose the first capture machine (see the amendment below)
- Date: 2026-12-13
- Plan: sections 6, 14 and 19; decision 51

## Context

Observation of the running original game now carries the research
([ADR 0027](0027-documentation-and-observation-before-analysis.md)). The original game is a
32-bit x86 Windows program that draws with DirectX 9. The development machine that was checked
is a Mac with Apple silicon. It cannot run the game natively.

Checked on 2026-12-13:

- The owner's home cluster has three x86-64 machines with a GPU, all on NixOS. None runs
  Windows today.
- Windows 11 on Arm in a virtual machine on Apple silicon runs x86 programs through emulation.
  Public reports of this game there are from 2021 to 2023 and are mixed: it starts, with
  display problems in older versions of the virtual machine. No current report was found, and
  nothing was found about the script extender there. Not tried on this machine.
- A compatibility layer (Wine and its relatives) replaces the Windows system libraries and
  translates DirectX. The game then runs on different code for timing, file access, audio and
  drawing.

## Decision

A capture names the class of machine it came from. The class limits what the capture may
prove.

| Class | Machine | May prove |
| --- | --- | --- |
| A | Windows on x86-64 hardware with a real GPU: installed, dual boot, or a virtual machine with the GPU passed through | Values, orderings, state changes, timings |
| B | Anything else that runs the unmodified game: Windows on Arm with emulation, a virtual machine with a virtual GPU, a compatibility layer | Values, orderings and state changes of game logic only, and only after the cross-check below |

- **Cross-check for class B.** A fixed set of scenarios, at least 20 and at least one per
  system under study, is recorded on class A and on the class B machine. Class B captures count
  only while every value in that set matches. The set is rerun when the class B setup changes.
- **Timings come from class A only.** A timing from class B is never a baseline and never
  enters a spec.
- **Frames from any class stay on the machine** (rule 1). They are never published.
- Until a class A machine exists, observation requests of type timing stay `open`, and class B
  captures are provisional (see the amendment below).
- The default class A machine is one of the owner's x86-64 machines with a GPU, booted into
  Windows or running it in a virtual machine with the GPU passed through. It needs no purchase
  of hardware. The owner picks the machine.
- The capture machine holds the owner's own copy of the game on a local disk. The copy is in no
  container image, no shared volume, no cache and no backup that leaves the machine.

## Amendment of 2026-12-13: the Mac first, provisional captures

The owner chose the first capture machine: the owner's Mac with Apple silicon, for now. A
Linux x86-64 machine follows later. This amendment exists because of that choice. It is not a
finding that class B is as good as class A.

- The Mac is class B, whether the game runs there in a Windows virtual machine with emulation
  or through a compatibility layer. Neither was tried when this was written.
- The later Linux machine is class A only when it runs Windows with a real or passed-through
  GPU. Running the game there through a compatibility layer is class B.
- With no class A machine, the cross-check cannot run. The rule "class B captures count only
  while every value in that set matches" would therefore block all observation. Instead, a
  class B capture made before the first cross-check is **provisional**:
  - its observation carries `oracle-class: B` and `provisional: yes`;
  - a spec claim that rests on it is tagged `[observed]` and marked provisional, and code may
    be written from it;
  - no parity scenario that rests only on provisional captures counts as proof of parity on
    the Pages site; it shows as provisional.
- When a class A machine first exists, the cross-check set is recorded on both. Every
  provisional observation is then either confirmed (`provisional: no`) or withdrawn, and the
  claims and code that rest on a withdrawn one are reopened. Nothing stays provisional after
  that run.
- Timing requests stay `open` until class A exists. No timing from the Mac enters a spec.
- Frames stay on the machine, as before.

Cost, stated plainly: work built on provisional captures may have to be redone where the
compatibility layer or the emulation differs from the game on Windows. The risk is smallest
for game logic computed from data (formulas, state changes, orderings inside one frame) and
largest for anything near timing, file access, audio or drawing.

## Consequences

- Research on game logic can start on a class B machine once the cross-check set exists, so a
  missing Windows machine does not block everything.
- The observation template gains the fields `oracle-class` and `provisional`. `cargo xtask specs check`
  refuses a timing (a value of type `duration`) recorded on class B, and confidence `high` on
  a provisional observation.
- A class A machine is on the critical path for timing work, for the cross-check itself, and
  for lifting the provisional mark.

## Alternatives considered

- Class B for everything: cheapest, but timings and system behaviour of a compatibility layer
  are not the game's.
- A rented Windows machine with a GPU: works as class A, costs money per hour, and puts the
  owner's game copy on someone else's disk.
- Buying a small x86 computer: works, but the owner already has x86-64 machines.
