---
topic: settings-combat-3
system: tweaks
status: draft
---

# lStewieAl's Tweaks settings: weapons, aiming, reloading, ammunition, V.A.T.S. and damage, part 3 of 3

## Scope

What each documented setting of this group changes, in plain words, from the plugin's readme for version 9.87. A key in backticks at the start of a claim is a key of section `Tweaks` unless the claim says otherwise; option keys name their section. Every main switch is 0 unless the claim says otherwise. The settings model is in identity-and-settings-model; the key register is in the ini-register files.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, lStewieAl's Tweaks and Engine Fixes, documentation tab (readme for version 9.87) | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 |

## Claims

### C1

- claim: `bSilentSneakPowerAttacks` makes melee and unarmed power attacks by a sneaking player silent.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C2

- claim: `bPowerAttackIfBlocking` removes the wait before a melee power attack while blocking. Option in section `Power Attack If Blocking`: `bOnlyIfBlocking` allows power attacks only out of a block.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C3

- claim: `bWeaponImpactEffects` gives sparks and an impact sound when a weapon that an actor holds or carries holstered is hit.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C4

- claim: `bExplosionRadiusBuff` changes how explosion damage falls off: full damage within the inner 30 percent of the radius and at least 20 percent at the edge. Options in section `Explosion Formula`: `fInnerRadius` (the part with full damage), `fOuterRadiusDamage` (the share at the edge), `bAffectPlayer`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C5

- claim: `bReloadingWithNoAmmoSwapsAmmoTypes` switches to another ammunition type when a reload finds none of the current type.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C6

- claim: `bEnteringVATSDoesntUnholsterWeapon` leaves the weapon holstered when V.A.T.S. is used and left without a chosen target.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C7

- claim: `bPowerArmorScalesLimbDamage` scales limb damage for wearers of power armour. Options in section `Power Armor Scales Limb Damage`: `fHeadScale` with a power armour helmet; `fLimbScale` with a power armour body piece; `iMode` is 1 for other actors, 2 for the player, 3 for both.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C8

- claim: `bPreventHittingHolsteredWeapons` lets projectiles pass through a weapon an actor carries holstered. Options in section `Shoot Through Weapons`: `bIgnoreUnholstered` also passes through drawn weapons, which rules out disarming by shot; `bAllowHitsInVATS` keeps weapons hittable in V.A.T.S.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C9

- claim: `bSplashDamageTorsoGibbing` gives the area damage of a projectile a chance to burst the torso the way the game's gore perk does.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C10

- claim: With `bVATSAPDisplayIncludesReloadCost` on, when a queued V.A.T.S. shot would empty the magazine, the displayed action point cost also counts the game setting `fActionPointsReload`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C11

- claim: `bTargetProjectilesInVATS` lets V.A.T.S. target projectiles; the shown chance counts distance and skill and not how visible the projectile is. Option in section `VATS Target Projectiles`: `bMines`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C12

- claim: `bAutoWeaponJamWhileFiring` lets an automatic weapon jam on any shot of a burst; in the game only the first shot can. The jam chances themselves stay with the game settings whose names start with `fWeaponConditionJam`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C13

- claim: `bChanceBasedKillcams` plays a kill camera for the last enemy of a group only by chance. Option in section `Killcam`: `fChance` in percent.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C14

- claim: `bCripplingDoesntDisarm` keeps actors from dropping their weapon when an arm is crippled.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C15

- claim: `bAmmoBurstCaseCountFix` gives a chance of more than one casing from a weapon that uses more than one round per shot.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C16

- claim: `bStrengthAffectsAllThrowables` applies the game setting `fThrowingStrengthPenalty` to grenades and mines too.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C17

- claim: `bVATSTargetPlayerProjectiles` lets V.A.T.S. target projectiles the player fired.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C18

- claim: `bPerksAffectFistWeaponSpeed` lets perks for attack speed apply to bare fists.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C19

- claim: `bVATSDequeueWeaponShotsOnDisarm` drops queued V.A.T.S. shots at a target's weapon once the target is disarmed.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C20

- claim: `bSemiAutoQueue` remembers a trigger pull made shortly before a semi-automatic shot ends and fires again. Options in section `Firing Queue`, in seconds: `fQueuePreAnimEnd` is the window before the end of the firing animation, 0.5 in the game; `fQueuePreAttackTextKey` is a window before the animation's attack text key, which the game does not have (0).
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C21

- claim: `bNPCsTakeLimbFallDamage` makes falls damage the limbs of other actors.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C22

- claim: `bFallDeathsCauseDismemberment` tears off or bursts the legs of an actor killed by a fall.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C23

- claim: `bHiddenFragsFix` lets explosives that an actor has equipped and that are flagged unplayable be shot to set them off.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C24

- claim: `bGodModePreventsJamAnims` removes weapon jam animations for a player in god mode.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C25

- claim: `bVATSIgnoreNonExplosiveProjectiles` keeps V.A.T.S. from targeting projectiles that do not explode.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C26

- claim: `bUseHitLocationInCinematicKillcams` aims the cinematic kill camera outside V.A.T.S. at the body part that was hit.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C27

- claim: `bVATSThrowablesUseVisibility` scales the shown chance for thrown weapons other than grenades by how visible the body part is.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C28

- claim: `bVATSStopFollowingDeadTargets` stops the player from turning after a target once it is dead.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C29

- claim: `bHostilesPrioritizePlayer` makes attackers prefer the player over companions. Options in section `Hostiles Prioritize Player`: `fSwapToPlayerChanceStartCombat` and `fSwapToPlayerChanceMidCombat` are the chances of switching target from a companion to the player; `iPlayerDetectionThreshold` is the detection level needed for it.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C30

- claim: `bHoldToHolsterMeleeWeapons` stops a short press of reload from holstering melee and unarmed weapons.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

### C31

- claim: `bAmmoSwapWindowMatchesReloadTime` allows a change of ammunition type during the whole reload animation and not only for the time of the game setting `fPlayerAmmoSwapTimer`.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the named key switched on in the original game with the plugin loaded, the described change does not happen, or it happens while the key is 0.

## Open questions

- The default of each option key. The readme gives almost none; the ini-register files show one player's values.
