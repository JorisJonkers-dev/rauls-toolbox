---
topic: jip-combat-destruction-explosions
system: script
status: draft
---

# JIP LN NVSE script functions: combat styles, destruction data, explosions, reference extra data, form flags and small families

## Scope

The functions of the JIP LN plugin that the register files first under the families Combat, Combat Style, Condition, Deprecated, Destruction Data, Encounter Zone, Event Handlers (the key and control handlers), Explosion, Extra Data, Faction, Flag, Game Effect and GameSetting, plus the three names whose pages are marked incomplete. 45 names. The effect functions are in jip-effects.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, FireWeaponEx | https://geckwiki.com/index.php?title=FireWeaponEx | 2026-11-21 |
| GECK Wiki, GetCombatStyleFlag | https://geckwiki.com/index.php?title=GetCombatStyleFlag | 2026-11-21 |
| GECK Wiki, SetCombatStyleFlag | https://geckwiki.com/index.php?title=SetCombatStyleFlag | 2026-11-21 |
| GECK Wiki, GetCombatStyleTraitNumeric | https://geckwiki.com/index.php?title=GetCombatStyleTraitNumeric | 2026-11-21 |
| GECK Wiki, SetCombatStyleTraitNumeric | https://geckwiki.com/index.php?title=SetCombatStyleTraitNumeric | 2026-11-21 |
| GECK Wiki, CrosshairRefInList | https://geckwiki.com/index.php?title=CrosshairRefInList | 2026-11-21 |
| GECK Wiki, GetCellRefs | https://geckwiki.com/index.php?title=GetCellRefs | 2026-11-21 |
| GECK Wiki, GetMessageDisplayTime | https://geckwiki.com/index.php?title=GetMessageDisplayTime | 2026-11-21 |
| GECK Wiki, SetVariableFloat | https://geckwiki.com/index.php?title=SetVariableFloat | 2026-11-21 |
| GECK Wiki, GetDestructionDataHealth | https://geckwiki.com/index.php?title=GetDestructionDataHealth | 2026-11-21 |
| GECK Wiki, SetDestructionDataHealth | https://geckwiki.com/index.php?title=SetDestructionDataHealth | 2026-11-21 |
| GECK Wiki, GetDestructionDataNumStages | https://geckwiki.com/index.php?title=GetDestructionDataNumStages | 2026-11-21 |
| GECK Wiki, GetDestructionDataTargetable | https://geckwiki.com/index.php?title=GetDestructionDataTargetable | 2026-11-21 |
| GECK Wiki, SetDestructionDataTargetable | https://geckwiki.com/index.php?title=SetDestructionDataTargetable | 2026-11-21 |
| GECK Wiki, GetNthDestructionStageTrait | https://geckwiki.com/index.php?title=GetNthDestructionStageTrait | 2026-11-21 |
| GECK Wiki, SetNthDestructionStageTrait | https://geckwiki.com/index.php?title=SetNthDestructionStageTrait | 2026-11-21 |
| GECK Wiki, GetNthDestructionStageDebris | https://geckwiki.com/index.php?title=GetNthDestructionStageDebris | 2026-11-21 |
| GECK Wiki, SetNthDestructionStageDebris | https://geckwiki.com/index.php?title=SetNthDestructionStageDebris | 2026-11-21 |
| GECK Wiki, GetNthDestructionStageExplosion | https://geckwiki.com/index.php?title=GetNthDestructionStageExplosion | 2026-11-21 |
| GECK Wiki, SetNthDestructionStageExplosion | https://geckwiki.com/index.php?title=SetNthDestructionStageExplosion | 2026-11-21 |
| GECK Wiki, GetNthDestructionStageReplacement | https://geckwiki.com/index.php?title=GetNthDestructionStageReplacement | 2026-11-21 |
| GECK Wiki, SetNthDestructionStageReplacement | https://geckwiki.com/index.php?title=SetNthDestructionStageReplacement | 2026-11-21 |
| GECK Wiki, AddDestructionStage | https://geckwiki.com/index.php?title=AddDestructionStage | 2026-11-21 |
| GECK Wiki, RemoveDestructionStage | https://geckwiki.com/index.php?title=RemoveDestructionStage | 2026-11-21 |
| GECK Wiki, GetZoneFlag | https://geckwiki.com/index.php?title=GetZoneFlag | 2026-11-21 |
| GECK Wiki, SetZoneFlag | https://geckwiki.com/index.php?title=SetZoneFlag | 2026-11-21 |
| GECK Wiki, OnKeyDown | https://geckwiki.com/index.php?title=OnKeyDown | 2026-11-21 |
| GECK Wiki, OnKeyUp | https://geckwiki.com/index.php?title=OnKeyUp | 2026-11-21 |
| GECK Wiki, OnControlDown | https://geckwiki.com/index.php?title=OnControlDown | 2026-11-21 |
| GECK Wiki, OnControlUp | https://geckwiki.com/index.php?title=OnControlUp | 2026-11-21 |
| GECK Wiki, GetExplosionFlag | https://geckwiki.com/index.php?title=GetExplosionFlag | 2026-11-21 |
| GECK Wiki, SetExplosionFlag | https://geckwiki.com/index.php?title=SetExplosionFlag | 2026-11-21 |
| GECK Wiki, GetExplosionTraitForm | https://geckwiki.com/index.php?title=GetExplosionTraitForm | 2026-11-21 |
| GECK Wiki, SetExplosionTraitForm | https://geckwiki.com/index.php?title=SetExplosionTraitForm | 2026-11-21 |
| GECK Wiki, GetExplosionTraitNumeric | https://geckwiki.com/index.php?title=GetExplosionTraitNumeric | 2026-11-21 |
| GECK Wiki, SetExplosionTraitNumeric | https://geckwiki.com/index.php?title=SetExplosionTraitNumeric | 2026-11-21 |
| GECK Wiki, GetRefExtraData | https://geckwiki.com/index.php?title=GetRefExtraData | 2026-11-21 |
| GECK Wiki, SetRefExtraData | https://geckwiki.com/index.php?title=SetRefExtraData | 2026-11-21 |
| GECK Wiki, RefHasExtraData | https://geckwiki.com/index.php?title=RefHasExtraData | 2026-11-21 |
| GECK Wiki, GetFactionReputationType | https://geckwiki.com/index.php?title=GetFactionReputationType | 2026-11-21 |
| GECK Wiki, SetFactionReputationType | https://geckwiki.com/index.php?title=SetFactionReputationType | 2026-11-21 |
| GECK Wiki, GetFormFlag | https://geckwiki.com/index.php?title=GetFormFlag | 2026-11-21 |
| GECK Wiki, SetFormFlag | https://geckwiki.com/index.php?title=SetFormFlag | 2026-11-21 |
| GECK Wiki, GetActiveEffects | https://geckwiki.com/index.php?title=GetActiveEffects | 2026-11-21 |
| GECK Wiki, GetGameSettings | https://geckwiki.com/index.php?title=GetGameSettings | 2026-11-21 |
| GECK Wiki, GetStringHash | https://geckwiki.com/index.php?title=GetStringHash | 2026-11-21 |
| GECK Wiki, HasKeywordCond | https://geckwiki.com/index.php?title=HasKeywordCond | 2026-11-21 |
| GECK Wiki, IsPCInCombat | https://geckwiki.com/index.php?title=IsPCInCombat | 2026-11-21 |

## Claims

**Firing a weapon**

### C1

- claim: `FireWeaponEx` is called on an actor and takes Weapon, a weapon base form, and Node, a string. The actor fires that weapon's projectiles as for one ordinary shot, so a weapon that shoots several projectiles per shot shoots them all. Node names the place on the model where the shot appears; the page's text calls it optional while its syntax line shows no optional mark, and its only example calls the base game's `FireWeapon` with a node string. The page states no return value. It also says that JohnnyGuitar NVSE 5.20 changes this function so that it works in combat actions that are not shooting.
- tag: documented
- source: https://geckwiki.com/index.php?title=FireWeaponEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call on an actor with a weapon that shoots seven projectiles per shot produces one projectile.

**Combat styles**

### C2

- claim: `GetCombatStyleFlag` takes combatStyle and flagID (0 to 8) and returns 1 or 0; `SetCombatStyleFlag` takes the same and newValue (0 or 1). The ids listed are 0 choose attack by percent chance, 1 melee alert allowed, 2 flee based on personal survival, 4 ignore threats, 5 ignore damaging self, 6 ignore damaging group, 7 ignore damaging spectators, 8 cannot use a Stealth Boy. Id 3 is inside the range and is not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCombatStyleFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCombatStyleFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetCombatStyleFlag` with id 4 and value 1, `GetCombatStyleFlag` with id 4 returns 0 for that style.

### C3

- claim: `GetCombatStyleTraitNumeric` takes combatStyle and traitID (0 to 63) and returns a float; `SetCombatStyleTraitNumeric` takes the same and newValue (float). Traits 0 to 14 are the ranged and cover values: 0 cover search radius, 1 take cover chance, 2 and 3 wait time minimum and maximum, 4 and 5 wait-to-fire timer minimum and maximum, 6 and 7 fire timer minimum and maximum, 8 ranged weapon range multiplier minimum, 9 weapon restrictions (0 none, 1 melee only, 2 ranged only), 10 ranged weapon range multiplier maximum, 11 maximum targeting field of view, 12 combat radius, 13 and 14 semi-automatic firing delay multiplier minimum and maximum. Traits 15 to 24 are dodging and idling: 15 dodge chance, 16 left or right chance, then minimum and maximum pairs for the dodge left or right timer (17, 18), dodge forward timer (19, 20), dodge back timer (21, 22) and idle timer (23, 24). Traits 25 to 42 are melee: 25 block chance, 26 attack chance, 27 recoil or stagger bonus to attack, 28 unconscious bonus to attack, 29 hand-to-hand bonus to attack, 30 power attack chance, 31 recoil or stagger bonus to power attack, 32 unconscious bonus to power attack, 33 to 37 power attack chance normal, forward, back, left and right, 38 and 39 hold timer minimum and maximum, 40 acrobatic dodge chance, 41 rushing attack chance, 42 rushing attack distance multiplier. Traits 43 to 63 are the advanced values, each a base and multiplier pair or an under-attack and not-under-attack pair: 43 and 44 dodge fatigue modifier, 45 and 46 encumbrance speed modifier, 47 and 48 dodge while under and not under attack, 49 and 50 dodge back while under and not under attack, 51 and 52 dodge forward while attacking and not attacking, 53 and 54 block skill modifier, 55 and 56 block while under and not under attack, 57 and 58 attack skill modifier, 59 and 60 attack while under and not under attack, 61 attack during block, 62 and 63 power attack fatigue modifier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCombatStyleTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCombatStyleTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 12 of a combat style returns a number other than the combat radius the editor shows for it.

**Crosshair condition**

### C4

- claim: `CrosshairRefInList` takes list, a form list, and returns an integer: 1 when the reference under the crosshair is itself in the list, 2 when its base form is. It may be used as a condition as well as in scripts. The page does not say what is returned when neither holds or when nothing is under the crosshair.
- tag: documented
- source: https://geckwiki.com/index.php?title=CrosshairRefInList
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the crosshair on a reference whose base form, and not the reference, is in the list, the result is 1.

**Deprecated names**

### C5

- claim: Three names are marked deprecated and kept for old scripts. `GetCellRefs` takes typeID, celldepth, includeTaken and targetCell and returns an array of the references of a cell, the player's current cell when no cell is given; the extender's own `GetRefs` and `GetRefsInCell` from 4.5.7 replace it. `GetMessageDisplayTime`, short `GetMDT`, takes nothing and returns as a float the default time that interface messages about items, critical hits, crippled limbs and the like stay on screen, 2.0 unless changed. `SetVariableFloat` is called on a reference or takes quest, with varname (string) and value (float), and sets a numeric variable by name in the script of that reference or quest; the extender's `SetVariable` from 4.5.6 replaces it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellRefs
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMessageDisplayTime (saved 2026-11-21), https://geckwiki.com/index.php?title=SetVariableFloat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetMessageDisplayTime` on a game where the time was never changed returns a number other than 2.0.

**Destruction data**

### C6

- claim: The destruction data functions take object, a base form that has destruction data. `GetDestructionDataHealth` returns its health as an integer and `SetDestructionDataHealth` takes newValue; `GetDestructionDataNumStages` returns the number of stages; `GetDestructionDataTargetable` returns 1 or 0 for the VATS-targetable mark and `SetDestructionDataTargetable` takes targetable (0 or 1). These five came from an older plugin for Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDestructionDataHealth
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetDestructionDataHealth (saved 2026-11-21), https://geckwiki.com/index.php?title=GetDestructionDataNumStages (saved 2026-11-21), https://geckwiki.com/index.php?title=GetDestructionDataTargetable (saved 2026-11-21), https://geckwiki.com/index.php?title=SetDestructionDataTargetable (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetDestructionDataNumStages` on an object with three stages in the editor returns another number.

### C7

- claim: `GetNthDestructionStageTrait` takes object, stageIndex and traitID (0 to 4) and returns an integer; `SetNthDestructionStageTrait` takes the same and newValue. Stage indexes start at 0. The traits are 0 health percentage, 1 self damage per second, 2 model damage stage, 3 a flags mask and 4 debris count. The mask bits are 1 cap damage, 2 disable object, 4 destroy object, so setting trait 3 to 5 switches the first and third on and the second off.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthDestructionStageTrait
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthDestructionStageTrait (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 3 of a stage to 5, reading trait 3 of that stage gives a number other than 5.

### C8

- claim: Per stage, `GetNthDestructionStageDebris` and `GetNthDestructionStageExplosion` take object and stageIndex and return the debris form and the explosion form, if any; `GetNthDestructionStageReplacement` returns the path of the replacement model as a string. `SetNthDestructionStageDebris` takes newDebris and `SetNthDestructionStageExplosion` takes newExplosion after the index, and the examples show that leaving that argument out clears the field. `SetNthDestructionStageReplacement` takes modelPath (string); its syntax line shows no return value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNthDestructionStageDebris
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetNthDestructionStageDebris (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthDestructionStageExplosion (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthDestructionStageExplosion (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthDestructionStageReplacement (saved 2026-11-21), https://geckwiki.com/index.php?title=SetNthDestructionStageReplacement (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetNthDestructionStageExplosion` with only object and stageIndex, `GetNthDestructionStageExplosion` still returns the earlier explosion.

### C9

- claim: `AddDestructionStage` takes object, index, healthPercent and damageStage, all integers after the object, and inserts a stage at that index; `RemoveDestructionStage` takes object and index. Each returns the new number of stages, or -1 when it failed. The pages give two limits: references of the object that already exist keep their old stages, only references created afterwards get the change, and the change is not kept in the save. The page of the adding function says it is for scripts only and cannot be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddDestructionStage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveDestructionStage (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `AddDestructionStage` on an object with two stages returns 2 after succeeding.

**Encounter zones**

### C10

- claim: `GetZoneFlag` takes EncounterZone and ZoneFlag (integer) and returns an integer; `SetZoneFlag` takes the same and NewZoneFlagValue and has no return value in its syntax line. The pages list two flags: value 1 (bit 0) never resets, value 2 (bit 1) match the player's level below the minimum. Their examples pass 1 as ZoneFlag for the never-resets flag.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetZoneFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetZoneFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetZoneFlag` with flag 1 and value 1 on a zone, `GetZoneFlag` with flag 1 returns 0.

**Key and control handlers by event name**

### C11

- claim: Four event names are used with the extender's `SetEventHandler`: the name, a colon and a number, then a user-defined function. `OnKeyDown` and `OnKeyUp` take a DirectX scancode after the colon and run the function when that key goes down or comes up, passing the key code as its one integer argument. `OnControlDown` and `OnControlUp` take a control code and pass the control code. `OnControlDown` fires even when the control was disabled with `DisableControl`. The control codes are 0 forward, 1 backward, 2 left, 3 right, 4 attack, 5 activate, 6 block or aim, 7 ready item or reload, 8 crouch, 9 run, 10 always run, 11 auto-move, 12 jump, 13 toggle point of view, 14 menu mode, 15 rest, 16 VATS, 17 to 24 hotkeys 1 to 8, 25 quicksave, 26 quickload, 27 grab. The key pages carry a sample table of scancodes that is not complete; in it the mouse buttons are 256 to 263 and the wheel up and down are 264 and 265.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnKeyDown
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnKeyUp (saved 2026-11-21), https://geckwiki.com/index.php?title=OnControlDown (saved 2026-11-21), https://geckwiki.com/index.php?title=OnControlUp (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set for `OnControlDown` with code 4 does not run when attack is pressed while that control is disabled.

**Explosions**

### C12

- claim: `GetExplosionFlag` takes explosion and flagID (1 to 6) and returns 1 or 0; `SetExplosionFlag` takes the same and newValue (0 or 1). The ids are 1 always use world orientation, 2 knock down always, 3 knock down by formula, 4 ignore the line-of-sight check, 5 push the explosion's source reference only, 6 ignore image space swap.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetExplosionFlag` with id 4 and value 0, `GetExplosionFlag` with id 4 returns 1.

### C13

- claim: `GetExplosionTraitForm` takes explosion and traitID and returns a form; `SetExplosionTraitForm` takes the same and newForm, and the example shows that leaving newForm out clears the field. The syntax lines give the range of traitID as 0 to 4 while the table under them lists seven ids: 0 light, 1 sound 1, 2 sound 2, 3 impact data set, 4 placed impact object, 5 enchantment, 6 image space modifier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionTraitForm
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionTraitForm (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 2 of an explosion returns a form other than its second sound.

### C14

- claim: `GetExplosionTraitNumeric` takes explosion and traitID (0 to 7) and returns a float; `SetExplosionTraitNumeric` takes the same and newValue (float). The traits are 0 force, 1 damage, 2 radius, 3 image space radius, 4 radiation level, 5 radiation dissipation time, 6 radiation radius, 7 sound level.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 2 to 1500, reading trait 2 returns another number.

**Extra data on references**

### C15

- claim: A reference can carry twenty slots of extra data per mod, numbered 0 to 19. Slots 0 to 17 hold a number or a form; slots 18 and 19 hold only a string. `SetRefExtraData` is called on a reference and takes slotIndex and value; called with no arguments at all it removes all extra data from the reference. `GetRefExtraData` takes slotIndex and altModIndex (optional) and returns what the slot holds, in the type stored. The data read belongs to the mod of the calling script, or to the mod whose load-order index is passed as altModIndex. `RefHasExtraData` takes altModIndex (optional) and returns 1 when the reference has any extra data of that mod, else 0. The setter's page shows no mod argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRefExtraData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRefExtraData (saved 2026-11-21), https://geckwiki.com/index.php?title=RefHasExtraData (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A value stored in slot 2 by a script of one mod is returned by `GetRefExtraData 2` called without altModIndex from a script of another mod.

**Faction reputation**

### C16

- claim: `GetFactionReputationType` takes faction and returns its reputation form. `SetFactionReputationType` takes faction and newReputation; the example shows that leaving newReputation out sets the reputation to none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionReputationType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFactionReputationType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetFactionReputationType` with only the faction, `GetFactionReputationType` still returns a reputation form.

**Form flags**

### C17

- claim: `GetFormFlag` takes form and flag, an integer bit value, and returns whether the form has that flag; `SetFormFlag` takes form, flag and value. Both came from an older plugin for Fallout 3. The same bit means different things on a reference and on a base form: 1024 is persistent on a reference and quest item on a base form. The pages carry a table of all 32 bit values taken from a record editor and warn against changing any bit the table marks as run-time. Among the values: 1 from a master file, 32 deleted, 1024 quest item or persistent, 2048 initially disabled, 32768 visible when distant. The setter's page adds that with this plugin bit value 4194304 on a cell makes the cell forget the positions of objects that were moved in it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFormFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetFormFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetFormFlag` with 1024 on a persistent reference returns 0.

**Active effects and game settings**

### C18

- claim: `GetActiveEffects` is called on an actor and takes filter (integer, optional). It returns an array of all effects active on the actor. The filter is a mask of 1 object effects, 2 actor effects, 4 ingestibles; without it all kinds are returned.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActiveEffects
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With filter 2 the array holds an effect that an ingestible put on the actor.

### C19

- claim: `GetGameSettings` takes gmstType (0 to 3, optional) and returns an array keyed by setting name with each setting's value. The argument is a mask: 1 includes the numeric settings, whose names start with i or f, and 2 the string settings, whose names start with s. Left out, it counts as 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameSettings
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With gmstType 2 the array has a key that starts with f.

**Pages marked incomplete**

### C20

- claim: The pages of `GetStringHash`, `HasKeywordCond` and `IsPCInCombat` are marked incomplete and carry no description. The first two have an empty syntax line. The page of `IsPCInCombat` gives a syntax with no parameters and an integer result, and files it as a condition function of an older Fallout 3 extender plugin. Nothing else is stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetStringHash
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=HasKeywordCond (saved 2026-11-21), https://geckwiki.com/index.php?title=IsPCInCombat (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The saved page of `GetStringHash` gives a parameter list.

## Compatibility notes

This project's remarks, not claims of the pages. Load-order indexes passed as altModIndex are one byte in the documented interface and are wide here (ADR 0049); extra data must be keyed by the plugin, not by a byte. Form flags are a 32-bit mask in the pages' table; which of them a rebuilt engine honours is a design decision per flag.

## Open questions

- Is the ZoneFlag argument the flag's value (1, 2) or its bit number (0, 1)? The pages show both columns and an example with 1.
- Which ids does `GetExplosionTraitForm` accept: 0 to 4 as the syntax says, or 0 to 6 as the table lists?
- Is the Node argument of `FireWeaponEx` optional? Text and syntax line disagree.
- What does `CrosshairRefInList` return when neither the reference nor its base form is listed?
