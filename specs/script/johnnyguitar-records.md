---
topic: johnnyguitar-records
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: notes, books, casinos, factions, encounter zones, quests and alarms

## Scope

The functions of the JohnnyGuitar plugin that read and change fields of notes, books, casinos and factions, the encounter zone of references and worldspaces, two quest queries, two alarm functions, the hotkey slot of an item and the player's karma title.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetNoteType | https://geckwiki.com/index.php?title=GetNoteType | 2026-11-21 |
| GECK Wiki, SetNoteType | https://geckwiki.com/index.php?title=SetNoteType | 2026-11-21 |
| GECK Wiki, GetNoteImage | https://geckwiki.com/index.php?title=GetNoteImage | 2026-11-21 |
| GECK Wiki, SetNoteImage | https://geckwiki.com/index.php?title=SetNoteImage | 2026-11-21 |
| GECK Wiki, GetNoteSound | https://geckwiki.com/index.php?title=GetNoteSound | 2026-11-21 |
| GECK Wiki, SetNoteSound | https://geckwiki.com/index.php?title=SetNoteSound | 2026-11-21 |
| GECK Wiki, GetNoteSpeaker | https://geckwiki.com/index.php?title=GetNoteSpeaker | 2026-11-21 |
| GECK Wiki, SetNoteSpeaker | https://geckwiki.com/index.php?title=SetNoteSpeaker | 2026-11-21 |
| GECK Wiki, GetNoteTopic | https://geckwiki.com/index.php?title=GetNoteTopic | 2026-11-21 |
| GECK Wiki, SetNoteTopic | https://geckwiki.com/index.php?title=SetNoteTopic | 2026-11-21 |
| GECK Wiki, GetNoteQuestList | https://geckwiki.com/index.php?title=GetNoteQuestList | 2026-11-21 |
| GECK Wiki, AddNoteQuest | https://geckwiki.com/index.php?title=AddNoteQuest | 2026-11-21 |
| GECK Wiki, RemoveNoteQuest | https://geckwiki.com/index.php?title=RemoveNoteQuest | 2026-11-21 |
| GECK Wiki, SetNoteRead | https://geckwiki.com/index.php?title=SetNoteRead | 2026-11-21 |
| GECK Wiki, PlayHolotape | https://geckwiki.com/index.php?title=PlayHolotape | 2026-11-21 |
| GECK Wiki, StopHolotape | https://geckwiki.com/index.php?title=StopHolotape | 2026-11-21 |
| GECK Wiki, GetBookFlags | https://geckwiki.com/index.php?title=GetBookFlags | 2026-11-21 |
| GECK Wiki, SetBookFlags | https://geckwiki.com/index.php?title=SetBookFlags | 2026-11-21 |
| GECK Wiki, GetBookSkill | https://geckwiki.com/index.php?title=GetBookSkill | 2026-11-21 |
| GECK Wiki, SetBookSkill | https://geckwiki.com/index.php?title=SetBookSkill | 2026-11-21 |
| GECK Wiki, GetCasinoChip | https://geckwiki.com/index.php?title=GetCasinoChip | 2026-11-21 |
| GECK Wiki, SetCasinoChip | https://geckwiki.com/index.php?title=SetCasinoChip | 2026-11-21 |
| GECK Wiki, GetCasinoWinnings | https://geckwiki.com/index.php?title=GetCasinoWinnings | 2026-11-21 |
| GECK Wiki, SetCasinoWinnings | https://geckwiki.com/index.php?title=SetCasinoWinnings | 2026-11-21 |
| GECK Wiki, GetFactionFlags | https://geckwiki.com/index.php?title=GetFactionFlags | 2026-11-21 |
| GECK Wiki, SetFactionFlags | https://geckwiki.com/index.php?title=SetFactionFlags | 2026-11-21 |
| GECK Wiki, GetFactionMembers | https://geckwiki.com/index.php?title=GetFactionMembers | 2026-11-21 |
| GECK Wiki, GetRefEncounterZone | https://geckwiki.com/index.php?title=GetRefEncounterZone | 2026-11-21 |
| GECK Wiki, SetRefEncounterZone | https://geckwiki.com/index.php?title=SetRefEncounterZone | 2026-11-21 |
| GECK Wiki, GetWorldspaceEncounterZone | https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone | 2026-11-21 |
| GECK Wiki, SetWorldspaceEncounterZone | https://geckwiki.com/index.php?title=SetWorldspaceEncounterZone | 2026-11-21 |
| GECK Wiki, GetQuestDelay | https://geckwiki.com/index.php?title=GetQuestDelay | 2026-11-21 |
| GECK Wiki, GetQuestFailed | https://geckwiki.com/index.php?title=GetQuestFailed | 2026-11-21 |
| GECK Wiki, SendStealingAlarm | https://geckwiki.com/index.php?title=SendStealingAlarm | 2026-11-21 |
| GECK Wiki, SendTrespassAlarmAlt | https://geckwiki.com/index.php?title=SendTrespassAlarmAlt | 2026-11-21 |
| GECK Wiki, GetHotkeySlot | https://geckwiki.com/index.php?title=GetHotkeySlot | 2026-11-21 |
| GECK Wiki, GetPlayerKarmaTitle | https://geckwiki.com/index.php?title=GetPlayerKarmaTitle | 2026-11-21 |

## Claims

**Notes and holotapes**

### C1

- claim: A note has a type: 0 sound, 1 text, 2 image, 3 voice. `GetNoteType` takes a note form and returns the type. `SetNoteType` takes a note form and type (integer) and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNoteType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A text note returns 0.

### C2

- claim: `GetNoteImage` takes a note form and returns the texture path of an image note as a string. `SetNoteImage` takes a note form and texturePath (string) and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteImage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNoteImage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The getter returns a form.

### C3

- claim: `GetNoteSound` takes a note form and returns the sound form of a sound note. `SetNoteSound` takes a note form and a sound form and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNoteSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The getter returns a path string.

### C4

- claim: A voice note has a speaker and a dialogue topic. `GetNoteSpeaker` and `GetNoteTopic` take a note form and return those forms; `SetNoteSpeaker` and `SetNoteTopic` take a note form and the new form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteSpeaker
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNoteSpeaker (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNoteTopic (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNoteTopic (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNoteTopic` returns the speaker.

### C5

- claim: Before version 5.24 of the plugin the five note getters could crash the game; that version repaired it. The pages do not say on which input.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNoteImage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A note getter crashes the game on version 5.24 or later with the input that crashed an earlier version.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: A note carries a list of quests. `GetNoteQuestList` takes a note form and returns the list as an array. `AddNoteQuest` and `RemoveNoteQuest` take a note form and a quest form, change the list and return an integer. A holotape needs its quest in this list for its dialogue topics to work and for the Pip-Boy to sort it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNoteQuestList
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AddNoteQuest (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveNoteQuest (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddNoteQuest` the array lacks the quest.

### C7

- claim: `SetNoteRead` takes a note form, isRead (flag) and an optional flag serialize. It marks the note as read or unread. With serialize set, from version 5.17 on, the mark is stored in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetNoteRead
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without serialize the mark is still there after saving and loading.

### C8

- claim: `PlayHolotape` takes a note form and an optional integer playStartStopSound (default 1) and plays that holotape. `StopHolotape` takes the same optional integer and stops the holotape that plays. The integer decides whether the start and stop sound is heard. Both work in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayHolotape
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=StopHolotape (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With 0 the start sound is heard.

**Books and casinos**

### C9

- claim: `GetBookFlags` takes a book base form and returns its flags as a mask: 1 is a scroll, 2 cannot be taken. `SetBookFlags` takes a book base form and flags (integer) and sets the mask.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBookFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBookFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A book that cannot be taken returns 1.

### C10

- claim: `GetBookSkill` takes a book base form and returns the actor value code of the skill the book raises, or -1 for a book that teaches none. `SetBookSkill` takes a book base form and avCode (integer): a skill code from 32 to 46, or -1 for none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBookSkill
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBookSkill (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An ordinary book returns 0.

### C11

- claim: `GetCasinoChip` takes a casino form and returns the chip form the casino uses. `SetCasinoChip` takes a casino form and a chip form and sets it. Both work in scripts only. The syntax line of the getter shows no argument while its text names one.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCasinoChip
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCasinoChip (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The getter compiles only without an argument.

### C12

- claim: `GetCasinoWinnings` takes a casino form and returns the number of chips the player has won there. `SetCasinoWinnings` sets that number; its syntax line shows only the casino argument, so the argument for the number is not documented.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCasinoWinnings
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCasinoWinnings (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The getter returns the casino's limit instead of the player's winnings.

**Factions, zones, quests**

### C13

- claim: `GetFactionFlags` takes a faction base form and returns its flags as a mask: 1 hidden from the player, 2 evil, 4 special combat, 8 player expelled, 16 enemy of the player, 32 player attacked a member, 64 player murdered a member, 256 track crime, 512 allow sell. `SetFactionFlags` takes a faction and flags (integer) and sets the mask.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFactionFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A faction that tracks crime returns a mask without 256.

### C14

- claim: `GetFactionMembers` takes a faction and an optional rank (integer) and returns an array of the actor base forms that belong to the faction, only those of that rank when one is given.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionMembers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array holds references.

### C15

- claim: `GetRefEncounterZone`, alias `GetRefZone`, is called on a reference and returns its encounter zone form. `SetRefEncounterZone`, alias `SetRefZone`, is called on a reference, takes an optional zone form and returns 1 on success; without the argument the reference's zone is removed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefEncounterZone
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRefEncounterZone (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call without argument leaves the zone in place.

### C16

- claim: `GetWorldspaceEncounterZone`, alias `GetWorldZone`, takes a worldspace form and returns its encounter zone. `SetWorldspaceEncounterZone`, alias `SetWorldZone`, takes a worldspace and an optional zone form and returns 1 on success; without the zone the worldspace's zone is removed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWorldspaceEncounterZone (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The getter returns the zone of the player's cell.

### C17

- claim: `GetQuestDelay` takes a quest form and returns the quest's script processing delay as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestDelay
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns the time left until the next run.

### C18

- claim: `GetQuestFailed`, alias `GetQF`, takes a quest form and returns 1 when the quest was failed, 0 when not. The page notes that the function of this name for the earlier game cannot serve as a condition and points to an alternative function for that.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetQuestFailed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed quest returns 0.

**Alarms, hotkeys, karma**

### C19

- claim: `SendStealingAlarm` is called on the thief actor and takes a reference, an item or a container, and an optional flag scanInventory. It alerts the owner of that reference as if the thing had been stolen. When the owner does not detect the actor, the result is a loss of karma instead. With a container and the flag set, the function first looks through the calling actor's inventory for items stolen from the container's owner and raises the alarm only when it finds some.
- tag: documented
- source: https://geckwiki.com/index.php?title=SendStealingAlarm
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the flag set and no stolen items carried, the owner is alerted.

### C20

- claim: `SendTrespassAlarmAlt` is called on any reference, not only an actor, and takes nothing. It works like the game's trespass alarm but checks factions against the owner of the calling reference instead of against its base form. It works in scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=SendTrespassAlarmAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call fails to compile on a reference that is no actor.

### C21

- claim: `GetHotkeySlot` is called on an inventory reference and returns the hotkey slot the item is bound to, a number from 0 to 8, where 0 stands for no hotkey.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHotkeySlot
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An item on the first hotkey returns 0.

### C22

- claim: `GetPlayerKarmaTitle` takes an integer titleOrTier (0 or 1) and returns a string: the player's karma title, which depends on level and karma, or the name of the karma tier. The page does not say which number gives which.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerKarmaTitle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call returns a number.

## Open questions

- Which value of titleOrTier gives the title.
- The argument for the number in `SetCasinoWinnings`.
- What the integer results of the note setters mean.
- Whether changes to notes, books, casinos, factions and zones are stored in the save.
- The opcodes of these functions. The reference pages state none.
