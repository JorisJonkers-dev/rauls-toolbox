---
topic: xnvse-events-2
system: script
status: draft
---

# xNVSE event handlers: the event names of the extender and the key and control events

## Scope

Each event name the extender's event-handling page lists, with the arguments a handler receives and what the page says about when it runs; the four key and control events that the JIP LN plugin adds to the same registration function, and its four setter functions for the same events. Registration, filters and priorities are in xnvse-events-1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, NVSE Event Handling | https://geckwiki.com/index.php?title=NVSE_Event_Handling | 2026-11-21 |
| GECK Wiki, OnKeyDown | https://geckwiki.com/index.php?title=OnKeyDown | 2026-11-21 |
| GECK Wiki, OnKeyUp | https://geckwiki.com/index.php?title=OnKeyUp | 2026-11-21 |
| GECK Wiki, OnControlDown | https://geckwiki.com/index.php?title=OnControlDown | 2026-11-21 |
| GECK Wiki, OnControlUp | https://geckwiki.com/index.php?title=OnControlUp | 2026-11-21 |
| GECK Wiki, SetOnKeyDownEventHandler | https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler | 2026-11-21 |
| GECK Wiki, SetOnKeyUpEventHandler | https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler | 2026-11-21 |
| GECK Wiki, SetOnControlDownEventHandler | https://geckwiki.com/index.php?title=SetOnControlDownEventHandler | 2026-11-21 |
| GECK Wiki, SetOnControlUpEventHandler | https://geckwiki.com/index.php?title=SetOnControlUpEventHandler | 2026-11-21 |

## Claims

**Events that mirror block types**

### C1

- claim: `OnActivate`: first argument the activated reference, second the reference that activates it. The handler runs before the script block of the same name and does not stop the normal activation, unlike such a block. It also runs when the activation is going to be refused, as with a door that cannot be used.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler for OnActivate prevents the object's normal activation.

### C2

- claim: `OnActorEquip`, also registered as `OnEquip`: first the actor reference that equips, second the base form of the item. It runs before the item counts as equipped and right after the item that held the same slots was taken off.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the handler the new item already counts as equipped.

### C3

- claim: `OnActorUnequip`, also registered as `OnUnequip`: first the actor reference, second the base form of the item taken off. It does not run when equipped ammunition is dropped.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Dropping equipped ammunition calls the handler.

### C4

- claim: `OnAdd`: first the item as a reference in the world, second the container reference it goes to. It runs only for items picked up from the world.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Buying an item from a vendor calls an OnAdd handler.

### C5

- claim: `OnDrop`: first the reference that drops, second the dropped item as a reference in the world. Unlike the block type it does not run when an item is moved between containers in the inventory menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Moving an item to a container in the container menu calls the handler.

### C6

- claim: `OnOpen`, `OnClose`, `OnLoad` and `OnReset` pass the affected reference; the table shows it in both argument places.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The second argument of OnReset differs from the first.

### C7

- claim: `OnHit`: first the target, any reference; second the attacker. The attacker is an actor, or a projectile reference when the target is not an actor and the weapon is neither melee nor unarmed. The handler runs before damage is applied, unlike the block type.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside an OnHit handler the target's health already shows the damage of that hit.

### C8

- claim: `OnHitWith`: first the target, any reference; second the weapon's base form. It also runs before damage is applied.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The second argument is a weapon reference.

### C9

- claim: `OnMagicEffectHit`: first the target, second the base effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The second argument is the spell or item that carries the effect.

### C10

- claim: `OnDeath`: first the actor killed, second the killer. `OnMurder`: first the actor murdered, second the murderer.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: OnDeath passes the killer first.

### C11

- claim: `OnStartCombat`: first the target, second the actor that starts combat. It does not fire again when a save is loaded in which combat was already going on. `OnCombatEnd`: first the target, second the actor that ends combat.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Loading a save made in combat calls OnStartCombat handlers.

### C12

- claim: `OnPackageStart`, `OnPackageChange` and `OnPackageDone`: first the actor, second the package.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The package comes first.

### C13

- claim: `OnTrigger`, `OnTriggerEnter` and `OnTriggerLeave`: first the trigger reference, second the reference that acts on it.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The acting reference comes first.

### C14

- claim: `OnSell`: first the base form of the item sold, second the seller, which is the player or a vendor reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The first argument is an inventory reference.

### C15

- claim: In the original extender the `OnSell` event never fired before version 6.2.8 of xNVSE. That is a fault of the original extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnSell handler is called on version 6.2.7.

### C16

- claim: `SayToDone`: first the speaker, second the dialogue info record.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The first argument is the listener.

**Events with one argument in the second place**

### C17

- claim: `OnApplyIMOD` and `OnRemoveIMOD` pass an image space modifier; the table places it in the second column and leaves the first empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler of OnApplyIMOD receives an actor.

### C18

- claim: `OnLockBroken`, `OnLockpickSuccess` and `OnLockpickBroken` pass the object reference with the lock, again in the second column.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: OnLockpickSuccess passes the player.

### C19

- claim: `OnTerminalHacked` and `OnTerminalHackFailed` pass the terminal reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: OnTerminalHacked passes a base form.

### C20

- claim: `OnRepair` passes the repaired item as an inventory reference, then the repairer as third argument and the kind of repair as fourth: 0 an ordinary repair, 1 a repair by a vendor.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The fourth argument is 1 for a repair the player does in the inventory.

### C21

- claim: `OnDisable` and `OnEnable` pass the reference that was disabled or enabled.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: OnDisable passes a base form.

**Events of the game session**

### C22

- claim: `LoadGame` passes the save's file name as a string. It runs when most of the save is already loaded: the player's cell is already the one from the save. It runs one extra time for the warning shown when a save lacks plugins. It does not run when the console command that moves to a cell is used from the main menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside a LoadGame handler the player's cell is still the one from before the load.

### C23

- claim: `PostLoadGame` passes a switch that tells whether the load succeeded. It does not run for a new game, nor for a cell move from the main menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Starting a new game calls PostLoadGame handlers.

### C24

- claim: `SaveGame` passes the save's file name as a string.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: SaveGame passes no argument.

### C25

- claim: `NewGame` passes nothing and does not run for a cell move from the main menu. `ExitGame`, `ExitToMainMenu` and `QQQ` are listed with no arguments.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: NewGame passes a file name.

### C26

- claim: `DeleteGame` passes a save file name and the length of that name. `RenameGame` passes the original full name and its length, `RenameNewGame` the new full name and its length.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: DeleteGame passes one argument.

### C27

- claim: `DeleteGameName`, `RenameGameName` and `RenameNewGameName` pass the relative file name (for the two rename events the original and the new one) and its length.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: DeleteGameName passes the full path.

### C28

- claim: `RuntimeScriptError` passes the error message as a string and an integer whose meaning the page does not give.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: RuntimeScriptError passes a script form.

### C29

- claim: The page advises, for an event that fires just before its change is visible, to delay the reaction by a few frames with the extender's main-loop callback.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Every event fires after its change is visible to script functions.

**Key and control events**

### C30

- claim: The event names `OnKeyDown` and `OnKeyUp`, followed by a colon and a DirectX scan code, are registered with `SetEventHandler` and call the handler when that key goes down or comes up. The handler receives the key code as an integer. They come from the JIP LN plugin, which took them over from the Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnKeyDown
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnKeyUp (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for the key-down name with code 38 is called for another key.

### C31

- claim: The event names `OnControlDown` and `OnControlUp`, followed by a colon and a control code, call the handler when that game control is pressed or released and pass the control code as an integer. Same origin.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnControlDown
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnControlUp (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives a scan code instead of the control code.

### C32

- claim: The control-down event fires even when the control was blocked by script.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnControlDown
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A control blocked with DisableControl does not fire the event.

### C33

- claim: `SetOnKeyDownEventHandler` (JIP LN) takes a handler script, a switch (1 to set, 0 to remove) and keyID (integer). The handler is called with the key code when that key is pressed.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for the event name as described is not called when the event happens in the original with the extender, or receives other arguments than described.

### C34

- claim: The key-down handler is called even when the key was blocked with the extender's key-blocking function.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnKeyDownEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key blocked with DisableKey does not call the handler.

### C35

- claim: `SetOnKeyUpEventHandler` (JIP LN) takes the same three arguments; the handler is called with the key code when the key is released.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnKeyUpEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for the event name as described is not called when the event happens in the original with the extender, or receives other arguments than described.

### C36

- claim: `SetOnControlDownEventHandler` (JIP LN) takes a handler script, a switch (1 to set, 0 to remove) and controlID (integer); the handler is called with the control code when the control is pressed.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnControlDownEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for the event name as described is not called when the event happens in the original with the extender, or receives other arguments than described.

### C37

- claim: `SetOnControlUpEventHandler` (JIP LN) takes the same three arguments; the handler is called with the control code when the control is released.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnControlUpEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for the event name as described is not called when the event happens in the original with the extender, or receives other arguments than described.

## Open questions

- Whether the events with an empty first column really leave the first argument empty and pass their value second, or pass it first. The table is the only source.
- Which of the two filters each block-type event accepts as a reference, a base form or both. The registration page tells authors to test it per event.
- The meaning of the integer of RuntimeScriptError, and when QQQ fires as opposed to ExitGame.
- Whether the key events fire in menu mode and for faked presses.
- The plugin events of JIP LN, JohnnyGuitar and ShowOff that use the same registration function are not listed here; they belong to those plugins' own files.
