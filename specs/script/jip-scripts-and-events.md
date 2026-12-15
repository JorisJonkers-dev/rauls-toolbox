---
topic: jip-scripts-and-events
system: script
status: draft
---

# JIP LN NVSE script functions: scripts, added variables, waiting, source run at run time and event handlers

## Scope

The functions of the JIP LN plugin that switch scripts and their event blocks off and on, add variables to scripts, make a block wait, compile and run script text, and the plugin's event handlers outside the interface. Menu event handlers are in jip-ui-2; the extender's event model is in xnvse-events-1.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetScriptDisabled | https://geckwiki.com/index.php?title=SetScriptDisabled | 2026-11-21 |
| GECK Wiki, GetScriptDisabled | https://geckwiki.com/index.php?title=GetScriptDisabled | 2026-11-21 |
| GECK Wiki, SetScriptEventDisabled | https://geckwiki.com/index.php?title=SetScriptEventDisabled | 2026-11-21 |
| GECK Wiki, GetScriptEventDisabled | https://geckwiki.com/index.php?title=GetScriptEventDisabled | 2026-11-21 |
| GECK Wiki, FakeScriptEvent | https://geckwiki.com/index.php?title=FakeScriptEvent | 2026-11-21 |
| GECK Wiki, HasScriptBlock | https://geckwiki.com/index.php?title=HasScriptBlock | 2026-11-21 |
| GECK Wiki, AddScriptVariable | https://geckwiki.com/index.php?title=AddScriptVariable | 2026-11-21 |
| GECK Wiki, HasVariableAdded | https://geckwiki.com/index.php?title=HasVariableAdded | 2026-11-21 |
| GECK Wiki, RemoveScriptVariable | https://geckwiki.com/index.php?title=RemoveScriptVariable | 2026-11-21 |
| GECK Wiki, RemoveAllAddedVariables | https://geckwiki.com/index.php?title=RemoveAllAddedVariables | 2026-11-21 |
| GECK Wiki, ScriptWait | https://geckwiki.com/index.php?title=ScriptWait | 2026-11-21 |
| GECK Wiki, IsScriptWaiting | https://geckwiki.com/index.php?title=IsScriptWaiting | 2026-11-21 |
| GECK Wiki, StopScriptWaiting | https://geckwiki.com/index.php?title=StopScriptWaiting | 2026-11-21 |
| GECK Wiki, GetDelayElapsed | https://geckwiki.com/index.php?title=GetDelayElapsed | 2026-11-21 |
| GECK Wiki, SetDelayElapsed | https://geckwiki.com/index.php?title=SetDelayElapsed | 2026-11-21 |
| GECK Wiki, RunScriptSnippet | https://geckwiki.com/index.php?title=RunScriptSnippet | 2026-11-21 |
| GECK Wiki, RunBatchScript | https://geckwiki.com/index.php?title=RunBatchScript | 2026-11-21 |
| GECK Wiki, RegisterSRScript | https://geckwiki.com/index.php?title=RegisterSRScript | 2026-11-21 |
| GECK Wiki, SetOnQuestStageEventHandler | https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler | 2026-11-21 |
| GECK Wiki, SetOnCraftingEventHandler | https://geckwiki.com/index.php?title=SetOnCraftingEventHandler | 2026-11-21 |
| GECK Wiki, SetOnDialogTopicEventHandler | https://geckwiki.com/index.php?title=SetOnDialogTopicEventHandler | 2026-11-21 |
| GECK Wiki, SetOnFastTravelEventHandler | https://geckwiki.com/index.php?title=SetOnFastTravelEventHandler | 2026-11-21 |
| GECK Wiki, SetOnLocationDiscoverEventHandler | https://geckwiki.com/index.php?title=SetOnLocationDiscoverEventHandler | 2026-11-21 |
| GECK Wiki, SetOnNoteAddedEventHandler | https://geckwiki.com/index.php?title=SetOnNoteAddedEventHandler | 2026-11-21 |
| GECK Wiki, SetOnPCTargetChangeEventHandler | https://geckwiki.com/index.php?title=SetOnPCTargetChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetOnTriggerDownEventHandler | https://geckwiki.com/index.php?title=SetOnTriggerDownEventHandler | 2026-11-21 |
| GECK Wiki, SetOnTriggerUpEventHandler | https://geckwiki.com/index.php?title=SetOnTriggerUpEventHandler | 2026-11-21 |
| GECK Wiki, OnButtonDown | https://geckwiki.com/index.php?title=OnButtonDown | 2026-11-21 |
| GECK Wiki, OnButtonUp | https://geckwiki.com/index.php?title=OnButtonUp | 2026-11-21 |
| GECK Wiki, OnCrosshairOn | https://geckwiki.com/index.php?title=OnCrosshairOn | 2026-11-21 |
| GECK Wiki, OnCrosshairOff | https://geckwiki.com/index.php?title=OnCrosshairOff | 2026-11-21 |
| GECK Wiki, OnPlayerGrab | https://geckwiki.com/index.php?title=OnPlayerGrab | 2026-11-21 |
| GECK Wiki, OnPlayerRelease | https://geckwiki.com/index.php?title=OnPlayerRelease | 2026-11-21 |

## Claims

**Switching scripts and blocks off**

### C1

- claim: `SetScriptDisabled` takes a script form, or a form list of scripts, and disable (flag). A disabled script is not run at all, none of its blocks. Its variables stay readable and writable from other scripts. `GetScriptDisabled` takes a script and returns 1 when it was disabled this way.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScriptDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetScriptDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A game-mode block of a disabled quest script still raises a counter.

### C2

- claim: `SetScriptEventDisabled` takes a form or form list, eventNames (string) and disable (flag). It switches off, or on again, event blocks in the script of the given form. A reference as first argument limits the effect to that reference; a base form applies it to every reference of the form; a list may mix both. The string holds one or several block names separated by spaces. A disabled block does not run when its event happens.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScriptEventDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the activation block disabled on a base form, activating one reference of it still runs the block.

### C3

- claim: Disabling event blocks does not touch the extender's event handlers, which keep firing. `GetScriptEventDisabled` takes a form (reference or base form) and eventName (string) and returns 1 when that block is disabled for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetScriptEventDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetScriptEventDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An extender handler for the same event stops firing while the block is disabled.

### C4

- claim: `FakeScriptEvent` is called on a reference and takes eventName (string) and an optional filterForm. When the reference's script has a block for the named event, that block runs, though the event did not happen; the form stands in for the block's own argument where the block has one. The result is 1 on success. A block switched off with `SetScriptEventDisabled` still runs this way. The extender's event handlers are not fired. Activation cannot be faked, and blocks of quest scripts cannot be run.
- tag: documented
- source: https://geckwiki.com/index.php?title=FakeScriptEvent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the activation event runs the activation block.

### C5

- claim: `HasScriptBlock` takes eventID (integer, a block type number) and an optional form that is a script or a scripted object, and may be called on a reference. It returns 1 when the script has a block of that type. Type 13 is the function block, which makes this the way to tell that a script is a user-defined function.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasScriptBlock
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a user-defined function script the call with 13 returns 0.

**Variables added at run time**

### C6

- claim: `AddScriptVariable` takes varName (string) and an optional quest, and may be called on a reference. It adds a variable of that name to the object script of the reference, or to the quest's script, and returns 1 when it was added. The variable has no fixed type: it holds a number or a form. It is read and written with the extender's functions that reach variables by name, and it is stored with the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddScriptVariable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A variable added before a save is missing after loading that save.

### C7

- claim: `HasVariableAdded` takes varName and an optional quest and returns 1 when a variable of that name was added this way; the extender's own test for a variable by name does not see added ones. `RemoveScriptVariable` takes the same and removes one, returning 1 on success. `RemoveAllAddedVariables` takes the optional quest and removes all that the calling mod added to that script. All may be called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=HasVariableAdded
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveScriptVariable (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveAllAddedVariables (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After removal `HasVariableAdded` returns 1.

**Waiting and timing**

### C8

- claim: `ScriptWait` takes waitTime (integer) and pauses the block it stands in at that line. While it waits, that block is skipped and the rest of the script runs normally; when the time is over the block continues after the call. The unit is one run of the script: every frame for an object script, the quest's processing delay for a quest script.
- tag: documented
- source: https://geckwiki.com/index.php?title=ScriptWait
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ScriptWait 10` in an object script the next line runs in the same frame.

### C9

- claim: A script has at most one waiting block: a `ScriptWait` in another block ends the wait of the first. The function cannot be used in effect scripts, user-defined functions or result scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=ScriptWait
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two blocks of one script wait at the same time.

### C10

- claim: `IsScriptWaiting` takes an optional quest, may be called on a reference, and returns 1 when a block of that script is waiting. `StopScriptWaiting` takes the same and ends the wait.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsScriptWaiting
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=StopScriptWaiting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `StopScriptWaiting` the first function returns 1.

### C11

- claim: `GetDelayElapsed` takes a quest and returns, in seconds, the time left until the quest's script runs next. `SetDelayElapsed` takes a quest and seconds (float) and sets that remaining time once, without changing the quest's delay setting; 0 makes the script run on the next frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDelayElapsed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetDelayElapsed (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetDelayElapsed` with 0 the quest script does not run on the next frame.

**Running script text**

### C12

- claim: `RunScriptSnippet` takes delayTime (integer, frames), a format string and up to 20 values. It builds script text from the formatted string, compiles it and runs it, at once or after that many frames. The text follows the rules of result scripts: local variables and conditional statements are allowed, no blocks. Lines are separated with the format specifier for a line break. A form is written as its form id in quotation marks, not as an editor id. Called on a reference, the text runs on that reference; otherwise on the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=RunScriptSnippet
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A snippet with an editor id in place of a form id runs correctly.

### C13

- claim: `RunBatchScript` takes filePath (string, relative to the game's installation folder), reads script text from that file, compiles and runs it at once, and returns 1 when the file was read and the script compiled and ran without error. The calling script waits until it is done. The text follows the same rules as for `RunScriptSnippet`, and the calling reference is passed on in the same way.
- tag: documented
- source: https://geckwiki.com/index.php?title=RunBatchScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns 1 for a file whose text does not compile.

### C14

- claim: `RegisterSRScript` takes filePath (string) and registers a script source file with the plugin's script runner, which runs source files from a folder at fixed moments chosen by a prefix of the file name. The path is relative to the scripts folder under the extender's plugins folder in Data and must include at least one sub-folder. The function works only when called from a script-runner file of the kind that runs at game start. It returns 1 on success, and 0 when the file cannot be read, does not compile, or a file of the same name is already registered.
- tag: documented
- source: https://geckwiki.com/index.php?title=RegisterSRScript
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call from an ordinary quest script returns 1.

**Event handlers**

### C15

- claim: `SetOnQuestStageEventHandler` takes handlerScript (a user-defined function), setORremove (1 adds, 0 removes), quest, stageIdx (integer) and an optional flag skipScript, and returns 1 on success. The handler is called with the quest and the stage number when any script sets that stage of that quest. With skipScript set, the stage's own result script is not run.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnQuestStageEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With skipScript set the stage's result script still runs.

### C16

- claim: `SetOnCraftingEventHandler` takes handlerScript and setOrRemove. The handler is called with two arguments, the base form of the item and the quantity, when an item is crafted in the recipe menu.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnCraftingEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives the recipe form.

### C17

- claim: `SetOnDialogTopicEventHandler` takes handlerScript, setORremove and topicOrInfo (a dialogue topic or a single response form). The handler is called on the speaking actor, with the topic or response as its one argument, when an actor speaks it. A response has no editor id and is given by form id. Another plugin, JohnnyGuitar, from its version 5.24 on lets the handler be set without a form, for all dialogue.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnDialogTopicEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler's calling reference is the player when a character speaks.

### C18

- claim: `SetOnFastTravelEventHandler` takes handlerScript and setORremove; the handler is called with the marker reference the player travelled to, which need not be a map marker itself, since a map marker may send the player to a linked marker. `SetOnLocationDiscoverEventHandler` takes the same; its handler is called with the map marker reference of a location the player just discovered.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnFastTravelEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnLocationDiscoverEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The discovery handler runs again for a location already known.

### C19

- claim: `SetOnNoteAddedEventHandler` takes handlerScript and setORremove; the handler is called with the note form when a note is added to the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnNoteAddedEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs for an ordinary item.

### C20

- claim: `SetOnPCTargetChangeEventHandler` takes handlerScript and setORremove; the handler is called with the actor under the player's aim each time that actor changes, and with an empty value when there is none any more. The reach follows the game setting fAutoAimMaxDistance.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnPCTargetChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs every frame while the aim rests on one actor.

### C21

- claim: `SetOnTriggerDownEventHandler` and `SetOnTriggerUpEventHandler` take handlerScript, setORremove and leftOrRight (0 left, 1 right). The handler is called with that number when the controller's trigger is pressed, or released.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnTriggerDownEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetOnTriggerUpEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set for the left trigger runs for the right one.

### C22

- claim: `OnButtonDown` and `OnButtonUp` are event names for the extender's handler registration. The name is followed by a colon and a button code; the handler is called with the code when that controller button is pressed, or released. A code may be the sum of several buttons. Codes: 1 pad up, 2 pad down, 4 pad left, 8 pad right, 16 start, 32 back, 64 left stick, 128 right stick, 256 left shoulder, 512 right shoulder, 1024 guide, 4096 A, 8192 B, 16384 X, 32768 Y.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnButtonDown
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnButtonUp (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for code 4096 runs when B is pressed.

### C23

- claim: `OnCrosshairOn` and `OnCrosshairOff` are event names for the extender's handler registration. The handler is called with the reference when a new reference comes under the crosshair, or when the current one leaves it. Only references within activation distance count, as for the crosshair function. The handler can be filtered by a form or form list, or by a form type number written after a colon in the event name.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnCrosshairOn
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnCrosshairOff (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler filtered to type 24 runs for a weapon.

### C24

- claim: `OnPlayerGrab` and `OnPlayerRelease` are event names for the extender's handler registration. The handler is called with the reference when the player grabs an object with the grab control, or lets it go. It can be filtered by a form or a form list.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnPlayerGrab
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnPlayerRelease (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The grab handler runs when the player picks an item up into the inventory.

## Open questions

- Whether handlers set with the plugin's own registration functions are stored in the save or must be set after each load.
- In which order several handlers of one event run.
- The block type numbers `HasScriptBlock` accepts, apart from 13.
- The file-name prefixes of the script runner and the moments they stand for; the introduction page of the script runner is saved and not yet worked through.
- Whether `RunScriptSnippet` text may use the extender's expression syntax.
- The opcodes of these functions. The reference pages state none.
