# Reference of the script functions

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

Every documented function of the game and of the script extenders, with its name in each language in which somebody can write a mod. It is for authors of old scripts and of new mods.

**You know the old name?** [Every name](names.md) is on one page, in the order of the alphabet. A short name such as `gpc` is there too.

| Family | Functions | Described | Work |
| --- | ---: | ---: | ---: |
| [Arrays, strings, maths, bits](values.md) | 278 | 29 | 0 |
| [Script, user functions, events](script.md) | 133 | 5 | 1 |
| [Files, INI, plugins, settings](files.md) | 192 | 41 | 0 |
| [Mod data in the save](mod_data.md) | 26 | 10 | 0 |
| [UI, menus, HUD, messages](ui.md) | 247 | 20 | 1 |
| [Input: keys, controller, hotkeys](input.md) | 75 | 23 | 0 |
| [Inventory, items, lists, recipes](inventory.md) | 244 | 50 | 3 |
| [Actors, their values, perks, factions, AI](actors.md), [page 2](actors-2.md) | 598 | 117 | 0 |
| [References, cells, worldspaces, movement](world.md) | 324 | 71 | 11 |
| [Weapons, armour, ammunition, projectiles](combat.md) | 308 | 16 | 0 |
| [Effects, quests, dialogue](quests.md) | 144 | 38 | 8 |
| [Sound, music, radio](sound.md) | 76 | 4 | 0 |
| [Weather, light, water, textures, grass](scenery.md) | 177 | 62 | 57 |
| [Not sorted on the wiki](unsorted.md) | 347 | 17 | 2 |
| **All** | 3169 | 503 | 83 |

"Described" counts the functions that have a row: we know what they take and what they return. "Work" counts those of them that have code behind them. The others give the error `NoBody` when a script or a mod calls them.

Today a mod is written in Rust, and [code mods](../features/code-mods.md) says what such a mod can do and what not. The names in Luau, Python and Ruby are the ones that their libraries will have.

## An entry

| Line | Says |
| --- | --- |
| Name | The name in each language |
| Other old names | More names that scripts use for the same function. They give no function of their own in the other languages |
| Called on | What stands before the point in a script: `Lamp.SetRadius 200` is called on `Lamp`. In the other languages it will be the first parameter, with the name `on`. An entry without this line has none, or its page does not say it |
| Parameters | The name and the kind of each value ([kinds of values](../../crates/nvdata-script/README.md#kinds-of-values)). When a language writes the name in another way, that stands behind it. For a form it says which kind of form, if the page does |
| Returns | The kind of the result. A code mod gets it at once from a function that reads. From one that writes it gets a ticket, and the result comes with a later tick |
| Permission | What a code mod asks for in its manifest to call the function, and the player agrees to. A script of a plugin needs none |
| Works | Whether there is code behind the function, and since which version of the table. This is version 1. For a compiled script of a plugin that is not enough: it calls a function by a number, and does not reach [a row without that number](../../crates/nvdata-script/README.md#a-row-without-an-opcode) |
| From | The game or the extenders that have the function, and the public page that our description comes from |

## The names

A name in a language follows from the old one by one rule, and nobody writes it by hand. The old name is cut into words: `GetUIString` is `Get`, `UI` and `String`. A digit belongs to what stands before it, so `V3Lerp` is `V3` and `Lerp`.

| Language | A name is | `GetUIString` | `Ar_Size` |
| --- | --- | --- | --- |
| Luau | The words without a space, the first one small | `getUIString` | `arSize` |
| Python, Ruby, Rust | The words in small letters with an underscore between them | `get_ui_string` | `ar_size` |

A word that the language keeps for itself gets an underscore behind it: a parameter `global` is `global_` in Python. So do `call`, `data` and `on` in every language, because our libraries use them. Parameters follow the same rule. No two functions have the same name in any language, and a test makes sure of it.

## Kinds of forms

A form is a record of the game or of a mod. The word behind it says which kind a function wants.

| Word | Is |
| --- | --- |
| `reference` | a thing that is placed in the world, or that somebody holds |
| `actor` | somebody in the world |
| `player` | the player |
| `container` | something in the world that holds things: a container, or somebody |
| `door` | a door |
| `item` | a thing that can be held |
| `weapon` | a weapon |
| `armour` | a piece of armour |
| `npc` | the base form of a person |
| `light` | a lamp |
| `cell` | a cell |
| `worldspace` | a worldspace |
| `region` | a region of a worldspace |
| `weather` | a weather |
| `climate` | a climate |
| `lighting_template` | a template from which cells take their light |
| `image_space_modifier` | a modifier of the image space |
| `global` | a global variable |
| `quest` | a quest |
| `message` | a message of a plugin |
| `music_type` | a type of music |
| `perk` | a perk |
| `form_list` | a list of forms |

An entry that says only `form` takes any, or its page leaves it open.

## For programs

[api.json](api.json) holds the same for programs, and the library of each language will be written from it. Every function that has a row is there with every key, one function on each line. What is only on the list of names is not in it, because no library can offer it.

| Key | Holds |
| --- | --- |
| `schema` | The version of the form of this file, now 1. It gets higher when a reader of before would go wrong. A new key does not change it |
| `table` | The version of the table: the newest `since` of a function |
| `languages`, `kinds`, `families`, `origins` | The words that the functions use, each with its `id` and a text |
| `functions` | The functions, by name |

A function has these keys:

| Key | Holds |
| --- | --- |
| `name`, `also` | The old name, which is the key, and the other old names |
| `names` | The name in each language |
| `family`, `origins` | The `id` of its family, and those of its origins, each with the version `since` which it has the function, or `null` |
| `summary`, `source` | What it does, and the evidence: the public page, or `observation:` with the name of our own |
| `on` | `null`, or the `kind` of what it is called on. `or` is the parameter that a call can give instead, or `null` |
| `params` | For each parameter its `name`, its `names`, its `type`, the `kind` of a form or `null`, and whether it is `optional` |
| `rest` | `null`, or the values that may follow the parameters: the keys of a parameter, with the `most` there may be in the place of `optional` |
| `returns` | The type of the result |
| `effect` | `reads`, `writes`, `both` or `unsorted` |
| `permissions`, `refused` | The permissions that a code mod needs, or `null` when it cannot call the function. `refused` then says why: `files`, `both` or `unsorted` |
| `works`, `since` | Whether there is code behind it, and since which version of the table, or `null` |
