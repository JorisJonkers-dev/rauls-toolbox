---
id: knvse-command-opcodes
spec: knvse/commands-sequences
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

# Observation: which opcode each kNVSE command has

## Question

Which opcode in the range 0x3911 to 0x3960 belongs to each documented kNVSE command, and with how many arguments of which kind is each called?

## Hypothesis

Each of the 29 documented command names compiles to one fixed opcode inside the range, and the arguments at every call site fit the parameter lists of the two command specs.

## Tried above

- rung 1: read the 29 GECK Wiki command pages, the category page and the opcode page; the range is stated for the author, an opcode per command is stated nowhere.

## Inputs

The player's own installed mods that call kNVSE commands, read with the project's plugin reader. For every compiled script: each call whose opcode lies in 0x3911 to 0x3960, with its opcode, argument count and the type code of each argument. Script text is read only to pair a command name with its opcode; none of it is recorded.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| opcode | int | none | The opcode of the call |
| command | enum | none | Which documented command name the call compiles from |
| argument_count | count | arguments | How many arguments the call passes |
| argument_kind | enum | none | Per argument: integer, float, string, form, array or function |
| calls_on_reference | bool | none | Whether the call has a calling reference |

## Expected

One opcode per name, all inside the range; argument counts between the required and the full parameter list of each command.

## Proved wrong by

A name with two opcodes, an opcode outside the range, or a call that passes more arguments than the command's page lists.

## Result

Not run yet.
