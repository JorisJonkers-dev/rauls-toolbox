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

`[hypothesis]` The archive that the game loads later wins. Which archive is loaded later is given by the order in which the game lists its archives (the order of the archive list in the game's settings file, with the archives of a plugin loaded along with that plugin).

## Tried above

- rung 1: the public pages on archive loading and on archive invalidation say that loose files beat archive files. They do not say, for two archives with the same file, which one wins.
- rung 2: the player's data files hold the archives and the settings file, which show the order the game is told about. They cannot show which copy is used.

## Inputs

The original game with a clean install and no mods. Two small test archives made by code, each holding one made-up texture file with the same path inside the archive. The two copies differ in a way that can be seen from outside, for example in the size of the picture. A test plugin made by code that names the first archive. Run the same steps in four setups, each with a fresh install of the test files:

1. Archive A listed before archive B in the settings file, both loaded.
2. The same two archives, listed the other way round.
3. Archive A loaded along with a plugin that sits early in the load order, archive B along with a plugin that sits late.
4. The same, with the two plugins swapped in the load order.

In each setup start a new game, go to a place where the made-up texture is used, and read the size of the texture that the game reports for it through the console or a documented script function. Do not look at the picture itself.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| winner | enum | none | Which archive (A or B) supplied the file that the game used |
| setup | id | none | Which of the four setups the value belongs to |
| texture_width | int | pixels | The width of the texture the game reports, which identifies the copy |

## Expected

In setups 1 and 2 the archive listed later wins. In setups 3 and 4 the archive that belongs to the plugin later in the load order wins. The result is the same in every run.

## Proved wrong by

Any setup in which the archive that is loaded earlier supplies the file, or in which the winner differs between runs of one setup.

## Result

Not run yet.
