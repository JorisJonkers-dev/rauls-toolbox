---
id: archive-same-file-winner
spec: bsa/archive-layout
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-15
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: which archive wins when two archives hold the same file

## Question

When two archives that the game loads both hold a file with the same path and the file is not also present as a loose file, which archive's copy does the game use?

## Hypothesis

`[hypothesis]` The archive that the game loads first wins. This is the working rule the owner chose on 2026-12-24, after the one page that states a rule in full (claim C24). It replaces "the later one wins" of 2026-12-15. Which archive is loaded first is given by the order in which the game lists its archives (the order of the archive list in the game's settings file, with the archives of a plugin loaded along with that plugin).

## Tried above

- rung 1: two public pages contradict each other (specs/bsa/archive-layout.md). C24 says that the archive loaded first wins, C26 that there is no dependable order. A third, C25, says that the archive of the later plugin wins, but it speaks of archives packed with an override file, for which C24 says the same; this request does not test that case. How a plugin gets its archive is stated in C27 and C28. Read again on 2026-12-24 as saved on 2026-11-21.
- rung 2: the player's data files hold the archives and the settings file, which show the order the game is told about. They cannot show which copy is used.

## Inputs

The original with the script extender and the capture plugin of this project, and no other extender plugin. JIP LN and JohnnyGuitar are left out on purpose: they look files up in archives by themselves, and JIP LN can change the order of archives, so they cannot be the measure here. Archive invalidation is off, no archive has an override file, and the file under test is never present as a loose file.

The readout is a height, so nobody has to look at the picture. Each mesh made for this request is a flat slab with collision, and its top lies at a height of its own above the floor of the test cell. The floor is a loose mesh of this project at height 0. For one reading, move the player to a marker above the slab, wait 5 seconds, and let the capture plugin record the height that GetPos gives for the player. The height tells which file the game read; 0 means that it used no mesh.

Two archives hold a mesh with the same path: in one copy the slab is 20 units high, in the other 60. F is the archive that loads first by the order of claim C24, L the one that loads later. Test four ways to give the two an order:

- **list**: both are named in the archive list of the settings file, F before L;
- **plugins**: each belongs to a plugin of its own, and the plugin of F is earlier in the load order;
- **mixed**: F is in the archive list, L belongs to a plugin;
- **one plugin**: both belong to one plugin, and F is the first in alphabetical order.

An archive is bound to a plugin by its name, as claim C27 states: the name of the plugin without its extension, a space, and a word, for example `tstone.esp` with `tstone - Meshes.bsa`. These plugins are empty, are switched on, and have the base master in their list of masters, since claim C28 says that an archive outside the list is not loaded otherwise. No plugin has a name that begins with that of another one. An archive in the list has a name that begins with the name of no plugin, and stands behind the archives of the game itself. The test plugin has the base master, holds the cell, and has no archive of its own.

In each way, vary three things on their own, each in both states, and keep the order fixed. That gives 8 setups per way:

- **name**: the file name of F sorts before that of L, or after it. In the way "one plugin" the name is the order, so only 4 setups remain there;
- **date**: F has the older change date, or the newer one. Set the dates of the plugins apart from this, and check the load order in the game's own list;
- **copy**: F holds the slab of 20, or the slab of 60.

Calibrate each way first, with one archive at a time: with only F the height is that of the copy in F, with only L that of the copy in L, and with neither it is 0. This checks the readout against known values, and it checks that the archives are bound. A way in which it fails says nothing about the question; if it fails for an archive of a plugin only, claim C27 or C28 is wrong.

Then run every setup five times, each from a new start of the game with nothing changed in between.

This measures meshes. Whether other kinds of file follow the same rule stays open.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| way | enum | none | List, plugins, mixed or one plugin |
| first_name_sorts_first | bool | none | Whether the name of F sorts before that of L |
| first_is_older | bool | none | Whether F has the older change date |
| height_in_first | float | units | Height of the slab in F, 20 or 60 |
| height_alone | float | units | Calibration: the height read with one archive or none |
| run | count | runs | The number of the run of this setup, 1 to 5 |
| height_read | float | units | The height read with both archives |
| winner | enum | none | F, L or neither, from the heights |

## Expected

F wins in every setup of every way, in all five runs.

## Proved wrong by

Any setup in which L wins. What holds instead is read from the pattern over all setups, never from one:

| Pattern over all setups | What it means |
| --- | --- |
| F wins in every setup of every way | C24 holds and C26 is refuted. |
| L wins in every setup of every way | The archive loaded later wins, without an override file too. C24 and C26 are refuted. |
| Within each way the same one of F and L always wins, but not the same in all ways | The rule depends on how the archive is loaded. C24 is refuted as a whole; write down which ways fit it. C26 is refuted. |
| Every setup gives the same winner in all five runs, and the winner follows the name, the date or the copy | Another rule: write down which. C24 is refuted. So is C26, since a rule by name or date is dependable. |
| Every setup gives the same winner in all five runs, and none of the above fits | A rule that is not known yet. C24 and C26 are refuted. Write a new request. |
| Some setup gives different winners in runs with nothing changed | C26 holds and C24 is refuted. |

No pattern decides C25, which speaks of archives with an override file.

## Result

Not run yet.
