---
id: xnvse-function-opcodes
spec: script/register-xnvse-1
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-14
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

# Observation: the opcode and compiled argument list of each script extender function that the player's mods call

## Question

Which opcode in 0x1400 to 0x1FFF does each function of the register compile to, and how many arguments of which kind does each call site pass?

## Hypothesis

Each function name of the register pairs with exactly one opcode in the extender's range, and the argument kinds at every call site fit the parameters that the family specs give for that name.

## Tried above

- rung 1: read the reference pages of about 285 functions in eight families and the page of opcode ranges; no function page states its opcode.

## Inputs

The plugin files of the player's own mod list, read with the project's plugin reader. For every script record: the compiled bytes, walked as a sequence of command calls, and the script text, read only to pair a function name with the opcode at the same place. Nothing of the text is recorded. Calls inside extender expressions are walked through the expression's own token stream.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| opcode | int | none | The opcode of the call |
| function | id | none | The register name the call compiles from |
| argument_count | count | arguments | How many arguments the call passes |
| argument_kind | enum | none | Per argument: integer, float, string, form, variable, or expression |
| on_reference | bool | none | Whether the call has a calling reference |
| call_sites | count | calls | How often the opcode occurs across the mod list |

## Expected

One opcode per name, all inside 0x1400 to 0x1FFF for names of the extender's register, with stable argument lists apart from optional arguments.

## Proved wrong by

A name with two opcodes, an opcode with two names that are not a documented short form of each other, or a call whose arguments the family spec of that name cannot explain.

## Result

Not run yet.
