# Engine feature map, second level: menus, sound, scripts, saves, mods and co-op

Date: 2026-12-24. Status: research note for issue #72. It says what an engine for Fallout: New
Vegas must be able to do for menus, sound, scripts, saves, input, mods, co-op and tools, as features
that a test can show. The first level is
[engine-feature-map-2026-12-15.md](engine-feature-map-2026-12-15.md); for the eight capabilities
below, this note goes before its tables. The other half is
[engine-map-actors-and-gameplay-2026-12-24.md](engine-map-actors-and-gameplay-2026-12-24.md). Its
sections "How to read it" and "Testing without game files" hold here too.

| Capability | Feature sets | Features | First version | Later |
| --- | --- | --- | --- | --- |
| UI and menus (`ui_menus`) | 10 | 71 | 53 | 18 |
| Audio and video (`audio_video`) | 5 | 30 | 22 | 8 |
| Scripting and extenders (`scripting`) | 6 | 42 | 34 | 8 |
| Saves (`saves`) | 3 | 17 | 11 | 6 |
| Input (`input`) | 2 | 14 | 10 | 4 |
| Modding interface (`modding`) | 5 | 33 | 21 | 12 |
| Co-op (`coop`) | 7 | 45 | 37 | 8 |
| Tools (`tools`) | 5 | 27 | 14 | 13 |
| Together | 43 | 279 | 202 | 77 |

## What is different in this half

- **More of it is decided than found out.** Code mods, co-op, the file of the engine's own saves and
  most tools do not exist in the original. Their rows name the decision or design page, and the set has
  `origin = "ours"` in the catalogue. Where one of them does speak of the original, it has a tag and a
  source.
- **Script functions are not listed.** The function table counts them, for the game and for each
  extender (issue #21). The rows here say what must work around them: when a script runs, what a
  variable keeps, how a mod asks for an extender. The two first-level items about functions stay as
  they are and point there.
- **The rules for co-op are the owner's** ([co-op.md](../design/co-op.md)): one player leads a
  conversation, everyone is rewarded, the one who acted pays, and time is skipped only when all agree.
  The owner answered P9 and P17 on 2026-12-24. The design pages get those answers in a change of
  their own, so an older copy of them can say less than the rows here.
- "Which is a fault" marks a known fault of the original; there are 28 such rows here. The engine
  does not copy it. Where a mod can depend on it, it becomes a setting
  (`modding.settings_of_mods.faults_as_choice`).

## What is built

46 features on 25 December 2026, 15 of them whole and 31 in part. A feature counts as built when a test shows it;
the row in the catalogue names the tests as `evidence`, and says what is there and what is missing. A
player can use none of it yet, because the program of the engine starts no game. The program and the menu
that are missing for this are named once in each set, such as in `coop.sessions.host_and_join`.

| Capability | Whole | In part |
| --- | --- | --- |
| Scripting | `scripting.extender_families`: table_status | none |
| Saves | `saves.playing`: without_stop; `saves.safe`: whole_or_nothing, damaged_part | `saves.playing`: save_and_load, clean_start; `saves.safe`: say_failure, missing_plugins, old_versions, clean_up |
| Input | `input.actions`: contexts; `input.controller`: switch | `input.actions`: keyboard_and_mouse, change_keys, mod_actions; `input.controller`: play |
| Modding interface | `modding.code_mods`: limits, keep_data; `modding.sdk`: test_without_game | `modding.code_mods`: read_state, send_commands, get_events, permissions, hooks, functions_for_scripts; `modding.data_mods`: play_with_plugins, many_plugins, last_wins, missing_master; `modding.sdk`: template, typed_calls |
| Co-op | `coop.in_step`: one_order, compare, repair; `coop.sessions`: same_game, join_running, slow_player | `coop.connection`: code; `coop.mods`: same_mods, display_mods, forbid_display; `coop.sessions`: host_and_join, agree_first, leave, host_gone |
| Tools | none | `tools.test_control`: replay |

Nothing of menus and sound is built. Begun, and still `missing` because no test shows the feature: the steps
through a menu exist without a menu (`ui_menus.access.controller_everywhere`), a function without code says so
when it is called (`scripting.extender_families.missing_function`), an encrypted link works where the host can
be reached and finds no way through a router (`coop.connection.direct`), and the messages for driving the
engine from a test are written down without anything that sends them (`tools.test_control.connect`).

Being built in tickets that are open: scripts (#436), sounds (#439), and menus (#457).

## Sources

A feature can have more than one statement in the tables: 274 are documented, 27 are hypotheses, and the few
marked "open" wait for a decision.
Nothing was observed for this note. The short names are those of the other half. The specs of the
script extenders, of the mod configuration menu, of the animation plugin and of the tweak collection
rest on the public documentation of those mods; each spec names its pages.

Not read: the code of any extender, mod or other engine, and any documentation of other open engines.

## Order

A proposal for the order in which the sets are of use, with the same steps as in the other half. The
issues of epic #203 decide. Inside the last step the scripting sets go first, because the menus of
mods and most large mods stand on an extender. Co-op comes last in the table but not in the design:
its test, that the same commands give the same hash, holds from the first step on. Where a set needs one
from a later step, that part of it waits: the pages of the Pip-Boy for effects and travel, the recipe
screen, and the sounds that hang on marks in an animation.

| Step | What works at its end | Feature sets of this note |
| --- | --- | --- |
| 1. One person in one room | Load a room from plugins, walk through it, pick something up, see and hear it. | `modding.data_mods`, `input.actions`, `ui_menus.menu_files`, `ui_menus.text`, `ui_menus.hud`, `audio_video.mixing`, `audio_video.world_sounds`, `tools.test_control` |
| 2. People who talk, and a first quest | The people of a room follow their day, talk, and a quest goes from its first to its last stage. | `scripting.language`, `scripting.when_scripts_run`, `scripting.write_scripts`, `audio_video.voice`, `ui_menus.talking`, `ui_menus.character_menus`, `ui_menus.pipboy`, `tools.console` |
| 3. A fight | Weapons, wounds and death, and people who notice, attack and flee. | none |
| 4. A town, and coming back to it | Buy, sell, open, travel, save, load, and play with a controller and with menus of any size. | `ui_menus.item_menus`, `ui_menus.locks_and_computers`, `ui_menus.game_menus`, `ui_menus.access`, `saves.playing`, `saves.safe`, `audio_video.music_and_radio`, `audio_video.video`, `input.controller` |
| 5. The whole game, mods and company | Everything else that the unmodified game has, then what mods and several players need. | `scripting.extended_language`, `scripting.extender_events`, `scripting.extender_families`, `modding.settings_of_mods`, `modding.code_mods`, `modding.sdk`, `modding.dll_host`, `saves.import`, `coop.sessions`, `coop.in_step`, `coop.sharing`, `coop.quests`, `coop.conversations`, `coop.connection`, `coop.mods`, `tools.inspect`, `tools.observe_original`, `tools.editor` |

## UI and menus

### ui_menus.menu_files: Menus from the game's menu files

- **First version:** draw the menus of the unmodified game from its own files, with values that follow each other.
- **Later:** menu parts of several mods in one menu, models in menus, changes by scripts.
- **Needs:** text and image data in `nvdata`, the tree of parts of the engine.
- **How to test it without game files:** small made-up menu files; tests read the tree of parts and the place, size and text of each part, and a picture of made-up shapes is compared.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `draw_files`: Draw a menu from a file of parts | First | A file is a tree of areas, texts, images, models and hot areas under one root. | documented | wiki, Tutorial: Understanding XML |
| `values_follow`: Move and resize parts when something they depend on changes | First | A value is a constant or a chain of steps over values of other parts, worked out from top to bottom; when a value appears twice, the last one counts. | documented | wiki, Tutorial: Understanding XML |
| `templates`: Repeat a part for each row of a list | First | A file can hold a template, a part to be used elsewhere; the page is not sure about its rules. | documented | wiki, Tutorial: Understanding XML |
|  |  | A template is made once for each entry of a list. | hypothesis | Add a made-up list with three entries to a menu and count the rows. |
| `shared_pieces`: Put pieces of other files into a menu | First | A file can include others, and mods use this to add their own parts. | documented | wiki, Tutorial: Understanding XML; `mcm/menu-protocol` C11 |
| `pictures`: Draw pictures, parts of pictures and repeated ones | First | Zoom, tiling, a part of a larger picture, order in depth and cutting at an edge are values of a part. | documented | wiki, Tutorial: Understanding XML |
| `models_in_menus`: Show a model inside a menu | Later | One kind of part shows a moving model. | documented | wiki, Tutorial: Understanding XML |
| `over_the_scene`: Draw menus sharp over the finished picture | First | Menus take the ordinary path, not the raytraced one. | documented | [PLAN](../PLAN.md) 8.7 |
| `mod_menus`: Join the menu changes of several mods without edits by hand | Later | Menu mods register their files in one place, and the engine joins them itself. | documented | [PLAN](../PLAN.md) 18 |
|  |  | Two mods that change one part: the later one in the load order wins. | hypothesis | Install two small menu mods in both orders. |
| `menu_scripts`: Let scripts read and change a menu | Later | A script names a part by a path of names or numbers. A path that does not exist gives a fixed number and no message. | documented | `script/xnvse-ui` C1, C2, C3, C6, C7, C9; `mcm/menu-protocol` C15 |

### ui_menus.hud: On the screen while playing

- **First version:** health, points, ammunition, compass, crosshair, prompts and messages.
- **Later:** hiding single parts, grenade warning, limb figure.
- **Needs:** the mirror of the simulation, ui_menus.menu_files.
- **How to test it without game files:** made-up state goes in, the tree of parts comes out; tests read what is shown, and no picture is needed.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `bars`: Show health, action points and the condition of the weapon | First | With the rounds loaded and left. | documented | manual 4 |
| `compass`: Show direction, places, enemies and targets on a compass | First | Yellow marks are friends, red ones enemies; how far they show depends on Perception. At most 10 people show. | documented | manual 5; `tweaks/settings-hud-2` C8 |
| `prompts`: Say what the player can do with the thing in front | First | The crosshair changes and the prompt names the thing; red means owned. | documented | manual 5, 20 |
|  |  | Some doors show the wrong colour, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C24 |
| `messages`: Show short messages in a corner, one after another | First | Items, experience and needs have messages; a message has an icon and a time. | documented | layout `mesg` INAM, TNAM, DNAM; `tweaks/settings-hud-2` C6, C11, C20; `tweaks/settings-hud-1` C5 |
| `objectives`: Show new and finished objectives | First | The texts hide while aiming and in some menus. | documented | `tweaks/settings-hud-1` C26, C46; `tweaks/settings-hud-2` C43 |
|  |  | Old ones stay on the screen after loading a save, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C23 |
| `target_info`: Show the health of the target and whether armour holds | First | A shield shows when the threshold is higher than the damage. | documented | manual 4, 12 |
| `warnings`: Warn of radiation, broken limbs and grenades | Later | A meter shows with radiation, a figure with broken limbs, an icon with a grenade. | documented | manual 4; `tweaks/settings-hud-1` C27, C34 |
| `hide_parts`: Hide the whole display or parts of it | Later | A command hides all menus; through a scope only some parts show. | documented | `tweaks/hotkeys-and-default-features` C9; `tweaks/settings-hud-1` C28 |

### ui_menus.pipboy: The Pip-Boy

- **First version:** status, items, map, quests, notes and radio on one device.
- **Later:** the map of the place, and small comforts such as keeping the place in a list.
- **Needs:** gameplay.inventory, gameplay.quests, gameplay.travel, gameplay.effects.
- **How to test it without game files:** made-up state goes in, the pages come out as a tree; tests move through all pages with keys only and with a controller only.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `status_page`: Show health, limbs, radiation, effects and needs | First | With healing of one limb from the page. | documented | manual 7 |
| `character_page`: Show attributes, skills, perks, standing and statistics | First | Raised and lowered values have a mark. | documented | manual 8 |
| `items_page`: List, use, wear, drop and repair items | First | Five lists with damage, threshold, weight, value and condition; keys assign a number key. | documented | manual 9 |
| `world_map`: Show the world map with known places | First | Zoom, move, choose a place to travel, set a mark. | documented | manual 10 |
| `local_map`: Show a map of the place around the player | Later | Seen from above, with doors, and also indoors. | documented | manual 10; `tweaks/settings-hud-2` C41 |
|  |  | Places where the player has not been stay dark. | hypothesis | Open it in a new house before and after walking through. |
| `quest_page`: List quests with their objectives and pick the followed one | First | Followed, open and finished quests look different; optional objectives are marked. | documented | manual 10 |
| `notes_page`: Read notes and hear recordings | First | A note is a text, a picture, a sound or a voice; recordings go on after the device is closed. | documented | manual 10; layout `note` DATA |
| `radio_page`: Choose a radio station | First | Stations out of range are listed dark. | documented | manual 10 |
| `light`: Light the way with the device | First | A long press switches it; it goes off on entering the open world. | documented | manual 2; `tweaks/settings-world-1` C4 |
| `shortcuts`: Open a page straight away | Later | Three fixed keys open the three parts; a mod adds single pages. | documented | `tweaks/hotkeys-and-default-features` C1, C6 |

### ui_menus.item_menus: Moving, trading and making things

- **First version:** container, trade, repair and recipe screens and the box for a number.
- **Later:** weapon parts, the companion wheel, store all.
- **Needs:** gameplay.inventory, gameplay.trade, gameplay.crafting.
- **How to test it without game files:** lists of made-up items; tests press actions and read the lists on both sides, the sums and what cannot be pressed.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `container`: Move things between the player and a container | First | Two lists side by side with kinds to filter by, and one key takes all. | documented | manual 20 |
| `trade`: Trade on one screen and see the balance | First | An arrow shows who pays; the sum is not shown when the merchant cannot pay. | documented | manual 20; `tweaks/settings-menus-2` C46 |
| `repair`: Repair from the inventory and at a merchant | First | Two screens; the list shows what can be used up. | documented | wiki, MenuMode; `tweaks/settings-menus-2` C11 |
| `recipes`: Choose a recipe and see what is missing | First | Recipes come in categories with the parts, their number and the skill. | documented | wiki, MenuMode; layout `rcpe` DATA, RCIL, RCQY; `tweaks/settings-menus-2` C23 |
|  |  | Counts can become negative, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C11 |
| `how_many`: Ask how many of a stack | First | A box with a slider opens for stacks. | documented | wiki, MenuMode; `tweaks/settings-menus-3` C2 |
| `weapon_parts`: Attach parts to a weapon on a screen | Later | Closing the device from it takes the weapon out of the hand, which is a fault. | documented | wiki, MenuMode; `original-faults/engine-bugs-tweaks-menus` C8 |
| `companion_wheel`: Order a companion on a wheel | Later | Eight orders round one picture. | documented | manual 15; wiki, MenuMode |

### ui_menus.talking: Talk, messages and waiting

- **First version:** the list of answers, message boxes with buttons, sleep and wait.
- **Later:** keys for answers.
- **Needs:** gameplay.dialogue, scripting.language.
- **How to test it without game files:** made-up lines and boxes; tests read which choices show and choose one by action, also with only a controller.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `answers`: Choose an answer from a list | First | A choice can be clicked after half a second; lines go on by themselves and a click skips one. | documented | `tweaks/settings-dialogue-quests` C3, C6, C7 |
| `check_labels`: Show the needed skill next to an answer | First | In brackets, with both numbers, red when it will fail. | documented | manual 19; `tweaks/settings-dialogue-quests` C1 |
| `message_boxes`: Show a box with buttons and tell the script which one was pressed | First | A box has a text, a picture and buttons, each with conditions. | documented | layout `mesg` ITXT, DNAM, INAM; wiki, MenuMode |
| `wait_box`: Choose how many hours to wait | First | One screen for sleeping and waiting. | documented | wiki, MenuMode; `tweaks/settings-menus-3` C15 |
| `hints`: Explain a new thing once | Later | Some first-time boxes are in the program, others come from data. | documented | `tweaks/settings-hud-1` C37; wiki, MenuMode |
| `text_entry`: Type a name | First | A screen for text exists, for the name of the player. | documented | wiki, MenuMode; `tweaks/settings-misc` C20 |
|  |  | With only a controller the engine shows a keyboard. | documented | [engine-side](../design/engine-side.md) |

### ui_menus.character_menus: Making and raising a character

- **First version:** name, face, attributes, skills and the screen for a new level.
- **Later:** traits, haircut and face surgery later in the game.
- **Needs:** gameplay.levels, animation.bodies.
- **How to test it without game files:** made-up rules for points; tests spend points by actions, and check that no point is lost or won and that every screen can be left.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `face`: Choose sex, looks and face | First | The same screen serves the barber and the surgeon. | documented | wiki, MenuMode |
| `attributes`: Share out points over seven attributes | First | The machine in the opening and the book use screens of their own. | documented | wiki, MenuMode; `tweaks/settings-misc` C21 |
| `tag_skills`: Pick the skills to begin with | First | Tagged skills start higher by a setting. | documented | wiki, Settings |
| `level_up`: Spend skill points and pick a perk | First | Skills first, then a perk when there is one. | documented | wiki, MenuMode; `tweaks/settings-menus-1` C43 |
|  |  | The screen can lock up at the highest values, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C15, C16 |
| `traits_screen`: Pick traits | Later | On a screen of its own. | documented | wiki, MenuMode |
| `change_later`: Offer to change choices at the end of the opening | Later | The game asks when the player leaves the first area. | documented | `tweaks/settings-misc` C13 |

### ui_menus.locks_and_computers: Locks and computers on the screen

- **First version:** the lock with a pin, the word game, and a computer with pages.
- **Later:** showing the whole text at once.
- **Needs:** gameplay.locks.
- **How to test it without game files:** the rules run without a screen; tests read the tree for a made-up computer with three pages and play a word game with a fixed list.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `lock_screen`: Turn a lock and a pin | First | Keys turn the lock and move the pin. | documented | wiki, MenuMode; `tweaks/settings-input` C3, C22 |
|  |  | The shown state of the pin is wrong at first, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C17 |
| `word_game`: Pick words until one is right | First | The length of the words follows the step of the computer; brackets remove wrong words or give tries back. | documented | `tweaks/settings-world-2` C1; `tweaks/settings-world-1` C25 |
| `computer_pages`: Read the pages of a computer and choose entries | First | An entry has a text, conditions, a script, a note or a page below it. | documented | layout `term` ITXT, RNAM, INAM, TNAM, ANAM |
| `computer_writes`: Write the text out letter by letter | First | A click shows it at once. | documented | `tweaks/settings-menus-1` C18; `tweaks/settings-menus-2` C10 |
| `computer_pictures`: Show pictures and notes on a computer | Later | An entry can show a note, and a note can be a picture; the welcome text can hide for it. | documented | layout `term` INAM, DNAM; layout `note` XNAM |

### ui_menus.game_menus: Start, pause, load and settings

- **First version:** start, continue, load, save, settings, leave.
- **Later:** credits, list of add-ons, more settings than the original.
- **Needs:** saves.playing, input.actions, the settings of the engine.
- **How to test it without game files:** no game data is needed: tests walk every screen by actions, change each setting and read it back after a restart.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `start_menu`: Continue, start, load, set and quit from a first screen | First | In the original also add-ons and credits. | documented | manual 3 |
| `pause_menu`: Pause and choose save, load, settings or quit | First | Displays stay hidden and settings get lost after closing it in some ways, which are faults. | documented | manual 24; `original-faults/engine-bugs-tweaks-menus` C21, C22 |
| `save_list`: List saves with picture, name, level, place and time | First | The original shows the picture for the entry under the pointer only, and handles at most 1000 saves. | documented | `original-faults/engine-bugs-tweaks-menus` C20, C29 |
| `settings_page`: Change settings for play, picture, sound and controls | First | The page is built from the declared settings, which the console and Raul read too. | documented | [engine-side](../design/engine-side.md); manual 24 |
| `loading_screen`: Show progress, tips and pictures while loading | First | A screen is chosen by place and has a kind that shows progress, an objective, a tip or statistics. | documented | layout `lscr` LNAM, WMI1; layout `lsct` DATA |
| `missing_content`: Name what is missing before a save is loaded | First | The original says that something is missing but not what, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C28; [data-and-identity](../design/data-and-identity.md) |
| `ownership_page`: Say what to do when ownership is not proven | First | The engine shows a page of its own when the check fails. | documented | [PLAN](../PLAN.md) 8.5 |
| `credits`: Show the credits and who made the parts | Later | The game has a credits screen. | documented | manual 3; wiki, MenuMode |

### ui_menus.text: Text and languages

- **First version:** text from the player's own data in the fonts of the game.
- **Later:** more languages for the engine's own text.
- **Needs:** text and font data in `nvdata`.
- **How to test it without game files:** a generated font with a few letters and made-up texts; tests measure lines and breaks, and that a missing letter shows a box and not nothing.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `own_data`: Show text only from the player's own copy | First | The engine ships no text of the game. | documented | [LEGAL.md](../../LEGAL.md) |
| `game_fonts`: Use the fonts that the game names | First | The fonts are listed in a settings file, and a part picks one by number. | documented | wiki, Tutorial: Understanding XML; wiki, GetFontFile |
| `sharp_letters`: Draw sharp letters at any size of the screen | First | The game's fonts are pictures and blur on large screens, so an outline font with the same widths is offered. | hypothesis | Compare one line at 1280 and 3840 pixels of width. |
| `letters_of_languages`: Show letters outside of English | First | The shipped languages use one letter table each, and translations by players bring their own fonts. | hypothesis | Open the text of two language versions with the reader of `nvdata`. |
| `filled_text`: Fill names, numbers and keys into a text | First | Scripts give messages up to 20 values. | documented | `script/xnvse-debugging` C1; `script/jip-ui-2` C16 |
|  |  | Texts of the game can hold marks for keys and names. | hypothesis | List the marks in the messages of the game with the record view. |
| `engine_text`: Show the engine's own text in the player's language | Later | Text comes from a table for each language, also for mods, with a fallback. | documented | [engine-side](../design/engine-side.md) |

### ui_menus.access: For every screen, hand and eye

- **First version:** a size for text and menus, every menu by controller, wide and narrow screens.
- **Later:** reading aloud, colours, less motion.
- **Needs:** ui_menus.menu_files.
- **How to test it without game files:** tests walk each menu with four directions and one button, and check at three sizes that no part leaves the screen.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `size`: Make menus and text larger or smaller | First | All menus are one tree of parts, so one scale works for all. | documented | [engine-side](../design/engine-side.md) |
| `controller_everywhere`: Use every menu with a controller | First | The host of the tree knows the part with the focus and moves it. | documented | [engine-side](../design/engine-side.md) |
| `read_aloud`: Read menus aloud through the screen reader | Later | The tree of parts carries it for all menus, also those of mods. | documented | [engine-side](../design/engine-side.md) |
| `colours`: Choose the colour of the display | Later | The player can change the colour of the device and how strong the display shows; a mod adds sliders and can use one colour for computers too. | documented | manual 24; `tweaks/settings-menus-1` C29 |
| `wide_screens`: Use wide and narrow screens fully | First | From 21:9 on, fades, scopes, locks and computers are wrong in the original, which is a fault. | documented | `original-faults/engine-bugs-tweaks-gameplay` C45 |
| `less_motion`: Turn down shaking, flashes and blur | Later | Mods scale or remove shaking and blur after hits and explosions. | documented | `tweaks/settings-audio-visual-1` C4, C5, C29 |

## Audio and video

### audio_video.mixing: Loudness and voices

- **First version:** groups with their own loudness, and a limit of voices with an order of importance.
- **Later:** rooms, tone of radios and masks.
- **Needs:** audio data in `nvdata`.
- **How to test it without game files:** the recording fake lists what was asked to play, how loud and in which group; no sound card is needed.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `groups`: Set the loudness of effects, voice, music, radio and steps | First | The whole and five groups have a loudness that scripts can read and set, from 0 to 100. | documented | `script/jip-recipes-and-sounds` C13; manual 24 |
| `importance`: Drop the least important sounds when there are too many | First | A sound has a priority; the engine decides which voices are heard. | documented | layout `soun` HNAM; [engine-side](../design/engine-side.md) |
| `many_shots`: Keep many sounds at once from stopping the game | First | In the original each pellet makes a sound of its own, and the game stalls, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C9 |
| `rooms`: Let a cave, a hall or water change the sound | Later | A cell names an acoustic space with one of 30 kinds of room; spaces placed in the world do nothing, which is a fault. | documented | layout `cell` XCAS; layout `aspc` ANAM; `original-faults/engine-bugs-jip-jg-ttw` C25 |
| `pause`: Quiet the world in menus and when the window loses the focus | First | The original opens its pause menu when the game loses the focus. | documented | `tweaks/settings-misc` C3 |
| `device_change`: Go on when headphones are plugged in or out | First | The original stays silent until a restart. | hypothesis | Change the device while music plays. |

### audio_video.world_sounds: Sounds in the world

- **First version:** sounds from a place, with distance, loops, steps and weapons.
- **Later:** far shots, sounds of a region by weather.
- **Needs:** audio_video.mixing, animation.marks.
- **How to test it without game files:** the recording fake and a listener on a flat floor; tests read loudness and side for given places, with a generated tone.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `from_a_place`: Hear where a sound comes from and how far it is | First | A sound has a nearest and a farthest distance and a curve between them. | documented | layout `soun` SNDD, ANAM |
| `variety`: Pick one of several files and change its pitch a little | First | Marks and numbers of a sound do this, with a chance not to play at all. | documented | layout `soun` SNDD, RNAM |
|  |  | A folder as file name means any file in it. | hypothesis | List which sounds name a folder with the record view. |
| `loops`: Play a sound for as long as its thing works | First | Sounds of things that were switched off sometimes go on, which is a fault. | documented | layout `soun` SNDD; `original-faults/engine-bugs-open` C29 |
| `steps`: Hear steps by ground and shoes | First | Cells and worlds name a sound for ten kinds of ground, and armour has its own. | documented | layout `cell` IMPF; layout `wrld` IMPF; layout `armo` SNAM |
| `near_and_far_shots`: Hear a shot near and far | Later | A weapon has a near sound, a far one and one for the own ears; they do not blend, which is a fault. | documented | layout `weap` SNAM, XNAM; `original-faults/engine-bugs-tweaks-gameplay` C11 |
| `places`: Hear the sounds of a region | Later | A region lists sounds with a chance and the weather they belong to. | documented | layout `regn` RDSD |
| `through_walls`: Keep sounds of other places out | First | Creatures in other cells and weapons of others can be heard at any distance, which are faults. | documented | `original-faults/engine-bugs-open` C19; `original-faults/engine-bugs-tweaks-gameplay` C28 |

### audio_video.voice: Voices and subtitles

- **First version:** the line for a voice, with subtitles.
- **Later:** tone of masks and radios, a second language.
- **Needs:** gameplay.dialogue, animation.speech.
- **How to test it without game files:** made-up lines with generated sounds; tests ask which file belongs to a line and a voice, and what the subtitle says when the sound is missing.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `spoken_lines`: Play the spoken line for a voice | First | Voices have a record; a line belongs to a voice and a character names one. | documented | layout `vtyp` DNAM; layout `npc_` VTCK |
|  |  | The path of the file comes from plugin, voice, quest, topic and line. | hypothesis | Compare the names in the archive list with the records. |
| `no_sound`: Show a line for as long as it takes to read when no sound exists | First | The original shows it for a time that follows the length of the text. | hypothesis | Play a mod with silent lines of three lengths. |
| `subtitles`: Show what is said, also from nearby | First | The talk of others shows up to 500 units away; notes for the actor in curly brackets are hidden. | documented | `tweaks/settings-audio-visual-1` C20; `tweaks/settings-dialogue-quests` C13 |
| `masks_and_radios`: Change a voice behind a mask or through a speaker | Later | A mark on armour does it; it fails for some speakers and recordings, which is a fault. | documented | `tweaks/settings-audio-visual-1` C1; layout `armo` DNAM; `original-faults/engine-bugs-jip-jg-ttw` C21 |
| `enough_rest`: Keep a voice from repeating the same cry | First | In the original a creature repeats its cry for every bullet, which is a fault. | documented | `original-faults/engine-bugs-open` C18 |
| `fade_with_distance`: Let every voice fade with distance | First | Some speakers set by script are heard everywhere at full volume, which is a fault. | documented | `original-faults/engine-bugs-open` C30 |

### audio_video.music_and_radio: Music and radio

- **First version:** music by place and fight, and radio stations that play in turn.
- **Later:** sets with layers by time of day, static by distance.
- **Needs:** audio_video.mixing, gameplay.dialogue, world_streaming.
- **How to test it without game files:** made-up sets with generated tones; a clock runs and the recording fake lists what plays when.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `place_music`: Play the music of a place | First | Worlds, cells and regions name music; a file has a loudness and may repeat. | documented | layout `wrld` ZNAM; layout `cell` XCMO; layout `regn` RDMO; layout `musc` ANAM, FNAM |
| `fight_music`: Change to fight music and back | First | Data names a set for fights with a start, a repeating part and an end. | documented | `tweaks/settings-audio-visual-1` C19; layout `mset` NAM1, HNAM, NAM2, INAM |
| `music_sets`: Mix music by distance to a place and by day or night | Later | Sets for places have three rings for day and three for night; sets for caves have exploring, suspense and fight. | documented | layout `mset` NAM1, NAM2, NAM3, NAM4, NAM5, NAM6, NAM7 |
|  |  | How the music changes from ring to ring. | hypothesis | Walk towards a town at noon and at night and note the changes. |
| `stations`: Play a radio station that goes on while nobody listens | First | A station is a speaker whose first topic starts a chain of lines and songs chosen by conditions. | documented | wiki, Creating Radio Stations; layout `tact` INAM |
|  |  | Songs stop at random or the next one does not start, which is a fault. | documented | `original-faults/engine-bugs-jip-jg-ttw` C26 |
| `range`: Lose a station with distance | Later | A station has a range or is heard everywhere, with a share of static at the edge. | documented | layout `refr` XRDO; `tweaks/settings-audio-visual-1` C32 |
| `radios_in_world`: Hear a station from radios in the world | First | They need a second file in one channel. In a world inside another they are silent, which is a fault. | documented | wiki, Creating Radio Stations; `original-faults/engine-bugs-jip-jg-ttw` C42 |
| `quiet_for_talk`: Turn music and radio down while somebody talks | First | In the original songs keep their loudness, or stay quiet after a talk that ended oddly, which are faults. | documented | `original-faults/engine-bugs-tweaks-gameplay` C33, C34 |

### audio_video.video: Films

- **First version:** play the opening film and skip it.
- **Later:** the film behind the start menu, films of mods.
- **Needs:** a film reader in the Foundations track, with a check of the source before anything is taken over (first-level note, question 4).
- **How to test it without game files:** a generated film of coloured fields with a tone; tests compare times of picture and sound and that skipping frees the file.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `play_film`: Play a film with sound on the whole screen | First | Video goes the same way as audio: a request, a fake for tests, a library inside one part. | documented | [engine-side](../design/engine-side.md) |
|  |  | The original plays them with a bought library, Bink; open decoders for it are listed as possible sources. | documented | [ADR 0048](../adr/0048-third-party-code.md); [PLAN](../PLAN.md) 6 |
|  |  | Which version of its format the files have. | hypothesis | Read the first bytes of the player's own files with the inspector. |
| `skip_film`: Skip a film with any key | First | Every film can be skipped, except while the game loads behind it. | hypothesis | Press keys during each film. |
| `menu_film`: Play a film while the start menu loads | Later | The start menu has one; a mod ends it as soon as loading is done. | documented | `tweaks/settings-menus-1` C15 |
| `film_text`: Show subtitles with a film | Later | The original has none. | hypothesis | Turn subtitles on and watch. |

## Scripting and extenders

### scripting.language: The game's own script language

- **First version:** run every compiled script of the unmodified game.
- **Later:** nothing; the language is closed.
- **Needs:** the bytecode model in `nvdata`, the function table (#21) for the functions, #26 for the interpreter and #31 and #32 for its open observations.
- **How to test it without game files:** scripts written for the tests, compiled by the repository's own compiler; the same script gives the same trace on each system.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `run_compiled`: Run compiled scripts | First | The interpreter is headless and works over a host. | documented | [PLAN](../PLAN.md) 8.8 |
|  |  | The byte code is as the spec describes. | hypothesis | See the observation requests that the spec of the byte code names. |
| `values`: Keep numbers and references in variables | First | Whole numbers, fractions and references; whole numbers are stored as fractions, and a fraction is cut when a whole number is asked. | documented | `script/language-variables-and-values` C1, C4, C6, C7 |
| `choices`: Choose with conditions and work out sums | First | Branches, sums and comparisons; there is no word for not and no choice from a list of cases. | documented | `script/language-expressions-and-calls` C5, C7, C8, C9, C10 |
| `own_copy`: Give every placed thing its own copy of a script | First | Each has its own values, also when it is switched off. | documented | `script/language-script-types-and-blocks` C10, C12 |
| `reach_others`: Read values of other scripts, quests and globals | First | Through a lasting reference, a quest or a global by name. | documented | `script/language-script-types-and-blocks` C11, C18; `script/language-variables-and-values` C15, C17 |
| `stop_on_error`: Stop only the script that makes a mistake | First | A call on an empty reference stops the script without a word. | documented | `script/language-variables-and-values` C12 |
|  |  | The engine also writes a line in the run log. | documented | [logging](../design/logging.md) |
| `console_line`: Run a line of script while playing | First | The console needs the compiler too. | documented | [PLAN](../PLAN.md) 8.8 |

### scripting.when_scripts_run: When a script runs

- **First version:** every frame, by a delay, and on events of a thing.
- **Later:** saving time on scripts that do nothing.
- **Needs:** scripting.language, the events of the simulation.
- **How to test it without game files:** a trace of blocks from a made-up world: which ran, in which order, in which tick, compared with a written list.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `each_frame`: Run the script of a thing in play or in menus | First | Two blocks, one for play and one for menus with a number for the menu. | documented | `script/language-script-types-and-blocks` C9; wiki, MenuMode |
| `quest_delay`: Run the script of a quest every few seconds | First | 5 seconds by default, a number per quest, while the quest runs. | documented | `script/language-script-types-and-blocks` C16, C17 |
| `on_events`: Run a block when something happens to a thing | First | Used, picked up, dropped, worn, hit, dead, entered, opened, loaded, reset and more; some fit only some kinds. | documented | `script/language-script-types-and-blocks` C6, C7; wiki, Object scripts |
| `result_scripts`: Run a short script from a quest stage, a line or a computer | First | They have no blocks and no name. | documented | `script/language-script-types-and-blocks` C1, C2, C4 |
| `who_did_it`: Tell a script who used or hit the thing | First | A script asks for the one who acted; inside the block for standing in an area there is no answer. | documented | wiki, OnTrigger |
| `in_order`: Keep the blocks of a script in the order they are written | First | From top to bottom in one frame. | documented | `script/language-script-types-and-blocks` C5 |
|  |  | The order between scripts of one frame. | hypothesis | Let ten things write a number when they run and compare over several loads. |
| `load_script`: Run blocks when a thing is loaded | First | The original does it only the first time in a session, or not after a save, and not reliably. | documented | wiki, OnLoad |
| `cost`: Show which scripts take the most time | Later | Scripts on stacked items and on hits are known to cost much. | documented | `original-faults/unofficial-patch-nvse` C4, C5 |

### scripting.write_scripts: Turning text into a script

- **First version:** compile the language of the unmodified game, with clear errors.
- **Later:** the language of the extender, all scripts of a plugin at once.
- **Needs:** scripting.language; a check of the source before anything is taken over (first-level note, question 5).
- **How to test it without game files:** pairs of text and expected statements written for the tests; compile, read back, compile again gives the same.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `compile`: Turn script text into a compiled script | First | Source is compiled to the same byte code. | documented | [PLAN](../PLAN.md) 8.8 |
| `find_mistakes`: Say in which line a mistake is and what was expected | First | The original does not save a script that fails and does not check paths in texts. | documented | `script/language-script-types-and-blocks` C20; `mcm/menu-protocol` C15 |
| `name_checks`: Refuse a name that means two things | First | A variable may not have the name of another one or of a form. | documented | `script/language-variables-and-values` C2, C3 |
| `compile_extended`: Compile the language of the extender | Later | Arrays, texts, loops, functions of an own and functions written in place. | documented | `script/xnvse-expressions` C1, C2, C3 |
| `compile_all`: Compile all scripts of a plugin again | Later | The editor does so for the plugin and all its masters and puts every script into the plugin, which then clashes with other mods. | documented | `script/language-script-types-and-blocks` C21 |

### scripting.extended_language: The language of the script extender

- **First version:** arrays, texts, functions of an own, loops.
- **Later:** functions written in place, searching in texts.
- **Needs:** scripting.language, scripting.write_scripts.
- **How to test it without game files:** each documented example, rewritten with own names, is a test; a second list holds what must fail.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `arrays`: Keep lists and maps in variables | First | Three kinds: a list without gaps, a map by number and a map by text; the keys stay sorted. | documented | `script/xnvse-arrays-1` C1, C2, C3, C5, C6, C9 |
| `texts`: Keep and change text in variables | First | Text is stored apart and saved with the game; the old and the new way to assign differ. | documented | `script/xnvse-strings-1` C1, C2, C3, C6, C7 |
| `own_functions`: Write functions with inputs and a result | First | They are saved as scripts for things and called by name. | documented | `script/language-script-types-and-blocks` C14; wiki, User Defined Function |
| `loops`: Repeat over numbers and lists | First | The extender adds one that runs while a condition holds and one over the entries of a list, a text or a container. | documented | `script/xnvse-loops-and-language` C1, C4, C5, C6, C7 |
| `richer_sums`: Use more operators in one expression | First | 17 levels of binding, with assignment inside an expression. | documented | `script/xnvse-expressions` C3, C4, C5, C6, C7, C8, C9 |
| `in_place`: Write a function right where it is used | Later | Queued calls and events take one. | documented | `script/xnvse-scheduling` C1 |
| `clean_up`: Forget texts and lists that nobody uses | First | Those inside a function go when it ends; others stay in the save until the mod is gone. | documented | `script/xnvse-strings-1` C8, C9 |

### scripting.extender_events: Events and timers for mods

- **First version:** handlers for the events of the game, filters, and calls after some seconds.
- **Later:** events that mods define, order between handlers.
- **Needs:** scripting.extended_language, scripting.when_scripts_run.
- **How to test it without game files:** a made-up world raises each event once; tests read which handler ran, with which values, and that none is left after loading.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `handlers`: Call a mod's function when something happens | First | Many functions for one event, in the order of a priority. | documented | `script/xnvse-events-1` C1, C7, C8 |
| `filters`: Call it only for certain things | First | Filters by argument, also with lists; a filter that is not valid counts as none. | documented | `script/xnvse-events-1` C9, C10, C11, C12, C13, C15 |
| `own_events`: Let mods send events to each other | Later | A mod can raise an event with values; a handler may take fewer. | documented | `script/xnvse-events-1` C6 |
| `later_calls`: Call a function after some seconds or for a while | First | Seconds follow game speed, and a number says whether menus count. | documented | `script/xnvse-scheduling` C5, C6, C7, C8, C9 |
| `after_loading`: Forget timers and some handlers when a save is loaded | First | Handlers of the first kind stay until the program ends, those of the second kind and all timers go. | documented | `script/xnvse-events-1` C2, C3; `script/xnvse-scheduling` C2 |
| `start_files`: Run text files of script when a game starts, loads or saves | First | The start of a file name says when; a file has a size limit. | documented | `script/jip-script-runner` C1, C2, C4 |
| `wait_inside`: Pause a block for a while | Later | One waiting block for each script. | documented | `script/jip-scripts-and-events` C8, C9 |
| `switch_off`: Switch off a script or one of its blocks | Later | Values stay readable. | documented | `script/jip-scripts-and-events` C1, C2, C3 |

### scripting.extender_families: The extenders that mods ask for

- **First version:** answer that the documented extenders are there, with a version, and keep their data in the save.
- **Later:** the long tail of small plugins.
- **Needs:** the function table (#21), which counts every function; saves.playing.
- **How to test it without game files:** for every family a list of names and versions from its documentation; tests ask as a mod asks, and count what is missing in the function table.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `say_present`: Tell a mod which extender and version it runs on | First | The extender answers with its version, and each plugin by its name with a number, or -1 when it is not there. | documented | wiki, GetNVSEVersion; `knvse/text-keys` C16; [ADR 0012](../adr/0012-extender-interfaces-are-implemented-natively.md) |
| `known_numbers`: Accept the numbers that compiled scripts hold for functions | First | Each plugin has a range of its own. | documented | `mcm/commands` C3; `knvse/text-keys` C20; `tweaks/identity-and-settings-model` C7 |
| `missing_function`: Go on when a function is missing, and say so once | First | A row that is missing answers with the empty value of its kind and a line in the run log. | documented | [code-mods](../design/code-mods.md) |
| `values_on_things`: Keep values that mods hang on things | First | Kept with the save or only for a while, private to a mod or open to all. | documented | `script/jip-auxiliary-variables` C1, C2, C3, C4, C6 |
| `extender_save`: Save what extenders keep, next to the game | First | Texts, lists and values of mods go into the engine's own save, each family with a section. | documented | `script/xnvse-strings-1` C2; [data-and-identity](../design/data-and-identity.md) |
| `animation_family`: Offer the animation functions of kNVSE | Later | Overrides and sequences by script. | documented | `knvse/animation-folders` C1; `knvse/commands-overrides-and-queries` C1 |
| `table_status`: Show which functions of each family work | First | The list comes from the function table. | documented | [PLAN](../PLAN.md) 18; [contracts](../design/contracts.md) |

## Saves

### saves.playing: Saving and loading

- **First version:** save at any time, load, quick save, autosave.
- **Later:** small files.
- **Needs:** all parts of the simulation, each with its own section.
- **How to test it without game files:** a generated world is saved and loaded; the hash of its state is the same, also over a version of the format.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `save_and_load`: Save the game and go on from it | First | The state of all parts comes back, form by form, also after the load order changed. | documented | [data-and-identity](../design/data-and-identity.md) |
| `quick`: Save and load with one key | First | Loading with no save there says nothing in the original, which is a fault. | documented | manual 2; `original-faults/engine-bugs-tweaks-menus` C27 |
| `by_itself`: Save by itself when resting, waiting and travelling | First | Three switches, on by default; the original has one such save and a mod adds more. | documented | manual 24; `tweaks/settings-saving` C1 |
| `without_stop`: Save without stopping the game | First | A copy of one tick is written on another thread. | documented | [data-and-identity](../design/data-and-identity.md) |
| `describe`: Show name, level, place, time and a picture of a save | First | The original keeps these in the head of the file. | hypothesis | Compare the list on the screen with the head read by `nvdata`. |
| `own_folder`: Keep the saves of each profile apart | First | The launch plan names the folder. | documented | [PLAN](../PLAN.md) 8.5 |
| `clean_start`: Load without anything of the game before | First | In the original, held keys, displays and vibration pass over into the loaded game, which are faults. | documented | `original-faults/engine-bugs-tweaks-menus` C23, C24, C43 |
| `small`: Keep saves small over a long game | Later | A list that nothing reads makes the original's saves up to 30 percent larger, which is a fault. | documented | `original-faults/actorcause-save-growth` C2, C3, C4 |

### saves.safe: Saves that survive

- **First version:** never lose the old save, and say what is wrong.
- **Later:** loading without a damaged part, a clean-up of things that mods left.
- **Needs:** saves.playing.
- **How to test it without game files:** files cut at every place and with changed bytes; the old file is still whole and the message names the section.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `whole_or_nothing`: Keep the old save when writing the new one fails | First | The file is written anew and then renamed. | documented | [data-and-identity](../design/data-and-identity.md) |
| `say_failure`: Tell the player when a save could not be written | First | The original says nothing. | documented | `original-faults/engine-bugs-tweaks-gameplay` C47 |
| `missing_plugins`: Load a save although a plugin is gone, and bring its things back later | First | Its forms sleep in the save and are named on the screen. | documented | decision D30; [data-and-identity](../design/data-and-identity.md) |
| `damaged_part`: Load without a damaged part when that is safe | Later | Only for parts that can start empty, and never for quests; the damaged bytes stay. | documented | decision P7; [data-and-identity](../design/data-and-identity.md) |
| `old_versions`: Load saves of every version since 1.0 | Later | Each step from one version to the next is a function of its own. | documented | [data-and-identity](../design/data-and-identity.md) |
| `clean_up`: Remove for good what missing mods left | Later | A command names what is still in use. | documented | decision D30; [code-mods](../design/code-mods.md) |

### saves.import: Saves of the original game

- **First version:** show what is inside an original save.
- **Later:** play on from it.
- **Needs:** the reader of original saves in `nvdata`.
- **How to test it without game files:** generated saves in the documented form; a real one stays on the player's machine and is only read there.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `inspect`: Show what an original save holds | First | Original saves are read on an explicit wish only. | documented | [PLAN](../PLAN.md) 8.8 |
| `import`: Go on in the engine from an original save | Later | The reader fills the same stores as a save of the engine; the file is never changed. | documented | [data-and-identity](../design/data-and-identity.md) |
|  |  | Enough of the format is documented for quests, inventory and place. | hypothesis | List the parts of a save for which no public page exists. |
| `report`: Say what could not be taken over | Later | Lists that the original never reads can be left out. | documented | `original-faults/actorcause-save-growth` C2, C3; [PLAN](../PLAN.md) 8.8 |

## Input

### input.actions: Actions and keys

- **First version:** play with keyboard and mouse, change every key.
- **Later:** mods that add actions, two keys for one action.
- **Needs:** the bridge from actions to commands.
- **How to test it without game files:** tests send raw key events and read actions, and send actions and read commands; no window is needed.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `keyboard_and_mouse`: Play with keyboard and mouse | First | The original has 28 controls with fixed numbers that scripts use. | documented | manual 2; `script/xnvse-input` C1, C5, C6 |
| `change_keys`: Change the key of every control | First | Taking a used key swaps the two in the original; some keys cannot be bound, which is a fault. | documented | `tweaks/settings-input` C28; `original-faults/engine-bugs-tweaks-menus` C25; `tweaks/hotkeys-and-default-features` C1 |
| `contexts`: Let one key mean different things in play, menus, text and console | First | Four contexts; an action belongs to one. | documented | [engine-side](../design/engine-side.md) |
|  |  | In the original some keys act on the game under an open console, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C34 |
| `hold_and_press`: Tell a press from holding a key | First | Reload also puts the weapon away and the key of the device is also a light. | documented | `tweaks/settings-combat-3` C30; manual 2; `tweaks/settings-input` C19 |
| `mouse_feel`: Set the speed and direction of the mouse | First | The manual names a sensitivity for each axis and a switch for up and down; the page of a mod says the menu holds one value and adds the other. | documented | manual 24; `tweaks/settings-input` C26, C29 |
|  |  | Which of the two is right. | hypothesis | Open the page for controls in the settings. |
|  |  | The mouse of the original is not smoothed. | hypothesis | Move the mouse by a known distance at three frame rates. |
| `window_focus`: Act only when the window is in front | First | The wheel acts on the game behind another window, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C44; `tweaks/settings-input` C20 |
| `mod_actions`: Let a mod add an action with a key | Later | The manifest declares it; when the key is taken it starts without one. | documented | [engine-side](../design/engine-side.md) |
| `scripts_press`: Let scripts ask for keys, press them and block them | Later | Keys and mouse share one list of numbers. A replay gives the same answer. | documented | `script/xnvse-input` C1, C5, C8, C9; [engine-side](../design/engine-side.md) |

### input.controller: Controllers

- **First version:** play the whole game with a controller.
- **Later:** vibration, layouts, gyro.
- **Needs:** input.actions, ui_menus.access.
- **How to test it without game files:** tests send sticks and buttons as numbers and read actions.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `play`: Play with a controller | First | The game has a set of buttons for it, with the direction pad for weapons. | documented | `tweaks/settings-input` C10, C11, C21, C24 |
| `switch`: Change between controller and keys at any time | First | With a controller in the socket the original ignores some keys. | documented | `tweaks/settings-input` C16, C24; `original-faults/engine-bugs-tweaks-menus` C26 |
| `sticks`: Set the dead zone and the curve of the sticks | First | A mod sets both, also for the triggers. | documented | `tweaks/settings-input` C8, C27, C31 |
| `right_symbols`: Show the symbols of the controller in hand | First | The original shows one kind of symbol only. | hypothesis | Connect two kinds of controller. |
| `vibration`: Feel hits and explosions | Later | Vibration goes on after loading a save, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C43 |
| `aim_help`: Help aiming with a controller | Later | Settings hold angles and a distance for helping the aim. | documented | wiki, Settings |
|  |  | It works with a controller only. | hypothesis | Aim just beside a target with both devices. |

## Modding interface

### modding.data_mods: Mods made of data

- **First version:** plugins, archives and loose files as the launch plan orders them.
- **Later:** nothing new: more of the data that mods change.
- **Needs:** load order, records and archives in `nvdata`.
- **How to test it without game files:** generated plugins that change one made-up record; tests ask the engine which version it plays with.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `play_with_plugins`: Play with the plugins of the profile in their order | First | The plan holds the order, and the engine never sorts. | documented | [PLAN](../PLAN.md) 8.6 |
| `many_plugins`: Play with more plugins than the original allows | First | The original stops at 255 plugins, and at fewer because of open files. | documented | `original-faults/file-handle-limit` C1, C2, C4, C5; [ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md) |
| `last_wins`: Let the last plugin win for each record | First | The last plugin's conditions of a topic or a quest win as a whole; they are not joined. | documented | `original-faults/engine-bugs-open` C7; [PLAN](../PLAN.md) 8.6 |
| `missing_master`: Say which file a plugin misses | First | A mod warns with names while the game loads. | documented | `tweaks/hotkeys-and-default-features` C28 |
|  |  | The original alone stops without a message. | hypothesis | Start it with a generated plugin that names a missing file. |
| `total_conversion`: Play Tale of Two Wastelands | Later | At run time it is data: other record shapes and another starting world. | documented | [PLAN](../PLAN.md) 8.8 |
| `reload_data`: See a changed file without a restart | Later | Textures, menus and sounds can be read again; records cannot. | hypothesis | Change one file of each kind in a running engine. |

### modding.code_mods: Code mods

- **First version:** a mod reads the state, gets events and sends commands, with permissions and limits.
- **Later:** hooks, own functions, several versions of an interface.
- **Needs:** the host for code mods, the simulation's commands and events.
- **How to test it without game files:** one suite runs the same made-up mod in both runtimes over a fake game, and a fake runtime that fails at each entry.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `read_state`: Let a mod read the state of the game | First | A call that reads is answered in the call. | documented | [code-mods](../design/code-mods.md); decision D23 |
| `send_commands`: Let a mod change the game by commands | First | A change applies in the next tick, and a ticket says what became of it. | documented | [code-mods](../design/code-mods.md); decision D23 |
| `get_events`: Tell a mod what happened | First | In deliveries with a limit; it learns when some are missing. | documented | [code-mods](../design/code-mods.md) |
| `permissions`: Ask the player what a mod may do | First | Fine rights shown as a few plain groups; an update that asks for more waits for a yes. | documented | decision D24 |
| `limits`: Stop a mod that takes too long | First | Steps, memory, commands and calls have limits that do not depend on time. A failure costs one call; many disable the mod. | documented | decision D26; [code-mods](../design/code-mods.md) |
| `keep_data`: Keep the data of a mod in the save | First | One store by mod, with a version; the mod's own memory is cleared every tick. | documented | decisions D10, D28, P1 |
| `mod_menus`: Let a mod show menus made of ready parts | Later | The engine draws them, also for a controller. | documented | decision D39 |
| `hooks`: Let a mod change a number while a rule is worked out | Later | Such a function only reads and returns a value. | documented | decision D9; [code-mods](../design/code-mods.md) |
| `functions_for_scripts`: Offer functions to scripts and other mods | Later | The mod's rows join the function table; what they change waits for the next tick. | documented | decisions D10, D32; [code-mods](../design/code-mods.md) |
| `make_forms`: Make new items, effects, perks and messages while playing | Later | A fixed list of kinds that grows. | documented | decision D34 |
| `old_mods`: Keep running mods made for the version before | Later | The current and the previous major version of each capability. | documented | decision D25 |

### modding.sdk: Making a code mod

- **First version:** a template, a build and a test run without the game.
- **Later:** checks for changes that break old mods.
- **Needs:** modding.code_mods.
- **How to test it without game files:** the examples of the kit are built and run in CI.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `template`: Start a mod from a template | First | The kit has the interface, wrappers and an example, under GPL-3.0. | documented | [ADR 0013](../adr/0013-the-code-mod-sdk-is-gpl-3.md); [PLAN](../PLAN.md) 8.8 |
| `typed_calls`: Call functions of the game with names and kinds | First | The wrappers are made from the function table. | documented | decision D29 |
| `test_without_game`: Test a mod without the game | First | The host runs headless. | documented | [PLAN](../PLAN.md) 8.8 |
| `trace`: See each call, its cost and its refusals | Later | Calls, failures and dropped lines go to the run log. | documented | [code-mods](../design/code-mods.md); [logging](../design/logging.md) |
| `clear_memory_check`: Find a mod that relies on its memory | Later | A mode clears it before each call. | documented | [code-mods](../design/code-mods.md) |

### modding.settings_of_mods: Settings of mods

- **First version:** the settings pages that mods register, and changed settings of the game.
- **Later:** one place for all of them, also in Raul.
- **Needs:** ui_menus.menu_files, scripting.extender_families.
- **How to test it without game files:** a made-up page with one option of each kind; tests press them and read the values that the script sees, and the file on disk.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `mod_pages`: Show the settings pages of mods in the pause menu | First | A mod adds itself to a list at each start and answers six signals while its page shows. | documented | `mcm/menu-protocol` C4, C5, C8, C16, C28; `mcm/option-traits` C1, C6, C8 |
| `option_kinds`: Offer switches, lists, sliders, keys and texts | First | Eleven kinds of option, one or two columns, up to ten pages below. | documented | `mcm/option-traits` C3, C8; `mcm/menu-protocol` C32 |
| `mod_files`: Keep the settings of mods in their files | First | Files in one folder; a missing key reads as 0, and numbers have four digits after the point. | documented | `mcm/ini-storage` C4, C6, C7, C8 |
| `game_settings`: Change settings of the game from the launch plan | First | Overrides come with the plan and never touch the player's files. | documented | [PLAN](../PLAN.md) 8.5 |
| `tweak_file`: Read the settings file of a well-known tweak collection | Later | The engine offers its fixes and choices as own settings; the file fills itself with defaults. | documented | [PLAN](../PLAN.md) 18; `tweaks/identity-and-settings-model` C8, C9 |
| `faults_as_choice`: Choose whether a known fault stays | Later | Fixes of the original's faults become settings of the engine. | documented | [PLAN](../PLAN.md) 18 |

### modding.dll_host: Plugins that are programs

- **First version:** load a plugin of the script extender in a process of its own, and say whether it works.
- **Later:** plugins that draw or read files, more functions of Windows.
- **Needs:** scripting.extender_families; ADR 0050.
- **How to test it without game files:** plugins built from own source for the test; one that hangs, one that crashes, one that asks for what is missing.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `verdict`: Say for each plugin whether it runs, runs in part or not | First | A plugin that changes the original program cannot work and is found out. | documented | [ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md); [PLAN](../PLAN.md) 18 |
| `functions_from_plugin`: Use the functions that a plugin adds | First | Its functions join the function table. | documented | [ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md) |
| `apart`: Keep the game running when a plugin crashes | First | It runs in a process of its own; after a deadline its functions answer that the host is gone. | documented | [code-mods](../design/code-mods.md); [ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md) |
| `only_named`: Run a plugin only when the profile names it | First | Files found in mod folders are reported and not loaded. | documented | [PLAN](../PLAN.md) 8.6 |
| `plugin_saves`: Keep the data of a plugin in the save | Later | Rebuilt interfaces keep names, numbers and saved data. | documented | [PLAN](../PLAN.md) decision 65 |

## Co-op

### coop.sessions: Playing together

- **First version:** host a game, join it with a code, leave, up to four players.
- **Later:** joining a game that is under way, taking over after the host is gone.
- **Needs:** saves.playing, coop.in_step.
- **How to test it without game files:** a host and its peers run in one test over a link in memory that delays, loses and mixes messages.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `host_and_join`: Host a game and let friends join | First | Four players at first; six when a measured session stays in the budget. | documented | decision P10; [co-op](../design/co-op.md) |
| `same_game`: Refuse a player whose game differs, and say in what | First | Protocol, plan and gameplay mods must match; the first differences are named. | documented | [co-op](../design/co-op.md); [PLAN](../PLAN.md) 8.5 |
| `agree_first`: Show what the mods of the host may do before joining | First | Joining means agreeing. | documented | decision P2 |
| `join_running`: Join while the others play on | Later | From a copy of one tick and the commands since then. | documented | decision D37; [co-op](../design/co-op.md) |
| `leave`: Leave and find the own character again | First | It stays in the save of the session and is out of the world until the player is back. | documented | [co-op](../design/co-op.md) |
| `host_gone`: Save and host again when the host is gone | Later | The session ends; every peer can save the last tick that the host confirmed. | documented | decision D36 |
| `slow_player`: Drop a player who falls too far behind, and let them come back | First | After a set time, by a command at the start of a tick. | documented | [co-op](../design/co-op.md) |

### coop.in_step: The same world for everyone

- **First version:** one order of commands for all, a comparison of the state, and own steps without a wait.
- **Later:** repair of single parts.
- **Needs:** the simulation, which gives the same result for the same commands on each system.
- **How to test it without game files:** thousands of ticks over a bad link end with equal hashes; a value changed by hand on one peer is found and repaired.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `one_order`: Give all players the same commands in the same tick | First | Everyone simulates; the host orders and checks. | documented | decision D27 |
| `compare`: Notice when a player's world differs | First | By a hash for each part of the state. | documented | [co-op](../design/co-op.md) |
| `repair`: Repair a part that differs without a stop for the others | Later | After the second comparison that differs. | documented | decision P8 |
| `smooth_self`: Move without waiting for the host | First | Only the own steps, the handling of a weapon and opening things are shown early; hits, kills and loot never. | documented | [co-op](../design/co-op.md) |
| `smooth_others`: See the others move smoothly | First | A message for the display only, which never enters the simulation. | documented | [co-op](../design/co-op.md) |
| `refused_action`: Take back an action that the host refused | First | The display goes back within a short time. | documented | [co-op](../design/co-op.md) |
| `own_view`: Let each player look through an own camera and own menus | First | Menus do not stop the time. | documented | [co-op](../design/co-op.md) |
|  |  | What aimed shots do in a session, because they stop the time. | open | Not decided; see the open questions |

### coop.sharing: What is shared and what is not

- **First version:** one world and one story, own things for each player.
- **Later:** messages about who has what.
- **Needs:** gameplay.inventory, gameplay.levels, actors_ai.companions.
- **How to test it without game files:** two players in a made-up world: each deed is done by one, and a table says what both have afterwards.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `one_world`: Share world, time, weather, doors and containers | First | What one takes is gone for all. | documented | decision D38 |
| `own_things`: Give each player own items, level, skills and perks | First | Also place, health, effects, marks on the map and number keys. | documented | decision D38 |
| `shared_companions`: Share companions, led by who took them along | First | Orders come from the one who recruited them. | documented | decision D38 |
| `shared_standing`: Share how groups think of the players | First | One standing for the group. | documented | decision D38; [co-op](../design/co-op.md) |
| `quest_items`: Keep quest items for the group | First | They lie in one store that every inventory shows, so nobody can leave with the only key. | documented | decision P14 |
| `skip_time`: Skip time only when everyone agrees | First | Everyone who was there at the question must say yes; no answer in time is a no. | documented | [co-op](../design/co-op.md) |
| `one_down`: Go on when one player dies | First | What happens to a player who dies while the others go on. | open | Not decided; see the open questions |

### coop.quests: Quests together

- **First version:** every player can move a quest on, and everyone gets the reward.
- **Later:** quests that were written for one person.
- **Needs:** gameplay.quests, the way back from an event to its command.
- **How to test it without game files:** a made-up quest with a cost and a reward and two or three players; tests read stage, money and items of each after every step.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `done_together`: Let every player finish objectives | First | A stage is reached once, for all, and changes the world once. | documented | decision P9 |
| `everyone_rewarded`: Give the full reward to everyone in the world | First | Experience, money and items; an item that exists once goes once to each. Who joins later gets nothing afterwards. | documented | decision P9 |
| `one_pays`: Let the one who acted pay and take the harm | First | Conditions ask the same player, so nobody can choose what they cannot pay. | documented | decision P9 |
| `nobody_acted`: Work it out for each player when nobody acted | First | For timers and for players who have left; stage, reward and the world still come once. | documented | decision P17 |
| `late_effects`: Remember who set a trap or gave a poison | First | What acts later keeps the player who caused it, also in a save. | documented | [co-op](../design/co-op.md) |
| `quest_item_once`: Give and take a quest item once | First | This goes before the rules on rewards and costs. | documented | decision P14; [co-op](../design/co-op.md) |

### coop.conversations: Talking together

- **First version:** one player leads, the others watch.
- **Later:** votes.
- **Needs:** gameplay.dialogue, coop.in_step.
- **How to test it without game files:** three players and a made-up talk; tests check that only the leader's choice reaches the simulation and that votes change no hash.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `one_leads`: Let the one who starts a talk lead it | First | The leader chooses and is the one who acted for what follows. | documented | decision P9 |
| `watch`: Watch a talk, and stop watching | First | Everyone who watches sees who leads. | documented | decisions P9, P17; [co-op](../design/co-op.md) |
| `vote`: Vote for an answer | Later | For answers that are open to the leader; the leader sees the votes and decides alone. | documented | decision P17 |
| `started_by_script`: Find a leader for a talk that a script starts | First | The one who acted, else the first player who answers. | documented | decision P17 |
| `leader_leaves`: End a talk without a choice when the leader leaves or dies | First | What was done stays, and the talk can be started again. | documented | decision P17 |
| `play_on`: Let the others play on during a talk | First | Watching is a matter of the display, and menus do not stop the time. | documented | [co-op](../design/co-op.md) |

### coop.connection: Finding each other

- **First version:** a code, a direct way, and a relay when that fails.
- **Later:** a way through a store's network, reports of a bad line.
- **Needs:** PLAN 8.8 for transport, relay and lobby.
- **How to test it without game files:** a transport in memory with bad lines for the tests; the real one runs between two processes on one machine.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `code`: Join by a short code | First | A small server gives codes and keeps nothing on disk. | documented | [PLAN](../PLAN.md) 8.8 |
| `direct`: Connect directly through home routers | First | With a way through address translation. | documented | [PLAN](../PLAN.md) 8.8 |
| `relay`: Use an encrypted relay when no direct way works | First | About 15 to 20 KB per second for each player. | documented | [PLAN](../PLAN.md) 8.8 |
| `own_servers`: Run the relay and the code server oneself | Later | Neither needs a database or a disk. | documented | [PLAN](../PLAN.md) 8.8 |
| `line_quality`: Show delay and loss for each player | Later | A peer without the next batch waits and says so. | documented | [co-op](../design/co-op.md) |
| `store_network`: Connect through the network of a game store | Later | Possible as a second transport. | documented | [PLAN](../PLAN.md) 8.8 |

### coop.mods: Mods with several players

- **First version:** the same gameplay mods for everybody, own display mods.
- **Later:** a host that switches display mods off, programs as plugins.
- **Needs:** modding.code_mods, coop.sessions.
- **How to test it without game files:** a session with a gameplay mod that differs is refused by name; one with a display mod that differs goes on with equal hashes.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `same_mods`: Ask for the same gameplay mods in the same order | First | Their programs and limits must match too. | documented | decision D31; [code-mods](../design/code-mods.md) |
| `display_mods`: Allow own mods that only show things | First | A mod that only reads and shows, without a hook. | documented | decision D31 |
| `host_events`: Let only the host's copy of a mod act on events | First | Its commands reach everyone in one batch. | documented | [code-mods](../design/code-mods.md) |
| `off_for_all`: Disable a failing mod for everyone at one tick | First | The host decides and says from which tick. | documented | [code-mods](../design/code-mods.md) |
| `forbid_display`: Let the host switch display mods off | Later | Because one that only reads can show too much. | documented | [code-mods](../design/code-mods.md) |
| `no_program_plugins`: Name the plugins that prevent a session | First | Profiles with plugins that are programs are refused for now. | documented | decision D33 |

## Tools

### tools.console: The console

- **First version:** open it, type a command, pick a thing.
- **Later:** history, filters, output to a file.
- **Needs:** scripting.write_scripts, input.actions.
- **How to test it without game files:** commands go in as text and the answers are read; the same commands run in a test without a screen.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `run_command`: Run a command of the script language | First | Some functions work only in the console. | documented | [PLAN](../PLAN.md) 8.8; `script/language-expressions-and-calls` C21 |
| `pick_thing`: Click a thing and use it in a command | First | In the original this fails with a menu open, which is a fault. | documented | `original-faults/engine-bugs-tweaks-menus` C32 |
| `developer_commands`: Fly, pass walls, be safe, travel and give items | First | Known commands with odd limits, such as a number that must be given. | documented | `original-faults/engine-bugs-tweaks-menus` C33; `tweaks/settings-console` C6, C12 |
| `history`: Find commands typed before | Later | A mod keeps the last 200 between sessions. | documented | `tweaks/settings-console` C4, C5 |
| `search_forms`: Search a thing by its name | Later | A command of an extender lists forms by name and kind. | documented | `script/jip-utility` C12 |
| `output_file`: Write the output to a file | Later | By a command, or always. | documented | `tweaks/settings-console` C15; `script/xnvse-debugging` C9 |
| `mod_messages`: Show errors with the mod they come from | First | A mod names the source in front of each line; the engine's log has a source for each line. | documented | `tweaks/settings-console` C9, C14; [logging](../design/logging.md) |
| `not_in_session`: Keep commands that change the game from peers | First | Who may use such commands in a session. | open | Not decided; see the open questions |

### tools.test_control: Driving the engine from a test

- **First version:** connect, step, press, read, replay.
- **Later:** routes and pictures.
- **Needs:** PLAN 14.4; ADR 0031.
- **How to test it without game files:** the engine runs without a window over a made-up world, driven by the same messages.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `connect`: Let a test drive a running engine | First | Over a local socket with a token for one run; release builds do not have it. | documented | [PLAN](../PLAN.md) 14.4; [ADR 0031](../adr/0031-own-test-control-channel.md) |
| `step`: Step the game tick by tick | First | With a clock that the test holds. | documented | [PLAN](../PLAN.md) 14.4 |
| `press`: Send actions as a player would | First | A closed list of messages, without free code. | documented | [PLAN](../PLAN.md) 14.4 |
| `read_state`: Read the state and the counters | First | By parts of the state. | documented | [PLAN](../PLAN.md) 14.4 |
| `picture`: Take a picture of one frame | Later | For comparison; pictures of game data stay on the machine. | documented | [PLAN](../PLAN.md) 14.4; [LEGAL.md](../../LEGAL.md) |
| `walk_route`: Walk a set route and report errors | Later | Scenarios are files, and the nightly check of mods uses them. | documented | [PLAN](../PLAN.md) 14.4; [PLAN](../PLAN.md) 18 |
| `replay`: Play recorded commands again and compare | First | The same commands give the same hashes. | documented | [co-op](../design/co-op.md); [engine-extension](../design/engine-extension.md) |

### tools.inspect: Looking into a running game

- **First version:** what is this thing, where does it come from, and how long does a frame take.
- **Later:** why it did that, stepping through scripts, drawn helpers.
- **Needs:** the mirror and the event log.
- **How to test it without game files:** a made-up world with two plugins; tests ask about one thing and compare the answer.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `about_thing`: Show what a thing is and which plugin won | First | A mod shows more about the picked thing, such as its cell and its model. | documented | `tweaks/settings-console` C8 |
| `why`: Show which command and event led to a change | Later | Events keep their cause, which co-op needs too. | documented | [co-op](../design/co-op.md); [engine-extension](../design/engine-extension.md) |
| `frame_time`: Show where the time of a frame goes | First | Scripts, tasks of characters, physics and drawing are enough groups to find a stall. | hypothesis | Record a stall in a crowded place and see whether one group explains it. |
| `script_trace`: Follow one script line by line | Later | Mods print values and switch it on for one mod. | documented | `script/xnvse-debugging` C2, C4, C5 |
| `draw_helpers`: Draw walkable ground, sight lines and sounds | Later | These three answer most reports about characters that stand still. | hypothesis | Sort the first fifty such reports by what explained them. |

### tools.observe_original: Measuring the original game

- **First version:** a list of values and pictures for one scenario, kept private.
- **Later:** comparison with the engine by a score.
- **Needs:** docs/research-method.md, rung 3.
- **How to test it without game files:** generated recordings in the same form; the original game itself runs only on the owner's machine.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `record`: Record what the original does in a scenario | First | Observation of the running game answers what no page does. | documented | [research-method.md](../research-method.md) |
| `compare`: Compare a recording with the engine | Later | The lab replays a scenario and reports differences. | documented | [PLAN](../PLAN.md) 14.4; [research-method.md](../research-method.md) |
| `keep_private`: Keep recordings on the machine | First | Nothing derived from the game enters the repository. | documented | [LEGAL.md](../../LEGAL.md) |

### tools.editor: Changing the world

- **First version:** nothing yet: it comes after everything else on this page.
- **Later:** place things, change records, save a plugin.
- **Needs:** writing of plugins in `nvdata`.
- **How to test it without game files:** generated plugins: change, save, read back, compare.

| Feature | When | What is known, or decided | Tag | Source, or the observation that settles it |
| --- | --- | --- | --- | --- |
| `place_things`: Place, move and remove things in the world | Later | An editor is planned for later, based on another project's. | documented | [PLAN](../PLAN.md) 8.8 |
| `edit_records`: Change the values of a record | Later | The editor that is planned for later covers records too. | documented | [PLAN](../PLAN.md) 8.8 |
| `save_plugin`: Save the changes as a plugin | Later | A plugin written by it loads in the original and in its editor. | hypothesis | Load one made from generated records. |
| `try_out`: Try a change in the running game | Later | Whether the editor works inside the running engine or beside it. | open | Not decided; see the open questions |

## Open questions

For the owner; none of them blocks a first version of another set:

- What aimed shots do in a session, because they stop the time. (`coop.in_step.own_view`)
- What happens to a player who dies while the others go on. (`coop.sharing.one_down`)
- Who may use such commands in a session. (`tools.console.not_in_session`)
- Whether the editor works inside the running engine or beside it. (`tools.editor.try_out`)
- Whether two players can share one screen. Both projects named in PLAN 8.8 can do it, and nothing is
  decided here.
- Whether the direct line between two players is encrypted, as the relay is.

For research:

- Which version of its format the films have, and whether the listed open decoders read it.
- Which letter table each language version of the game uses.
- How the original mixes the layers of its music sets.

## Pages of the GECK wiki

| Page | Address | Last edit | Saved |
| --- | --- | --- | --- |
| Creating Radio Stations | <https://geckwiki.com/index.php?title=Creating_Radio_Stations> | 22 September 2024, at 08:06. | 2026-11-21 |
| GetFontFile | <https://geckwiki.com/index.php?title=GetFontFile> | 16 May 2021, at 23:18. | 2026-11-21 |
| GetNVSEVersion | <https://geckwiki.com/index.php?title=GetNVSEVersion> | 10 December 2025, at 08:57. | 2026-11-21 |
| MenuMode | <https://geckwiki.com/index.php?title=MenuMode> | 9 January 2024, at 16:28. | 2026-11-21 |
| Object scripts | <https://geckwiki.com/index.php?title=Object_scripts> | 26 July 2022, at 12:49. | 2026-11-21 |
| OnLoad | <https://geckwiki.com/index.php?title=OnLoad> | 4 August 2024, at 07:18. | 2026-11-21 |
| OnTrigger | <https://geckwiki.com/index.php?title=OnTrigger> | 30 March 2023, at 18:39. | 2026-11-21 |
| Settings | <https://geckwiki.com/index.php?title=Settings> | 9 January 2024, at 17:00. | 2026-11-21 |
| Tutorial: Understanding XML | <https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML> | 12 June 2025, at 11:54. | 2026-11-21 |
| User Defined Function | <https://geckwiki.com/index.php?title=User_Defined_Function> | 22 September 2024, at 09:28. | 2026-11-21 |
