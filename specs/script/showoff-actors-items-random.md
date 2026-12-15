---
topic: showoff-actors-items-random
system: script
status: draft
---

# ShowOff NVSE script functions: actor and item helpers, lists, seeded random numbers, player state and projectiles

## Scope

The functions of ShowOff NVSE that earlier files left out, across the families Actor Value, Animation, Array, Challenge, Compass, Condition, Crosshair, Debugging, Explosion, Game Effect, GameSetting, Inventory, List, Math, Message, Player, Projectile, Savebaked, String, Time and VATS and the names without a family, without the two pickpocket functions, which wait for a second read in their own file. 61 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetActorValueName | https://geckwiki.com/index.php?title=GetActorValueName | 2026-11-21 |
| GECK Wiki, GetCalculatedAPCost | https://geckwiki.com/index.php?title=GetCalculatedAPCost | 2026-11-21 |
| GECK Wiki, ForceHitStaggerReaction | https://geckwiki.com/index.php?title=ForceHitStaggerReaction | 2026-11-21 |
| GECK Wiki, ForceRecoilAnim | https://geckwiki.com/index.php?title=ForceRecoilAnim | 2026-11-21 |
| GECK Wiki, GetEquippedItems | https://geckwiki.com/index.php?title=GetEquippedItems | 2026-11-21 |
| GECK Wiki, GetNumBrokenEquippedItems | https://geckwiki.com/index.php?title=GetNumBrokenEquippedItems | 2026-11-21 |
| GECK Wiki, GetEquippedWeapon | https://geckwiki.com/index.php?title=GetEquippedWeapon | 2026-11-21 |
| GECK Wiki, GetEquippedWeaponRef | https://geckwiki.com/index.php?title=GetEquippedWeaponRef | 2026-11-21 |
| GECK Wiki, GetEquippedItemRefForItem | https://geckwiki.com/index.php?title=GetEquippedItemRefForItem | 2026-11-21 |
| GECK Wiki, GetPosArray | https://geckwiki.com/index.php?title=GetPosArray | 2026-11-21 |
| GECK Wiki, PlaceAtReticleAlt | https://geckwiki.com/index.php?title=PlaceAtReticleAlt | 2026-11-21 |
| GECK Wiki, SetEnableParent | https://geckwiki.com/index.php?title=SetEnableParent | 2026-11-21 |
| GECK Wiki, IsReferenceCloned | https://geckwiki.com/index.php?title=IsReferenceCloned | 2026-11-21 |
| GECK Wiki, GetChallengeProgress | https://geckwiki.com/index.php?title=GetChallengeProgress | 2026-11-21 |
| GECK Wiki, GetCompassTargets | https://geckwiki.com/index.php?title=GetCompassTargets | 2026-11-21 |
| GECK Wiki, GetSpellUsageNumEx | https://geckwiki.com/index.php?title=GetSpellUsageNumEx | 2026-11-21 |
| GECK Wiki, ConditionPrint | https://geckwiki.com/index.php?title=ConditionPrint | 2026-11-21 |
| GECK Wiki, GetShowOffDebugMode | https://geckwiki.com/index.php?title=GetShowOffDebugMode | 2026-11-21 |
| GECK Wiki, SetShowOffDebugMode | https://geckwiki.com/index.php?title=SetShowOffDebugMode | 2026-11-21 |
| GECK Wiki, IsBaseForm | https://geckwiki.com/index.php?title=IsBaseForm | 2026-11-21 |
| GECK Wiki, IsOutsideMainThread | https://geckwiki.com/index.php?title=IsOutsideMainThread | 2026-11-21 |
| GECK Wiki, DumpFormList | https://geckwiki.com/index.php?title=DumpFormList | 2026-11-21 |
| GECK Wiki, GetExplosionHitDamage | https://geckwiki.com/index.php?title=GetExplosionHitDamage | 2026-11-21 |
| GECK Wiki, SetExplosionHitDamage | https://geckwiki.com/index.php?title=SetExplosionHitDamage | 2026-11-21 |
| GECK Wiki, ModNumericGameSetting | https://geckwiki.com/index.php?title=ModNumericGameSetting | 2026-11-21 |
| GECK Wiki, GetItemHotkeyIconPath | https://geckwiki.com/index.php?title=GetItemHotkeyIconPath | 2026-11-21 |
| GECK Wiki, SetItemHotkeyIconPath | https://geckwiki.com/index.php?title=SetItemHotkeyIconPath | 2026-11-21 |
| GECK Wiki, ListAddArray | https://geckwiki.com/index.php?title=ListAddArray | 2026-11-21 |
| GECK Wiki, ListAddList | https://geckwiki.com/index.php?title=ListAddList | 2026-11-21 |
| GECK Wiki, SetRandomizerSeed | https://geckwiki.com/index.php?title=SetRandomizerSeed | 2026-11-21 |
| GECK Wiki, SetSeedUsingForm | https://geckwiki.com/index.php?title=SetSeedUsingForm | 2026-11-21 |
| GECK Wiki, GetRandomizerSeed | https://geckwiki.com/index.php?title=GetRandomizerSeed | 2026-11-21 |
| GECK Wiki, AdvanceSeed | https://geckwiki.com/index.php?title=AdvanceSeed | 2026-11-21 |
| GECK Wiki, RandSeeded | https://geckwiki.com/index.php?title=RandSeeded | 2026-11-21 |
| GECK Wiki, GetRandomPercentSeeded | https://geckwiki.com/index.php?title=GetRandomPercentSeeded | 2026-11-21 |
| GECK Wiki, ApplyEasingAlt | https://geckwiki.com/index.php?title=ApplyEasingAlt | 2026-11-21 |
| GECK Wiki, GetIsPlayerOverencumbered | https://geckwiki.com/index.php?title=GetIsPlayerOverencumbered | 2026-11-21 |
| GECK Wiki, GetIsActivationPromptShown | https://geckwiki.com/index.php?title=GetIsActivationPromptShown | 2026-11-21 |
| GECK Wiki, IsPlayerLookingAround | https://geckwiki.com/index.php?title=IsPlayerLookingAround | 2026-11-21 |
| GECK Wiki, GetNumQueuedCornerMessages | https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages | 2026-11-21 |
| GECK Wiki, PlayerHasNightVisionActive | https://geckwiki.com/index.php?title=PlayerHasNightVisionActive | 2026-11-21 |
| GECK Wiki, GetPCHasSleepWaitOverride | https://geckwiki.com/index.php?title=GetPCHasSleepWaitOverride | 2026-11-21 |
| GECK Wiki, SetPCHasSleepWaitOverride | https://geckwiki.com/index.php?title=SetPCHasSleepWaitOverride | 2026-11-21 |
| GECK Wiki, SetIsPCAMurderer | https://geckwiki.com/index.php?title=SetIsPCAMurderer | 2026-11-21 |
| GECK Wiki, RefillPlayerAmmo | https://geckwiki.com/index.php?title=RefillPlayerAmmo | 2026-11-21 |
| GECK Wiki, GetProjectileRefIsStuck | https://geckwiki.com/index.php?title=GetProjectileRefIsStuck | 2026-11-21 |
| GECK Wiki, SetForceDrawHitscanProjectiles | https://geckwiki.com/index.php?title=SetForceDrawHitscanProjectiles | 2026-11-21 |
| GECK Wiki, SetProjectileTracerChanceOverride | https://geckwiki.com/index.php?title=SetProjectileTracerChanceOverride | 2026-11-21 |
| GECK Wiki, SpawnTracingProjectile | https://geckwiki.com/index.php?title=SpawnTracingProjectile | 2026-11-21 |
| GECK Wiki, IsAiming | https://geckwiki.com/index.php?title=IsAiming | 2026-11-21 |
| GECK Wiki, IsBlockingOrAiming | https://geckwiki.com/index.php?title=IsBlockingOrAiming | 2026-11-21 |
| GECK Wiki, FreezeAmmoRegen | https://geckwiki.com/index.php?title=FreezeAmmoRegen | 2026-11-21 |
| GECK Wiki, GetVATSMaxEngageDistance | https://geckwiki.com/index.php?title=GetVATSMaxEngageDistance | 2026-11-21 |
| GECK Wiki, HighlightAdditionalReferenceAlt | https://geckwiki.com/index.php?title=HighlightAdditionalReferenceAlt | 2026-11-21 |
| GECK Wiki, GetAddedItemRefShowOff | https://geckwiki.com/index.php?title=GetAddedItemRefShowOff | 2026-11-21 |
| GECK Wiki, ClearShowoffSavedData | https://geckwiki.com/index.php?title=ClearShowoffSavedData | 2026-11-21 |
| GECK Wiki, ToANSIChar | https://geckwiki.com/index.php?title=ToANSIChar | 2026-11-21 |
| GECK Wiki, PatchFreezeTime | https://geckwiki.com/index.php?title=PatchFreezeTime | 2026-11-21 |
| GECK Wiki, GetActorFadeState | https://geckwiki.com/index.php?title=GetActorFadeState | 2026-11-21 |
| GECK Wiki, GetCalculatedActorSpread | https://geckwiki.com/index.php?title=GetCalculatedActorSpread | 2026-11-21 |
| GECK Wiki, IsFormLoading | https://geckwiki.com/index.php?title=IsFormLoading | 2026-11-21 |

## Claims

**Actor values and action points**

### C1

- claim: `GetActorValueName`, short `GetAVName`, takes an actor value and returns its name as a string; a script can hand it a number in an inline expression, and the page's example gets the name of value 1 that way. `GetCalculatedAPCost`, also `GetCalculatedWeaponAttackAPCost`, takes whatAttack (integer) and weaponOverride (a weapon base form, optional) and returns as an integer the action points the player would pay for that targeting-mode attack with the equipped weapon, with the fists when none is equipped, or with the override weapon when one is given. whatAttack 0 is the normal attack. 1 is the first special attack: the melee weapon's own special attack, or for unarmed weapons the uppercut or stomp, priced by a game setting. 2 is the second special attack, the cross of unarmed weapons, priced by another game setting. 1 and 2 are not reliable outside the targeting mode.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCalculatedAPCost (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCalculatedAPCost 0` with a weapon override returns the cost of the equipped weapon when the two weapons' costs differ.

**Animations**

### C2

- claim: `ForceHitStaggerReaction`, short `ForceHitReaction`, is called on an actor and takes checkForIgnoreCrippledLimbsAV (0 or 1, default 0); it makes the actor play the stagger animation for the limb just hit and returns 1 on success. It works only inside a handler of a hit event and only when the hit has a location. Only stagger animations whose conditions test `GetForceHitReaction` respond, and the game sets those up for third person only. With the argument at 1 nothing plays for an actor whose ignore-crippled-limbs value is above 0. `ForceRecoilAnim` is called on an actor, takes nothing and makes it play the weapon recoil animation, which as a rule exists for melee and unarmed weapons only; it does nothing while a stagger animation plays, and returns 1 on success. Both are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceHitStaggerReaction
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ForceRecoilAnim (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ForceHitStaggerReaction` called outside any hit event handler returns 1.

**Equipped items**

### C3

- claim: `GetEquippedItems` is called on an actor and takes filterFlags (integer, optional); it returns an array of the base forms the actor has equipped, each once even when it fills several slots. With no flags, or 0, every playable equipped item is returned. `GetNumBrokenEquippedItems`, short `GetNumBrokenEq` from version 1.25, takes healthPercThreshold (integer) and flagsMask (integer), both optional, and returns how many equipped items are broken: at or under the threshold in percent of condition, 0 by default. It may be a condition. The page reports that weapons with a mod that raises maximum condition are not counted correctly. Both use the same mask. Slot bits: 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 body addons 1 to 3. Further bits: 20 leave out unplayable items, 21 leave out quest items, 22 leave out items without a slot.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedItems
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumBrokenEquippedItems (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNumBrokenEquippedItems 30 32` returns 1 for an actor whose only equipped weapon is at 50 percent.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: `GetEquippedWeapon` is called on an actor and returns the base form of its equipped weapon, and the fists weapon form when none is equipped, which is its difference from asking for the weapon slot's object. `GetEquippedWeaponRef` returns the equipped weapon as an inventory reference, 0 when there is none. `GetEquippedItemRefForItem` is called on an actor and takes itemOrFormlist; when the actor has that item equipped it returns it as an inventory reference, else 0, and from version 1.51 a form list gives the first item of the list that is equipped. That last one is for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedWeapon
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetEquippedWeaponRef (saved 2026-11-21), https://geckwiki.com/index.php?title=GetEquippedItemRefForItem (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetEquippedWeapon` on an unarmed actor returns 0.

**Position and placing**

### C5

- claim: `GetPosArray` is called on a reference and returns an array of its X, Y and Z position in that order. `PlaceAtReticleAlt` is called on a reference and takes formToPlace, count (integer), minDistance, maxDistance and healthPercent (floats), and places the form at the spot the crosshair points at; it is for scripts only. `SetEnableParent`, short `SetParentRef`, is called on a reference and takes newParent (a reference, optional); it makes that reference the enable parent, and without one, or with a null one, removes the enable parent. `IsReferenceCloned` is called on a reference and returns 1 when it was made during play, such as an item dropped from an inventory; the test is that its form id has the prefix kept for forms made at run time.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPosArray
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=PlaceAtReticleAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=SetEnableParent (saved 2026-11-21), https://geckwiki.com/index.php?title=IsReferenceCloned (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetEnableParent` without an argument, disabling the old parent still disables the reference.

**Challenges, compass and effects**

### C6

- claim: `GetChallengeProgress` takes challenge and returns the player's progress on it as an integer; it may be a condition. For a completed challenge it returns the top threshold when the challenge is not recurring, and for a recurring one it starts again at 0 and counts up. `GetCompassTargets` takes includeWhat (0, 1 or 2, default 0) and returns an array of the player's compass targets: all, only hostile actors, or only detected actors. It moved here from JohnnyGuitar and lost that version's argument for skipping invisible targets: only targets the compass really shows count. The page reports that it sometimes returns invalid forms, perhaps only on some machines. `GetSpellUsageNumEx` is called on an actor and takes an ingestible that carries a usage monitor effect; it returns as a float the number of uses multiplied by the effect's magnitude. Unlike the base game's `GetSpellUsageNum` it answers also when the effect is not active, and it follows a monitor that is set to fall with time. It may be a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChallengeProgress
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCompassTargets (saved 2026-11-21), https://geckwiki.com/index.php?title=GetSpellUsageNumEx (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetChallengeProgress` for a completed challenge that is not recurring returns 0.

**Debugging**

### C7

- claim: `ConditionPrint` takes nothing, always returns 1 and prints a console line that names the reference the game handed to the condition, with its form id and, when the reference has one and editor ids are loaded, its editor id; it exists to see when a condition list is evaluated. `SetShowOffDebugMode` takes isDebugEnabled (0 or 1) and turns the plugin's own debug messages on or off; `GetShowOffDebugMode` returns the setting. `IsBaseForm` takes a reference variable and returns 1 when it holds a valid base form. `IsOutsideMainThread` returns 1 when the script runs outside the game's main thread, which as a rule happens only in some event handlers; printing there can end the game abnormally while debug text is on. `DumpFormList`, short `FListDump`, takes a form list, fileName (string, optional) and bAppend (0 or 1, optional): without a file name it prints the list to the console, else it writes to that file in the game folder, creating it when missing, adding to it when bAppend is left out or 1, and replacing its text otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=ConditionPrint
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetShowOffDebugMode (saved 2026-11-21), https://geckwiki.com/index.php?title=SetShowOffDebugMode (saved 2026-11-21), https://geckwiki.com/index.php?title=IsBaseForm (saved 2026-11-21), https://geckwiki.com/index.php?title=IsOutsideMainThread (saved 2026-11-21), https://geckwiki.com/index.php?title=DumpFormList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `DumpFormList` with a file name and bAppend 0 keeps the file's earlier text.

**Explosions and game settings**

### C8

- claim: `GetExplosionHitDamage` takes nothing and returns as a float the damage about to be dealt by the explosion that raised the plugin's explosion-hit event; `SetExplosionHitDamage` takes newDamage (float) and changes it, after which the getter returns the new figure. Neither can be used outside that event. `ModNumericGameSetting` takes settingName (string) and valueModifier (float), adds the modifier to that numeric game setting and returns 1, or 0 when it fails, as when no setting has that name.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionHitDamage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionHitDamage (saved 2026-11-21), https://geckwiki.com/index.php?title=ModNumericGameSetting (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ModNumericGameSetting` with a name no setting has returns 1.

**Item icons and lists**

### C9

- claim: `SetItemHotkeyIconPath` takes item and newPath (string) and sets a texture that replaces the item's icon in the hotkey menu; an empty string removes the override. `GetItemHotkeyIconPath` takes item and bOnlyReturnOverride (integer, default 0) and returns the override when there is one, else the item's regular icon path; with the argument at 1 it returns the override or an empty string. `ListAddArray`, also `AddArrayToFormList`, takes formlist, array and index (optional) and inserts the array's forms into the list at that index, at the end without one, in key order; elements that are not valid forms are skipped. `ListAddList`, also `AddFormListToFormList`, takes destinationList, sourceList and index (optional) and inserts the source's forms in their order. Both return 1 on success and 0 on an error, and change the list as repeated `ListAddForm` calls would, so the change is not kept in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetItemHotkeyIconPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetItemHotkeyIconPath (saved 2026-11-21), https://geckwiki.com/index.php?title=ListAddArray (saved 2026-11-21), https://geckwiki.com/index.php?title=ListAddList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ListAddArray` with an array holding two numbers and two forms makes the list four longer.

**Seeded random numbers**

### C10

- claim: Each mod has its own seed for the plugin's seeded generator, which touches no other source of random numbers. `SetRandomizerSeed`, short `SetSeed`, takes seedValue (unsigned integer, optional), sets the calling mod's seed and starts its sequence over; with no value or 0 the default seed 5489 is used. `SetSeedUsingForm`, short `SetFormSeed`, takes seedForm and uses that form's id as the seed, the default seed when the form is not valid. `GetRandomizerSeed`, short `GetSeed`, returns the calling mod's seed and is documented to return -1 when none is set, with a warning on the page that this case does not work as described at present. `AdvanceSeed` takes numIncrement (unsigned integer) and skips that many numbers of the sequence, as if they had been drawn and thrown away; it returns 0 when the mod has no seed, else 1.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetRandomizerSeed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetSeedUsingForm (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRandomizerSeed (saved 2026-11-21), https://geckwiki.com/index.php?title=AdvanceSeed (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two runs that set the same seed and then draw five numbers with the same bounds give different numbers.

### C11

- claim: `RandSeeded`, also `GenerateSeededRandomNumber`, takes Minimum and Maximum (unsigned integers) and returns the next number of the calling mod's sequence scaled into that range, both ends included. Minimum above Maximum is documented to return -1, with a note that the check is not in place and the call ends the game abnormally. `GetRandomPercentSeeded` takes nothing and returns a number from 1 to 100, the same as `RandSeeded` with 1 and 100; the base game's `GetRandomPercent` gives 0 to 99. A mod without a seed gets the default seed on its first draw, so its numbers are the same on every run. `ApplyEasingAlt`, short `EaseAlt`, takes input (float, 0 to 1), easingFuncCode and easingMode and returns the eased value, or -1 on failure. Codes: 0 sine, 1 quadratic, 2 cubic, 3 quartic, 4 quintic, 5 circular, 6 exponential, 7 back, 8 elastic, 9 bounce. Modes: 0 ease in, 1 ease out, 2 both. It is for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=RandSeeded
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRandomPercentSeeded (saved 2026-11-21), https://geckwiki.com/index.php?title=ApplyEasingAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `RandSeeded 1 6` never returns 6 in a thousand draws.
- engine: do not reproduce: the fixed behaviour is the target

**Player state**

### C12

- claim: `GetIsPlayerOverencumbered`, short `IsPCOverencumbered`, takes ignoreGodMode (default 0) and returns 1 when the player carries too much; in god mode the player counts as not overencumbered unless the argument is non-zero. It takes in the perk entry points that lighten items and change the carry limit. `GetIsActivationPromptShown` returns 1 while an activation prompt is on screen. `IsPlayerLookingAround` returns 1 while the player is turning the camera, and respects a control lock that disables looking. `GetNumQueuedCornerMessages` returns how many corner messages are queued, the one on screen included. `PlayerHasNightVisionActive` returns 1 while night vision is on, as when aiming at night through a scope that has the night vision flag. All five may be conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetIsPlayerOverencumbered
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetIsActivationPromptShown (saved 2026-11-21), https://geckwiki.com/index.php?title=IsPlayerLookingAround (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages (saved 2026-11-21), https://geckwiki.com/index.php?title=PlayerHasNightVisionActive (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetNumQueuedCornerMessages` returns 0 while one corner message is on screen and none waits.

### C13

- claim: `SetPCHasSleepWaitOverride` takes 0 or 1; 1 sets the flag that stops the player from sleeping or waiting and 0 clears it. The flag is kept in the save, is the one `EnableFastTravel` changes too, and is apart from the flag a cell can carry; the refusal message is the game's text for not being able to wait in the cell. `GetPCHasSleepWaitOverride` returns 1 while the flag is set. `SetIsPCAMurderer` takes isMurderer (0 or 1) and sets whether the player counts as a murderer. `RefillPlayerAmmo` takes numAmmoToAdd and gives the player that much ammunition for the equipped weapon, of the equipped ammunition type or else the weapon's default, filling the magazine first and putting the rest in reserve; it does not work for weapons with regenerating ammunition. Its page marks it as deprecated in favour of `RefillAmmo` of another plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCHasSleepWaitOverride
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPCHasSleepWaitOverride (saved 2026-11-21), https://geckwiki.com/index.php?title=SetIsPCAMurderer (saved 2026-11-21), https://geckwiki.com/index.php?title=RefillPlayerAmmo (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetPCHasSleepWaitOverride 1`, a save and a load, `GetPCHasSleepWaitOverride` returns 0.

**Projectiles and weapons**

### C14

- claim: `GetProjectileRefIsStuck` is called on a projectile reference and returns 1 when its stuck flag is set; the page warns that the flag shows up on projectiles one would not expect and advises filtering. `SetForceDrawHitscanProjectiles` takes forceDraw (integer, default -1): 1 makes instant-hit projectiles be drawn as in the targeting mode, 0 restores the game's behaviour, -1 or no argument changes nothing; it returns whether drawing was forced before the call. `SetProjectileTracerChanceOverride` takes chanceOverride (integer, default -2): -1 removes the override, 0 never draws tracers, 1 always draws them for projectiles whose base form has a tracer chance above 0, -2 or lower or no argument changes nothing; it returns the override as it was before the call. `SpawnTracingProjectile` is called on a projectile reference and takes projToSpawn, ignoreGravity (default 1) and copyDataFromSourceProjectile (default 0); it creates a projectile that follows the calling one, with its position and rotation, and with the last argument set also its source reference and weapon, and returns the new reference. All four are for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileRefIsStuck
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetForceDrawHitscanProjectiles (saved 2026-11-21), https://geckwiki.com/index.php?title=SetProjectileTracerChanceOverride (saved 2026-11-21), https://geckwiki.com/index.php?title=SpawnTracingProjectile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetForceDrawHitscanProjectiles` without an argument changes what the next call without an argument returns.

### C15

- claim: `IsAiming` is called on an actor and returns 1 while it aims or zooms. `IsBlockingOrAiming` returns 1 while it aims, zooms or holds a block. `FreezeAmmoRegen` takes toggle (1 or 0, optional), stops or resumes the regeneration of ammunition and returns whether it was frozen before; without the argument it only reports. `GetVATSMaxEngageDistance` returns as a float the greatest distance at which the targeting mode engages, and takes into account a setting of a well-known tweaks plugin that ties it to weapon range; it is for scripts only.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsAiming
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsBlockingOrAiming (saved 2026-11-21), https://geckwiki.com/index.php?title=FreezeAmmoRegen (saved 2026-11-21), https://geckwiki.com/index.php?title=GetVATSMaxEngageDistance (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `FreezeAmmoRegen` without an argument, called twice in a row, returns two different values.

**Highlights, events and saved data**

### C16

- claim: `HighlightAdditionalReferenceAlt` is called on a reference and takes checkInvisibility (default 1) and setFlashing (default 1); it draws the flickering targeting-mode highlight over the reference and returns 1 on success. With the first argument on it refuses a target that is invisible and that the player's perks do not reveal. Several references can be highlighted, the last one flashing unless setFlashing is 0, and the highlight lasts for the session. `GetAddedItemRefShowOff`, short `GetAddedItemRefSO`, is for a handler of the plugin's item-added event and returns the added item as a world reference or an inventory reference. `ClearShowoffSavedData` takes an unused first argument (0) and auxTimers: 1 deletes the calling mod's own permanent private auxiliary timers, 2 all permanent public ones; deleted data is not written to the save. `ToANSIChar` takes Scancode (integer) and ignoreShift and returns the character that key gives under the user's keyboard layout, the unshifted one when ignoreShift is set, else according to the Shift key's state. `PatchFreezeTime` takes nothing and is described as unfinished: it lets new cells load while the player walks during a time freeze.
- tag: documented
- source: https://geckwiki.com/index.php?title=HighlightAdditionalReferenceAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAddedItemRefShowOff (saved 2026-11-21), https://geckwiki.com/index.php?title=ClearShowoffSavedData (saved 2026-11-21), https://geckwiki.com/index.php?title=ToANSIChar (saved 2026-11-21), https://geckwiki.com/index.php?title=PatchFreezeTime (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `ToANSIChar 2 1` returns the shifted character while Shift is held.

**Pages without content**

### C17

- claim: The saved pages of `GetActorFadeState`, `GetCalculatedActorSpread` and `IsFormLoading` are marked incomplete and hold an empty syntax line and no description. Nothing about arguments or results is documented there.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorFadeState
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetCalculatedActorSpread (saved 2026-11-21), https://geckwiki.com/index.php?title=IsFormLoading (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: One of the three saved pages names an argument.

## Compatibility notes

This project's remarks, not claims of the pages. Seeded sequences are only useful to mods if the same seed gives the same numbers in a rebuild as in the original plugin; the pages name the default seed but not the generator, so matching sequences needs an observation of drawn numbers for known seeds. The prefix that marks forms made at run time follows this project's wide form ids (ADR 0049).

## Open questions

- Which generator and which scaling into the range do the seeded functions use?
- What does `GetRandomizerSeed` return today when no seed is set?
- What do minDistance and maxDistance of `PlaceAtReticleAlt` do when nothing is hit within them?
