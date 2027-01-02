---
topic: language-script-types-and-blocks
system: script
status: draft
---

# The script language: script types, blocks and when a script runs

## Scope

The kinds of script of Fallout 3 and New Vegas, what each can be attached to, the blocks a script is made of, and how often each kind runs, as the pages of the editor's wiki state it. Variables are in [language-variables-and-values](language-variables-and-values.md); expressions, flow control and calls are in [language-expressions-and-calls](language-expressions-and-calls.md). What each single block type reacts to is left to the specs of the events. The compiled form is in [bytecode](bytecode.md).

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 |
| GECK Wiki, Object scripts | https://geckwiki.com/index.php?title=Object_scripts&oldid=31969 | 2026-11-21 |
| GECK Wiki, Quest scripts | https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536 | 2026-11-21 |
| GECK Wiki, Reference scripts | https://geckwiki.com/index.php?title=Reference_scripts&oldid=20612 | 2026-11-21 |
| GECK Wiki, Non-reference scripts | https://geckwiki.com/index.php?title=Non-reference_scripts&oldid=5324 | 2026-11-21 |
| GECK Wiki, Edit Scripts | https://geckwiki.com/index.php?title=Edit_Scripts&oldid=16881 | 2026-11-21 |
| GECK Wiki, Running an OnLoad block on a disabled item | https://geckwiki.com/index.php?title=Running_an_OnLoad_block_on_a_disabled_item&oldid=6113 | 2026-11-21 |

## Claims

**Kinds of script**

### C1

- claim: A script has one of three types: object, quest or effect (the editor's list calls the third magic effect). The type decides which forms the script can be attached to. Result scripts, short fragments that belong to a quest stage, a dialogue line or a few other objects, stand outside the three types.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Edit_Scripts&oldid=16881 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script of type quest that the editor lets be attached to a weapon.

### C2

- claim: Every script except a result script begins with a declaration of its own name: the keyword ScriptName, or its alias scn, followed by the editor id of the script.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script of type object without this first line that the editor compiles and saves.

### C3

- claim: Scripts fall into two classes by whether they run on a reference. Reference scripts are the scripts attached to objects and the result scripts of dialogue. Non-reference scripts are the quest scripts and the result scripts of quest stages.
- tag: documented
- source: https://geckwiki.com/index.php?title=Reference_scripts&oldid=20612
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Non-reference_scripts&oldid=5324 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A result script of a quest stage in which a reference function called without a reference acts on some reference in the original game.

**Blocks**

### C4

- claim: Apart from the name and the variable declarations, the code of a script other than a result script sits in blocks that open with Begin and close with End. Begin is followed by a block type, which is one of a fixed list of conditions, and for some block types by a parameter that narrows it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A statement that calls a function, written outside every block in an object script, that the editor compiles and the game runs.

### C5

- claim: In every frame in which a script runs, its blocks are looked at one after another from the top of the script to the bottom; the body of a block runs in that frame when the condition of its block type holds, and is left out for that frame when it does not.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with two blocks of the same type that both write one variable, in which the value written by the upper block is the one that remains after a frame.

### C6

- claim: The block types fall into three groups. For effect scripts: ScriptEffectStart, ScriptEffectUpdate, ScriptEffectFinish. General: GameMode, MenuMode. Tied to a reference: OnActivate, OnActorEquip, OnActorUnequip, OnAdd, OnCombatEnd, OnDeath, OnDestructionStageChange, OnDrop, OnEquip, OnHit, OnHitWith, OnLoad, OnMagicEffectHit, OnMurder, OnPackageChange, OnPackageDone, OnPackageStart, OnRelease, OnSell, OnStartCombat, OnTrigger, OnTriggerEnter, OnTriggerLeave, OnUnequip, SayToDone.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A block type of the unextended game that the editor compiles and that is in none of the three groups.

### C7

- claim: Most block types tied to a reference work only on some kinds of form: OnDeath only on actors, that is non-player characters and creatures, and OnAdd only on forms that can be carried, such as weapons.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnDeath block in a script attached to a door that runs in the original game.

**Object scripts**

### C8

- claim: An object script is attached to a form that can have references, such as an actor or an activator, or to a form that can be carried. It does nothing until it is attached. It is a reference script, may use the block types tied to a reference, and has more block types open to it than a quest or an effect script.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An object script that is attached to nothing and whose GameMode block changes a global in the original game.

### C9

- claim: The GameMode and MenuMode blocks of an object script run once every frame, and this interval cannot be changed. One page limits this to the frames in which the scripted object is loaded, or its container when the object is in an inventory.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A counter raised by one in the GameMode block of an object script on a loaded reference that, over 600 frames with no menu open, rises by a number other than 600.

### C10

- claim: Every reference of a scripted form runs its own copy of the script with its own values of the variables; a change in one does not show in another.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two references of one scripted form in the original game of which one sets a variable and the other then reads the new value from its own copy.

### C11

- claim: A variable of an object script is read and written from another script as the reference, a period and the variable name. That works only when the reference is marked persistent.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that compiles in the editor while it names a variable on a reference that is not persistent.

### C12

- claim: An object script also runs on a reference that is disabled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A counter in the GameMode block of an object script on a disabled, loaded reference that stays unchanged while the game runs.

### C13

- claim: An OnLoad block does not run on a disabled reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Running_an_OnLoad_block_on_a_disabled_item&oldid=6113
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An OnLoad block on an initially disabled reference that writes a global when its cell loads in the original game.

### C14

- claim: A user-defined function, a feature of the script extender, has to be saved with the script type object to work.
- tag: documented
- source: https://geckwiki.com/index.php?title=Object_scripts&oldid=31969
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A user-defined function saved as a quest script that is called and returns its value under xNVSE.

**Quest scripts**

### C15

- claim: A script can be attached to a quest only when its type is quest. A quest script is a non-reference script and cannot use the block types tied to a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest script with an OnActivate block that the editor compiles.

### C16

- claim: A quest script runs only while its quest is running. A quest is started and stopped with StartQuest and StopQuest; setting one of its stages with SetStage or showing one of its objectives with SetObjectiveDisplayed starts it as well. Running is a different thing from being completed: a completed quest keeps running until it is stopped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stopped quest in the original game whose script changes a global after a stage of it was set from the console.

### C17

- claim: A quest script does not run every frame but once per its processing delay, a time in seconds set on the quest form and changeable in play with SetQuestDelay. The default is one run every 5 seconds, and a delay of 0 means the default. A very small delay, for which the pages give 0.01 and 0.001, makes the script run in effect every frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest with delay 0 whose script, counting its runs over 60 seconds of play in the original game, counts far more or far fewer than 12.

### C18

- claim: A variable of a quest script is read and written from elsewhere as the quest's editor id, a period and the variable name. That stays possible while the quest is stopped: the script is not processed then, but the variables exist and keep their values.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest variable in the original game that reads as 0 after the quest was stopped although it held 5 before.

**Effect scripts**

### C19

- claim: An effect script is attached to a base effect, which in turn is used by object effects, actor effects and ingestibles. It is a reference script, but the reference it runs on is the target of the effect, not the form that carries the script. Its variables cannot be reached from another script. It may use three block types only: ScriptEffectStart, ScriptEffectUpdate and ScriptEffectFinish.
- tag: documented
- source: https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An effect script with a GameMode block that the editor compiles and the game runs.

**The editor and the compiler**

### C20

- claim: Saving a script in the editor compiles it first, and a script that does not compile is not saved.
- tag: documented
- source: https://geckwiki.com/index.php?title=Edit_Scripts&oldid=16881
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script with a syntax error that is found in the plugin after the editor reported the error on save.

### C21

- claim: The editor's command to recompile everything compiles again every script of the loaded plugin and of all its masters, the scripts of the base master included, and stores all of them in the plugin being edited, so that the plugin then conflicts with every mod that changes one of those scripts on purpose.
- tag: documented
- source: https://geckwiki.com/index.php?title=Edit_Scripts&oldid=16881
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A plugin saved after that command which holds no script record of its masters.

## Open questions

- In which order do the scripts of different objects, quests and effects run within one frame? No page of this group says. For objects the request is [script-order-in-a-frame](../observations/script-order-in-a-frame.md).
- What does the parameter that its page gives OnCombatEnd do? No script of the games gives one, and the compiled form has no place for it ([script-block-codes](../observations/script-block-codes.md), which has the numbers of the block types too).
- One page says an object script runs every frame in which its object or the container is loaded, another that object scripts run even on disabled references. Whether a disabled reference in a cell that is not loaded runs its script is not settled by either, nor by the page of DisableAlt, which says the same as the second. Both are kept. The request is [script-disabled-reference-unloaded-cell](../observations/script-disabled-reference-unloaded-cell.md).
- When exactly does the first run of a quest script fall after the quest starts, and is the delay counted in game time or in real time? The request is [quest-script-delay](../observations/quest-script-delay.md).
- Which block types may a quest script use: only GameMode and MenuMode? The pages say what it cannot use.
- Does a block with a parameter run when the parameter does not match, and how many parameters can a block type take? The page shows one case with one parameter.
- What happens when two blocks of the same type stand in one script: do both run in the frame? The request is [script-order-in-a-frame](../observations/script-order-in-a-frame.md).
