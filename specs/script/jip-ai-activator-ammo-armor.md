---
topic: jip-ai-activator-ammo-armor
system: script
status: draft
---

# JIP LN NVSE script functions: AI packages, activators, ammo, animation sequences and armour

## Scope

The functions of the JIP LN plugin filed under the families AI package, activator, actor value (carry weight), ammo effect, ammo, animation and armour, in the order of the register. 37 names. The actor, inventory and miscellaneous functions are in the other jip files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetPackageFlag | https://geckwiki.com/index.php?title=GetPackageFlag | 2026-11-21 |
| GECK Wiki, SetPackageFlag | https://geckwiki.com/index.php?title=SetPackageFlag | 2026-11-21 |
| GECK Wiki, GetActivatorPrompt | https://geckwiki.com/index.php?title=GetActivatorPrompt | 2026-11-21 |
| GECK Wiki, SetActivatorPrompt | https://geckwiki.com/index.php?title=SetActivatorPrompt | 2026-11-21 |
| GECK Wiki, GetActivatorRadioStation | https://geckwiki.com/index.php?title=GetActivatorRadioStation | 2026-11-21 |
| GECK Wiki, SetActivatorRadioStation | https://geckwiki.com/index.php?title=SetActivatorRadioStation | 2026-11-21 |
| GECK Wiki, GetActivatorSoundActivate | https://geckwiki.com/index.php?title=GetActivatorSoundActivate | 2026-11-21 |
| GECK Wiki, GetActivatorSoundLooping | https://geckwiki.com/index.php?title=GetActivatorSoundLooping | 2026-11-21 |
| GECK Wiki, SetActivatorSoundActivate | https://geckwiki.com/index.php?title=SetActivatorSoundActivate | 2026-11-21 |
| GECK Wiki, SetActivatorSoundLooping | https://geckwiki.com/index.php?title=SetActivatorSoundLooping | 2026-11-21 |
| GECK Wiki, GetActivatorWaterType | https://geckwiki.com/index.php?title=GetActivatorWaterType | 2026-11-21 |
| GECK Wiki, SetActivatorWaterType | https://geckwiki.com/index.php?title=SetActivatorWaterType | 2026-11-21 |
| GECK Wiki, MarkActivatorAshPile | https://geckwiki.com/index.php?title=MarkActivatorAshPile | 2026-11-21 |
| GECK Wiki, GetEncumbranceRate | https://geckwiki.com/index.php?title=GetEncumbranceRate | 2026-11-21 |
| GECK Wiki, GetAmmoEffectTraitNumeric | https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric | 2026-11-21 |
| GECK Wiki, SetAmmoEffectTraitNumeric | https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumeric | 2026-11-21 |
| GECK Wiki, AddAmmoEffect | https://geckwiki.com/index.php?title=AddAmmoEffect | 2026-11-21 |
| GECK Wiki, RemoveAmmoEffect | https://geckwiki.com/index.php?title=RemoveAmmoEffect | 2026-11-21 |
| GECK Wiki, GetNthAmmoEffect | https://geckwiki.com/index.php?title=GetNthAmmoEffect | 2026-11-21 |
| GECK Wiki, GetNumAmmoEffects | https://geckwiki.com/index.php?title=GetNumAmmoEffects | 2026-11-21 |
| GECK Wiki, GetAmmoProjectile | https://geckwiki.com/index.php?title=GetAmmoProjectile | 2026-11-21 |
| GECK Wiki, SetAmmoProjectile | https://geckwiki.com/index.php?title=SetAmmoProjectile | 2026-11-21 |
| GECK Wiki, GetAmmoTraitNumeric | https://geckwiki.com/index.php?title=GetAmmoTraitNumeric | 2026-11-21 |
| GECK Wiki, SetAmmoTraitNumeric | https://geckwiki.com/index.php?title=SetAmmoTraitNumeric | 2026-11-21 |
| GECK Wiki, SetAmmoCasing | https://geckwiki.com/index.php?title=SetAmmoCasing | 2026-11-21 |
| GECK Wiki, PlayAnimSequence | https://geckwiki.com/index.php?title=PlayAnimSequence | 2026-11-21 |
| GECK Wiki, GetArmorAudioTemplate | https://geckwiki.com/index.php?title=GetArmorAudioTemplate | 2026-11-21 |
| GECK Wiki, SetArmorAudioTemplate | https://geckwiki.com/index.php?title=SetArmorAudioTemplate | 2026-11-21 |
| GECK Wiki, GetArmorClass | https://geckwiki.com/index.php?title=GetArmorClass | 2026-11-21 |
| GECK Wiki, SetArmorClass | https://geckwiki.com/index.php?title=SetArmorClass | 2026-11-21 |
| GECK Wiki, GetArmorRCT | https://geckwiki.com/index.php?title=GetArmorRCT | 2026-11-21 |
| GECK Wiki, SetArmorRCT | https://geckwiki.com/index.php?title=SetArmorRCT | 2026-11-21 |
| GECK Wiki, GetBipedModelList | https://geckwiki.com/index.php?title=GetBipedModelList | 2026-11-21 |
| GECK Wiki, SetBipedModelList | https://geckwiki.com/index.php?title=SetBipedModelList | 2026-11-21 |
| GECK Wiki, SetBipedModelPathAlt | https://geckwiki.com/index.php?title=SetBipedModelPathAlt | 2026-11-21 |
| GECK Wiki, ToggleBipedSlotVisibility | https://geckwiki.com/index.php?title=ToggleBipedSlotVisibility | 2026-11-21 |
| GECK Wiki, IsArmorAddon | https://geckwiki.com/index.php?title=IsArmorAddon | 2026-11-21 |

## Claims

**AI package flags**

### C1

- claim: `GetPackageFlag` takes package and flagID (0 to 28) and returns 1 or 0 for that flag of the AI package. `SetPackageFlag` takes package, flagID and newValue (0 or 1) and returns the flag. The ids the page lists are: 0 offers services, 1 must reach location, 2 must complete, 3 to 5 lock doors at start, at end, at location, 6 to 8 unlock doors at start, at end, at location, 9 continue if the player is near, 10 once per day, 11 created, 12 skip Fallout behaviour, 13 always run, 14 script package, 17 always sneak, 18 allow swimming, 19 allow falls, 20 armour unequipped, 21 weapons unequipped, 22 defensive combat, 23 weapons drawn, 24 no idle animations, 25 pretend in combat, 26 continue during combat, 27 no combat alert, 28 no warn or attack behaviour.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPackageFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPackageFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetPackageFlag` with id 13 on a package whose always-run option is switched on in the editor returns 0.

### C2

- claim: The setter's page lists the same ids as the getter's except 11 (created) and 14 (script package); no page lists ids 15 and 16. Whether the setter refuses, ignores or accepts those ids is not stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPackageFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPackageFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `SetPackageFlag` with id 11 or 14 changes what `GetPackageFlag` then returns for that id.

**Activators**

### C3

- claim: `GetActivatorPrompt` takes activator (a form) and returns the activation prompt text of that activator as a string; `SetActivatorPrompt` takes prompt (string) and activator. Both syntax lines show an optional calling reference. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActivatorPrompt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActivatorPrompt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetActivatorPrompt` with a new string, `GetActivatorPrompt` on the same activator returns a different string than before.

### C4

- claim: `GetActivatorRadioStation` takes activator and returns the radio station attached to it, a talking activator, as a reference. `SetActivatorRadioStation` takes radioStation and activator. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActivatorRadioStation
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActivatorRadioStation (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The station returned for a radio activator is not the one that the setter last assigned to it.

### C5

- claim: `GetActivatorSoundActivate` and `GetActivatorSoundLooping` take activator and return its activation sound and its looping sound as references. `SetActivatorSoundActivate` and `SetActivatorSoundLooping` take sound and activator and replace the respective sound. All four came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActivatorSoundActivate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetActivatorSoundLooping (saved 2026-11-21), https://geckwiki.com/index.php?title=SetActivatorSoundActivate (saved 2026-11-21), https://geckwiki.com/index.php?title=SetActivatorSoundLooping (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetActivatorSoundLooping`, the activator keeps playing its old looping sound, or `GetActivatorSoundLooping` still returns the old one.

### C6

- claim: `GetActivatorWaterType` takes activatorOrPlaceableWater, a base form, and returns its water type; a reference may be passed, and its base form is then used. `SetActivatorWaterType` takes waterType and activator and sets it; its page names only activators. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActivatorWaterType
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetActivatorWaterType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetActivatorWaterType` given a placeable water form returns no water type, or `SetActivatorWaterType` has no effect on a plain activator.

### C7

- claim: `MarkActivatorAshPile` takes one argument, either an activator base form or a form list of such forms. From then on the game handles each of them as an ash pile, which is what makes the form usable with `AttachAshPileEx` to attach it to an actor reference. The marking is not kept beyond the running game: a mod repeats the call after every restart.
- tag: documented
- source: https://geckwiki.com/index.php?title=MarkActivatorAshPile
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After a restart without calling the function again, an activator marked in the previous session still behaves as an ash pile.

**Carry weight**

### C8

- claim: `GetEncumbranceRate` is called on an actor and returns, as a float written as a percentage such as 87.5, the actor's inventory weight divided by its maximum carry weight. A carry weight value below 1 is read as 1. It works in scripts and in conditions. The player counts as overencumbered above 100.66. The page says it takes into account the perk entry point that changes the weight of light items, and that, before version 56.28, it did not take the one that changes the maximum carry weight into account.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEncumbranceRate
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor carrying exactly half of its maximum weight gets a value other than 50.

**Ammo effects**

### C9

- claim: `GetAmmoEffectTraitNumeric` takes ammoEffect and traitID (0 to 2) and returns a float; `SetAmmoEffectTraitNumeric` takes ammoEffect, traitID and newValue and returns a float. Trait 0 is the effect type (0 damage, 1 damage resistance, 2 damage threshold, 3 spread, 4 weapon condition, 5 fatigue), trait 1 the operation (0 add, 1 multiply, 2 subtract) and trait 2 the value.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Reading trait 1 of an ammo effect that the editor shows as multiplying returns 0 or 2.

**Ammo**

### C10

- claim: `AddAmmoEffect` takes ammo and ammoEffect and `RemoveAmmoEffect` takes the same two; both return 1 on success and 0 otherwise, and the page of the first adds that it works only in scripts. `GetNthAmmoEffect` takes ammo and effectIndex and returns that effect. `GetNumAmmoEffects` takes ammo and returns the number of effects as an integer.
- tag: documented
- source: https://geckwiki.com/index.php?title=AddAmmoEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveAmmoEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthAmmoEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNumAmmoEffects (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `AddAmmoEffect` returns 1, `GetNumAmmoEffects` for that ammo has not grown by one.

### C11

- claim: `GetAmmoProjectile` takes ammo and returns its projectile. `SetAmmoProjectile` takes ammo and newProjectile and replaces it; the page's example without newProjectile leaves the ammo with no projectile.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoProjectile
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAmmoProjectile (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetAmmoProjectile`, `GetAmmoProjectile` returns the old projectile.

### C12

- claim: `GetAmmoTraitNumeric` takes ammo and traitID and returns a float; `SetAmmoTraitNumeric` takes ammo, traitID and newValue. The page lists the traits as 0 speed, 1 projectiles per shot, 2 percent of ammo consumed and 3 clip rounds, while its syntax line limits the id to 0 to 2.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAmmoTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAmmoTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: `GetAmmoTraitNumeric` with id 3 returns the clip size of the ammo, or fails.

### C13

- claim: `SetAmmoCasing` (version 57.15) takes ammoType and casingItem and sets which item is the casing of that ammo. Each shot fired with the ammo may, by chance, put one casing item among the player's items. The page's example without casingItem leaves the ammo with no casing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAmmoCasing
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Firing ammo with a casing set never adds the casing item to the player's inventory over many shots.

**Animation sequences**

### C14

- claim: `PlayAnimSequence` is called on a reference and takes sequenceName (string) and nodeName (string, optional); it returns 1 on success and 0 otherwise. It plays a named animation sequence of the caller's loaded model. The model must define the sequence in an animation controller, and the function searches for that controller at the model's root unless nodeName names another node to search at. Called on an actor it also accepts, as sequenceName, the path of a `.kf` file written from the meshes folder onward, and so reaches every variant of every animation group the actor has. The page names two things `PlayGroup` cannot do and this function can: play a sequence that belongs to no animation group, and start from a node that is not the root.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayAnimSequence
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Calling it with the name of a sequence that the model defines returns 0 and nothing plays.

**Armour**

### C15

- claim: `GetArmorAudioTemplate` takes armorForm and returns the armour form it uses as audio template. `SetArmorAudioTemplate` takes armorForm and audioTemplate; without the second argument the template is cleared.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorAudioTemplate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetArmorAudioTemplate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetArmorAudioTemplate` called with one argument leaves the previous template in place.

### C16

- claim: `GetArmorClass`, short form `GetAC`, takes armor (a form, optional) and may be called on an actor; it returns 0 none, 1 light, 2 medium or 3 heavy. Without armor it looks at the upper-body armour the caller wears. A result of 0 never stands for a class. It signals one of two things: nothing is worn on the upper body, or the call went wrong, as when the form given is not valid. It came from the older Lutana plugin. `SetArmorClass` takes armor and class (1 to 3).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorClass
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetArmorClass (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetArmorClass` on an actor wearing a heavy upper-body armour returns a value other than 3.

### C17

- claim: `GetArmorRCT` takes armor and returns, as a string, the path of the ragdoll constraint template file of that armour. `SetArmorRCT` takes armor and RCTPath; the path starts at the meshes folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetArmorRCT
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetArmorRCT (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetArmorRCT` relative to the meshes folder is not returned by `GetArmorRCT`.

### C18

- claim: `GetBipedModelList`, short form `GetBMList`, takes armor, which may be an armour or a weapon form, and returns its biped model list. `SetBipedModelList`, short form `SetBMList`, takes armor and formList. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBipedModelList
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetBipedModelList (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetBipedModelList` on a weapon form fails.

### C19

- claim: `SetBipedModelPathAlt` takes armor, modelSlot (0 to 3), filePath (a formatted string) and up to 20 format values, and sets the model file path of that slot, relative to the meshes folder. Slot 0 is the male biped model, 1 the female biped model, 2 the male world model and 3 the female world model. The page says it does the same as `SetBipedModelPathEx`, which it describes as partly or fully broken when it was written.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetBipedModelPathAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After the call the armour still uses its old model file in the given slot.

### C20

- claim: `ToggleBipedSlotVisibility` takes slotID (0 to 19) and toggle (1 or 0, optional) and returns the visibility of that slot in first person. Without toggle it only reports. Normally only the upper body, both hands and the Pip-Boy slots show in first person; this function overrides that. Items already worn change only after the player's equipped models are reloaded with `ReloadEquippedModels`. The slot ids are the equipment slots 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 body add-ons 1 to 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleBipedSlotVisibility
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With slot 10 switched on, a hat worn by the player stays hidden in first person after the models are reloaded.

### C21

- claim: `IsArmorAddon` takes BaseItem and returns 1 when that form is an armour addon. Armour addons carry the same type code as armour, 24, so the type code cannot tell them apart; this function can.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsArmorAddon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsArmorAddon` returns 1 for an ordinary armour form.

## Compatibility notes

Forms are passed as references throughout; ADR 0049 makes them wide, and nothing on these pages depends on their width. The slot, flag and trait numbers are small and stay as given.

## Open questions

- Does `SetPackageFlag` refuse, ignore or accept the ids 11 and 14, which only its counterpart lists?
- Is the id range of the ammo trait functions 0 to 2 or 0 to 3? The page's syntax line and its table disagree.
- Which form is used when `GetActivatorPrompt` and its siblings are called on a reference without an activator argument? The pages show an optional reference and no rule.
