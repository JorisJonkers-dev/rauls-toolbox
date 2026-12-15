---
topic: johnnyguitar-events
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: event handlers

## Scope

The event handlers of the JohnnyGuitar plugin: the functions that add or remove a user-defined function as handler of an event, their filters, and what each handler receives.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetJohnnyOnStartQuestEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnDyingEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnCrosshairEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnCrosshairEventHandler | 2026-11-21 |
| GECK Wiki, SetOnProcessLevelChangeEventHandler | https://geckwiki.com/index.php?title=SetOnProcessLevelChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnStopQuestEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnStopQuestEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnCompleteQuestEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnCompleteQuestEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnFailQuestEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnFailQuestEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnChallengeCompleteEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnChallengeCompleteEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnAddPerkEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnAddPerkEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnRemovePerkEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnRemovePerkEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnLimbGoneEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnLimbGoneEventHandler | 2026-11-21 |
| GECK Wiki, SetOnActorValueChangeEventHandler | https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetOnNPCActorValueChangeEventHandler | https://geckwiki.com/index.php?title=SetOnNPCActorValueChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetOnNPCResponseEventHandler | https://geckwiki.com/index.php?title=SetOnNPCResponseEventHandler | 2026-11-21 |
| GECK Wiki, SetOnReputationChangeEventHandler | https://geckwiki.com/index.php?title=SetOnReputationChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnRadioPostSoundAttachEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnRadioPostSoundAttachEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnKeyboardControllerSelectionChangeEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnKeyboardControllerSelectionChangeEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnSettingsUpdateEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnSettingsUpdateEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnSleepWaitEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnSleepWaitEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnySeenDataEventHandler | https://geckwiki.com/index.php?title=SetJohnnySeenDataEventHandler | 2026-11-21 |
| GECK Wiki, SetJohnnyOnRenderUpdateEventHandler | https://geckwiki.com/index.php?title=SetJohnnyOnRenderUpdateEventHandler | 2026-11-21 |

## Claims

**The shape shared by the handler functions**

### C1

- claim: The handler functions of this plugin share one argument order: setORremove (1 adds, 0 removes), handlerScript (a user-defined function), flag (integer), then the event's filters, which are optional. The flag comes before the script, the reverse of the JIP LN handler functions. Except where a claim below says otherwise, the flag is reserved and is to be 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call with the script first and the flag second registers the handler.

### C2

- claim: A filter that takes a form also takes a form list, and the event then fires for each form of the list. Without a filter the handler runs for every occurrence.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered with a form list never runs.

### C3

- claim: The handlers for dying, limb loss, the crosshair and processing level are dropped at every load of a save. A mod registers them again after each load, from a block that runs in normal play; registering once per game session is not enough. The other pages do not say whether their handlers survive a load.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnCrosshairEventHandler (saved 2026-11-21), https://geckwiki.com/index.php?title=SetOnProcessLevelChangeEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A dying handler set before a load still runs after it.

**Quests, challenges, perks**

### C4

- claim: `SetJohnnyOnStartQuestEventHandler` (alias `SetOnStartQuestEventHandler`) and `SetJohnnyOnStopQuestEventHandler` (alias `SetOnStopQuestEventHandler`) take the shared arguments and a quest filter. The handler is called with the quest when it starts, or stops running.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnStartQuestEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnStopQuestEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The start handler runs when the quest is stopped.

### C5

- claim: `SetJohnnyOnCompleteQuestEventHandler` (alias `SetOnCompleteQuestEventHandler`) and `SetJohnnyOnFailQuestEventHandler` (alias `SetOnFailQuestEventHandler`) take the shared arguments and a quest filter. The handler is called with the quest when it is completed, or failed.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnCompleteQuestEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnFailQuestEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The fail handler runs for a completed quest.

### C6

- claim: `SetJohnnyOnChallengeCompleteEventHandler`, alias `SetOnChallengeCompleteEventHandler`, takes the shared arguments and a challenge filter. The handler is called with the challenge. It runs after the challenge's own script and before the challenge is marked complete; a handler that needs the mark waits one frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnChallengeCompleteEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the handler the challenge already counts as completed.

### C7

- claim: `SetJohnnyOnAddPerkEventHandler`, alias `SetOnAddPerkEventHandler`, takes the shared arguments and a perk filter. The handler is called with three arguments, the perk, its rank before and its rank after, when the perk is added or its rank changes.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnAddPerkEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives the perk only.

### C8

- claim: `SetJohnnyOnRemovePerkEventHandler`, alias `SetOnRemovePerkEventHandler`, takes the shared arguments and a perk filter. The handler is called with the removed perk.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnRemovePerkEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives two ranks as well.

### C9

- claim: From version 4.0 of the plugin the two perk events fire for any actor, since JIP LN from version 56.24 lets other actors hold perks. The events cannot be filtered by actor and do not pass the actor, so a handler has to find out by other means whose perk changed.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnAddPerkEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetJohnnyOnRemovePerkEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With both plugins current, the add handler stays silent when a companion gains a perk.

**Actors**

### C10

- claim: `SetJohnnyOnDyingEventHandler`, alias `SetOnDyingEventHandler`, takes the shared arguments and an actor filter. The handler is called with the actor at the moment it is killed; the game's own death block runs later, after the dying time of the game setting fDyingTimer. The filter goes by base form: a reference given as filter stands for its base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnDyingEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A filter on one reference leaves out other references of the same base form.

### C11

- claim: `SetJohnnyOnLimbGoneEventHandler`, alias `SetOnLimbGoneEventHandler`, takes the shared arguments, an actor filter and a limb number filter. The handler is called with the actor and the limb number when the actor loses that limb. The page's table of limb numbers was not captured in this reading.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnLimbGoneEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives the limb number first.

### C12

- claim: `SetOnActorValueChangeEventHandler`, alias `SetJohnnyOnActorValueChangeEventHandler`, takes the shared arguments and an actor value code as filter. It covers the player only. The handler is called with the code, the value before and the value after. Here the flag has a meaning: with bit 0 set, the two values are passed as full floats; without it, as rounded integers.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With flag 0 the handler receives 12.5 for a value of 12.5.

### C13

- claim: `SetOnNPCActorValueChangeEventHandler`, alias `SetJohnnyOnNPCActorValueEventHandler`, is the same for other actors: it takes the shared arguments, an actor filter and an actor value code filter, and bit 0 of the flag has the same meaning. The handler is called with the code, the value before and the value after.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnNPCActorValueChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler filtered to one actor runs for another actor.

### C14

- claim: The actor value event does not fire for the carried weight value, which the game only works out when asked for it. It does not fire for a skill that rises because its governing attribute rose; a direct change of the skill does fire it. Before version 5.08 the two values passed were wrong.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnActorValueChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Raising an attribute fires the event for each skill it governs.

### C15

- claim: `SetOnProcessLevelChangeEventHandler` takes the shared arguments and two filters: an actor (reference, base form, or a list of either) and the new processing level. The handler is called with the actor reference, the old level and the new level when the game moves the actor between its levels of AI processing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnProcessLevelChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives only the new level.

**Dialogue, reputation, radio**

### C16

- claim: `SetOnNPCResponseEventHandler` takes the shared arguments and an emotion number as filter. The handler runs when a character answers the player in the dialogue menu, and is called with five arguments: the response text, the path of the voice file, the emotion number, the emotion strength and the response number. Emotion numbers: 0 neutral, 1 anger, 2 disgust, 3 fear, 4 sad, 5 happy, 6 surprise, 7 pained.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnNPCResponseEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler filtered to 1 runs for a happy response.

### C17

- claim: `SetOnReputationChangeEventHandler` takes the shared arguments and a reputation form as filter. The handler runs when that reputation changes. The page works in scripts only and does not list the handler's arguments.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnReputationChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs when another reputation changes.

### C18

- claim: `SetJohnnyOnRadioPostSoundAttachEventHandler`, alias `SetOnRadioPostSoundHandler`, takes the shared arguments without a filter. The handler runs after a sound has been attached to a radio reference; the skeleton on the page gives it two arguments, the radio reference and an integer mode whose values are not explained.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnRadioPostSoundAttachEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives no arguments.

**Interface, world and frame**

### C19

- claim: `SetJohnnyOnCrosshairEventHandler`, alias `SetOnCrosshairEventHandler`, takes the shared arguments and two filters: a form (base form, reference or list) and a form type number. The handler is called with the reference under the crosshair whenever the activation prompt is about to show for it. It runs before the prompt is built, so a change the handler makes to the object shows in the prompt. To use the type filter alone, a form that matches nothing useful is passed in the first filter's place; the page's example uses a marker form for that.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnCrosshairEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A name change made in the handler shows only on the next prompt.

### C20

- claim: `SetJohnnyOnKeyboardControllerSelectionChangeEventHandler`, alias `SetOnKBCTrlUIDeltaHandler`, takes setOrRemove, handlerScript, an optional flag (default 0) and an optional MenuID (default 0, every menu). The handler runs when the keyboard or a controller moves the selection inside a menu, which mouse-based events miss. It is called with one integer, a step whose meaning depends on the menu. It fires for moving between items of one category, not for switching category. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnKeyboardControllerSelectionChangeEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs when the mouse moves over another item.

### C21

- claim: `SetJohnnyOnSettingsUpdateEventHandler`, alias `SetOnSettingsUpdateEventHandler`, takes the shared arguments without a filter. The handler runs when the player has changed something in the settings menu and closes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnSettingsUpdateEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs when the menu is closed with nothing changed.

### C22

- claim: `SetJohnnyOnSleepWaitEventHandler`, alias `SetONSleepWEventHandler`, takes the shared arguments and an integer filter: 0 both, 1 waiting, 2 sleeping. The handler runs when the player starts to wait or sleep. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnSleepWaitEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler with filter 1 runs when the player sleeps.

### C23

- claim: `SetJohnnySeenDataEventHandler`, alias `SetSeenDataEventHandler`, takes the shared arguments and a cell filter. The handler is called with the cell when the game marks it as seen. The page warns that the event does not fire when a certain minimap mod is installed.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnySeenDataEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler receives a reference.

### C24

- claim: `SetJohnnyOnRenderUpdateEventHandler`, alias `SetOnRenderUpdateEventHandler`, takes the shared arguments without a filter. The handler runs every frame, just before the frame is drawn. The page asks that it be used only for work that must be in step with the frame, and that other per-frame work go through the main-loop callback of JIP LN.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetJohnnyOnRenderUpdateEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs after the frame is drawn.

## Open questions

- The limb numbers of the limb event, and the numbers of the processing levels.
- The arguments of the reputation handler, and the mode values of the radio handler.
- Whether the handlers not named as dropped at load survive a load.
- In which order several handlers of one event run.
- The opcodes of these functions. The reference pages state none.
