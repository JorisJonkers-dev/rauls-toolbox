# 0059: The sky of the engine is the real one, with NASA's map of the moon

- Status: Proposed. The owner asked for the sky and for NASA's moon; the points under "For the owner" are open.
- Date: 2026-12-25
- Plan: section 8.7 and decision 50 (NUMOS is a reference for the sky until the engine draws one of its own)
- Related: [0048](0048-third-party-code.md), [LEGAL.md](../../LEGAL.md) rules 1, 4 and 10, `notices/nasa-svs/`. Tasks #445 (the
  almanac), #446 (this one) and #440 (the calendar of the simulation).

## Context

The engine needs a sky. The original game has one of its own: files with a moon, stars and clouds, and records that say when
the sun rises. An engine that copies it needs those files read and those rules known, and neither is there yet.

The games play at a place and a date that exist: Washington, D.C. from 2277 and Las Vegas from 2281. Where the sun, the moon,
the planets and the stars stand there can be worked out from published formulas, to a small part of a degree. NASA publishes
maps of the moon that are made for such pictures.

## Decision

1. **The engine can show the real sky** of a date, a time and a place. The almanac `nvsim-almanac` says where things are,
   `nvengine-sky` says how bright and in which colours, and the scene of a frame carries both. So every backend gets the same
   sky, and the tests can hash it.
2. **It is a setting and starts off** (`sky.real`), like every addition to the picture. The place is a setting too
   (`sky.place`): Las Vegas, or Washington.
3. **The simulation knows nothing of it.** The sky is only looked at. The program hands the date to the engine; the calendar
   of the simulation will fill it.
4. **The moon is NASA's.** The map is `lroc_color_2k.jpg` of the CGI Moon Kit of NASA's Scientific Visualization Studio, put on
   a ball that is turned and lit as the almanac says. No picture of the moon or the stars of the game is read or replaced on disk.
5. **The map is in the repository, as it was published**, 458 kB. A test compares its SHA-256. `guard.toml` allows this one file and
   no folder.
6. **NASA is named as its source** in `notices/nasa-svs/`, on the feature page and in the pictures that the example writes. NASA's
   terms allow the use and ask for that. Nothing says or suggests that NASA supports the project, and no emblem is used.
7. **Sun and moon have their real size**, half a degree. How bright the night is, is a choice of this engine: the numbers are in
   one file, `nvengine-sky/src/look.rs`.

## Consequences

- The first image in the repository that is not the project's own. Rule 1 in [LEGAL.md](../../LEGAL.md) forbids content of the game,
  and this is none, but its allow-list was one of "the project's own images". The owner agreed on 2026-12-25 that it also holds
  images "of a named public source with its notice", and the rule says so in LEGAL.md and in the plan. Each one is listed by itself,
  with its source, its credit and its terms under `notices/`. Pictures of the game stay forbidden.
- Whoever ships the engine ships the notice with it.
- Sunrise, the length of a night and the phase of the moon differ from the original game. That is why the setting starts off, and why
  no check of parity may run with it.
- The plain sky stays as it was. While the real one is off, nothing is made, sent or drawn for it.
- NUMOS stays a reference. It was not read for this, and the engine can take over none of its parts by accident.

## For the owner

- Whether the real sky starts on, once there is a program that plays a game.

## Alternatives considered

- **The moon of the game, read from the player's files.** It is one of the few pictures the game shows large, and it does not look
  like the sky of a date. It can still come as the sky of the original, next to this one.
- **Fetching NASA's map when the engine is built or starts.** Then a build needs a network and an address that lives, and the check
  of the file is the same one.
- **The map with 4096 pixels or more.** Larger than the guard allows, and at its real size the moon is some twenty pixels wide. A
  picture through a strong lens shows the difference, and nothing else does.
- **NASA's frames of one year.** They fit no other year, and no place on the ground.
