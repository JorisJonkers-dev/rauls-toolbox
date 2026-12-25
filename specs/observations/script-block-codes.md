---
id: script-block-codes
spec: script/language-script-types-and-blocks
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-25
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

## Expected

One code for each block type, and 0 for GameMode.

## Proved wrong by

A block type with two codes, two block types with one code, or another code than 0 for GameMode.

## Result

Not run yet.
