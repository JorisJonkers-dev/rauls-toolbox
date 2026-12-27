---
id: script-words-as-they-are
spec: script/language-expressions-and-calls
rung: 2
status: done
requested-by: JorisJonkers-dev
date: 2026-12-27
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

# Observation: what the scripts of the games write that no page allows or forbids

## Question

Does the plain language take a text without quotation marks, a word of a list between them, a name that begins with a digit, and a variable that a result script declares?

## Hypothesis

It takes all four, and they mean the same as in the usual form.

## Tried above

- rung 1: the pages have texts between marks (https://geckwiki.com/index.php?title=IsModLoaded) and words of a list without them (https://geckwiki.com/index.php?title=Inline_Expression). None says what the other form does. No page that was read says whether a result script can declare a variable or how a name can begin.

## Inputs

The plugins of a player who has both games, read as data with `nvdata-esm` (`visit_units`) and `nvdata-script` (`decode`): every script, quest stage, line and package that has compiled bytes and a text, 14,511 in New Vegas and 11,840 in Fallout 3. No text of a script and no name out of a plugin is written down. Compile each text with `nvdata-script-compile`, which takes the four forms, and compare the program with the bytes.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| form | enum | none | One of the four |
| same_program | count | scripts | Scripts with it whose program is the one of the bytes, or is so but for the order of the list of forms and the numbers of variables |
| other_program | count | scripts | Scripts with it that have another program |

## Expected

No script with another program.

## Proved wrong by

One script with another program.

## Result

Supported. A text of one word without marks: 116 scripts (84 in New Vegas and 32 in Fallout 3), all the same program. A name that begins with a digit: 29 (21 and 8), all the same. A variable in a result script: 171 (102 and 69), all the same; the variables are counted from 1 as in every script. A word of a list between marks stands in 40 scripts (8 and 32), each with a number of the list in the bytes. These have words with a space in them.
