---
topic: menu-protocol
system: mcm
status: draft
---

# How a mod registers a menu with the Mod Configuration Menu and talks to it

## Scope

The contract between MCM and the menu script of a mod, as the author's guide gives it: the presence check, registration in a form list, the tile that holds the menu, the signal traits a menu script polls and answers, sub-menus and several menus per mod. The traits of single options, lists and scales are in option-traits.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| MCM Guide v6, the modder's guide shipped as a file | https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000 | 2026-12-14 |
| Nexus, The Mod Configuration Menu, description | https://www.nexusmods.com/newvegas/mods/42507 | 2026-12-14 |

## Claims

**Presence and registration**

### C1

- claim: A mod that offers an MCM page does not name MCM as a master file. It works without MCM; its page is only shown when MCM is installed and active.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod written to the guide refuses to load when MCM is absent.

### C2

- claim: A menu script tests for MCM by asking whether a plugin with the file name "The Mod Configuration Menu.esp" is loaded, and does nothing else when the answer is no.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin file of the mod has another name, so the documented check never succeeds.

### C3

- claim: MCM's plugin holds a form list whose local form id is 2790 in decimal (0xAE6). A mod finds it at run time from MCM's load-order index and that number, with the commands GetModIndex and BuildRef.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The form with that local id in MCM's plugin is not a form list, or registering in it does not add an entry to the menu.

### C4

- claim: A mod registers by adding one item of its own to that form list. The item is a Misc Item whose name is the text shown for the mod in MCM's list of mods.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item added to the list does not appear in the list of mods, or appears under a text other than the item's name.

### C5

- claim: Registration is done once per start of the game, in a GameMode block guarded by GetGameRestarted, and so has to be repeated after every start: the list entry is not expected to persist.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A registration made in one session is still present after the game is restarted without the script running again.

### C6

- claim: The name of the item does not decide where the mod stands in the list of mods.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Renaming the item changes the mod's position in the list.

### C7

- claim: The menu script is a quest script on a quest that starts enabled, with a script processing delay between 0.01 and 0.1 seconds, so that it answers the menu's signals quickly.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu script on a quest with the default delay answers the menu just as quickly in the original.

### C8

- claim: MCM adds one entry to the pause menu. Choosing it opens a window with the list of registered mods; choosing a mod shows that mod's options in the same window.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The pause menu holds no entry of MCM, or a mod's options open in a window of their own.

**The tile and its children**

### C9

- claim: The menu script runs its menu logic in a MenuMode block for menu type 1013, the start and pause menu.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block for menu type 1013 does not run while MCM's window is open.

### C10

- claim: The whole of MCM is one tile named MCM under the tile StartMenu, so every trait path starts with StartMenu/MCM.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A trait read at StartMenu/MCM/_ActiveMod returns nothing while the menu is open.

### C11

- claim: The tile is brought into the start menu by an include line for the file MCM.xml in the folder MCM, placed in the start menu's XML (menus/options/start_menu.xml) or in the prefab file includes_StartMenu.xml. Only one such line may exist; MCM warns the player when it finds more.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu works with two include lines and gives no warning.

### C12

- claim: The children of the MCM tile that a menu script addresses have these positions and names: 1 is MCM_Options, 2 is MCM_Scale, 3 is MCM_List, 5 is MCM_ModList, 8 is MCM_Title and 9 is MCM_Info.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The path StartMenu/MCM/*:3 does not reach the same tile as StartMenu/MCM/MCM_List, or likewise for one of the other five.

### C13

- claim: A child may be addressed by position, written as an asterisk, a colon and the number, or by its name; both forms reach the same tile. The positional form needs version 1.0 beta 9 or later of the script extender.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same trait read through the positional form and through the name form gives different values.

### C14

- claim: Trait and tile names in a path are matched without regard to case, but otherwise have to be spelled exactly, and a leading underscore is part of the name.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path whose letters differ in case from the XML fails where the exact spelling works.

### C15

- claim: The script compiler does not check these path strings. A wrong path is not an error; the call simply has no effect.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A SetUIFloat call with a misspelled path stops the script or reports an error to the player.

**The signals**

### C16

- claim: The trait _ActiveMod on the MCM tile holds the load-order index of the mod whose page is showing. A menu script acts only while it equals its own plugin's index.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a mod's page open, _ActiveMod differs from what GetModIndex returns for that mod's plugin.

### C17

- claim: The trait _ActiveOption holds the number of the option the player is working on, counted from 1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the player picks option 4, _ActiveOption holds another number.

### C18

- claim: The trait _Value holds the value of the active option: MCM puts the player's new input there, and the script puts there the current or default value when it opens a list or a scale.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the player confirms a new value for a toggle, _Value does not hold the new state.

### C19

- claim: MCM sets _Reset to a non-zero value whenever a page has to be drawn again. The script answers by setting _Reset to 0 and writing every option's traits again.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A page shows correct options although the script never writes them after _Reset is raised.

### C20

- claim: A script that does not put _Reset back to 0 makes the menu hang on that action. The same holds for the other signals below.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The menu stays responsive when a script leaves _Reset at 1.

### C21

- claim: MCM sets _Default to a non-zero value when the player presses the button that restores all options of the page. The script answers by setting _Default to 0, restoring its own variables, and setting _Reset to 1 so the page is drawn again.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Pressing the button raises no _Default signal.

### C22

- claim: MCM sets _NewValue to a non-zero value when the player has given new input for the active option. The script answers by setting _NewValue to 0, copying _Value into its own variable for the option named by _ActiveOption, and setting _Reset to 1.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a change by the player, _NewValue stays 0.

### C23

- claim: For options with two or three values (types 8 and 9) the new input is in _Value1, _Value2 and _Value3 instead of _Value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a change to a type 8 option, _Value1 and _Value2 do not hold the new numbers.

### C24

- claim: MCM sets _ShowList to 1 when the player picks a list option. The script answers by setting _ShowList to 2 and filling the list's traits. The value 2 tells MCM that the list is ready to show.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list opens although the script leaves _ShowList at 1.

### C25

- claim: MCM sets _ShowScale to 1 when the player picks an option that is edited with a scale. The script answers by setting _ShowScale to 2 and filling the scale's traits.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The scale opens although the script leaves _ShowScale at 1.

### C26

- claim: MCM sets _DefaultScale to a non-zero value when the player presses the default button inside the scale window. The script answers by setting _DefaultScale to 0, setting _ShowScale to 2, and writing the option's default into _Value, or into _Value1 to _Value3 for a multi-value option.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Pressing the default button of the scale raises no _DefaultScale signal.

### C27

- claim: The default written to the scale is only shown. It becomes the option's value only if the player confirms, which then raises _NewValue; the player may still cancel.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the default button and a cancel, _NewValue is raised.

### C28

- claim: The guide's script tests the six signals in one chain in this order, at most one per run of the block: _Reset, _Default, _NewValue, _ShowList, _ShowScale, _DefaultScale.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: MCM raises two of these signals at once and expects both answered in the same frame.

### C29

- claim: The trait _optionID on the MCM_Options child holds the number of the option under the pointer. It is 0 when no option is under it, and also when that option's _enable is 0 or 2.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Hovering an option whose _enable is 2 gives a non-zero _optionID.

### C30

- claim: The MCM_Info child is the help text panel. A script shows it by setting its trait visible to 1 and its trait string to the text, and hides it by setting visible to 0. The script does this each time _optionID changes.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written to the string trait of child 9 does not show in the help panel.

### C31

- claim: The trait _dUI on the MCM tile lets a script find out whether the DarNified UI fonts are in use, which matters when it picks a font by number.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: No trait of that name exists on the tile.

**Sub-menus and several menus**

### C32

- claim: A mod may have up to 10 sub-menus. Each is switched on by setting the trait _enable to 1 on the tile SubMenu followed by its number under MCM_ModList, and named by the trait string of that tile's child text.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An eleventh sub-menu works, or enabling SubMenu1 shows no entry under the mod.

### C33

- claim: The heading shown above the options for a sub-menu is the trait string of the tile SubTitle followed by its number under MCM_Title.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Text written there does not show as the page heading.

### C34

- claim: The guide gives the heading path in two forms, one with the trait directly on the SubTitle tile and one with a child named text in between. Its full scripts use the first.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Only the form with the child named text changes the heading in the original.

### C35

- claim: The trait _ActiveSubMenu on the MCM tile holds the sub-menu that is showing: 0 for the mod's main page, otherwise the sub-menu's number. A script writes it once to choose the page shown first when the mod is picked.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With sub-menu 2 showing, _ActiveSubMenu holds another number.

### C36

- claim: The guide's script sets its sub-menus up when it finds that the _enable trait of SubMenu1 is 0, which is the state MCM gives the tiles when a mod is picked.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The _enable trait of SubMenu1 is already 1 when a mod with sub-menus is picked for the first time.

### C37

- claim: The guide advises against the positional path form for SubMenu tiles: they are to be addressed by name.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A SubMenu tile addressed by its name under MCM_ModList cannot be reached.

### C38

- claim: A mod may register several items in the form list. Each becomes its own entry in the list of mods, the entries stand next to each other, and each may have its own sub-menus.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two items of one mod give one entry, or entries that other mods' entries stand between.

### C39

- claim: The order of several entries of one mod follows the Value field of their items: an item with a higher value comes later.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Swapping the two items' values does not swap the entries.

### C40

- claim: The trait _ActiveMenu on the MCM tile holds which of the mod's entries is showing, counted from 1 in that order.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the third entry of a mod showing, _ActiveMenu is not 3.

**Compatibility notes**

### C41

- claim: The documented registration and the _ActiveMod comparison both pass a load-order index through script numbers. This engine has no limit of 255 plugins and its form ids are 64 bits wide (ADR 0049), so the index a script gets from GetModIndex, gives to BuildRef and compares with _ActiveMod can be larger than 255 and all three must agree on the same wide value.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/42507?tab=files&file_id=105000
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod at load-order place 300 registers and compares by the guide's pattern and its page does not open.

## Open questions

- Whether the form list is emptied by MCM at every start or simply not saved. The guide only shows that mods register again after each start.
- What MCM does when the active mod's script answers no signal at all (a mod that registered and then stopped running).
- The positions 4, 6 and 7 among the children of the MCM tile. The guide names only six of the children.
- How a rebuild that is not a plugin file answers IsModLoaded, GetModIndex and BuildRef for "The Mod Configuration Menu.esp". The player's own copy of the mod's plugin and XML can simply be loaded; then only the nine commands are rebuilt.
