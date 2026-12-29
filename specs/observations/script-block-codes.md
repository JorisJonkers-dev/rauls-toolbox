---
id: script-block-codes
spec: script/language-script-types-and-blocks
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-25
game: the owner's New Vegas and Fallout 3 data folders, store and edition not read
oracle-class: none
provisional: no
extender: none
language: not read
mods: none
scenario: none
capture: counts-of-compiled-scripts
runs: 2
reproduced-by: none
---

# Observation: which number stands for each block type in a compiled script

## Question

Which 16-bit code does the `Begin` statement of each block type carry in the compiled scripts of the game, and is it 0 for GameMode?

## Hypothesis

Every block type has one code, the same in all scripts, and that of GameMode is 0.

## Tried above

- rung 1: the pages on block types name them (language-script-types-and-blocks C6) and give no number for any. No page that was read gives one.

## Inputs

The plugins of a player who has the game, read as data with `nvdata-esm` (`script_units`) and `nvdata-script` (`decode`). Take every script record that has compiled bytes and a source text. The reader takes the word behind `Begin` of every block from the source, in memory, and looks it up in the list of C6 without regard to case; it writes down the place of the word in that list and nothing of the text. Take the codes of the blocks of the compiled form in their order. Leave out a script whose two numbers of blocks differ, and count it.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| block_type | enum | none | The block type, by its place in the list of C6 |
| code | int | none | The code in the compiled form |
| blocks | count | blocks | How many blocks have this pair |
| left_out | count | scripts | Scripts whose numbers of blocks differ |
| list | enum | none | Whether the `Begin` of this type has a list of parameters |
| given | count | blocks | How many blocks give a parameter |

## Expected

One code for each block type, and 0 for GameMode.

## Proved wrong by

A block type with two codes, two block types with one code, or another code than 0 for GameMode.

## Result

Supported, but for one pair. Every block type has one code, the same in both games, and that of GameMode is 0. No script was left out. OnPackageDone and OnPackageEnd share 0x10; a page has them as two names of one block type (https://geckwiki.com/index.php?title=OnPackageDone). OnMurder is in no script.

A block type that can take a parameter always has the list of parameters, with a count of 0 when the text gives none, and the others never have it. OnCombatEnd never has one, although its page has a parameter; no text of the games gives it one.

| Block type | Code | Blocks of New Vegas | Blocks of Fallout 3 | List | With a parameter |
| --- | --- | ---: | ---: | --- | ---: |
| GameMode | 0x00 | 1023 | 1031 | never | 0 |
| MenuMode | 0x01 | 83 | 19 | always | 75 |
| OnActivate | 0x02 | 767 | 678 | always | 76 |
| OnAdd | 0x03 | 270 | 43 | always | 270 |
| OnEquip | 0x04 | 17 | 11 | always | 21 |
| OnUnequip | 0x05 | 14 | 10 | always | 15 |
| OnDrop | 0x06 | 19 | 3 | always | 21 |
| SayToDone | 0x07 | 308 | 181 | always | 475 |
| OnHit | 0x08 | 232 | 120 | always | 250 |
| OnHitWith | 0x09 | 34 | 22 | always | 49 |
| OnDeath | 0x0A | 468 | 333 | always | 55 |
| OnCombatEnd | 0x0C | 36 | 13 | never | 0 |
| OnPackageStart | 0x0F | 10 | 16 | always | 26 |
| OnPackageDone | 0x10 | 10 | 22 | always | 32 |
| OnPackageEnd | 0x10 | 11 | 28 | always | 39 |
| ScriptEffectStart | 0x11 | 257 | 62 | never | 0 |
| ScriptEffectFinish | 0x12 | 57 | 33 | never | 0 |
| ScriptEffectUpdate | 0x13 | 44 | 17 | never | 0 |
| OnPackageChange | 0x14 | 5 | 11 | always | 16 |
| OnLoad | 0x15 | 418 | 364 | never | 0 |
| OnMagicEffectHit | 0x16 | 5 | 0 | always | 5 |
| OnSell | 0x17 | 2 | 0 | always | 2 |
| OnTrigger | 0x18 | 249 | 23 | always | 217 |
| OnStartCombat | 0x19 | 147 | 32 | always | 122 |
| OnTriggerEnter | 0x1A | 1008 | 712 | always | 1387 |
| OnTriggerLeave | 0x1B | 121 | 74 | always | 150 |
| OnActorEquip | 0x1C | 1 | 2 | always | 3 |
| OnActorUnequip | 0x1D | 0 | 1 | always | 1 |
| OnReset | 0x1E | 45 | 0 | never | 0 |
| OnOpen | 0x1F | 3 | 1 | never | 0 |
| OnClose | 0x20 | 2 | 0 | never | 0 |
| OnRelease | 0x22 | 3 | 2 | never | 0 |
| OnDestructionStageChange | 0x23 | 16 | 9 | always | 1 |

The parameter is a whole number for MenuMode and OnDestructionStageChange and a form for all others. Two more codes are in use, 0x21 and 0x24, in 12 blocks. Their names are on no page that was read.
