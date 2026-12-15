---
topic: jip-effects
system: script
status: draft
---

# JIP LN NVSE script functions: effect lists, base effects, addiction, unarmed effects and temporary effects

## Scope

The 29 functions of the JIP LN plugin that the register files first under the effect family: the effect entries of ingestibles, object effects and actor effects, flags of effect forms and base effects, addiction data, an actor's own effects, casting, and the temporary effects on an actor. `GetActiveEffects` is in jip-combat-destruction-explosions.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetNumEffects | https://geckwiki.com/index.php?title=GetNumEffects | 2026-11-21 |
| GECK Wiki, GetNthEffectBase | https://geckwiki.com/index.php?title=GetNthEffectBase | 2026-11-21 |
| GECK Wiki, SetNthEffectBase | https://geckwiki.com/index.php?title=SetNthEffectBase | 2026-11-21 |
| GECK Wiki, GetNthEffectTraitNumeric | https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric | 2026-11-21 |
| GECK Wiki, SetNthEffectTraitNumeric | https://geckwiki.com/index.php?title=SetNthEffectTraitNumeric | 2026-11-21 |
| GECK Wiki, AddNewEffect | https://geckwiki.com/index.php?title=AddNewEffect | 2026-11-21 |
| GECK Wiki, RemoveNthEffect | https://geckwiki.com/index.php?title=RemoveNthEffect | 2026-11-21 |
| GECK Wiki, GetEffectFlag | https://geckwiki.com/index.php?title=GetEffectFlag | 2026-11-21 |
| GECK Wiki, SetEffectFlag | https://geckwiki.com/index.php?title=SetEffectFlag | 2026-11-21 |
| GECK Wiki, GetIngestibleFlag | https://geckwiki.com/index.php?title=GetIngestibleFlag | 2026-11-21 |
| GECK Wiki, SetIngestibleFlag | https://geckwiki.com/index.php?title=SetIngestibleFlag | 2026-11-21 |
| GECK Wiki, GetBaseEffectFlag | https://geckwiki.com/index.php?title=GetBaseEffectFlag | 2026-11-21 |
| GECK Wiki, SetBaseEffectFlag | https://geckwiki.com/index.php?title=SetBaseEffectFlag | 2026-11-21 |
| GECK Wiki, GetBaseEffectScript | https://geckwiki.com/index.php?title=GetBaseEffectScript | 2026-11-21 |
| GECK Wiki, SetBaseEffectScript | https://geckwiki.com/index.php?title=SetBaseEffectScript | 2026-11-21 |
| GECK Wiki, GetAddictionChance | https://geckwiki.com/index.php?title=GetAddictionChance | 2026-11-21 |
| GECK Wiki, SetAddictionChance | https://geckwiki.com/index.php?title=SetAddictionChance | 2026-11-21 |
| GECK Wiki, GetAddictionEffect | https://geckwiki.com/index.php?title=GetAddictionEffect | 2026-11-21 |
| GECK Wiki, SetAddictionEffect | https://geckwiki.com/index.php?title=SetAddictionEffect | 2026-11-21 |
| GECK Wiki, GetIsPoison | https://geckwiki.com/index.php?title=GetIsPoison | 2026-11-21 |
| GECK Wiki, IsSkillMagazine | https://geckwiki.com/index.php?title=IsSkillMagazine | 2026-11-21 |
| GECK Wiki, GetNumActorEffects | https://geckwiki.com/index.php?title=GetNumActorEffects | 2026-11-21 |
| GECK Wiki, GetNthActorEffect | https://geckwiki.com/index.php?title=GetNthActorEffect | 2026-11-21 |
| GECK Wiki, GetActorUnarmedEffect | https://geckwiki.com/index.php?title=GetActorUnarmedEffect | 2026-11-21 |
| GECK Wiki, SetActorUnarmedEffect | https://geckwiki.com/index.php?title=SetActorUnarmedEffect | 2026-11-21 |
| GECK Wiki, SetObjectEffect | https://geckwiki.com/index.php?title=SetObjectEffect | 2026-11-21 |
| GECK Wiki, CastImmediate | https://geckwiki.com/index.php?title=CastImmediate | 2026-11-21 |
| GECK Wiki, GetTempEffects | https://geckwiki.com/index.php?title=GetTempEffects | 2026-11-21 |
| GECK Wiki, RemoveNthTempEffect | https://geckwiki.com/index.php?title=RemoveNthTempEffect | 2026-11-21 |

## Claims

**Effect entries of a form**

### C1

- claim: An effect form is an ingestible, an object effect or an actor effect, and it has a list of effect entries indexed from 0. `GetNumEffects` takes effectForm and returns the number of entries. `GetNthEffectBase` takes effectForm and effectIndex and returns the base effect of that entry; `SetNthEffectBase` takes the same and newBaseEffect and returns a base effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumEffects
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthEffectBase (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthEffectBase (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNumEffects` on an ingestible with three entries in the editor returns another number.

### C2

- claim: `GetNthEffectTraitNumeric` takes effectForm, effectIndex and traitID (0 to 3) and returns an integer: 0 magnitude, 1 area, 2 duration in seconds, 3 range (0 self, 1 touch, 2 target). `SetNthEffectTraitNumeric` takes the same and newValue, and its syntax line gives the range of traitID as 0 to 2, one less than the getter's.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthEffectTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthEffectTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetNthEffectTraitNumeric` with trait 3 changes the range that `GetNthEffectTraitNumeric` reports for the entry.

### C3

- claim: `AddNewEffect` takes effectForm, baseEffect, duration, magnitude, range (optional, default 0), area (optional, default 0) and append (0 or 1, optional). Range uses 0 self, 1 touch, 2 target. The new entry goes to the top of the list unless append is not zero, when it goes to the end. `RemoveNthEffect` takes effectForm and index. Both return the new number of entries, or -1 on failure. Removing shifts the indexes of the entries after it, and the last remaining entry of a list cannot be removed: that call returns -1. The adding function is for scripts only, not for conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddNewEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveNthEffect (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RemoveNthEffect` with index 0 on a form that has exactly one entry returns 0.

**Flags**

### C4

- claim: `GetEffectFlag` takes effectForm and flagID and returns 1 or 0; `SetEffectFlag` takes the same and flagSet (0 or 1). The ids depend on the kind of form. Actor effect: 0 no automatic calculation, 2 player start effect, 4 area effect ignores line of sight, 5 script effect always applies, 6 no absorb or reflect, 7 force touch explode. Object effect: 0 no automatic calculation, 2 hide effect. Ingestible: 0 no automatic calculation, 1 food item, 2 medicine.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEffectFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEffectFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetEffectFlag` with id 1 on an ingestible marked as food in the editor returns 0.

### C5

- claim: `GetIngestibleFlag` takes ingestible and flag and returns true or false; `SetIngestibleFlag` takes ingestible, flag and value. Here the flag is a bit value, not an id: 2 food, 4 medicine. The food mark makes the item's effects scale with the Survival skill and the medicine mark with the Medicine skill, and an item may carry both.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIngestibleFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetIngestibleFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetIngestibleFlag` with 2 on an item marked as food returns 0.

### C6

- claim: `GetBaseEffectFlag` takes baseEffect and flagID and returns 1 or 0; `SetBaseEffectFlag` takes the same and flagSet (0 or 1). The ids listed are 0 hostile, 1 recover, 2 detrimental, 3 hidden, 4 self, 5 touch, 6 target, 7 no duration, 8 no magnitude, 9 no area, 10 effect persists, 12 gory visuals, 13 display name only, 19 use skill, 20 use attribute, 24 painless, 27 no hit effect, 28 no death dispel. The other ids up to 28 are not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEffectFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBaseEffectFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBaseEffectFlag` with id 0 on a base effect marked hostile in the editor returns 0.

### C7

- claim: `GetBaseEffectScript` takes baseEffect, which has to be a base effect of the script kind, and returns the script tied to it; `SetBaseEffectScript` takes baseEffect and script, and its syntax line shows no return value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEffectScript
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBaseEffectScript (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetBaseEffectScript` with a script, `GetBaseEffectScript` returns a different script.

**Ingestibles**

### C8

- claim: `GetAddictionChance` takes ingestible and returns its addiction chance as a float; `SetAddictionChance` takes ingestible and newChance (the example passes 0.2). `GetAddictionEffect` takes ingestible and returns the actor effect used as its addiction; `SetAddictionEffect` takes ingestible and newEffect.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAddictionChance
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAddictionChance (saved 2026-11-21), https://geckwiki.com/index.php?title=GetAddictionEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=SetAddictionEffect (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetAddictionChance` with 0.2, `GetAddictionChance` returns another number.

### C9

- claim: `GetIsPoison` takes ingestible and returns 1 only when every one of its effects is both detrimental and hostile, else 0. `IsSkillMagazine` takes ingestible, a base form, and returns 1 when one of its effects carries a condition that tests for the Retention perk or the Comprehension perk, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIsPoison
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsSkillMagazine (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetIsPoison` returns 1 for an ingestible that has one hostile detrimental effect and one beneficial effect.

**Effects that belong to an actor or an item**

### C10

- claim: `GetNumActorEffects` is called on an actor or takes baseForm, and returns how many actor effects the actor has. `GetNthActorEffect` takes effectIndex and baseForm (optional when called on a reference) and returns the actor effect at that index, counting from 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumActorEffects
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNthActorEffect (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNumActorEffects` on an actor base with two actor effects in the editor returns another number.

### C11

- claim: `GetActorUnarmedEffect` is called on an actor or takes baseForm, and returns the effect of the actor's unarmed attack. `SetActorUnarmedEffect` takes newEffect and then baseForm in the same either-or way, and returns 1 on success, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorUnarmedEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActorUnarmedEffect (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a successful `SetActorUnarmedEffect`, `GetActorUnarmedEffect` on the same actor returns the earlier effect.

### C12

- claim: `SetObjectEffect` takes form, a base form that is a weapon, an armour or an explosion, and objectEffect (optional), and returns 1 on success, else 0. Without objectEffect it removes the object effect from the form. The page files it also under a second, older plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetObjectEffect
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetObjectEffect` with only the form, the form still has its object effect.

**Casting**

### C13

- claim: `CastImmediate` is called on an actor and takes gameEffect (an actor effect, object effect or ingestible) and casterRef (optional). It applies the effect to the actor at once, as the base game's `CastImmediateOnSelf` does. With casterRef the effect counts as inflicted by that actor: a hostile effect item makes the call an assault, a death caused by it gives the player experience when the player is the caster, and hit events can fire for each effect item that applies, provided the target is not a ghost and the effect is not a disease, an ability or an addiction. For that attribution the hostile effect items need the range touch; the example without a caster needs them to have the range self. When the target reference is not loaded the call does nothing. The page files the function among those whose result is kept in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=CastImmediate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `CastImmediate` with the player as casterRef and a hostile effect of range touch on a non-hostile actor leaves that actor non-hostile towards the player.

**Temporary effects**

### C14

- claim: `GetTempEffects` is called on an actor and returns an array with one sub-array per temporary effect entry, meaning an entry with a limited duration, that is active on the actor. Each sub-array has six elements: 0 the parent effect form, 1 the base effect, 2 the magnitude, 3 the time left, 4 the actor that applied it, 5 the duration; elements 2, 3 and 5 are floats and the others forms. `RemoveNthTempEffect` takes index, dispels and removes the entry at that index, and returns 1 on success, else 0. The index is one from `GetTempEffects`, which has to be called earlier in the same frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTempEffects
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveNthTempEffect (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sub-array returned by `GetTempEffects` has five elements.

## Compatibility notes

This project's remarks, not claims of the pages. The effect-list edits change base forms at run time; the pages of this family do not say whether they survive a save, unlike the destruction stage pages, which say theirs do not.

## Open questions

- Is the range of an effect entry settable? The getter lists trait 3, the setter's syntax line stops at 2.
- What do the effect-list edits do to effects that are already active on actors?
