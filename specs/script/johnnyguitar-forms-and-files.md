---
topic: johnnyguitar-forms-and-files
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: debugging helpers, dialogue, race and armour models, hashes, flags, base effects, lighting and the barber menu

## Scope

Functions of the JohnnyGuitar plugin that report on the running program (archives, libraries, heap size, addresses), read the dialogue state of topic infos, give the paths and flags of races, armour and terminal entries, hash files, look up a form by editor id, describe base effects, and change interior lighting and imagespace modifiers. The sound, music and region weather functions are in the sound file of this extender.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, AsmBreak | https://geckwiki.com/index.php?title=AsmBreak | 2026-11-21 |
| GECK Wiki, RefAddr | https://geckwiki.com/index.php?title=RefAddr | 2026-11-21 |
| GECK Wiki, IsBSALoaded | https://geckwiki.com/index.php?title=IsBSALoaded | 2026-11-21 |
| GECK Wiki, IsDLLLoaded | https://geckwiki.com/index.php?title=IsDLLLoaded | 2026-11-21 |
| GECK Wiki, GetDefaultHeapSize | https://geckwiki.com/index.php?title=GetDefaultHeapSize | 2026-11-21 |
| Nexus Mods, JohnnyGuitar NVSE | https://www.nexusmods.com/newvegas/mods/66927?tab=logs | 2026-11-21 |
| GECK Wiki, GetActorValueModifierAlt | https://geckwiki.com/index.php?title=GetActorValueModifierAlt | 2026-11-21 |
| GECK Wiki, GetSaidOnce | https://geckwiki.com/index.php?title=GetSaidOnce | 2026-11-21 |
| GECK Wiki, SetSaidOnce | https://geckwiki.com/index.php?title=SetSaidOnce | 2026-11-21 |
| GECK Wiki, GetTopicInfo | https://geckwiki.com/index.php?title=GetTopicInfo | 2026-11-21 |
| GECK Wiki, IsInDialogueWithPlayer | https://geckwiki.com/index.php?title=IsInDialogueWithPlayer | 2026-11-21 |
| GECK Wiki, GetRefActivationPromptOverride | https://geckwiki.com/index.php?title=GetRefActivationPromptOverride | 2026-11-21 |
| GECK Wiki, GetRaceBodyModelPath | https://geckwiki.com/index.php?title=GetRaceBodyModelPath | 2026-11-21 |
| GECK Wiki, GetRaceHeadModelPath | https://geckwiki.com/index.php?title=GetRaceHeadModelPath | 2026-11-21 |
| GECK Wiki, GetRaceFlag | https://geckwiki.com/index.php?title=GetRaceFlag | 2026-11-21 |
| GECK Wiki, SetRaceFlag | https://geckwiki.com/index.php?title=SetRaceFlag | 2026-11-21 |
| GECK Wiki, GetFacegenModelFlag | https://geckwiki.com/index.php?title=GetFacegenModelFlag | 2026-11-21 |
| GECK Wiki, SetFacegenModelFlag | https://geckwiki.com/index.php?title=SetFacegenModelFlag | 2026-11-21 |
| GECK Wiki, SetBipedIconPathAlt | https://geckwiki.com/index.php?title=SetBipedIconPathAlt | 2026-11-21 |
| GECK Wiki, MD5File | https://geckwiki.com/index.php?title=MD5File | 2026-11-21 |
| GECK Wiki, SHA1File | https://geckwiki.com/index.php?title=SHA1File | 2026-11-21 |
| GECK Wiki, GetFormOverrideIndex | https://geckwiki.com/index.php?title=GetFormOverrideIndex | 2026-11-21 |
| GECK Wiki, EditorIDToFormID | https://geckwiki.com/index.php?title=EditorIDToFormID | 2026-11-21 |
| GECK Wiki, GetTerminalMenuItemFlags | https://geckwiki.com/index.php?title=GetTerminalMenuItemFlags | 2026-11-21 |
| GECK Wiki, SetTerminalMenuItemFlags | https://geckwiki.com/index.php?title=SetTerminalMenuItemFlags | 2026-11-21 |
| GECK Wiki, GetBaseEffectArchetype | https://geckwiki.com/index.php?title=GetBaseEffectArchetype | 2026-11-21 |
| GECK Wiki, GetBaseEffectAV | https://geckwiki.com/index.php?title=GetBaseEffectAV | 2026-11-21 |
| GECK Wiki, GetIMODAnimatable | https://geckwiki.com/index.php?title=GetIMODAnimatable | 2026-11-21 |
| GECK Wiki, SetIMODAnimatable | https://geckwiki.com/index.php?title=SetIMODAnimatable | 2026-11-21 |
| GECK Wiki, GetInteriorLightingTraitNumeric | https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric | 2026-11-21 |
| GECK Wiki, SetInteriorLightingTraitNumeric | https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric | 2026-11-21 |
| GECK Wiki, ShowBarberMenuEx | https://geckwiki.com/index.php?title=ShowBarberMenuEx | 2026-11-21 |

## Claims

**Debugging helpers**

### C1

- claim: `AsmBreak` takes nothing and triggers a breakpoint for a debugger. It works only in scripts. `RefAddr` takes a reference and returns its memory address as a float; it works only in scripts. Design note of this project, not a statement of the pages: a rebuild has no address that matches the original's, so it may return any number that is unique to the reference for the session.
- tag: documented
- source: https://geckwiki.com/index.php?title=AsmBreak
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RefAddr (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two different references return the same number in one session.

### C2

- claim: `IsBSALoaded` (added in version 5.06, by the changelog) takes bsaName, relative to the data folder, and returns 1 when that archive is loaded. `IsDLLLoaded` takes dllName and checkOutsideOfGameFolder (0 or 1, optional), and returns 1 when a library of that name is loaded into the game; the optional flag chooses between any matching library and only those that come from the game folder. `GetDefaultHeapSize` takes nothing and returns, as a float in megabytes, the initial heap size set by the extender's configuration file.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsBSALoaded
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsDLLLoaded (saved 2026-11-21), https://geckwiki.com/index.php?title=GetDefaultHeapSize (saved 2026-11-21), https://www.nexusmods.com/newvegas/mods/66927?tab=logs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsBSALoaded` returns 0 for an archive that is mounted.

**Deprecated**

### C3

- claim: `GetActorValueModifierAlt`, short form `GetAVModAlt`, is deprecated; the page says the JIP LN function of the same job has since been repaired and `GetActorValueModifier` is the one to use. Called on an actor with an actor value, it reports the combined modifier that current effects put on that value. Its optional typeFilter selects 1 for permanent modifiers only, 2 for temporary only and 3 (the default) for both. The page claims it, unlike the earlier JIP LN version, copes properly with harmful effects.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueModifierAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The alternate returns a different result from `GetActorValueModifier` of a current JIP LN version.

**Dialogue**

### C4

- claim: `GetSaidOnce` (version 5.20) takes TopicInfo and returns the value of its said-once flag. `SetSaidOnce` (version 5.20) takes TopicInfo, flagValue and saveBake and sets the flag. The page does not explain saveBake; its name suggests that it makes the change part of the save, and that reading is not confirmed by the page.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetSaidOnce
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSaidOnce (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With saveBake given as 1 the changed flag is lost on saving and loading, or with 0 it is kept.

### C5

- claim: `GetTopicInfo` takes a topic and, optionally, a quest. It returns an array with the topic infos of that topic, or with those of the quest when one is given. It works only in scripts. `IsInDialogueWithPlayer` is called on an actor and returns 1 while the actor is talking with the player; it works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTopicInfo
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsInDialogueWithPlayer (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsInDialogueWithPlayer` returns 1 for an actor that only stands near the player.

### C6

- claim: `GetRefActivationPromptOverride`, also `GetXATO` (version 4.30), is called on a reference and returns the activation prompt override set for it as a string; the page names the place in the editor where it is entered.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefActivationPromptOverride
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the prompt of the base form.

**Races and armour models**

### C7

- claim: `GetRaceBodyModelPath` takes race, modelPartID (0 upper body, 1 left hand, 2 right hand) and isFemale and returns a model path. `GetRaceHeadModelPath` takes modelPartID from 0 to 7 (head, ears, mouth, lower teeth, upper teeth, tongue, left eye, right eye) and isFemale.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRaceBodyModelPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRaceHeadModelPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Part 3 of the body function, or part 8 of the head function, is accepted.

### C8

- claim: `GetRaceFlag` and `SetRaceFlag` take race and flagID; the page lists flag 0 playable and flag 2 child. The setter takes setOrRemove (0 or 1).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRaceFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRaceFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 1 is reported as playable.

### C9

- claim: `GetFacegenModelFlag` takes armor, flagID (0 head, 1 torso, 2 right hand, 3 left hand) and isFemale and returns 0 or 1; `SetFacegenModelFlag` takes the same and onOrOff.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFacegenModelFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFacegenModelFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 4 is accepted.

### C10

- claim: `SetBipedIconPathAlt` is called on a reference, takes NewPath, isFemale and form, and sets the file path of the male or female icon of a biped object. The page says the extender's own function for this, `SetBipedIconPathEx`, is broken.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedIconPathAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The female icon changes when isFemale is 0.

**Files, ids and forms**

### C11

- claim: `MD5File` and `SHA1File` take filepath, relative to the game folder, and return the hash of the file as a string. The pages warn that hashing can cost performance.
- tag: documented
- source: https://geckwiki.com/index.php?title=MD5File
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SHA1File (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result has the wrong number of characters for the hash named.

### C12

- claim: `GetFormOverrideIndex` takes a form and returns the index of the last mod that overrides it. It was broken before version 5.08.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormOverrideIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: It returns the index of the first plugin that defines the form.

### C13

- claim: `EditorIDToFormID` takes editorID, a string that is case-sensitive, and returns the form with that editor id.
- tag: documented
- source: https://geckwiki.com/index.php?title=EditorIDToFormID
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The lookup ignores the letter case.

**Terminal entries, base effects, lighting, the barber menu**

### C14

- claim: `GetTerminalMenuItemFlags` (version 4.30) takes terminal and entryIndex and returns the flags of that menu entry as a mask; `SetTerminalMenuItemFlags` (4.30) takes the mask. Bit 0, value 1, adds a note and bit 1, value 2, forces a redraw.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTerminalMenuItemFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetTerminalMenuItemFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mask of an entry that adds a note has no bit 0.

### C15

- claim: `GetBaseEffectArchetype` takes baseEffect and returns its archetype number: 0 value modifier, 1 script, 2 dispel, 3 cure disease, 11 invisibility, 12 chameleon, 13 light, 16 lock, 17 open, 18 bound item, 19 summon creature, 24 paralysis, 30 cure paralysis, 31 cure addiction, 32 cure poison, 33 concussion, 34 value and parts, 35 limb condition, 36 turbo. `GetBaseEffectAV` takes baseEffect of the value modifier archetype and returns the actor value code.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEffectArchetype
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseEffectAV (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script effect returns an archetype other than 1.

### C16

- claim: `GetIMODAnimatable` takes an imagespace modifier and returns its animatable flag; `SetIMODAnimatable` takes newVal.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIMODAnimatable
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetIMODAnimatable (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The setter changes the flag for every modifier.

### C17

- claim: `GetInteriorLightingTraitNumeric` takes interiorCell and traitID (0 to 15) and returns a float; `SetInteriorLightingTraitNumeric` takes newValue. The traits are 0 to 2 ambient colour red, green, blue; 3 to 5 directional colour; 6 directional rotation in the XY plane; 7 directional rotation about Z; 8 directional fade; 9 to 11 fog colour; 12 fog near; 13 fog far; 14 fog power; 15 fog clip distance.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 8 returns the fog power.

### C18

- claim: `ShowBarberMenuEx` (version 4.97) takes flag and a form list, and opens the barber menu with that list as a black or white list of beards and hairs: flag 0 black-lists beards and hairs, 1 black-lists beards and white-lists hairs, 2 white-lists beards and black-lists hairs, 3 white-lists both.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowBarberMenuEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With flag 3 a hair that is not on the list is offered.

**Compatibility notes**

### C19

- claim: `IsDLLLoaded` asks about libraries loaded into the original game's program. Design note of this project, not a statement of the page: plugin libraries run in a separate host here (ADR 0050) and the engine has none loaded in its own process, so the answer here is about that host and the mods it has loaded; what a mod author needs is a yes for a library the profile has installed.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsDLLLoaded
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page says the function reports libraries of other processes.

### C20

- claim: `GetFormOverrideIndex` returns a load-order place as an integer; its page gives no range for it. Design note of this project, not a statement of the page: places can exceed 255 here (ADR 0049) and are returned wide.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormOverrideIndex
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The page states a range for the returned index.

## Open questions

- What `AsmBreak` does when no debugger is attached.
- Whether `GetTopicInfo` returns the infos of a quest given as the second argument only for that quest, and the type of that argument: the page gives its syntax with the names swapped.
- The meaning of the second archetype numbers not listed on the page for `GetBaseEffectArchetype`.
- Whether `EditorIDToFormID` finds editor ids of forms made at run time.
- The opcodes of these functions. The reference pages state none.
