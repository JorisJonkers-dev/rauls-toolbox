---
id: fault-open-file-count
spec: original-faults/file-handle-limit
rung: 3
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

# Observation: how many files the original holds open per plugin

## Question

How many file handles does the unmodified original hold open for each loaded plugin, and at what number of plugins do files start failing to open?

## Hypothesis

The original holds 3 or 4 handles per plugin file, and files start failing to open when the process has 512 files open.

## Tried above

- rung 1: the page of FNV Mod Limit Fix states 3 to 4 handles per plugin file, a limit of 512 open files, and roughly 140 plugins as the point of failure; it gives no measurement.

## Inputs

The unmodified original with the script extender only, started with load orders of 20, 60, 100, 140 and 180 small synthetic plugins made by the testkit, each adding one form. At the main menu and again after loading a new game, count the open handles of the process on plugin files and in total, with the operating system's own handle listing (from outside; no debugger). In game, ask through the capture plugin whether a form from the last plugin exists.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| plugins | count | plugins | The size of the load order |
| handles_on_plugins | count | handles | Open handles on plugin files |
| handles_total | count | handles | Open file handles of the process |
| last_form_present | bool | none | Whether a form of the last plugin exists in game |

## Expected

Handles on plugin files equal to 3 or 4 times the plugin count; the last form missing in a load order whose total passes 512.

## Proved wrong by

One handle per plugin, or all forms present at 180 plugins with more than 512 files open.

## Result

Not run yet.
