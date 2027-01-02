---
id: menu-quest-marks
spec: menus/wrist-computer
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2027-01-02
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

# Observation: how the menu file marks the followed quest and darkens the done ones

## Question

How does the menu file of the game mark the quest that is followed, darken the quests that are done or have failed and the objectives that are done, and which template makes the rows of the list of objectives?

## Hypothesis

The followed quest carries a small box beside its name, made visible by a trait of its row; the done or failed quests and the done objectives keep their own row and template and only take a darker text colour; and the rows of the objectives are made from the same template as the rows of the quests.

## Tried above

- rung 1: the manual page says that a small box marks the active quest and that done or failed quests and done objectives are dark (wrist-computer C28); it says nothing about how the menu file does that, nor about the template of the objectives.
- rung 2: the menu file of the game is not read with the tools of this project, so which tile and trait carry the mark and the darkness is not known from the files.

## Inputs

The original game, with a test plugin of this project's own that has one running quest with several objectives, some of them done, and one quest that is done. Follow the running quest, open the page of the quests, and give the focus to each row in turn, with the capture plugin of this project reading for each row which tile and which trait of the menu file carry its mark, its darkness and its text. Read the same for the rows of the objectives. Repeat the probe at least three times, and repeat it with the menu file of a mod that changes the page, to see which of the readings come from the file of the game and which from the mod.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| followed_mark_tile | id | none | The tile that carries the mark of the followed quest |
| followed_mark_trait | id | none | The trait that makes the mark visible |
| dark_trait | id | none | The trait that darkens a done or failed row |
| objective_template | id | none | The template the rows of the objectives are made from |
| same_template_as_quests | bool | none | Whether that template is the one of the rows of the quests |

## Expected

The mark of the followed quest is a small box beside its name, switched by one trait of its row. Done or failed rows keep their template and take a darker colour through one trait. The objectives are made from the same template as the quests.

## Proved wrong by

A mark that is not a small box or that is not switched by a trait of the row; a done row that is made from another template instead of only darkened; an objectives template that is not the one of the quests.

## Result

Not run yet.
