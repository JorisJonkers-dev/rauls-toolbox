---
id: menu-time-and-keys
spec: menus/list-of-menus
rung: 3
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

# Observation: for each menu: whether time stands, and which keys open, close and move through it

## Question

For each menu of both games: does the world stand still while it is open, which key and which button of a controller opens and closes it, what moves the focus, and when do films play and how do they end?

## Hypothesis

The world stands still in every menu except the display while playing. Escape opens the pause and goes one step back everywhere; Tab opens and closes the wrist computer; the arrow keys and the stick move the focus; Enter and the lowest button choose. A film ends on any key except while the game loads behind it.

## Tried above

- rung 1: the manuals give the keys of play, of the wrist computer, of containers, of targeting and of the games of chance, and not those of the first screen, the pause, the settings, a box and the lists of saves. The function that says whether a menu pauses says that without a mod every menu does.
- The merged specs of a collection of tweaks say only what the unchanged game does not do.

## Inputs

The unchanged game, once New Vegas and once Fallout 3, with a keyboard and mouse and then with a controller. For each menu of the list in the spec: open it; note with the documented function for the number of the top menu which number it has; watch for 30 seconds whether something in the world behind it moves and whether the hour of the game advances (read before and after with the console); try Escape, Tab, Enter, the arrow keys, the letters W A S D, the wheel, both mouse buttons and each button of the controller, and note what each does as one of the enum values. For films: start the program, start a new game; press a key during each film. Last, each hypothesis of the specs under specs/menus whose method says that it was inferred from what a plugin changes is tried once in the unchanged game, by doing what the claim names and noting whether the game does what it says.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| menu_number | int | none | Number of the menu, 1001 to 1084 |
| world_rests | bool | none | Nothing behind the menu moves and the hour does not advance |
| world_seen | enum | none | hidden, darker, as in play, blurred |
| opens_with | enum | none | The action that opens it, by the name of the action in the list of controls: its place in that list |
| key_effect | enum | none | For each key tried: nothing, back, close, choose, focus up, down, left, right, page, scroll, other |
| mouse_focus | bool | none | The pointer on an entry gives it the focus |
| counts_as_menu_mode | bool | none | The documented function for menu mode in general answers yes while this menu is on top; asked also in play with only the display |
| pause_query | bool | none | The documented function that asks whether a menu holds the game still answers yes for this menu |
| claim | id | none | A hypothesis of a spec under specs/menus that was inferred from what a plugin changes, as its file and number |
| claim_holds | bool | none | The unchanged game does what that claim says |
| film_number | order | none | Which film of the session, in the order shown |
| film_ends_on_key | bool | none | A key ends the film |
| film_seconds | duration | seconds | Length of the film when no key is pressed |

## Expected

world_rests true for every number but 1004; back for Escape in every menu; a key ends every film but the one behind the first loading.

## Proved wrong by

A menu in which the hour advances; a menu that Escape does not leave; a film that no key ends.

## Result
