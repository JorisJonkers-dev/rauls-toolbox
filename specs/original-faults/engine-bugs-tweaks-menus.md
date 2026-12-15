---
topic: engine-bugs-tweaks-menus
system: original-faults
status: draft
---

# Menu and input faults of the original game that lStewieAl's Tweaks fixes

## Scope

Claims about the original program only: faults in menus, the HUD, the console and input that the GECK Wiki's engine bug list gives as fixed by lStewieAl's Tweaks, with the menu and input changes it lists as enhancements where they describe what the original does. The engine must not share the faults.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |

## Claims

**Inventory, barter and containers**

### C1

- claim: In the original game, the currency item appears only in the complete list of a container and in no category, and cannot be seen in the Pip-Boy inventory.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The currency item is listed under a category tab.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, repair items could be duplicated in the Pip-Boy repair menu by opening and closing it rapidly.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Rapid open and close leaves the item count unchanged.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, the mouse does not work properly in a barter or container menu opened from a terminal.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Clicking an item in such a menu selects it.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: In the original game, the display of damage resistance becomes invisible after the player has looked at an armour that has both resistance and threshold.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The resistance value shows for the next armour viewed.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: In the original game, the condition arrows of the HUD ignore the HUD's visibility flags when the weapon changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With the HUD hidden, changing weapon shows no arrows.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: In the original game, shift with the arrow keys sometimes fails to switch between the two item lists of barter and container menus.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Every such key press switches the list.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: In the original game, the selection in the inventory disappears when the arrow keys or the movement keys are used.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The highlight follows the keys.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: In the original game, closing the Pip-Boy straight from the weapon mod menu unequips the weapon if it was equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The weapon is still equipped after the Pip-Boy closes.
- engine: do not reproduce: the fixed behaviour is the target

### C9

- claim: In the original game, the repair menu shows modified weapons without the plus mark behind the name.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A modified weapon is marked in the repair list.
- engine: do not reproduce: the fixed behaviour is the target

**Crafting and recipes**

### C10

- claim: In the original game, recipes for armour show the icon of their message instead of their inventory icon.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The recipe shows the item's inventory icon.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: In the original game, component counts in the recipe menu can become negative.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: No count below 0 is ever shown.
- engine: do not reproduce: the fixed behaviour is the target

### C12

- claim: In the original game, the recipe menu keeps the category of its last use when it opens again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The menu opens on its first category.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: In the original game, the crafting menu's condition bar uses the wrong condition value.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The bar matches the item's condition.
- engine: do not reproduce: the fixed behaviour is the target

**Level-up, perks and statistics menus**

### C14

- claim: In the original game, the perk menu hides a perk's third requirement, and prints stray separators for perks that have only a level requirement.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A perk with three requirements shows all three.
- engine: do not reproduce: the fixed behaviour is the target

### C15

- claim: In the original game, gaining attribute points while all attributes are at their maximum locks the game in the menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The menu can be closed.
- engine: do not reproduce: the fixed behaviour is the target

### C16

- claim: In the original game, the level-up menu locks up when the point limit is reached while the game setting iSkillPointsTagSkillMult is in use.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The menu can be confirmed.
- engine: do not reproduce: the fixed behaviour is the target

### C17

- claim: In the original game, the health shown for the lock pick when the lock menu opens is wrong.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The first value shown equals the pick's real health.
- engine: do not reproduce: the fixed behaviour is the target

### C18

- claim: In the original game, the selected entry in the note, quest and level-up or trait menus disappears when the arrow keys are used, and clicking a quest after using them loses the scroll position.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The highlight and the scroll position stay.
- engine: do not reproduce: the fixed behaviour is the target

**Start menu, saves and settings**

### C19

- claim: In the original game, the list of saves disappears when a deletion is confirmed with Enter or Space.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The list is still there after the confirmation.
- engine: do not reproduce: the fixed behaviour is the target

### C20

- claim: In the original game, at most 1000 saves are handled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A folder with 1001 saves lists all of them.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: In the original game, changed settings are lost when the start menu is closed without pressing its back button, and Pip-Boy scroll positions are lost when that menu is closed without a click.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A setting changed and left by Escape is still changed.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: In the original game, experience, quest and message displays are hidden after the start menu closes, and the experience bar disappears when menus close. The plugin lists the second fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Pending messages show after the pause menu closes.
- engine: do not reproduce: the fixed behaviour is the target

### C23

- claim: In the original game, objective, quest, crippled-limb and experience indicators of the old session stay on screen when a save is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: No indicator from before the load is visible after it.
- engine: do not reproduce: the fixed behaviour is the target

### C24

- claim: In the original game, keyboard and mouse input held while a save loads carries over into the loaded game, and the ammunition count and type on the HUD are reset.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A key held during loading has no effect after it.
- engine: do not reproduce: the fixed behaviour is the target

### C25

- claim: In the original game, the key 2 cannot be bound to an action in the controls menu, and Escape during binding does not clear a binding.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The key 2 can be bound.
- engine: do not reproduce: the fixed behaviour is the target

### C26

- claim: In the original game, Escape and the print-screen key do not work while a controller is connected.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Escape opens the pause menu with a controller plugged in.
- engine: do not reproduce: the fixed behaviour is the target

### C27

- claim: In the original game, loading with no save present by the quick-load key gives no message.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A message says that no save exists.
- engine: do not reproduce: the fixed behaviour is the target

### C28

- claim: In the original game, the pop-up for missing content when loading a save does not say which plugins are missing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The pop-up names them.
- engine: do not reproduce: the fixed behaviour is the target

### C29

- claim: In the original game, save pictures show in the save and load menu only for the entry under the mouse.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The picture of the selected entry shows without the mouse.
- engine: do not reproduce: the fixed behaviour is the target

**Console**

### C30

- claim: In the original game, the console becomes invisible after returning to the main menu, and cannot be shown on loading screens or in V.A.T.S.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The console can be opened and read after a return to the main menu.
- engine: do not reproduce: the fixed behaviour is the target

### C31

- claim: In the original game, the console can be opened before settings have finished loading. The plugin lists the block as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The console key does nothing until start-up is complete.
- engine: unknown: needs observation

### C32

- claim: In the original game, picking a reference by id in the console prints a doubled line, and references cannot be picked while a menu is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: One line is printed per pick.
- engine: do not reproduce: the fixed behaviour is the target

### C33

- claim: In the original game, the console commands AddItem and RemoveItem need a count, and the cell-travel command does not take a form id.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: AddItem with no count adds one item.
- engine: unknown: needs observation

### C34

- claim: In the original game, the Pip-Boy hotkeys F1 to F3 act while the console is open, and the shift key can get stuck in menus and in the console.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: F1 with the console open types nothing and opens nothing.
- engine: do not reproduce: the fixed behaviour is the target

**Input and movement rules**

### C35

- claim: In the original game, the game setting fForegroundMouseMult is ignored when fForegroundMouseBase is 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With base 0 and multiplier 2 the mouse moves twice as fast as with multiplier 1.
- engine: do not reproduce: the fixed behaviour is the target

### C36

- claim: In the original game, the key names usable in menu XML do not cover the number keys, F1 to F12, caps lock, tab and alt. The plugin adds names of the form _PCBUTTON_1, _PCBUTTON_F10, _PCBUTTON_CAPS and _PCBUTTON_TAB.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu XML that names _PCBUTTON_F10 reacts to F10 in the original.
- engine: unknown: needs observation

### C37

- claim: In the original game, the mouse takes priority in menus after the arrow keys were used, and likewise in V.A.T.S. when a body part is chosen by keys or wheel.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: After an arrow key the highlight stays where the key put it although the mouse rests elsewhere.
- engine: do not reproduce: the fixed behaviour is the target

### C38

- claim: In the original game, alt and F4 do not close the game during a loading screen.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The window closes.
- engine: do not reproduce: the fixed behaviour is the target

### C39

- claim: In the original game, the grid-size setting uGridsToLoad cannot be below 5, items cannot be dropped in mid-air, a weapon needs at least one round to fire even in god mode, and flying out of bounds with collision off resets the player's position.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: uGridsToLoad at 3 loads a 3 by 3 grid.
- engine: unknown: needs observation

### C40

- claim: In the original game, books and one implant item cannot be put on a hotkey, and the active quest cannot be unset by clicking it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A book can be assigned to a hotkey.
- engine: unknown: needs observation

### C41

- claim: In the original game, a companion using a weapon that recharges still says it is out of ammunition.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: No such line plays for a recharging weapon.
- engine: do not reproduce: the fixed behaviour is the target

### C42

- claim: In the original game, text after a skill tag in dialogue has one space too many.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: One space follows the tag.
- engine: do not reproduce: the fixed behaviour is the target

**Other**

### C43

- claim: In the original game, controller vibration that is running when a save is loaded is not stopped, and the memory use of the process grows a little with each vibration.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Loading a save during a rumble stops the motors.
- engine: do not reproduce: the fixed behaviour is the target

### C44

- claim: In the original game, the scroll wheel acts on the game while another window has focus. The plugin lists this fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Scrolling in another window changes nothing in the game.
- engine: do not reproduce: the fixed behaviour is the target

### C45

- claim: In the original game, GetVATSValue and StopMagicShaderVisuals print to the console when scripts call them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A script call of either leaves the console text unchanged.
- engine: do not reproduce: the fixed behaviour is the target

## Open questions

- The list's enhancements mix real faults with changes of taste. Only those that say what the original does are kept here; the rest belongs to the Tweaks settings specs.
- Several entries are paired in one claim where the list gives them in one line. A test should take them one at a time.
