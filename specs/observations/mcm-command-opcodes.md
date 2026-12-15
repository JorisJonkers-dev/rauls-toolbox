---
id: mcm-command-opcodes
spec: mcm/commands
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

# Observation: which opcode and which parameters each MCM command has

## Question

Which of the opcodes 0x21C0 to 0x21C8 belongs to each of the nine commands, and how many parameters of which type do SetMCMFloatMass, SetMCMStringMass, SetMCMModList and GetMCMListWidth take?

## Hypothesis

The nine opcodes map one to one to the nine commands, and each of the four undocumented commands is called with the same number and types of arguments at every call site in MCM's own plugin.

## Tried above

- rung 1: read the nine GECK Wiki command pages, the opcode page, the mod's page and changelog and the author's guide; the opcode per command is stated nowhere, and four command pages are empty stubs.

## Inputs

The player's own copy of the plugin file of The Mod Configuration Menu, version 1.5, read with the project's plugin reader. For every script record: the compiled bytes, walked as a sequence of command calls. For every call whose opcode lies in 0x21C0 to 0x21C8: the opcode, the number of arguments and the type code of each argument. Script text is read only to pair a command name with its opcode; none of it is recorded.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| opcode | int | none | The opcode of the call |
| command | enum | none | Which of the nine command names the call compiles from |
| argument_count | count | arguments | How many arguments the call passes |
| argument_kind | enum | none | Per argument: integer, float, string, or form |
| call_sites | count | calls | How often the opcode is called in the plugin |

## Expected

Nine distinct opcodes in the range, each paired with exactly one command name; the float and string commands with the argument counts of the commands spec; one stable argument list for each of the four undocumented commands.

## Proved wrong by

An opcode in the range that pairs with two names, a name with two opcodes, or an undocumented command whose argument count differs between call sites.

## Result

Not run yet.
