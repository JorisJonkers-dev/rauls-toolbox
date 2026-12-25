# 0059: The sky of the engine is the real one, with NASA's map of the moon and ESO's photograph of the Milky Way

- Status: Proposed. The owner asked for the sky, NASA's moon, a true photograph of the sky and a larger sun and moon, and decided on
  2026-12-25 that it starts on.
- Date: 2026-12-25
- Plan: section 8.7 and decision 50 (NUMOS is a reference for the sky until the engine draws one of its own)
- Related: [0048](0048-third-party-code.md), [LEGAL.md](../../LEGAL.md) rules 1, 4 and 10, `notices/nasa-svs/`,
  `notices/eso-milky-way/`. Tasks #445 (the almanac), #446 (the sky), #451 (size, the Milky Way and shadows) and #440 (the calendar
  of the simulation).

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
2. **It is a setting and starts on** (`sky.real`). The owner chose that against the rule that an addition to the picture starts off.
   Off, the sky is the plain one. **What compares a picture with the original game, or with an earlier picture, runs with it off.**
   The place is a setting too (`sky.place`): Las Vegas, or Washington.
3. **The simulation knows nothing of it.** The sky is only looked at. The program hands the date to the engine; the calendar
   of the simulation will fill it.
4. **The moon is NASA's.** The map is `lroc_color_2k.jpg` of the CGI Moon Kit of NASA's Scientific Visualization Studio, put on
   a ball that is turned and lit as the almanac says. No picture of the moon or the stars of the game is read or replaced on disk.
5. **The map is in the repository, as it was published**, 458 kB. A test compares its SHA-256. `guard.toml` allows this file and
   the one of the Milky Way by their names, and no folder.
6. **NASA is named as its source** in `notices/nasa-svs/`, on the feature page and in the pictures that the example writes. NASA's
   terms allow the use and ask for that. Nothing says or suggests that NASA supports the project, and no emblem is used. The same
   holds for ESO. A player reads both credits in the description of the setting `sky.real`.
7. **Places and times are real, size and brightness are not.** Real are: where everything stands, the phase and the lean of the moon,
   the side of it that is seen, the turning of the sky, and which stars come out first. Chosen are:
   - **the size of the sun and the moon**: five times the real one, half a degree. On a screen the real size looks far too small,
     because a picture shows a wide view on a small surface, and because an eye takes a moon close to houses for larger than it is.
     The middle of the disc stays in its place, and so does the light on the ground.
   - **the size of bright stars**, which grow with their strength. A screen has nothing brighter than white, so without that Orion
     looks like all the stars around it.
   - **every brightness and colour**: how light a night is, how much of the Milky Way is seen, the glow around the sun and the moon.
     The numbers are in one file, `nvengine-sky/src/look.rs`.

   The sizes, the strength of the stars and that of the Milky Way are settings. With 1 or 100 percent nothing is larger than it is.
8. **The Milky Way is a true photograph**: "The Milky Way panorama" of ESO/S. Brunier, CC BY 4.0. It is changed: turned to its right
   place, its bright stars and planets are taken out, and the dark sky is black. A tool in the crate makes the picture from ESO's
   file, and `notices/eso-milky-way/` says every change. The result is in the repository, 625 kB, under the same licence.
9. **The one light throws shadows**, from the sun by day and from the moon at night. It goes out before it comes from the other one,
   so nothing jumps.

## Consequences

- The first image in the repository that is not the project's own. Rule 1 in [LEGAL.md](../../LEGAL.md) forbids content of the game,
  and this is none, but its allow-list was one of "the project's own images". The owner agreed on 2026-12-25 that it also holds
  images "of a named public source with its notice", and the rule says so in LEGAL.md and in the plan. Each one is listed by itself,
  with its source, its credit and its terms under `notices/`. Pictures of the game stay forbidden.
- Whoever ships the engine ships the notice with it.
- Sunrise, the length of a night, the phase and the size of the moon differ from the original game. That is why no check of parity may
  run with the setting on.
- `sky.real` is no longer marked as a graphics addition in the settings, because such a one has to start off. It is the only exception.
- With both five times as large, the moon would cover a part of the sun at many new moons at which it passes it by in truth. So
  neither covers the other, and there are no eclipses of the sun.
- The plain sky stays as it was. While the real one is off, nothing is made, sent or drawn for it.
- NUMOS stays a reference. It was not read for this, and the engine can take over none of its parts by accident.

## For the owner

Nothing. That the real sky starts on, and that the stars come from Wikidata, was decided on 2026-12-25.

## Alternatives considered

- **The moon of the game, read from the player's files.** It is one of the few pictures the game shows large, and it does not look
  like the sky of a date. It can still come as the sky of the original, next to this one.
- **Fetching NASA's map when the engine is built or starts.** Then a build needs a network and an address that lives, and the check
  of the file is the same one.
- **The map with 4096 pixels or more.** Larger than the guard allows, and at five times its real size the moon is some fifty pixels
  wide. A picture through a strong lens shows the difference, and nothing else does.
- **NASA's Deep Star Maps for the Milky Way** (ID 3895, made from catalogues of stars). It was drawn next to the photograph. The places
  are the same, and the photograph has the dark clouds and the colours that the map only hints at. The newer version of the map (ID
  4851) holds data of the Gaia satellite under other terms and was not looked at.
- **The Milky Way out of the stars of a catalogue.** It takes a hundred thousand and more of them for a band, each drawn in every frame.
- **NASA's frames of one year.** They fit no other year, and no place on the ground.
