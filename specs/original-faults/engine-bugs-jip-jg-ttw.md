---
topic: engine-bugs-jip-jg-ttw
system: original-faults
status: draft
---

# Faults of the original game that JIP LN NVSE, JohnnyGuitar NVSE and the TTW plugin fix

## Scope

Claims about the original program only: the faults that the GECK Wiki's engine bug list gives as fixed by JIP LN NVSE, by JohnnyGuitar NVSE and by the plugin of Tale of Two Wastelands. Each is a symptom with its conditions; where the list says which plugin now carries the fix, the claim says so. The engine must not share them.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |
| Nexus, Yukichigai Unofficial Patch, description | https://www.nexusmods.com/newvegas/mods/51664 | 2026-12-14 |

## Claims

**Fixed by JIP LN NVSE: items and weapons**

### C1

- claim: In the original game, the armour flag for a backpack misbehaves when the wearer holsters a weapon while moving; weapons carried on the back are affected. The list names both JIP LN and JohnnyGuitar for the fix.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor with such armour holsters while walking and the back-mounted weapon sits right.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, a hotkey for a weapon picks the copy in worst condition when the inventory holds several copies with the same set of mods.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With two copies at 20 and 90 percent condition, the hotkey equips the one at 90.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, the add block of an object script does not fire for an item made at a crafting bench until it is dropped and picked up. The list notes the fix covers armour and weapons that are not used up.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A crafted armour's add block fires at the moment of crafting.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: In the original game, a weapon with mods is drawn as the unmodified weapon when another actor carries it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A non-player actor holding a scoped weapon shows the scope.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: In the original game, adding an ammunition form to an ammunition form list with AddFormToFormList makes the game crash while a save is being loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A save made after such a call loads.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: In the original game, a form list of ammunition whose first entry is not ammunition (a misc item) crashes the game. The list says this fix moved from the TTW plugin to JIP LN.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A weapon whose ammunition list starts with a misc item can be equipped and fired.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: In the original game, a weapon with mods loses the plus mark behind its name when it is sold or moved between containers.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The mark is still shown in the other container's list.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: In the original game, ejected casings vanish almost at once in first person but stay for a short while in third person, so first person ignores the game setting for their fade time.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Casings last equally long in both views.
- engine: do not reproduce: the fixed behaviour is the target

### C9

- claim: In the original game, a weapon that fires several projectiles per shot makes a sound and a muzzle flash for each projectile, which causes a long pause when there are many.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A weapon with 20 projectiles per shot costs no more frame time for sound and flash than one with 1.
- engine: do not reproduce: the fixed behaviour is the target

### C10

- claim: In the original game, firing a weapon that has no muzzle flash at a target beyond a certain distance crashes the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Such a weapon fires at a far target without a crash.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: In the original game, a projectile with no sound assigned crashes the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A projectile without a sound flies and hits.
- engine: do not reproduce: the fixed behaviour is the target

### C12

- claim: In the original game, lights attached to projectiles and to explosions do not shine.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A projectile with a light lights the ground under its path.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: In the original game, the perk entry point that changes how long chems last does not leave out consumables with the food flag, so it changes food as well.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14; also read https://www.nexusmods.com/newvegas/mods/51664 (saved 2026-12-14)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With a perk on that entry point, a food item's effect lasts as long as without the perk.
- engine: do not reproduce: the fixed behaviour is the target

**Fixed by JIP LN NVSE: actors, dialogue and world**

### C14

- claim: In the original game, a perk with an activate entry set to run at once crashes the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Such a perk runs its script on activation.
- engine: do not reproduce: the fixed behaviour is the target

### C15

- claim: In the original game, ash piles in cells whose encounter zone never resets never go away.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An ash pile in such a cell is gone after the usual clean-up time.
- engine: do not reproduce: the fixed behaviour is the target

### C16

- claim: In the original game, dialogue of the death-response kind never plays.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor with a death response line speaks it when a nearby ally dies.
- engine: do not reproduce: the fixed behaviour is the target

### C17

- claim: In the original game, the dialogue for the player being hit and for a non-player actor being hit does not play. The list gives this under both JIP LN and the TTW plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A hit actor with a hit line speaks it.
- engine: do not reproduce: the fixed behaviour is the target

### C18

- claim: In the original game, kill challenges count an essential actor that is only knocked out.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Knocking out an essential actor leaves the kill counter unchanged.
- engine: do not reproduce: the fixed behaviour is the target

### C19

- claim: In the original game, the AI still sees markers that are disabled.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor does not use a disabled furniture or patrol marker.
- engine: do not reproduce: the fixed behaviour is the target

### C20

- claim: In the original game, the needs values of hardcore mode (thirst, hunger, lack of sleep) have no lower bound and can go far below zero.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Lowering a needs value by more than its amount leaves it at 0.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: In the original game, voice modulation of a talking activator does not work while the player is in dialogue mode, never works on holotapes, and fails on some talking activators.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A holotape with a modulation effect plays with the effect.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: In the original game, an actor with the condition OffersServicesNow in its dialogue, where no GetIsID condition comes before it, crashes the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Dialogue with that condition first in the list opens.
- engine: do not reproduce: the fixed behaviour is the target

### C23

- claim: In the original game, dialogue with a talking activator crashes where a reference is missing.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Talking to an activator whose speaker reference is unset does not crash.
- engine: do not reproduce: the fixed behaviour is the target

### C24

- claim: In the original game, an unlocked teleport door that has an owner is shown in the warning colour on the HUD even when the cell behind it is public.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The prompt for such a door uses the normal colour.
- engine: do not reproduce: the fixed behaviour is the target

### C25

- claim: In the original game, acoustic spaces placed in the world have no effect.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Sound inside a placed acoustic space uses the space's settings.
- engine: do not reproduce: the fixed behaviour is the target

### C26

- claim: In the original game, radio songs stop at random or the next song is not started.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A radio station plays for an hour without a gap longer than its pause between tracks.
- engine: do not reproduce: the fixed behaviour is the target

### C27

- claim: In the original game, Z-height checks in AI packages for markers, and for navmeshes with doors, do not work at all. The list says this fix moved from the TTW plugin to JIP LN; it also lists it under lStewieAl's Tweaks.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor chooses a marker on its own floor over one directly above it.
- engine: do not reproduce: the fixed behaviour is the target

**Fixed by JIP LN NVSE: sky and image space**

### C28

- claim: In the original game, image-space modifiers set for midnight never apply.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A weather's midnight modifier is visible at 0:00.
- engine: do not reproduce: the fixed behaviour is the target

### C29

- claim: In the original game, image-space modifiers set for high noon fade in the wrong direction.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The noon modifier is strongest at 12:00.
- engine: do not reproduce: the fixed behaviour is the target

### C30

- claim: In the original game, after the player has entered and left a cell the sun glare texture is replaced by a plain halo.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The sun glare looks the same before and after a visit to an interior.
- engine: do not reproduce: the fixed behaviour is the target

### C31

- claim: In the original game, clouds are missing for several seconds after the player leaves an interior.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Clouds are drawn in the first frame outside.
- engine: do not reproduce: the fixed behaviour is the target

**Fixed by JohnnyGuitar NVSE**

### C32

- claim: In the original game, a companion's goodbye line does not play after trading with the companion.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Closing the trade window is followed by the companion's goodbye line.
- engine: do not reproduce: the fixed behaviour is the target

### C33

- claim: In the original game, the misc statistic for water drunk is not raised together with the counter of the matching challenge.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Drinking raises both numbers.
- engine: do not reproduce: the fixed behaviour is the target

### C34

- claim: In the original game, entering a cell that holds ash piles raises the statistic for disintegrated enemies. The list gives this under JohnnyGuitar, the TTW plugin and lStewieAl's Tweaks.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The statistic is the same before and after walking into a cell with three ash piles.
- engine: do not reproduce: the fixed behaviour is the target

### C35

- claim: In the original game, the challenge for kills by disintegration counts every critical energy kill by anyone, not only the player's. The list says this fix moved from the TTW plugin to JohnnyGuitar, and also lists it under lStewieAl's Tweaks.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A companion's critical energy kill leaves the player's challenge counter unchanged.
- engine: do not reproduce: the fixed behaviour is the target

### C36

- claim: In the original game, a weapon that has a backpack part and a mod applied leaves a second backpack on the actor each time it is unequipped and equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: After ten equip cycles the actor shows one backpack.
- engine: do not reproduce: the fixed behaviour is the target

### C37

- claim: In the original game, a weapon's backpack part can stay on the actor after RemoveAllItems or RemoveAllTypedItems.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: After RemoveAllItems no backpack part is drawn.
- engine: do not reproduce: the fixed behaviour is the target

### C38

- claim: In the original game, hostile creatures, and perhaps other actors, can sometimes shoot the player while facing away.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In the original game without the fix: A ranged attack only starts when the target is inside the attacker's firing arc.
- engine: do not reproduce: the fixed behaviour is the target

### C39

- claim: In the original game, death lines are cut off before they end. The list says this fix moved from the TTW plugin to JohnnyGuitar.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A two-second death line plays to its end.
- engine: do not reproduce: the fixed behaviour is the target

**Fixed by the TTW plugin**

### C40

- claim: In the original game, perk entry points do not apply to the weapon that is already equipped when a save is loaded, for example a faster reload. The list says lStewieAl's Tweaks now carries this fix.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Reload time right after loading equals reload time after re-equipping the weapon.
- engine: do not reproduce: the fixed behaviour is the target

### C41

- claim: In the original game, hit dialogue, once working, would not play on every hit as it did in Fallout 3 but has a cool-down timer. The list calls the Fallout 3 behaviour intended for that game and the timer unintended here.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With hit dialogue restored, two hits one second apart give two lines.
- engine: unknown: needs observation

### C42

- claim: In the original game, a radio that is a talking activator with a radius does not play in a child worldspace. The list says the TTW plugin turned its fix into a function that switches the behaviour, and lStewieAl's Tweaks lists the fix too.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Such a radio is heard inside a child worldspace of its own worldspace.
- engine: do not reproduce: the fixed behaviour is the target

## Open questions

- The list names several fixes under two or three plugins. Which plugin's version is active when all are installed is not stated.
- The saved page for the TTW plugin's functions is missing from the archive, so nothing here says how its switch function is called.
